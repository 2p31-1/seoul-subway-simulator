//! Ground height, water and rail clearance around a window of track.
use super::*;

pub(super) struct Land<'a> {
    pub(super) atlas: &'a Atlas,
    pub(super) samples: Vec<Frame>,
    pub(super) campus: Option<hanyang::Hill>,
    pub(super) konkuk: Option<Frame>,
}
impl Land<'_> {
    pub(super) fn new(route: &Route, samples: Vec<Frame>, start: f32, end: f32) -> Self {
        let mut land = Land {
            atlas: MAP.get_or_init(Atlas::load),
            samples,
            campus: None,
            konkuk: route
                .stops
                .iter()
                .find(|s| route.code == "K2" && s.code == "212")
                .map(|s| route.sample(s.d)),
        };
        let campus = |s: &crate::Stop| {
            s.code == "209" && s.d >= start - 250. && s.d <= end + 250. && route.code == "K2"
        };
        if land.samples.iter().any(|f| !f.tunnel) && route.stops.iter().any(campus) {
            land.campus = Some(hanyang::Hill::new(|x, z| land.coarse_ground(x, z)));
        }
        land
    }
    // Both K2 services share the junction; the Bundang tunnel below it
    // must not inherit surface works from the elevated railway.
    pub(super) fn seongsu(&self) -> bool {
        self.konkuk.is_some()
            || self
                .samples
                .iter()
                .any(|f| !f.tunnel && k2_seongsu_streets::deck(f.p))
    }
    pub(super) fn water(&self, x: f32, z: f32) -> bool {
        if let Some(stream) = guro_junction::anyangcheon(x, z) {
            return stream;
        }
        anyang::water(x, z)
            || gapyeong::channel(x, z)
            || yangsu::channel(x, z)
            || self.atlas.river.wet(x, z)
            || (self.atlas.cover(x, z) == 1 && self.atlas.river.distance(x, z) > 64.)
    }
    pub(super) fn near_siding(&self, p: Vec3, radius: f32) -> bool {
        let (x, z) = tile(p.x, p.z);
        let here = glam::Vec2::new(p.x, p.z);
        for i in x - 1..=x + 1 {
            for j in z - 1..=z + 1 {
                let Some(yard) = self.atlas.yards.get(&(i, j)) else {
                    continue;
                };
                for row in yard {
                    let [a, b, c, d] = row.0;
                    let start = glam::Vec2::new(a, b);
                    let delta = glam::Vec2::new(c, d) - start;
                    let t = ((here - start).dot(delta) / delta.length_squared().max(0.001))
                        .clamp(0., 1.);
                    if (start + delta * t).distance_squared(here) < radius * radius {
                        let (f, dist) = self.nearest((a + c) * 0.5, (b + d) * 0.5);
                        if !f.tunnel && dist >= width(f) + 1.1 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    pub(super) fn wet(&self, f: Frame) -> bool {
        let p = axis(f);
        self.water(p.x, p.z)
            || [15., 35.].into_iter().any(|r| {
                self.water(p.x - r * f.r.x, p.z - r * f.r.z)
                    && self.water(p.x + r * f.r.x, p.z + r * f.r.z)
            })
    }
    pub(super) fn raised(&self, f: Frame) -> bool {
        if k2_seongsu_streets::deck(f.p)
            || k4_changdong::viaduct(f)
            || (self.konkuk.is_some() && jamsil::approach(f))
        {
            return !f.tunnel;
        }
        let mut grade = self.atlas.dem(f.p.x, f.p.z);
        if let Some(site) = self.konkuk {
            grade = k2_konkuk::street(site, f.p.x, f.p.z, grade);
        }
        !f.tunnel && (f.p.y - grade > 4.35 || self.wet(f))
    }
    pub(super) fn nearest(&self, x: f32, z: f32) -> (Frame, f32) {
        let mut score = f32::MAX;
        let mut f = self.samples[0];
        for &s in &self.samples {
            let dist = distance2(axis(s), x, z);
            if dist < score {
                score = dist;
                f = s;
            }
        }
        let p = axis(f);
        let t = ((x - p.x) * f.f.x + (z - p.z) * f.f.z).clamp(-12., 12.);
        (f, distance2(p + f.f * t, x, z).sqrt())
    }
    pub(super) fn ground(&self, x: f32, z: f32) -> f32 {
        if yangsu::channel(x, z) {
            return yangsu::POOL;
        }
        if let Some(y) = anyang::ground(self, x, z) {
            return y;
        }
        if let Some(hill) = &self.campus
            && hanyang::patch(x, z)
        {
            return hill.height(x, z);
        }
        let grade = self.coarse_ground(x, z);
        let grade = guro_depot::ground(x, z, grade);
        let grade = guro_junction::anyangcheon_bed(x, z, grade);
        if let Some(y) = k2_seongsu_streets::ground(x, z, grade)
            && self.seongsu()
        {
            return y;
        }
        if let Some(site) = self.konkuk {
            let grade = jamsil::ground(x, z, grade);
            return k2_konkuk::street(site, x, z, grade);
        }
        let grade = k4_changdong::ground(self, x, z, grade);
        oksu_exterior::ground(self, x, z, grade)
    }
    pub(super) fn coarse_ground(&self, x: f32, z: f32) -> f32 {
        let (f, dist) = self.nearest(x, z);
        let h = self.atlas.dem(x, z);
        // A wholly underground window has no portal to cut through the
        // DEM. Never pull the street down to the tunnel floor.
        if f.tunnel && self.samples.iter().all(|s| s.tunnel) {
            return h;
        }
        // A portal and a tunnel can coexist in the same streamed window.
        // Preserve a full 32 m terrain-cell diagonal of clearance, so a
        // surface triangle cannot pierce the cab between sampled vertices.
        if f.tunnel && dist < 54. && h < f.p.y + 14.0 {
            return f.p.y - 1.6;
        }
        if self.atlas.river.wet(x, z) {
            return 5.7;
        }
        let bank = self.atlas.river.distance(x, z);
        if bank < 58. {
            let k = ((bank - 14.) / 44.).clamp(0., 1.);
            let shore = 5.95 + bank.min(14.) * 0.19;
            return (shore + (h - shore) * k).max(6.06).min(f.p.y - 1.);
        }
        if self.water(x, z) {
            return h.min(f.p.y - 2.).max(-0.3);
        }
        if dist > 64. {
            return h;
        }
        if self.raised(f) {
            return h.min(f.p.y - 2.3);
        }
        let grade = axis(f).y - 1.26;
        let k = ((dist - 29.) / 35.).clamp(0., 1.);
        grade + (h - grade) * k
    }
}

/// Surface height below an aerial camera near the distance d on the route.
pub fn ground_at(route: &Route, d: f32, x: f32, z: f32) -> f32 {
    let samples = (-40..=40)
        .map(|i| route.sample(d + i as f32 * 20.))
        .collect();
    Land::new(route, samples, d - 800., d + 800.).ground(x, z)
}
