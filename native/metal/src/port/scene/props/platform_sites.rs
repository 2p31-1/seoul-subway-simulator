//! Mixed-length local trains. Only scenery is added here. Distances and
//! which screen doors open continue to come from the booked train.
use super::platform::{Boarding, StopMarker, boarding, label, print, stop_marker};
use super::{Batch, Frame, Lod, add_detail, js};
use crate::canvas::hex;
use crate::course::Platform;
use crate::scene::stop_guide::stop_guide_position;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Bank {
    Gyeongbu,
    Gyeongui,
    Ansan,
}

impl Bank {
    // Compared the departure and the next 20 m in both directions of all
    // 38 services. Require a shared road and compatible platform numbers.
    // Do not merge the two faces of an island or the two levels of Gajwa.
    fn select(route: &str, code: &str, dir: f64) -> Option<Self> {
        match (route, code) {
            // Gasan, Doksan, Geumcheon-gu Office. The shuttle is separate
            // at Yeongdeungpo and uses offset stops at Guro.
            ("K1S" | "K1D" | "K1G", "P142" | "P143" | "P144") => Some(Self::Gyeongbu),
            // Goksan, Baengma, Pungsan and the Wonsi departure at Ilsan.
            // https://m.blog.naver.com/qkrtmdwns0x/223200997052
            // https://m.blog.naver.com/qkrtmdwns0x/223200931762
            // https://m.blog.naver.com/qkrtmdwns0x/223200926694
            // https://m.blog.naver.com/qkrtmdwns0x/223198751278
            ("Kc" | "KcS", "K323" | "K324" | "K325") | ("Ki", "S08" | "S09" | "S10") => Some(Self::Gyeongui),
            ("Kc" | "KcS", "K326") | ("Ki", "S07") if dir > 0. => Some(Self::Gyeongui),
            ("K4", "450" | "451" | "452" | "453" | "454" | "455")
            | ("Kd", "K252" | "K253" | "K254" | "K255" | "K256" | "K257") => Some(Self::Ansan),
            _ => None,
        }
    }

    fn lengths(self) -> (u8, u8) {
        match self {
            Self::Gyeongbu => (4, 10),
            Self::Gyeongui => (4, 8),
            Self::Ansan => (6, 10),
        }
    }

    // On the Ansan line the 6-car train has been photographed using the
    // leading end of the platform (https://brunch.co.kr/@bigstar102/174).
    // A second cab plate or an inactive-door decal based on centring there
    // would contradict that arrangement. Keep the active door index only.
    fn other(self, active: u8) -> Option<u8> {
        let (short, long) = self.lengths();
        if self == Self::Ansan {
            None
        } else if active == short {
            Some(long)
        } else if active == long {
            Some(short)
        } else {
            None
        }
    }
}

/// Convert a zero-based gate in the longer bank into a one-based car
/// number, or None where that train has no doors. The middle four cars
/// of ten correspond to 4..7, those of eight to 3..6.
fn car_at(index: u8, bank: u8, cars: u8) -> Option<u8> {
    let first = bank.checked_sub(cars)? / 2;
    let car = index.checked_sub(first)?;
    (car < cars).then(|| car + 1)
}

// At Geumcheon-gu Office the Seoul express uses the inside pair. The
// pictured shuttle sign is on platform 1, never on platforms 2 and 3.
fn shared_face(code: &str, dir: f64, platform: Option<&str>) -> bool {
    code != "P144" || platform == Some(if dir > 0. { "1" } else { "4" })
}

// Dark numbered triangles at the sliding leaves. Doksan and Gasan have
// pink tiles. The blue secondary number is a game aid for the shared bay.
// https://m.blog.naver.com/qkrtmdwns0x/222853232695
// https://m.blog.naver.com/qkrtmdwns0x/222853222438
// https://m.blog.naver.com/qkrtmdwns0x/222853217300
fn gate_index(b: &Batch, frame: &Frame, car: u8, door: u8, short_car: Option<u8>, pink: bool) {
    let text = format!("{car}-{door}");
    let name = format!("props-gate-{text}-{pink}");
    let key = print(b, &name, 144., 96., 0.87, |pen, w, h| {
        pen.set_fill_style(hex(if pink { 0xcd948c } else { 0xdcb969 }));
        pen.fill_rect(0., 0., w, h);
        pen.set_fill_style(hex(0x353739));
        pen.begin_path();
        pen.move_to(0., 0.);
        pen.line_to(w, 0.);
        pen.line_to(w / 2., h);
        pen.fill();
        label(pen, &text, 72., 23., 84., 42., 0xfff7e1);
    });
    frame.pad(key, 0., 0., 0., 0.272, 0.184, 0xffffff);
    if let Some(other) = short_car {
        let name = format!("props-gate-short-{other}-{door}");
        let key = print(b, &name, 192., 64., 0.9, |pen, w, h| {
            pen.set_fill_style(hex(0x20425b));
            pen.fill_rect(0., 0., w, h);
            label(pen, &format!("4량 {other}-{door}"), 96., 32., 178., 46., 0xf8f7ef);
        });
        frame.pad(key, 0.32, 0., 0., 0.336, 0.112, 0xffffff);
    }
}

// Geumcheon-gu Office, platform 1, 2019-10-24, white heading and a navy
// fourth-car sign on two hangers. The position along car four is estimated.
// https://commons.wikimedia.org/wiki/File:Korail-P144-Geumcheon-gu-office-station-platform-1-2-20191024-115044.jpg
fn gwangmyeong_sign(b: &Batch, st: &Platform, d: f64, floor: f64) {
    let p = b.coord(d, st.side * (st.edge + 1.31), floor + 2.64);
    let yaw = b.frame(d).yaw;
    add_detail(b, p, "Gwangmyeong shuttle", |b, lod| {
        let key = print(b, "props-shuttle-four", 720., 240., 0.88, |pen, w, h| {
            pen.set_fill_style(hex(0xf8f8f4));
            pen.fill_rect(0., 0., w, h);
            pen.set_fill_style(hex(0x123056));
            pen.fill_rect(0., 110., w, h - 110.);
            label(pen, "광명행", 170., 56., 280., 78., 0x172c47);
            label(pen, "To Gwangmyeong", 511., 60., 342., 44., 0x172c47);
            label(pen, "정차위치 4호차 (4량 편성)", 360., 174., 679., 62., 0xfffffc);
        });
        let f = Frame::new(b, p, yaw);
        f.block(0., 0., 0., 1.466, 0.505, 0.096, 0x565b5c);
        for s in [-1., 1.] {
            f.block(s * 0.54, 0.585, 0., 0.028, 0.67, 0.028, 0x454a4d);
            if lod == Lod::Near {
                f.block(s * 0.54, 0.27, 0., 0.084, 0.038, 0.056, 0x787b7a);
                f.block(s * 0.54, 0.923, 0., 0.118, 0.026, 0.086, 0x606461);
            }
        }
        for angle in [yaw, yaw + js::PI] {
            Frame::new(b, p, angle).panel(key, 0., 0., 0.05, 1.44, 0.48, 0xffffff);
        }
    });
}

/// Called immediately after the ordinary plate and live indicator are fitted.
/// The inactive plate uses the same eye-to-side-window offset as the active
/// one. Both train types here have the same 20 m body and four doors.
pub(crate) fn fit(b: &Batch, st: &Platform) {
    let c = &b.course;
    let Some(bank) = Bank::select(&c.line.code, &st.stop.code, c.dir) else { return };
    let train = &c.line.train;
    let active = train.count as u8;
    let (short, long) = bank.lengths();
    if st.absent
        || st.siding.as_deref() == Some("bypass")
        || !shared_face(&st.stop.code, c.dir, st.platform.as_deref())
        || train.doors.len() != 4
        || train.length != 20.
        || (active != short && active != long)
    {
        return;
    }
    let side = st.side;
    let floor = train.floor - 0.026;
    let seed = st.i as u32;
    let other = bank.other(active);
    if let Some(cars) = other {
        let guide = stop_guide_position(c, st);
        let at = c.shift(guide.at, (f64::from(cars) - train.count) * train.length * 0.5);
        // Never hang a plate beyond the actual slab, including older maps
        // with only four gate bays in the short service's platform model.
        if (at - st.d).abs() + 0.25 <= st.half && guide.y.is_finite() {
            let p = b.coord(at, side * (st.edge + 0.078), guide.y);
            let yaw = b.frame(at).yaw - side * b.layout_sign(at) * js::PI / 2.;
            add_detail(b, p, "Second stop plate", |b, lod| {
                stop_marker(b, p, yaw, seed, lod, cars, StopMarker::Rail(&st.stop.name));
            });
        }
    }
    if st.stop.code == "P144" && c.dir > 0. {
        let fourth = (train.count - f64::from(short)) * 0.5 + 3.;
        gwangmyeong_sign(b, st, c.car(st.d, fourth), floor);
    }
    // Keep the door pitch of the current train. Use the longer bank for
    // the extensions of a centred shuttle, but only if it actually fits.
    let both = other.is_some();
    let slots = if both { long } else { active };
    let pink = matches!(st.stop.code.as_str(), "P142" | "P143" | "451" | "454" | "K253" | "K256");
    for index in 0..slots {
        // Follow Core::platform_doors exactly. Moving gates use rail length.
        // The six closed shuttle bays use a fixed pitch on the platform axis.
        let car = car_at(index, slots, active);
        let centre = match car {
            Some(car) => c.car(st.d, f64::from(car - 1)),
            None if c.line.code == "K1G" && st.platform_length.is_some() => {
                let offset = (f64::from(slots) * 0.5 - f64::from(index) - 0.5) * train.length;
                if offset.abs() + train.length * 0.5 > st.half {
                    continue;
                }
                st.d + offset
            }
            None => continue,
        };
        let anchor = b.coord(centre, side * (st.edge + 0.58), floor);
        let short_car = both.then(|| car_at(index, slots, short)).flatten();
        add_detail(b, anchor, "Platform door indices", |b, lod| {
            if lod != Lod::Near {
                return;
            }
            for (j, &dz) in train.doors.iter().enumerate() {
                let at = if car.is_some() { c.shift(centre, -dz) } else { centre - dz };
                let yaw = b.frame(at).yaw + side * b.layout_sign(at) * js::PI / 2.;
                let p = b.coord(at, side * (st.edge + 0.55), floor + 0.025);
                gate_index(b, &Frame::new(b, p, yaw), index + 1, j as u8 + 1, short_car, pink);
            }
            if both && short_car.is_none() {
                // Place it on the near fixed pane below the emergency bar,
                // clear of the sliding leaves (station_doors).
                let at = if car.is_some() { c.shift(centre, -0.62) } else { centre - 0.62 };
                let p = b.coord(at, side * (st.edge + 0.148), floor + 0.70);
                let yaw = b.frame(at).yaw + side * b.layout_sign(at) * js::PI / 2.;
                boarding(b, p, yaw, seed, lod, short, Boarding::NoStop);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centres_and_doors_agree_in_both_directions() {
        for (bank, first) in [(Bank::Gyeongbu, 3), (Bank::Gyeongui, 2)] {
            let (short, long) = bank.lengths();
            assert_eq!(bank.other(short), Some(long));
            assert_eq!(bank.other(long), Some(short));
            assert_eq!(bank.other(6), None);
            let mut shared = 0;
            for i in 0..long {
                let Some(car) = car_at(i, long, short) else { continue };
                assert_eq!(car + first, i + 1);
                for dz in [-7.08, -2.36, 2.36, 7.08] {
                    let at = |cars: u8, index: u8| (f64::from(cars) / 2. - f64::from(index) - 0.5) * 20. - dz;
                    assert_eq!(at(long, i), at(short, car - 1));
                    shared += 1;
                }
            }
            assert_eq!(shared, 16);
        }
    }

    #[test]
    fn geumcheon_excludes_seoul_express_and_unknown_roads() {
        for dir in [1., -1.] {
            assert_eq!(shared_face("P144", dir, Some("1")), dir > 0.);
            assert_eq!(shared_face("P144", dir, Some("4")), dir < 0.);
            for other in [None, Some("2"), Some("3")] {
                assert!(!shared_face("P144", dir, other));
            }
            assert!(Bank::select("K1G", "140", dir).is_none());
            assert!(Bank::select("K1G", "P144-1", dir).is_none());
        }
    }

    #[test]
    fn only_verified_roads_are_paired() {
        for dir in [-1., 1.] {
            assert_eq!(Bank::select("K1G", "P144", dir), Bank::select("K1S", "P144", dir));
            assert_eq!(Bank::select("Ki", "S10", dir), Bank::select("Kc", "K323", dir));
            assert!(Bank::select("K1G", "141", dir).is_none());
            assert!(Bank::select("KcS", "K315", dir).is_none());
            assert!(Bank::select("Ki", "S11", dir).is_none());
            assert!(Bank::select("K4", "456", dir).is_none());
            assert_eq!(Bank::select("Ki", "S07", dir).is_some(), dir > 0.);
        }
        assert!(Bank::Ansan.other(10).is_none());
        assert!(Bank::Ansan.other(6).is_none());
    }
}
