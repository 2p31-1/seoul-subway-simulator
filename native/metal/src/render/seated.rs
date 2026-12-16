use super::{Drive, Mat4, Route, Vec3, commuters, g};
use g::util::DeviceExt;
use std::ops::Range;

const OUTFITS: usize = 10;
pub(super) const CAPACITY: usize = 64;

pub(super) struct Models {
    vertices: g::Buffer,
    indices: g::Buffer,
    ends: [u32; OUTFITS],
    ranges: Groups,
}

type Groups = [[Range<u32>; OUTFITS]; 2];

impl Models {
    pub(super) fn new(device: &g::Device) -> Self {
        let upload = |contents: &[u8], usage| {
            device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("seated commuters"),
                contents,
                usage,
            })
        };
        Self {
            ranges: std::array::from_fn(|_| std::array::from_fn(|_| 0..0)),
            vertices: upload(
                include_bytes!(concat!(env!("OUT_DIR"), "/seated.vertices")),
                g::BufferUsages::VERTEX,
            ),
            indices: upload(
                include_bytes!(concat!(env!("OUT_DIR"), "/seated.indices")),
                g::BufferUsages::INDEX,
            ),
            ends: serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/seated.json")))
                .unwrap(),
        }
    }

    pub(super) fn update(
        &mut self,
        seats: &[(usize, Mat4)],
        route: &Route,
        drive: &Drive,
        eye: Vec3,
        transforms: &mut Vec<Mat4>,
    ) -> Range<u32> {
        Self::group(&mut self.ranges, seats, route, drive, eye, transforms)
    }

    fn group(
        groups: &mut Groups,
        seats: &[(usize, Mat4)],
        route: &Route,
        drive: &Drive,
        eye: Vec3,
        transforms: &mut Vec<Mat4>,
    ) -> Range<u32> {
        // A busy platform must never evict a rider from the moving car.
        let mut riders = Vec::with_capacity(CAPACITY);
        commuters::saloon(route, drive, |id, t| riders.push((id, t, 0.)));
        let count = riders.len();
        // Only upload nearby benches; a streamed landscape can span several stations.
        riders.extend(seats.iter().filter_map(|&(id, t)| {
            let d = eye.distance_squared(t.w_axis.truncate());
            (d < 80. * 80.).then_some((id, t, d))
        }));
        if riders.len() > CAPACITY {
            riders[count..].select_nth_unstable_by(CAPACITY - count, |a, b| a.2.total_cmp(&b.2));
            riders.truncate(CAPACITY);
        }
        let start = transforms.len() as u32;
        let (cabin, platform) = riders.split_at(count);
        for (ranges, seats) in groups.iter_mut().zip([cabin, platform]) {
            for (id, range) in ranges.iter_mut().enumerate() {
                let first = transforms.len() as u32;
                transforms.extend(seats.iter().filter_map(|&(i, t, _)| (i == id).then_some(t)));
                *range = first..transforms.len() as u32;
            }
        }
        start..start + count as u32
    }

    pub(super) fn draw(&self, pass: &mut g::RenderPass) {
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), g::IndexFormat::Uint32);
        let mut first = 0;
        for (id, end) in self.ends.into_iter().enumerate() {
            for ranges in &self.ranges {
                if !ranges[id].is_empty() {
                    pass.draw_indexed(first..end, 0, ranges[id].clone());
                }
            }
            first = end;
        }
    }
}

#[test]
fn crowded_platform_does_not_displace_or_relight_cabin_riders() {
    let routes = Route::catalog();
    let r = routes.iter().find(|r| r.code == "K2").unwrap();
    let mut d = Drive::new(r.stops.iter().find(|s| s.code == "212").unwrap());
    d.start_time(8 * 60);
    d.view(super::View::Saloon);
    let eye = d.camera(r).0;
    let platform = vec![(0, Mat4::from_translation(eye)); CAPACITY];
    let mut groups: Groups = std::array::from_fn(|_| std::array::from_fn(|_| 0..0));
    let mut empty = vec![Mat4::IDENTITY];
    let cabin = Models::group(&mut groups, &[], r, &d, eye, &mut empty);
    assert!(!cabin.is_empty());
    let mut busy = vec![Mat4::IDENTITY];
    assert_eq!(
        Models::group(&mut groups, &platform, r, &d, eye, &mut busy),
        cabin
    );
    assert_eq!(busy.len(), CAPACITY + 1);
    assert_eq!(&busy[..empty.len()], &empty);
    assert_eq!(groups[1][0].start, cabin.end);
}
