//! src/train/saloon-profile.ts. Car-centred coordinates. K2S and K2D have the
//! same fleet code as K2, so match both cab ends of the train when choosing a
//! furnishing scheme. The web's comments list the sources of each entry.
use super::express_interior::{ROWS, row};
use super::fleet::TrainSpec;
use super::metropolitan_seats::{Bench, korail_bench};
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trim {
    Legacy,
    Bucket,
    Regional,
    Rotem,
    Moulded,
    Stainless,
    Nine,
    Incheon,
    Ic2,
    Dx,
    Gtx,
    Seohae,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saloon {
    pub trim: Trim,
    pub count: f64,
    pub pitch: f64,
    pub seat: f64,
    pub priority: f64,
    pub strap: f64,
    pub aisle: f64,
    pub border: f64,
    pub stripe: f64,
    pub width: f64,
}
/// Integer colours, stored as the web's numbers.
const fn hex(c: u32) -> f64 {
    c as f64
}
const RAIL_BLUE: Saloon = Saloon {
    count: 7., pitch: 0.45, trim: Trim::Legacy, seat: hex(0x376898), priority: hex(0x9e3447), strap: hex(0xea612d),
    aisle: hex(0x507aa7), border: hex(0xb2b5ac), stripe: hex(0xadb0ac), width: 0.473,
};
const REGIONAL: Saloon = Saloon {
    trim: Trim::Regional, seat: hex(0x23386d), strap: hex(0x6e2630),
    aisle: hex(0x405176), border: hex(0xb4b7b2), stripe: hex(0x616776), width: 0.52, ..RAIL_BLUE
};
const ROTEM: Saloon = Saloon {
    count: 7., pitch: 0.45, trim: Trim::Rotem, seat: hex(0x2a6899), priority: hex(0x6e4959), strap: hex(0x32a756),
    aisle: hex(0x54b588), border: hex(0xb7b7b0), stripe: hex(0x508c60), width: 0.548,
};
const STEEL: Saloon = Saloon {
    count: 7., pitch: 0.45, trim: Trim::Stainless, seat: hex(0xc2beb8), priority: hex(0xc2beb8), strap: hex(0xe5e3d9),
    aisle: hex(0x8b9c9f), border: hex(0x82939a), stripe: hex(0x708444), width: 0.805,
};
const NEW_METRO: Saloon = Saloon {
    count: 6., pitch: 0.48, trim: Trim::Moulded, seat: hex(0x203a68), priority: hex(0xf6a02d), strap: hex(0x999d99),
    aisle: hex(0xc4c4bf), border: hex(0x72787b), stripe: hex(0x368451), width: 0.562,
};

/// Cloth comes out darker and stronger on the screen than it is written here.
/// The seats of Kf, Kg, Kh and Ki are lighter than in the photographs by as
/// much, so that the picture has the colour of the photograph.
fn plans(code: &str) -> Option<Saloon> {
    Some(match code {
        "K2" => ROTEM,
        "K3" => Saloon { seat: hex(0xeceeec), aisle: hex(0xbfc1bd), border: hex(0xbfc1bd), stripe: hex(0xc96a35), ..NEW_METRO },
        "K4" => Saloon { seat: hex(0xeceeec), priority: hex(0xf5c21a), aisle: hex(0x4a9fdc), border: hex(0x9ba0a2), stripe: hex(0x328ccd), ..NEW_METRO },
        "K6" => Saloon { strap: hex(0xd4d4ce), stripe: hex(0xa5714c), ..STEEL },
        "K7" => STEEL,
        "K8" => Saloon { stripe: hex(0xba4560), ..STEEL },
        "K9" => Saloon {
            count: 7., pitch: 0.45, trim: Trim::Nine, seat: hex(0xa1a1a0), priority: hex(0x948781), strap: hex(0xeebe12),
            aisle: hex(0x72726f), border: hex(0x6c6c6a), stripe: hex(0x7a6a50), width: 0.548,
        },
        // Set 117 got a grey cloth with small coloured figures in 2023. This is their mean.
        // https://www.discoverynews.kr/news/articleView.html?idxno=1030090
        "Ka" => Saloon {
            count: 6., trim: Trim::Incheon, seat: hex(0x76756f), priority: hex(0x344177), strap: hex(0xd7d8cd),
            aisle: hex(0x6b95a6), border: hex(0x658e9f), stripe: hex(0x5094a9), width: 0.718, ..REGIONAL
        },
        "Kb" => Saloon {
            count: 6., trim: Trim::Ic2, seat: hex(0x1695b0), priority: hex(0x94bc3c), strap: hex(0x1e88aa),
            aisle: hex(0x909d9d), border: hex(0x757f84), stripe: hex(0x6c8582), width: 0.626, ..REGIONAL
        },
        "Kc" => REGIONAL,
        "Kd" => Saloon {
            seat: hex(0x284988), strap: hex(0x552826), aisle: hex(0xa9aeae), border: hex(0x889297), stripe: hex(0xc9cbc9),
            ..RAIL_BLUE
        },
        // Set 361008. https://commons.wikimedia.org/wiki/File:Korail_361608_inside.JPG
        "Kf" => Saloon {
            seat: hex(0x769a5f), strap: hex(0x1b5b87), aisle: hex(0xa4aba6), border: hex(0x737978), stripe: hex(0x849b8f),
            ..REGIONAL
        },
        "Kg" => Saloon {
            trim: Trim::Dx, seat: hex(0x6f77c8), priority: hex(0xc07a4a), strap: hex(0xdadbd6),
            aisle: hex(0x506f9a), border: hex(0x446597), stripe: hex(0x464a50), width: 0.719, ..REGIONAL
        },
        "Kh" => Saloon {
            seat: hex(0xbd8981), priority: hex(0xc6b491), strap: hex(0xd1d1cf),
            aisle: hex(0xc0b6a8), border: hex(0x5d5b63), stripe: hex(0x9ba09d), ..REGIONAL
        },
        "Ki" => Saloon {
            count: 6., pitch: 0.48, trim: Trim::Seohae, seat: hex(0x85bea2), priority: hex(0x78b195), strap: hex(0xb4d849),
            aisle: hex(0xcccac8), border: hex(0x8c8f94), stripe: hex(0x469b7b), width: 0.551, ..REGIONAL
        },
        "Ko" => Saloon {
            count: 7., pitch: 3.784 / 7., trim: Trim::Gtx, seat: hex(0x6faacb), priority: hex(0xd6d5c8), strap: hex(0x3a6d84),
            aisle: hex(0x757071), border: hex(0x757071), stripe: hex(0xb42c78), width: 0.851,
        },
        _ => return None,
    })
}
fn first_series(number: &str) -> Option<Saloon> {
    let bucket = |Bench { count, pitch }: Bench| Saloon { count, pitch, trim: Trim::Bucket, ..RAIL_BLUE };
    Some(match number {
        "5111" => Saloon { strap: hex(0x6c2530), seat: hex(0x2b4d8a), stripe: hex(0x9e3f30), ..RAIL_BLUE },
        // Refitted with wine-coloured straps and glass doors between the cars.
        "311047" => Saloon { strap: hex(0x5a3528), ..RAIL_BLUE },
        // Blue back inserts in sister set 312010: https://youtu.be/ZfjsjW0wwio?t=3
        "312014" => Saloon {
            seat: hex(0x455fbc), priority: hex(0xbabdbb), strap: hex(0xadb1b0), aisle: hex(0x959498), border: hex(0x88888c),
            stripe: hex(0x58616e), width: 0.582, ..bucket(korail_bench("312014"))
        },
        "312025" => Saloon {
            seat: hex(0x2b2f52), priority: hex(0x55524f), strap: hex(0xc8cdcc), aisle: hex(0x7e8d9c), border: hex(0x91a0a9),
            stripe: hex(0x2d537a), width: 0.582, ..bucket(korail_bench("312025"))
        },
        _ => return None,
    })
}

pub fn saloon_profile_of(code: &str, number: &str) -> Option<Saloon> {
    if code == "K1" {
        return Some(first_series(number).unwrap_or(RAIL_BLUE));
    }
    if code == "K2" && (number == "2045" || number == "2545") {
        return Some(NEW_METRO);
    }
    plans(code)
}
pub fn saloon_profile(f: &TrainSpec) -> Option<Saloon> {
    saloon_profile_of(&f.code, &f.number)
}

/// Seoul Metro marks BOTH ends of the same centre row, distinct from the
/// short protected banks at each end. X+ is the representative car side.
/// Line 9 by set 940 and the city's table, Incheon Line 1 by a photograph of
/// 2019 which does not tell the side of the car.
/// On KORAIL and other suburban stock the diagonal side is an estimate.
pub fn maternity_seat(plan: &Saloon, side: f64, mid: f64, place: f64) -> bool {
    if plan.trim == Trim::Gtx || plan.trim == Trim::Ic2 {
        return mid * side > 0. && place == if side == 1. { plan.count - 1. } else { 0. };
    }
    if mid.abs() > 0.01 {
        return false;
    }
    // 312025 is the only one with six moulded buckets.
    if plan.trim == Trim::Bucket && plan.count == 6. || matches!(plan.trim, Trim::Moulded | Trim::Rotem | Trim::Stainless | Trim::Nine | Trim::Incheon) {
        return side == 1. && (place == 0. || place == plan.count - 1.);
    }
    place == if side == 1. { 0. } else { plan.count - 1. }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatKind {
    Regular,
    Maternity,
    Priority,
}
/// side is the model's local X sign and place starts at the lowest local Z.
/// Pass the bench centre in metres and flag the short banks beyond the doors.
pub fn seat_kind_of(code: &str, number: &str, side: f64, mid: f64, place: f64, priority: bool) -> SeatKind {
    use SeatKind::*;
    let pink = |yes: bool| if yes { Maternity } else { Regular };
    if priority {
        return Priority;
    }
    if code == "Ke" {
        return pink(mid.abs() > 2. && side * mid > 0. && place == if side < 0. { 0. } else { 5. });
    }
    if code == "K5" {
        return pink(side == 1. && mid.abs() < 1. && (place == 0. || place == 5.));
    }
    let Some(plan) = saloon_profile_of(code, number) else { return Regular };
    if maternity_seat(&plan, side, mid, place) {
        return Maternity;
    }
    if plan.trim == Trim::Dx && (if side > 0. { place < 2. } else { place >= plan.count - 2. }) {
        return Priority;
    }
    Regular
}
pub fn seat_kind(f: &TrainSpec, side: f64, mid: f64, place: f64, priority: bool) -> SeatKind {
    seat_kind_of(&f.code, &f.number, side, mid, place, priority)
}

/// Keep the original substrate under the applied seat films on older
/// stainless cars. Pink locations carry the floor and back decals as well.
/// Tints are visual estimates, not factory paint codes.
pub fn seat_colour(plan: &Saloon, kind: SeatKind) -> f64 {
    match kind {
        SeatKind::Regular => plan.seat,
        SeatKind::Priority => plan.priority,
        SeatKind::Maternity => hex(match plan.trim {
            Trim::Bucket => 0xdc3a68,
            Trim::Seohae => 0xbe337e,
            Trim::Nine => 0xc25879,
            Trim::Gtx => 0xc45d84,
            Trim::Moulded => 0xdc296b,
            Trim::Stainless => 0xe982a8,
            Trim::Rotem => 0xd15186,
            _ => 0xc34e7d,
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MouldedSeat {
    pub z: f64,
    pub pitch: f64,
    pub pink: bool,
}
/// On line 3 both end seats of the designated bank are 510 mm wide.
/// The middle four seats and the stanchion positions stay on a 480 mm pitch.
pub fn moulded_seat(f: &TrainSpec, side: f64, mid: f64, i: f64, priority: bool) -> MouldedSeat {
    let plan = saloon_profile(f).unwrap();
    let count = if priority { 3. } else { plan.count };
    let pink = !priority && maternity_seat(&plan, side, mid, i);
    let extra = if pink && &*f.code == "K3" { 0.03 } else { 0. };
    let z = mid + (i - (count - 1.) / 2.) * plan.pitch + (if i == 0. { -extra } else { extra }) * 0.5;
    MouldedSeat { z, pitch: plan.pitch + extra, pink }
}

pub fn door_monitor(f: &TrainSpec) -> bool {
    &*f.code == "K5"
        || saloon_profile(f).is_some_and(|p| matches!(p.trim, Trim::Stainless | Trim::Moulded | Trim::Nine | Trim::Dx | Trim::Gtx | Trim::Ic2 | Trim::Seohae))
}

/// Light rail seats occupy shorter and sometimes asymmetric bays. The same
/// values are used by the seat builder and by the seated passenger placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightRail {
    pub count: f64,
    pub pitch: f64,
    pub seat: f64,
    pub strap: f64,
    pub deck: f64,
}
pub fn light_rail_profile(code: &str) -> Option<LightRail> {
    let car = |count, pitch, seat, strap, deck| Some(LightRail { count, pitch, seat: hex(seat), strap: hex(strap), deck: hex(deck) });
    match code {
        "Kj" => car(3., 0.456, 0x274977, 0xcdd0c3, 0x99968d),
        // Thirteen shells, counted in https://2427junction.com/61a-8y110.jpg. The
        // pitch is an estimate, from the length left between the doors.
        "Kk" => car(13., 0.49, 0xbfc1bd, 0xdcdfd9, 0x8f918f),
        "Kl" => car(9., 0.45, 0x7192af, 0xcad945, 0x55595d),
        "Km" => car(8., 0.448, 0x745f53, 0xe0dfd3, 0xbeb9ac),
        "Kn" => car(8., 0.45, 0x5a7fbe, 0xf3efeb, 0xa0b0b4),
        "Kp" => car(8., 0.45, 0x203052, 0x283c64, 0xa7aaa9),
        _ => None,
    }
}

/// `reverse` is false by default on the web.
pub fn has_long_bench(code: &str, side: f64, mid: f64, reverse: bool) -> bool {
    if code == "Kj" {
        return mid * side >= 0.;
    }
    // A reversed maglev car swaps the transverse seats into the opposite
    // half of the anchor. The VAL's diagonal arrangement is symmetric.
    code != "Kp" || if reverse { side > 0. } else { side < 0. }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassengerSeat {
    pub side: f64,
    pub z: f64,
}
/// Use the centre of a real cushion. On even banks the divider is directly
/// on the car centre line. A VAL has an offset standing ledge on one side.
pub fn passenger_seat(f: &TrainSpec, car: f64, preferred: f64) -> PassengerSeat {
    let reverse = car == f.count - 1.;
    let bench = saloon_profile(f)
        .map(|p| (p.count, p.pitch))
        .or_else(|| light_rail_profile(&f.code).map(|p| (p.count, p.pitch)));
    let mut mid = match f.doors[..] {
        // The other half has luggage.
        _ if f.code == "KeX" && reverse => -row(1., ROWS - 2),
        [_, b, c] => (b + c) / 2.,
        // The same bench in the car turned round.
        [a, b] if reverse => -(a + b) / 2.,
        [a, b] => (a + b) / 2.,
        _ => 0.,
    };
    let mut side = preferred;
    if !has_long_bench(&f.code, side, mid, reverse) {
        if mid != 0. && !mid.is_nan() {
            mid = -mid
        } else {
            side = -side
        }
    }
    let shift = match bench {
        Some((count, pitch)) if js::abs(count % 2.) == 0. => pitch / 2.,
        _ if &*f.code == "K5" => 0.24,
        _ => 0.,
    };
    PassengerSeat { side, z: mid - shift }
}
