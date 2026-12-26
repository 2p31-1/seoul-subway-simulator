//! Things of the surface platforms of the light railways, Incheon Line 2, the
//! airport lines, Neunggok and the open ends of Lines 6, 8 and 9. Each was seen
//! in the photographs named beside it, with what it stands next to. The metres
//! along the platform, the depths and the sizes are estimates.
use super::under::{plate, telephone};
use super::*;
use crate::scene::open_station::Apron;
use crate::scene::stations::everline;
use crate::scene::stations::fit_out::wire_bin;
use crate::scene::turnout::platform_end;

const RED: u32 = 0xc0252b;
const BLACK: u32 = 0x1f2123;
const STEEL: u32 = 0xa9adaf;

/// The part of a platform that a thing is placed against.
struct Side<'a> {
    b: &'a Batch,
    st: &'a Platform,
    /// The outer edge, and the way from the track to it.
    wall: f64,
    out: f64,
    f: f64,
}
/// Called once for a station, before it is drawn.
pub(crate) fn furnish(b: &Batch, st: &Platform, aprons: &[Apron], gap: f64, f: f64) {
    if bare() || WEB_LOOK {
        return;
    }
    let (line, stop) = (&*b.course.line.code, &*st.stop.code);
    // Tracks on both sides, one model for the station.
    match (line, stop) {
        ("K9", "901") => {
            ends_gaehwa::draw(b, st, aprons, f);
            return gaehwa(b, st, gap / 2., f);
        }
        // A clear bin in black frames, before a lamp post (29508) and by a seat
        // (18831). The white stand beside it is left out: its use cannot be read.
        ("Kk", "Y110") => {
            return basket(b, st.d + b.course.dir * 13., gap / 2., f, &Cage { long: 0.42, wide: 0.42, high: 0.84, frame: BLACK, bars: 0 });
        }
        _ => {}
    }
    for p in aprons {
        let out = if p.fence != 0. {
            p.fence
        } else if (p.left + p.right) / 2. < gap / 2. {
            -1.
        } else {
            1.
        };
        let side = Side { b, st, wall: if out < 0. { p.left } else { p.right }, out, f };
        match line {
            _ if line.starts_with("Kj") => side.uline(stop),
            "Kk" => side.everline(stop),
            "Kb" => side.incheon2(stop),
            "Kp" => side.maglev(stop, (p.left + p.right) / 2.),
            "Km" if stop == "G100" => {
                // Over the name case of the plain half (7079, 27173, 7477).
                side.sos(side.at(-14.6), 0.06, 0.82);
            }
            "Ke" if stop == "A08" => side.unseo(),
            "Ki" if stop == "S12" => side.neunggok((p.left + p.right) / 2.),
            "K6" if stop == "648" => side.sinnae(),
            "K8" if stop == "821" => side.namwirye(),
            _ => {}
        }
    }
}

impl Side<'_> {
    /// `t` metres from the middle, the same for trains of both directions.
    fn at(&self, t: f64) -> f64 {
        self.st.d + self.b.course.dir * t
    }
    /// `depth` metres from the outer edge.
    fn x(&self, depth: f64) -> f64 {
        self.wall - self.out * depth
    }
    /// The way to the right of somebody who faces the wall.
    fn right(&self) -> f64 {
        -self.out * self.b.layout_sign(self.st.d)
    }
    fn bottle(&self, d: f64, depth: f64) {
        bottle(self.b, d, self.x(depth), self.f, -self.out);
    }
    /// A red plate `depth` from the outer edge, square to it.
    fn sos(&self, d: f64, depth: f64, rise: f64) {
        sos(self.b, d, self.x(depth), -self.out, self.f + rise);
    }

    /// Two clear bags in one steel frame beside the drink machine: on its left at
    /// City Hall (36424), Heungseon (36428) and Jungang (36434), on its right at
    /// Saemal (36442), the provincial office (36448), Hyoja (36453), Gonje (36457)
    /// and Eoryong (36462). Which platform each picture shows is not known.
    fn uline(&self, stop: &str) {
        let hand = match stop {
            "U114" | "U115" | "U117" => -1.,
            "U119" | "U120" | "U121" | "U122" | "U123" => 1.,
            // At the foot of a post beside the seats (35472).
            "U112" => {
                let (a, z) = (platform_end(&self.b.course, self.st, -1.), platform_end(&self.b.course, self.st, 1.));
                let pitch = (z - a) / js::ceil((z - a) / 7.3);
                return self.bottle(self.st.d + self.right() * ((z - a) - pitch) / 2., 0.66);
            }
            _ => return,
        };
        let c = &self.b.course;
        let machine = crate::scene::stations::uline_ways::machine(c, self.st, self.st.d);
        let (d, x) = (machine + hand * self.right(), self.x(0.78));
        let cage = Cage { long: 0.38, wide: 0.38, high: 0.76, frame: STEEL, bars: 3 };
        placed("open pair", d, x);
        add_detail(self.b, self.b.coord(d, x, self.f), "Platform basket", |b, _| {
            for o in [-0.21, 0.21] {
                cage.draw(b, d + o, x, self.f);
            }
        });
    }

    fn everline(&self, stop: &str) {
        // `furniture` of everline.rs has the steel cabinet here.
        let away = if matches!(stop, "Y117" | "Y120") { 7.5 } else { 9.9 };
        // Red plates up at the columns: 18833, 46444, 18837 and 46634.
        match stop {
            // On the face of the round post there, which a plate on the wall would go into.
            "Y112" | "Y113" | "Y116" => {
                let [a, z] = [-1., 1.].map(|side| platform_end(&self.b.course, self.st, side));
                let off = |d: &f64| js::abs(d - self.at(-away));
                if let Some(d) = everline::posts(a, z).into_iter().min_by(|p, q| off(p).total_cmp(&off(q))) {
                    self.sos(d, everline::POST[0] + everline::POST[1], 0.3);
                }
            }
            "Y124" => self.sos(self.at(-away), 0.05, 0.3),
            _ => {}
        }
        // The telephone on a post of its own (7403, 2401, 18838, 53860).
        match stop {
            "Y113" | "Y116" | "Y117" | "Y119" => self.post(self.at(-away - 1.15)),
            // A pale bin with its lid open at the side of the cabinet (53859).
            "Y120" => {
                let (d, x, f) = (self.at(-away - 1.2), self.x(0.62), self.f);
                placed("open basket", d, x);
                let front = -self.out;
                add_detail(self.b, self.b.coord(d, x, f), "Platform basket", |b, _| {
                    b.box_(Mat::PAINT, d, x, f + 0.38, 0.4, 0.76, 0.42, 0xd6d5cd);
                    b.box_(Mat::PAINT, d, x, f + 0.78, 0.42, 0.05, 0.44, 0x9b9a90);
                    b.box_(Mat::RUBBER, d, x, f + 0.807, 0.32, 0.006, 0.34, 0x24272a);
                    b.box_(Mat::PAINT, d, x + front * 0.204, f + 0.62, 0.008, 0.16, 0.34, 0xa32a2c);
                    b.box_(Mat::BASE, d, x + front * 0.204, f + 0.46, 0.008, 0.16, 0.34, 0xeceae4);
                });
            }
            _ => {}
        }
    }
    /// A dark case with a red side on a steel post with a round foot. The words
    /// on the side are left out.
    fn post(&self, d: f64) {
        let (x, f, front) = (self.x(0.62), self.f, -self.out);
        placed("open phone", d, x);
        add_detail(self.b, self.b.coord(d, x, f), "Emergency phone", |b, _| {
            b.pole(Mat::CHROME, d, x, f + 0.03, 0.14, 0.06, 0xc4c8c9);
            b.pole(Mat::CHROME, d, x, f + 0.6, 0.035, 1.14, 0xc4c8c9);
            b.box_(Mat::PAINT, d, x, f + 1.36, 0.18, 0.44, 0.28, 0x34363a);
            for o in [-0.146, 0.146] {
                b.box_(Mat::PAINT, d + o, x, f + 1.38, 0.17, 0.5, 0.012, RED);
            }
            b.box_(Mat::GLASS, d, x + front * 0.094, f + 1.4, 0.008, 0.28, 0.2, 0x6d777b);
            b.box_(Mat::RUBBER, d - 0.05, x + front * 0.1, f + 1.4, 0.02, 0.2, 0.045, 0x15171a);
        });
    }

    fn incheon2(&self, stop: &str) {
        let d = match stop {
            // Past the blue cupboard (40743).
            "I201" => 21.88,
            // On the other side of the drink machine (40583).
            "I226" => 19.38,
            _ => return,
        };
        let cage = Cage { long: 0.38, wide: 0.38, high: 0.86, frame: BLACK, bars: 3 };
        // Level with the front of the machine, clear of the wall and the seats.
        basket(self.b, self.at(d), self.x(0.78), self.f, &cage);
        if stop == "I201" {
            // Steel case with a bell and a lit lamp right of a name board, and the wrapped
            // pipe between the two (34167). Its words are left out.
            let (d, x, f, front) = (self.at(-7.9), self.x(0.42), self.f, -self.out);
            let pipe = self.at(-8.36);
            placed("open hydrant", d, x);
            add_detail(self.b, self.b.coord(d, x, f), "Platform hydrant", |b, _| {
                b.box_(Mat::STEEL, d, x, f + 1.02, 0.4, 2.04, 0.76, 0xc3c7c9);
                for y in [1.06, 1.52] {
                    b.box_(Mat::RUBBER, d, x + front * 0.202, f + y, 0.004, 0.012, 0.74, 0x6f7477);
                }
                for y in [0.56, 1.78] {
                    b.box_(Mat::RUBBER, d - self.right() * 0.28, x + front * 0.206, f + y, 0.012, 0.16, 0.04, 0x33383b);
                }
                let (bell, lamp) = (d - self.right() * 0.16, d - self.right() * 0.02);
                b.box_(Mat::PAINT, bell, x + front * 0.23, f + 1.32, 0.06, 0.15, 0.15, 0xb3201f);
                b.box_(Mat::LIGHT, lamp, x + front * 0.21, f + 1.36, 0.02, 0.05, 0.08, lamps::ALARM);
                b.pole(Mat::PAINT, pipe, x, f + 0.58, 0.05, 1.16, 0xc83a62);
            });
        }
    }

    fn maglev(&self, stop: &str, middle: f64) {
        let round = |d: f64, x: f64| {
            placed("open bin", d, x);
            add_detail(self.b, self.b.coord(d, x, self.f), "Platform basket", |b, _| wire_bin(b, d, x, self.f));
        };
        match stop {
            // A wide grey rim over a dark glazed drum, by a post (1005).
            "101" => {
                let (d, x, f) = (self.at(9.4), middle, self.f);
                placed("open bin", d, x);
                add_detail(self.b, self.b.coord(d, x, f), "Platform basket", |b, _| {
                    b.pole(Mat::PAINT, d, x, f + 0.05, 0.21, 0.1, 0x55595b);
                    b.pole(Mat::PAINT, d, x, f + 0.4, 0.2, 0.62, 0x4d5b59);
                    b.pole(Mat::PAINT, d, x, f + 0.75, 0.25, 0.07, 0x8f9496);
                    b.pole(Mat::RUBBER, d, x, f + 0.787, 0.19, 0.008, 0x1d2022);
                });
            }
            // Between the guiding path and the glass (6541, 43226, 6513).
            "102" | "105" | "106" => {
                round(self.at(8.8), self.x(0.95));
                if stop == "102" {
                    // At the wall past the end of a bench (6541).
                    self.bottle(self.at(18.2), 0.5);
                }
            }
            _ => {}
        }
    }

    /// The plate hangs off a rib over the seats (24756, 19213), the bottle stands
    /// at the foot of a column near the stairs (412).
    fn unseo(&self) {
        let (a, z) = (platform_end(&self.b.course, self.st, -1.), platform_end(&self.b.course, self.st, 1.));
        let pitch = (z - a) / js::round((z - a) / 3.15);
        let i = js::round((self.at(-3.) - a) / pitch);
        // The ribs lean in over the platform, every other one is a slim one.
        let half = js::abs(self.wall - gap_at(&self.b.course, self.st.d) / 2.);
        let depth = crate::scene::stations::arex_unseo::rib_inset(half, self.f + 0.5 + 2.32, i % 2. == 0.);
        self.sos(a + i * pitch, depth - 0.02, 0.5);
        self.bottle(self.at(2.5), 0.62);
    }

    /// A round bin with a clear bag beside a column (46546) and the red plate at
    /// the foot of the stairs (46548). The columns are those of seohae.rs.
    fn neunggok(&self, c: f64) {
        let (b, st, f) = (self.b, self.st, self.f);
        let (a, z) = (platform_end(&b.course, st, -1.), platform_end(&b.course, st, 1.));
        let pitch = (z - a) / js::round((z - a) / 7.2);
        let column = |at: f64| a + (js::floor((at - a) / pitch) + 0.5) * pitch;
        let d = column(self.at(24.)) + b.course.dir * 0.62;
        placed("open bin", d, c);
        add_detail(b, b.coord(d, c, f), "Platform basket", |b, _| wire_bin(b, d, c, f));
        // The stairs go up along the course of the model, whichever that is. The
        // first column clear of them is a single one.
        sos(b, column(st.d - 10.6), c - 0.27, -1., f + 0.3);
    }

    /// The piers of sinnae.rs come 9.6 m apart. A bottle stands in the corner of
    /// some (7066, 7068), an orange telephone and its plate are on others (7074,
    /// 7075). Which ones is an estimate.
    fn sinnae(&self) {
        let (b, st) = (self.b, self.st);
        let end = 2. * st.half - 23.;
        let first = if b.course.dir > 0. { st.d - st.half } else { st.d - st.half + 23. };
        let pier = |i: f64| Some(4.6 + 9.6 * i).filter(|t| t + 2. < end).map(|t| first + t);
        for d in [4., 8., 12.].into_iter().filter_map(pier) {
            self.bottle(d + 0.86, 0.2);
        }
        for d in [3., 9.].into_iter().filter_map(pier) {
            let x = self.x(0.9);
            placed("open call", d, x);
            add_detail(b, b.coord(d, x, self.f), "Emergency phone", |b, _| {
                telephone(b, d, x, -self.out, self.f, 0xe08a1e);
                plate(b, d, x, -self.out, self.f + 0.35, RED);
            });
        }
    }

    /// A red case and the plate over it on a post of the windows: beside the
    /// waiting room (7550, 38024) and by the seats at the other end (6329, 3001).
    /// Bottles stand at the end of a seat (6329, 6333).
    fn namwirye(&self) {
        let (b, f, front) = (self.b, self.f, -self.out);
        let half = self.st.half;
        let bay = half / 10.;
        for i in [4., 15.] {
            let (d, x) = (self.at(half * (i / 10. - 1.)), self.x(0.295));
            placed("open call", d, x);
            add_detail(b, b.coord(d, x, f), "Emergency phone", |b, _| {
                b.box_(Mat::PAINT, d, x + front * 0.06, f + 1.32, 0.12, 0.36, 0.28, 0x9c2226);
                b.box_(Mat::RUBBER, d, x + front * 0.123, f + 1.33, 0.006, 0.24, 0.2, 0x5b1518);
                plate(b, d, x, front, f + 0.1, RED);
            });
        }
        for i in [6., 14.] {
            self.bottle(self.at(half * (i / 10. - 1.) + bay / 2. + 1.6), 0.58);
        }
    }
}

/// Gaehwa. Two red plates on the columns that have the wheeled bottles (231,
/// 7348, 26541, 26542). The drink machine looks along the platform (39366). The
/// waiting room behind it is not modelled, so it has a column at its back.
fn gaehwa(b: &Batch, st: &Platform, c: f64, f: f64) {
    let dir = b.course.dir;
    let at = |t: f64| st.d + dir * t;
    for i in (0..5).map(f64::from) {
        let d = at(-37. + 24. * i);
        for s in [-1., 1.] {
            sos(b, d, c + s * 0.55, s, f + 0.2);
        }
    }
    let (d, y) = (at(24.2), |h: f64| f + h);
    placed("open machine", d, c);
    b.box_(Mat::PAINT, d, c, y(0.93), 1.1, 1.84, 0.78, 0xe6e9ec);
    // Without a range, as the rows of `vendors`: the driver sees the lit window from afar.
    let part = Batch::new(&b.course, &b.kit, "Platform machine");
    const CANS: [u32; 5] = [0x3f8f4a, 0xb8743a, 0x3a6fa6, 0xe0b250, 0xd8dde0];
    // Its right hand as one looks at it.
    let hand = -dir * b.layout_sign(d);
    let front = |o: f64| d + dir * (0.39 + o);
    let glass = c - hand * 0.12;
    part.box_(Mat::LIGHT, front(0.005), glass, y(1.24), 0.74, 0.98, 0.02, 0xdfe6e4);
    for row in 0..3 {
        let h = 0.86 + 0.3 * f64::from(row);
        part.box_(Mat::STEEL, front(0.02), glass, y(h - 0.02), 0.72, 0.036, 0.02, 0xc9ced0);
        for i in 0..8 {
            let color = CANS[(row * 2 + i / 2) as usize % CANS.len()];
            part.box_(lamps::GOODS, front(0.026), glass + (f64::from(i) - 3.5) * 0.086, y(h + 0.09), 0.054, 0.17, 0.034, color);
        }
    }
    part.box_(Mat::RUBBER, front(0.008), glass, y(0.32), 0.62, 0.2, 0.02, 0x22262a);
    part.box_(Mat::BASE, front(0.008), c - hand * 0.27, y(0.61), 0.34, 0.2, 0.016, 0x3d78b0);
    part.box_(Mat::RUBBER, front(0.008), c + hand * 0.41, y(0.75), 0.18, 0.4, 0.02, 0x2e3338);
    b.append(part.finish());
}

fn bottle(b: &Batch, d: f64, x: f64, f: f64, s: f64) {
    let p = b.coord(d, x, f);
    let yaw = b.frame(d).yaw + s * js::PI / 2. * b.layout_sign(d);
    placed("open bottle", d, x);
    add_detail(b, p, "Platform extinguisher", |b, lod| {
        kit::model(b, p, yaw, 0, lod, Kind::Extinguisher);
    });
}
/// The plate of `under.rs`, 2.32 m over `f`, out from `x` towards `s`.
fn sos(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    placed("open plate", d, x + s * 0.2);
    add_detail(b, b.coord(d, x, f + 2.3), "Emergency plate", |b, _| plate(b, d, x, s, f, RED));
}

/// A square frame with a clear bag in it.
struct Cage {
    long: f64,
    wide: f64,
    high: f64,
    frame: u32,
    /// Thin bars on each face.
    bars: i32,
}
impl Cage {
    fn draw(&self, b: &Batch, d: f64, x: f64, f: f64) {
        let (l, w) = (self.long / 2. - 0.015, self.wide / 2. - 0.015);
        let (low, tall) = if self.bars == 0 { (0.07, 0.1) } else { (0.05, 0.03) };
        for (y, h) in [(low, tall), (self.high - 0.02, 0.04)] {
            for s in [-1., 1.] {
                b.box_(Mat::PAINT, d + s * l, x, f + y, self.wide, h, 0.03, self.frame);
                b.box_(Mat::PAINT, d, x + s * w, f + y, 0.03, h, self.long - 0.06, self.frame);
            }
        }
        for p in [-1., 1.] {
            for q in [-1., 1.] {
                b.box_(Mat::PAINT, d + p * l, x + q * w, f + self.high / 2., 0.03, self.high, 0.03, self.frame);
            }
            for i in 1..=self.bars {
                let u = 2. * f64::from(i) / f64::from(self.bars + 1) - 1.;
                b.box_(Mat::PAINT, d + p * l, x + u * w, f + self.high / 2., 0.01, self.high, 0.01, self.frame);
                b.box_(Mat::PAINT, d + u * l, x + p * w, f + self.high / 2., 0.01, self.high, 0.01, self.frame);
            }
        }
        b.box_(Mat::GLASS, d, x, f + self.high / 2., self.wide - 0.08, self.high - 0.1, self.long - 0.08, 0xe4e9e9);
    }
}
fn basket(b: &Batch, d: f64, x: f64, f: f64, cage: &Cage) {
    placed("open basket", d, x);
    add_detail(b, b.coord(d, x, f), "Platform basket", |b, _| cage.draw(b, d, x, f));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::station::Station;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// Station, and how many of each thing its model has.
    const SITES: &[(&str, &str, &[(&str, usize)])] = &[
        ("Kj", "U112", &[("open bottle", 2)]),
        ("Kj", "U114", &[("open pair", 2)]),
        ("Kj", "U115", &[("open pair", 2)]),
        ("Kj", "U117", &[("open pair", 2)]),
        ("Kj", "U119", &[("open pair", 2)]),
        ("Kj", "U120", &[("open pair", 2)]),
        ("Kj", "U121", &[("open pair", 2)]),
        ("Kj", "U122", &[("open pair", 2)]),
        ("Kj", "U123", &[("open pair", 2)]),
        ("Kk", "Y110", &[("open basket", 1)]),
        ("Kk", "Y112", &[("open plate", 2)]),
        ("Kk", "Y113", &[("open plate", 2), ("open phone", 2)]),
        ("Kk", "Y116", &[("open plate", 2), ("open phone", 2)]),
        ("Kk", "Y117", &[("open phone", 2)]),
        ("Kk", "Y119", &[("open phone", 2)]),
        ("Kk", "Y120", &[("open basket", 2)]),
        ("Kk", "Y124", &[("open plate", 2)]),
        ("Kb", "I201", &[("open basket", 2), ("open hydrant", 2)]),
        ("Kb", "I226", &[("open basket", 2)]),
        ("Kp", "101", &[("open bin", 1)]),
        ("Kp", "102", &[("open bin", 2), ("open bottle", 2)]),
        ("Kp", "105", &[("open bin", 2)]),
        ("Kp", "106", &[("open bin", 2)]),
        ("Km", "G100", &[("open plate", 2)]),
        ("Ke", "A08", &[("open plate", 2), ("open bottle", 2)]),
        ("Ki", "S12", &[("open bin", 2), ("open plate", 2)]),
        ("K6", "648", &[("open bottle", 3), ("open call", 2)]),
        ("K8", "821", &[("open bottle", 4), ("open call", 4)]),
        ("K9", "901", &[("open plate", 10), ("open machine", 1)]),
    ];
    /// Half the length, half the width, the lowest and the highest part.
    fn size(code: &str, name: &str) -> [f64; 4] {
        let rise = match code {
            "G100" => 0.82,
            "A08" => 0.5,
            "901" => 0.2,
            _ => 0.3,
        };
        match name {
            "open bottle" => [0.13, 0.13, 0.02, 0.56],
            "open pair" => [0.4, 0.19, 0.02, 0.76],
            "open basket" => [0.19, 0.19, 0.02, 0.86],
            "open bin" => [0.25, 0.25, 0.02, 0.78],
            "open phone" => [0.15, 0.1, 0.02, 1.63],
            "open hydrant" => [0.38, 0.2, 0.02, 2.04],
            "open machine" => [0.39, 0.55, 0.02, 1.85],
            "open plate" => [0.02, 0.16, 2.14 + rise, 2.5 + rise],
            // On the face of a pier or a post.
            "open call" => [0.14, 0., 1.2, 1.5],
            _ => panic!("{name} has no size"),
        }
    }

    /// Every model has its things in both directions, on the same ground, clear
    /// of the boxes of the station and of the trains.
    #[test]
    fn the_open_platforms_have_their_things() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        // The app has the trees before any station (`Grounds::new`).
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let mut wrong: Vec<String> = vec![];
        for &(line, code, wanted) in SITES {
            let mut seen: Vec<Vec<(&str, [f64; 2])>> = vec![];
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code && !st.absent).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let (c, st, f) = (&model.c, &model.st, model.c.line.train.floor - 0.026);
                let gap = gap_at(c, st.d);
                let mut list = vec![];
                for &(name, d, x) in model.things.iter().filter(|p| p.0.starts_with("open ")) {
                    let [l, w, low, high] = size(code, name);
                    // The screens and the yellow line are within a metre of the edge.
                    let one = st.layout.as_deref() == Some("stacked");
                    let track = if one { js::abs(x) } else { js::min(js::abs(x), js::abs(x - gap)) };
                    let near = track - w - js::abs(st.edge);
                    if near < 1. {
                        wrong.push(format!("{line} {dir:+} {code}: {name} is {near:.2} m from the edge"));
                    }
                    let meets = |b: &&crate::scene::geometry::BoxCall| {
                        let own = name == "open machine" && js::abs(b.d - d) < 0.01 && js::abs(b.x - x) < 0.01;
                        let upright = b.rx == 0. && b.ry == 0. && b.rz == 0.;
                        let over = |p: f64, q: f64, size: f64| js::abs(p - q) < size - 0.01;
                        !own && upright
                            && b.y + js::abs(b.h) / 2. > f + low + 0.03
                            && b.y - js::abs(b.h) / 2. < f + high
                            && over(b.d, d, js::abs(b.l) / 2. + l)
                            && over(b.x, x, js::abs(b.w) / 2. + w)
                    };
                    if let Some(b) = model.boxes.iter().find(meets) {
                        let at = d - st.d;
                        wrong.push(format!("{line} {dir:+} {code}: {name} at {at:.2} is in {:.2}×{:.2}×{:.2} at {:.2}", b.w, b.h, b.l, b.d - st.d));
                    }
                    let p = c.place(d, x * c.layout_sign(d), 0.);
                    list.push((name, [p.x, p.z]));
                }
                for &(name, count) in wanted {
                    let found = list.iter().filter(|p| p.0 == name).count();
                    if found != count {
                        wrong.push(format!("{line} {dir:+} {code}: {found} of {count} {name}"));
                    }
                }
                let known = |name: &str| wanted.iter().any(|w| w.0 == name);
                wrong.extend(list.iter().filter(|p| !known(p.0)).map(|p| format!("{line} {dir:+} {code}: {} is not in the list", p.0)));
                seen.push(list);
            }
            // The two tracks are surveyed apart. The model of Neunggok turns its
            // stairs round with the train, and the plate stays at their foot.
            for (name, p) in seen[0].iter().filter(|p| (code, p.0) != ("S12", "open plate")) {
                let off = seen[1].iter().filter(|q| q.0 == *name).map(|q| (p[0] - q.1[0]).hypot(p[1] - q.1[1]));
                let off = off.fold(f64::INFINITY, js::min);
                if off > 5. {
                    wrong.push(format!("{line} {code}: {name} is {off:.1} m from the one of the other direction"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The window of the machine at Gaehwa and the goods in it do not go out at some distance.
    #[test]
    fn the_machine_of_gaehwa_is_lit_from_afar() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        let start = db.route("K9").stops.len() - 1;
        for (dir, start) in [(1., 0), (-1., start)] {
            let (plan, tracks) = departure(&db, "K9", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|st| &*st.stop.code == "901" && !st.absent).unwrap();
            let b = Batch::new(&c, &kit, "Machine");
            gaehwa(&b, st, gap_at(&c, st.d) / 2., 1.);
            let model = b.finish();
            let lit: Vec<_> = model.draws.iter().filter(|r| r.material == Mat::LIGHT).collect();
            let count: usize = lit.iter().map(|r| r.instances.len()).sum();
            assert!(count > 20, "{dir:+}: {count} lit");
            assert!(lit.iter().all(|r| r.range.is_none()), "{dir:+}");
        }
    }

    /// The round posts are not among the boxes of the station, but their square feet
    /// are. No plate goes into a post, and each hangs on one.
    #[test]
    fn the_plates_hang_on_the_round_posts() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let kit = Surfaces::open();
        let mut wrong: Vec<String> = vec![];
        for code in ["Y112", "Y113", "Y116"] {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0.0_f64 { 0 } else { db.route("Kk").stops.len() - 1 };
                let (plan, tracks) = departure(&db, "Kk", start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let st = c.stations.iter().find(|st| &*st.stop.code == code).unwrap();
                PLACED.with_borrow_mut(Vec::clear);
                drop(clear::drawn());
                drop(Station::new(&c, &kit, st, &net));
                let model = clear::drawn().unwrap();
                let same = |p: f64, q: f64| js::abs(p - q) < 0.001;
                let feet: Vec<_> = model.boxes.iter().filter(|b| same(b.w, 0.62) && same(b.h, 0.4) && same(b.l, 0.62)).collect();
                let plates: Vec<_> = model.things.iter().filter(|p| p.0 == "open plate").collect();
                if plates.len() != 2 || feet.is_empty() {
                    wrong.push(format!("{code} {dir:+}: {} plates, {} posts", plates.len(), feet.len()));
                }
                for &&(_, d, x) in &plates {
                    let [l, w, ..] = size(code, "open plate");
                    let r = everline::POST[1];
                    let inside = feet.iter().any(|b| js::abs(b.d - d) < r + l && js::abs(b.x - x) < r + w);
                    let held = feet.iter().any(|b| js::abs(b.d - d) < 0.01 && js::abs(b.x - x) < r + w + 0.06);
                    if inside || !held {
                        wrong.push(format!("{code} {dir:+}: the plate at {:.2} is in a post: {inside}, on one: {held}", d - model.st.d));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
