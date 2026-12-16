use super::{Drive, Route, Shape, Vertex, coach::leaves, g, g::util::DeviceExt};

pub(super) struct Leaves {
    closed: Vec<Vertex>,
    posed: Vec<Vertex>,
    parts: Vec<leaves::Leaf>,
    shapes: [Shape; 2],
    opening: f32,
}

impl Leaves {
    pub(super) fn new(device: &g::Device, route: &Route) -> Self {
        let (mesh, parts) = leaves::build(&route.code, route.color);
        let closed = mesh.vertices.clone();
        let usage = g::BufferUsages::VERTEX | g::BufferUsages::COPY_DST;
        let forward = Shape::upload_with_usage(device, mesh, usage);
        let reversed = Shape {
            v: device.create_buffer_init(&g::util::BufferInitDescriptor {
                label: Some("rear cab doors"),
                contents: bytemuck::cast_slice(&closed),
                usage,
            }),
            i: forward.i.clone(),
            ..forward
        };
        Self {
            posed: closed.clone(),
            closed,
            parts,
            shapes: [forward, reversed],
            opening: 0.,
        }
    }

    pub(super) fn car(&self, route: &Route, car: usize) -> &Shape {
        // The trailing cab uses the nose mesh with both horizontal axes reversed.
        &self.shapes[usize::from(car != 0 && car + 1 == route.cars)]
    }

    pub(super) fn update(&mut self, queue: &g::Queue, d: &Drive, route: &Route, opening: f32) {
        // Stop.side is already course.doorSide in travel coordinates.
        let signed = d.nearby(route).map_or(0., |stop| stop.side * opening);
        if self.opening == signed {
            return;
        }
        self.opening = signed;
        for (shape, fraction) in self.shapes.iter().zip([signed, -signed]) {
            for part in &self.parts {
                part.pose(&self.closed, &mut self.posed, fraction);
            }
            queue.write_buffer(&shape.v, 0, bytemuck::cast_slice(&self.posed));
        }
    }
}

#[test]
#[ignore = "set METAL_LEAF_CAPTURE_DIR for K1 platform and door captures"]
fn metal_k1_yard_doors() {
    use super::{Arc, Renderer, View};
    let out = std::path::PathBuf::from(std::env::var_os("METAL_LEAF_CAPTURE_DIR").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let runs = Arc::new(Route::catalog());
    let mut renderer = Renderer::new(None, 800, 450);
    let mut checked = 0;
    for (key, route) in runs.iter().enumerate() {
        for (i, stop) in route
            .stops
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.aprons.is_empty())
        {
            let mut d = Drive::new(stop);
            d.start_time(720);
            d.hud = false;
            d.view(View::Platform);
            let frame = route.sample(d.lead(route));
            let door = crate::coach::door_centres(&route.code)[1] * route.car_length / 20.;
            d.capture_from(
                frame.at(stop.side * 4.3, 2.52, door - 0.7),
                frame.at(stop.side * 1.77, 2.37, door),
            )
            .unwrap();
            for (phase, amount) in [("closed", 0.), ("start", 0.), ("open", 1.)] {
                if phase == "start" {
                    d.toggle_doors(route);
                } else {
                    d.advance(route, 0.8);
                }
                let file = out.join(format!(
                    "{}-{}-{}-{phase}.png",
                    route.code, stop.code, route.dir
                ));
                renderer.draw(&runs, key, &d, (key, i), Some(&file), None);
                let scene = renderer.scene.as_ref().unwrap();
                assert!((scene.doors.at(stop.d) - amount).abs() < 0.001);
                assert!((scene.leaves.opening - stop.side * amount).abs() < 0.001);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 16);
}

#[test]
#[ignore = "set METAL_LEAF_CAPTURE_DIR for offscreen Metal captures"]
fn metal_leaf_captures() {
    use super::{Arc, Renderer, View};
    let out = std::path::PathBuf::from(std::env::var_os("METAL_LEAF_CAPTURE_DIR").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let runs = Arc::new(Route::catalog());
    let mut renderer = Renderer::new(None, 800, 540);
    for (key, route) in runs.iter().enumerate().filter(|(_, r)| r.code == "K2") {
        let station = if route.dir == 1 { "213" } else { "219" };
        let index = route.stops.iter().position(|s| s.code == station).unwrap();
        let stop = &route.stops[index];
        let mut d = Drive::new(stop);
        d.start_time(if route.dir == 1 { 8 * 60 } else { 21 * 60 });
        d.hud = false;
        let lead = route.sample(d.lead(route));
        let tail = route.sample(d.lead(route) - (route.cars - 1) as f32 * route.car_length);
        for (phase, amount) in [("closed", 0.), ("half", 0.5), ("open", 1.), ("shut", 0.)] {
            if phase == "half" || phase == "shut" {
                d.toggle_doors(route);
                let file = out.join(format!("{station}-{phase}-start.png"));
                renderer.draw(&runs, key, &d, (key, index), Some(&file), None);
            }
            d.advance(route, if phase == "shut" { 0.8 } else { 0.4 });
            assert_eq!(d.speed, 0.);
            d.view(View::Saloon);
            let file = out.join(format!("{station}-aisle-{phase}.png"));
            renderer.draw(&runs, key, &d, (key, index), Some(&file), None);
            for (name, car, eye, side) in [
                ("saloon", lead, -0.3, stop.side),
                ("opposite", lead, -0.3, -stop.side),
                ("exterior", tail, 3.5, stop.side),
            ] {
                d.capture_from(
                    car.at(side * eye, 2.25, 2.36),
                    car.at(side * 1.52, 2.2, 2.36),
                )
                .unwrap();
                if eye < 0. {
                    d.view = View::Saloon;
                }
                let file = out.join(format!("{station}-{name}-{phase}.png"));
                renderer.draw(&runs, key, &d, (key, index), Some(&file), None);
                let opening = renderer.scene.as_ref().unwrap().leaves.opening;
                assert!(
                    (opening - stop.side * amount).abs() < 1e-4,
                    "{phase}: {opening}"
                );
            }
            if phase == "half" {
                d.paused = true;
                d.advance(route, 5.);
                // Force the same scene reload as flying >650 m from the train.
                renderer.scene.as_mut().unwrap().centre += 1000.;
                let file = out.join(format!("{station}-paused.png"));
                renderer.draw(&runs, key, &d, (key, index), Some(&file), None);
                assert!((renderer.scene.as_ref().unwrap().leaves.opening.abs() - 0.5).abs() < 1e-4);
                d.paused = false;
            }
        }
    }
}
