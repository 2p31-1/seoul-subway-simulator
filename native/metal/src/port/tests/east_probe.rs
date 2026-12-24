//! 임시: 기준 선형을 10 m마다 적는다. OUT, KEYS.
use seoul_port::course::Course;
use seoul_port::scene::way::{gap_at, siding_at};
use seoul_port::seoul::network::{Database, departure};
use std::fmt::Write;
#[test]
#[ignore]
fn probe() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
    let db = Database::read(&std::fs::read(root).unwrap()).unwrap();
    let mut out = String::new();
    for key in std::env::var("KEYS").unwrap().split(',') {
        for dir in [1., -1.] {
            let from = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, from, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            for s in &c.stations {
                let p = c.frame(s.d);
                writeln!(out, "S\t{key}\t{dir}\t{:.2}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{:?}\t{:?}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}", s.d, s.stop.code, s.stop.name, s.half, s.edge, s.side, s.layout, s.siding, gap_at(&c, s.d), siding_at(&c, s.d), p.x, p.z, p.y).unwrap();
            }
            let mut d = 0.;
            while d <= c.length {
                let p = c.frame(d);
                writeln!(out, "P\t{key}\t{dir}\t{d:.0}\t{:.3}\t{:.3}\t{:.3}\t{:.5}\t{:.5}\t{:.3}\t{:.3}\t{}", p.x, p.z, p.y, p.dx, p.dz, gap_at(&c, d), siding_at(&c, d), c.tunnel(d) as u8).unwrap();
                d += 10.;
            }
        }
    }
    std::fs::write(std::env::var("OUT").unwrap(), out).unwrap();
}
