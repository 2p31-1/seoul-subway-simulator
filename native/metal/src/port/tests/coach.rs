//! How long the coach interiors and cabs take to build.
use seoul_port::train::{
    cab::*, fleet::*, geometry::*, interior::passenger_space, shell::car_space,
};

/// `cargo test --release --test coach -- --ignored --nocapture`
#[test]
#[ignore = "measures time"]
fn time_to_build() {
    for code in ["K2", "K4", "Ke", "G"] {
        let f = &get_train_spec(code, None);
        let g = car_space(f, true);
        let mut times = vec![];
        let mut size = [0; 2];
        for _ in 0..30 {
            let start = std::time::Instant::now();
            let m = CoachMesh::new(true, false, false);
            passenger_space(&m, f, &g, true);
            driver_cab(&m, f, &g, false);
            let parts = m.take().parts();
            times.push(start.elapsed().as_secs_f64() * 1000.);
            size = [parts.iter().map(|p| p.vertices.len()).sum(), parts.iter().map(|p| p.indices.len()).sum()];
        }
        times.sort_by(f64::total_cmp);
        println!("{code}: {:.2} ms (median of 30), {size:?} vertices and indices", times[15]);
    }
}
