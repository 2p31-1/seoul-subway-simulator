//! Mixed-length local trains. Only scenery is added here. Distances and
//! which screen doors open continue to come from the booked train.
use super::platform::{Boarding, StopMarker, boarding, label, matte, print, stop_marker};
use super::{Batch, Frame, Lod, add_detail, js};
use crate::canvas::hex;
use crate::course::{Course, Platform};
use crate::scene::platform_finish::{Doors, orange_pads, platform_finish, railway_open};
use crate::scene::stop_guide::stop_guide_position;
use crate::train::fleet::{TrainSpec, get_train_spec};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Bank {
    Gyeongbu,
    Yeongdeungpo,
    Gwangun,
    Gyeongui,
    Ansan,
}

impl Bank {
    // Use the physical face selected by seoul/network, including its express
    // overrides. A matching station name alone also catches separate branches.
    fn select(route: &str, code: &str, dir: f64, platform: Option<&str>) -> Option<Self> {
        let (bank, down, up) = match (route, code) {
            ("K1" | "K1S" | "K1D" | "K1G", "140") => (Self::Gyeongbu, "4", "3"),
            ("K1S" | "K1G", "139") => (Self::Yeongdeungpo, "5", "5"),
            ("K1S" | "K1D" | "K1G", "P142") => (Self::Gyeongbu, "2", "1"),
            ("K1S" | "K1D" | "K1G", "P143") => (Self::Gyeongbu, "1", "2"),
            ("K1S" | "K1D" | "K1G", "P144") => (Self::Gyeongbu, "1", "4"),
            ("K1" | "K1D" | "K1S" | "KfG", "119") => (Self::Gwangun, "2", "1"),
            // https://m.blog.naver.com/qkrtmdwns0x/223200997052
            // https://m.blog.naver.com/qkrtmdwns0x/223200926694
            // https://m.blog.naver.com/qkrtmdwns0x/223198751278
            ("Kc" | "KcS", "K323" | "K325") | ("Ki", "S08" | "S10") => (Self::Gyeongui, "1", "2"),
            ("Kc" | "KcS", "K326") | ("Ki", "S07") => (Self::Gyeongui, "3", "4"),
            ("K4", "453") | ("Kd", "K255") => (Self::Ansan, "3", "1"),
            ("K4", "450" | "451" | "452" | "454" | "455") | ("Kd", "K252" | "K253" | "K254" | "K256" | "K257") => {
                (Self::Ansan, "2", "1")
            }
            _ => return None,
        };
        (platform? == if dir > 0. { down } else { up }).then_some(bank)
    }

    fn services(self) -> (&'static str, &'static str) {
        match self {
            Self::Gyeongbu | Self::Yeongdeungpo => ("K1G", "K1S"),
            Self::Gwangun => ("KfG", "K1"),
            Self::Gyeongui => ("Ki", "Kc"),
            Self::Ansan => ("Kd", "K4"),
        }
    }

    // Use fleet geometry rather than baking in train lengths or door pitch.
    // A centred overlay requires the same door pattern and whole-car offsets.
    fn lengths(self, train: &TrainSpec) -> Option<(u8, u8)> {
        let (short, long) = self.services();
        let a = get_train_spec(short, None);
        let b = get_train_spec(long, None);
        let compatible =
            |t: &TrainSpec| t.length == train.length && t.doors == train.doors && t.count == f64::from(t.count as u8);
        let (short, long) = (a.count as u8, b.count as u8);
        if !compatible(&a) || !compatible(&b) || short == 0 || short >= long || (long - short) % 2 != 0 {
            return None;
        }
        (train.count == a.count || train.count == b.count).then_some((short, long))
    }

    // Ansan short trains have been pictured stopping at the leading end
    // (https://brunch.co.kr/@bigstar102/174). At Yeongdeungpo and Gwangun
    // the services still have distinct approaches. In these three cases
    // there is no confirmed common centre for a second plate or decal.
    fn centred(self) -> bool {
        matches!(self, Self::Gyeongbu | Self::Gyeongui)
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

// Dark numbered triangles at the sliding leaves. Doksan and Gasan have
// pink tiles. The blue secondary number is a game aid for the shared bay.
// https://m.blog.naver.com/qkrtmdwns0x/222853232695
// https://m.blog.naver.com/qkrtmdwns0x/222853222438
// https://m.blog.naver.com/qkrtmdwns0x/222853217300
fn gate_index(b: &Batch, frame: &Frame, car: u8, door: u8, short_car: Option<(u8, u8)>, pink: bool) {
    let text = format!("{car}-{door}");
    let name = format!("props-gate-{text}-{pink}");
    let key = matte(b, &name, 144., 111., 0.87, 0.9, |pen, w, h| {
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
    // As deep as the triangle of `doorway_marks` that it covers.
    frame.pad(key, 0., 0., 0., 0.272, 0.21, 0xffffff);
    if let Some((cars, other)) = short_car {
        let name = format!("props-gate-short-{cars}-{other}-{door}");
        let key = matte(b, &name, 192., 64., 0.9, 0.9, |pen, w, h| {
            pen.set_fill_style(hex(0x20425b));
            pen.fill_rect(0., 0., w, h);
            label(pen, &format!("{cars}량 {other}-{door}"), 96., 32., 178., 46., 0xf8f7ef);
        });
        frame.pad(key, 0.32, 0., 0., 0.336, 0.112, 0xffffff);
    }
}

// Geumcheon-gu Office, platform 1, 2019-10-24, white heading and a navy
// fourth-car sign on two hangers. The first-car sign at Yeongdeungpo is
// similar. Both positions are estimated from the indicated car centre.
// https://m.blog.naver.com/qkrtmdwns0x/222788517180
// https://commons.wikimedia.org/wiki/File:Korail-P144-Geumcheon-gu-office-station-platform-1-2-20191024-115044.jpg
fn gwangmyeong_sign(b: &Batch, st: &Platform, d: f64, floor: f64, cars: u8, car: u8) {
    let p = b.coord(d, st.side * (st.edge + 1.31), floor + 2.64);
    let yaw = b.frame(d).yaw;
    add_detail(b, p, "Gwangmyeong shuttle", |b, lod| {
        let name = format!("props-shuttle-{cars}-{car}");
        let key = print(b, &name, 720., 240., 0.88, |pen, w, h| {
            pen.set_fill_style(hex(0xf8f8f4));
            pen.fill_rect(0., 0., w, h);
            pen.set_fill_style(hex(0x123056));
            pen.fill_rect(0., 110., w, h - 110.);
            label(pen, "광명행", 170., 56., 280., 78., 0x172c47);
            label(pen, "To Gwangmyeong", 511., 60., 342., 44., 0x172c47);
            label(pen, &format!("정차위치 {car}호차 ({cars}량 편성)"), 360., 174., 679., 62., 0xfffffc);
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
/// one. Keep the active centre and the train-specific station geometry.
/// `heads` are all the trains whose plates hang at this station, `st` among
/// them. Of those at one centred face the longest numbers the doors, and a
/// train that is there has its own plate instead of a second one.
pub(crate) fn fit(b: &Batch, st: &Platform, heads: &[(&Course, &Platform)]) {
    let c = &b.course;
    if st.absent || st.siding.as_deref() == Some("bypass") {
        return;
    }
    let Some(bank) = Bank::select(&c.line.code, &st.stop.code, c.dir, st.platform.as_deref()) else { return };
    let train = &c.line.train;
    let Some((short, long)) = bank.lengths(train) else { return };
    let active = train.count as u8;
    let side = st.side;
    let floor = train.floor - 0.026;
    let seed = st.i as u32;
    let both = bank.centred();
    let me = heads.iter().position(|(_, p)| std::ptr::eq(*p, st));
    let shares = |(o, p): &(&Course, &Platform)| {
        let known = || Bank::select(&o.line.code, &p.stop.code, o.dir, p.platform.as_deref()) == Some(bank);
        both && o.dir == c.dir && p.platform == st.platform && !p.absent && p.siding.as_deref() != Some("bypass") && known()
    };
    let rivals: Vec<(usize, u8)> =
        heads.iter().enumerate().filter(|(i, h)| Some(*i) != me && shares(*h)).map(|(i, h)| (i, h.0.line.train.count as u8)).collect();
    // Two trains alike would put everything there twice.
    if rivals.iter().any(|&(i, cars)| cars == active && Some(i) < me) {
        return;
    }
    let cars = if active == short { long } else { short };
    if both && !rivals.iter().any(|r| r.1 == cars) {
        let guide = stop_guide_position(c, st);
        let at = c.shift(guide.at, f64::from(cars) * train.length * 0.5 - c.half_train);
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
    if c.dir > 0. {
        let car = match (st.stop.code.as_str(), c.line.code.as_str()) {
            ("P144", _) => Some(short),
            ("139", "K1G") => Some(1),
            _ => None,
        };
        if let Some(car) = car {
            let index = (train.count - f64::from(short)) * 0.5 + f64::from(car - 1);
            gwangmyeong_sign(b, st, c.car(st.d, index), floor, short, car);
        }
    }
    if rivals.iter().any(|r| r.1 > active) {
        return;
    }
    // Keep the door pitch of the current train. Use the longer bank for
    // the extensions of a centred shuttle, but only if it actually fits.
    let slots = if both { long } else { active };
    let pink = matches!(st.stop.code.as_str(), "P142" | "P143" | "451" | "454" | "K253" | "K256");
    // The studs begin nearer to the edge where they are pads, as in `Core::padded`.
    let (route, id) = (c.line.code.as_str(), st.stop.code.as_str());
    let pads = platform_finish(route, id, side, c.dir).and_then(|p| p.doors) == Some(Doors::Pads);
    let padded = pads && (railway_open(route) || route.starts_with("Ki")) || orange_pads(route, id);
    let near = if padded { 0.45 } else { 0.488 };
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
        let short_car = car_at(index, slots, short).filter(|_| both).map(|car| (short, car));
        add_detail(b, anchor, "Platform door indices", |b, lod| {
            if lod != Lod::Near {
                return;
            }
            for (j, &dz) in train.doors.iter().enumerate() {
                let at = if car.is_some() { c.shift(centre, -dz) } else { centre - dz };
                let yaw = b.frame(at).yaw + side * b.layout_sign(at) * js::PI / 2.;
                let p = b.coord(at, side * (st.edge + near + 0.105), floor + 0.025);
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
        for bank in [Bank::Gyeongbu, Bank::Gyeongui] {
            let (a, b) = bank.services();
            let (a, b) = (get_train_spec(a, None), get_train_spec(b, None));
            let (short, long) = bank.lengths(&a).unwrap();
            assert_eq!(bank.lengths(&b), Some((short, long)));
            let mut shared = 0;
            for i in 0..long {
                let Some(car) = car_at(i, long, short) else { continue };
                for (j, dz) in b.doors.iter().enumerate() {
                    let at = |t: &TrainSpec, index: u8| (t.count / 2. - f64::from(index) - 0.5) * t.length;
                    assert_eq!(at(&b, i) - *dz, at(&a, car - 1) - a.doors[j]);
                    shared += 1;
                }
            }
            assert_eq!(shared, usize::from(short) * a.doors.len());
            let mut incompatible = a.clone();
            incompatible.doors.pop();
            assert!(bank.lengths(&incompatible).is_none());
            assert!(bank.lengths(&TrainSpec { count: a.count + 1., ..a }).is_none());
        }
    }

    #[test]
    fn match_service_and_direction_to_the_actual_platform() {
        for (route, code, down, up, bank) in [
            ("K1G", "140", "4", "3", Bank::Gyeongbu),
            ("K1", "140", "4", "3", Bank::Gyeongbu),
            ("K1G", "139", "5", "5", Bank::Yeongdeungpo),
            ("K1D", "P142", "2", "1", Bank::Gyeongbu),
            ("K1G", "P143", "1", "2", Bank::Gyeongbu),
            ("K1S", "P144", "1", "4", Bank::Gyeongbu),
            ("K1G", "P144", "1", "4", Bank::Gyeongbu),
            ("KfG", "119", "2", "1", Bank::Gwangun),
            ("K1S", "119", "2", "1", Bank::Gwangun),
            ("Ki", "S10", "1", "2", Bank::Gyeongui),
            ("Kc", "K323", "1", "2", Bank::Gyeongui),
            ("KcS", "K325", "1", "2", Bank::Gyeongui),
            ("Ki", "S08", "1", "2", Bank::Gyeongui),
            ("Kc", "K326", "3", "4", Bank::Gyeongui),
            ("Ki", "S07", "3", "4", Bank::Gyeongui),
            ("K4", "453", "3", "1", Bank::Ansan),
            ("Kd", "K255", "3", "1", Bank::Ansan),
            ("Kd", "K257", "2", "1", Bank::Ansan),
        ] {
            for (dir, expected) in [(1., down), (-1., up)] {
                for face in [None, Some("1"), Some("2"), Some("3"), Some("4"), Some("5"), Some("8")] {
                    assert_eq!(
                        Bank::select(route, code, dir, face),
                        (face == Some(expected)).then_some(bank),
                        "{route} {code} {dir} {face:?}"
                    );
                }
            }
            assert!(bank.lengths(&get_train_spec(route, None)).is_some());
        }
    }

    #[test]
    fn separate_tracks_and_uncertain_alignment_do_not_get_secondary_signs() {
        for (route, code) in [
            ("K1G", "141"),
            ("K1G", "P144-1"),
            ("K2", "234"),
            ("K2D", "234"),
            ("K2S", "211"),
            ("Kc", "K324"),
            ("Ki", "S09"),
            ("KcS", "K315"),
            ("Ki", "S11"),
            ("K4", "456"),
        ] {
            for dir in [-1., 1.] {
                for face in ["1", "2", "3", "4", "5"] {
                    assert!(Bank::select(route, code, dir, Some(face)).is_none());
                }
            }
        }
        for bank in [Bank::Yeongdeungpo, Bank::Gwangun, Bank::Ansan] {
            assert!(!bank.centred());
        }
    }
}
