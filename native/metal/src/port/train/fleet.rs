//! src/train/fleet.ts. See scripts/train/README.md for rolling stock
//! references and approximations.
use super::line5::line_five_car;
use super::util::rgb;
use crate::js;
use crate::seoul::stock;

/// Metres. Pitch is the nominal space per car, width the bodyshell
/// (excluding marker lights), height the roof (excluding HVAC housings and
/// pantographs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrainSpec {
    pub code: String,
    pub series: String,
    pub count: f64,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub floor: f64,
    pub gauge: f64,
    pub wire: f64,
    /// Middles of the doors of a leading car, front first. `doors_of` has those
    /// of any car.
    pub doors: Vec<f64>,
    pub door_width: f64,
    /// Enamel, waist band, secondary stripe, seats, backrest, deck, grab handles.
    pub body: f64,
    pub band: f64,
    pub accent: f64,
    pub seat: f64,
    pub back: f64,
    pub deck: f64,
    pub grip: f64,
    pub number: String,
}

impl TrainSpec {
    /// Middles of the doors of a car as it runs in the train, front first. The
    /// last car is a leading one turned round.
    pub fn doors_of(&self, car: usize) -> impl Iterator<Item = f64> + '_ {
        let turned = is_turned(car, self.count as usize);
        (0..self.doors.len()).map(move |k| door_of(&self.doors, turned, k))
    }
    /// The doors of a car that people use. Behind the front door of the last car of
    /// the AREX express there is only luggage.
    /// https://2427junction.com/koreaseoularex1000.html
    pub fn ways_in(&self, car: usize) -> Vec<f64> {
        let mut doors: Vec<f64> = self.doors_of(car).collect();
        if self.code == "KeX" && is_turned(car, self.count as usize) {
            doors.pop();
        }
        doors
    }
    /// The doors of the whole train, as distances ahead of its middle.
    pub fn all_doors(&self) -> impl Iterator<Item = f64> + '_ {
        let ahead = move |car: usize| ((self.count - 1.) / 2. - car as f64) * self.length;
        (0..self.count as usize).flat_map(move |car| self.doors_of(car).map(move |z| ahead(car) - z))
    }
}
pub fn is_turned(car: usize, cars: usize) -> bool {
    car > 0 && car + 1 == cars
}
/// One door out of `TrainSpec::doors_of`.
pub fn door_of(doors: &[f64], turned: bool, k: usize) -> f64 {
    if turned { -doors[doors.len() - 1 - k] } else { doors[k] }
}

const SILVER: u32 = 0xc8d0d4;
/// `paint` is body, band, accent, seat, back, deck and grip.
fn car(
    code: &str, series: &str, number: &str, cars: f64, length: f64, width: f64, height: f64, floor: f64, gauge: f64,
    door_count: f64, door_width: f64, paint: [u32; 7],
) -> TrainSpec {
    // The same door stations are used on every car, including the two end cars.
    let pitch = match code {
        "Ka" => 4.22,
        "Kj" => 3.95,
        "Kk" => 8.64,
        // Nine seats of 450 mm and two half doors fill the space between the doors.
        // The nose to the first door in 61a-8ui03.jpg gives the same.
        "Kl" => 5.9,
        "E" => 5.11,
        "S" => 4.82,
        _ if door_count == 4. => 4.72,
        _ if length == 18. => 6.,
        _ => 5.18,
    };
    let doors = js::range(0., door_count).map(|i| (i - (door_count - 1.) / 2.) * pitch).collect();
    let wire = match code.as_bytes() {
        [b'K', b'b' | b'j'..=b'n' | b'p', ..] | b"M" | b"G" => 0.,
        b"E" => 3.60,
        _ => 4.60,
    };
    let [body, band, accent, seat, back, deck, grip] = paint.map(rgb);
    let (code, series, number) = (code.into(), series.into(), number.into());
    TrainSpec {
        code, series, number, count: cars, length, width, height, floor, gauge, wire, doors, door_width,
        body, band, accent, seat, back, deck, grip,
    }
}

#[rustfmt::skip]
fn tokyo(code: &str) -> Option<TrainSpec> {
    let car = |series: &str, number: &str, count, length, width, height, floor, gauge, doors, door_width, paint| {
        Some(car(code, series, number, count, length, width, height, floor, gauge, doors, door_width, paint))
    };
    match code {
        "G" => car("1000", "1025", 6., 16., 2.598, 3.465, 1.06, 1.435, 3., 1.30, [0xffbf17, 0xb12828, 0xfcf8e9, 0xd99334, 0xe5a341, 0xd9bd97, 0xf1ebe1]),
        "M" => car("2000", "2026", 6., 18., 2.78, 3.48, 1.065, 1.435, 3., 1.40, [0xe00d27, 0xf3f3ed, 0x61212a, 0x343338, 0xd72146, 0xb16a74, 0x282326]),
        "H" => car("13000", "13111", 7., 20., 2.78, 3.585, 1.14, 1.067, 4., 1.30, [SILVER, 0xbccbd4, 0x7b9aab, 0x4c596e, 0x617284, 0x38476b, 0xf0edeb]),
        "T" => car("15000", "15001", 10., 20., 2.80, 3.635, 1.14, 1.067, 4., 1.80, [SILVER, 0x079edc, 0x143c76, 0x21448d, 0x294fa5, 0x827f76, 0xece7db]),
        "C" => car("16000", "16030", 10., 20., 2.80, 3.635, 1.14, 1.067, 4., 1.30, [SILVER, 0x00a582, 0xb7df64, 0x204886, 0x254e96, 0x465477, 0xe1e3e3]),
        "Y" => car("17000", "17105", 10., 20., 2.80, 3.585, 1.14, 1.067, 4., 1.30, [SILVER, 0xc95c2d, 0xedd02d, 0x35313a, 0xffce12, 0x4f5053, 0x9d3b23]),
        "F" => car("17000", "17188", 8., 20., 2.80, 3.585, 1.14, 1.067, 4., 1.30, [SILVER, 0xc95c2d, 0xedd02d, 0x35313a, 0xffce12, 0x4f5053, 0x9d3b23]),
        "Z" => car("18000", "18007", 10., 20., 2.78, 3.585, 1.14, 1.067, 4., 1.30, [SILVER, 0xb9a8e0, 0x6d499b, 0x623b87, 0x92469a, 0x67598b, 0x5f4099]),
        "N" => car("9000", "9803", 8., 20., 2.78, 3.635, 1.14, 1.067, 4., 1.30, [SILVER, 0x00acb2, 0x008e7a, 0x2d8987, 0x389986, 0x77847e, 0xf2eee9]),
        "A" => car("5500", "5503-8", 8., 18., 2.76, 3.62, 1.13, 1.435, 3., 1.30, [0xf2efe5, 0xe64a43, 0xcfaa6a, 0x9a3549, 0xb13f53, 0x757374, 0xedece9]),
        "I" => car("6500", "6510-8", 8., 20., 2.78, 3.63, 1.13, 1.067, 4., 1.30, [SILVER, 0x0068e8, 0x124ea7, 0x2858a0, 0x3664aa, 0x676d77, 0xededeb]),
        "S" => car("10-300", "10-450", 10., 20., 2.77, 3.64, 1.13, 1.372, 4., 1.30, [SILVER, 0x7ebc31, 0x285d93, 0x467e77, 0x519171, 0x777c77, 0xe9e8dd]),
        "E" => car("12-600", "12-691", 8., 16.5, 2.49, 3.138, 0.80, 1.435, 3., 1.30, [SILVER, 0xb82c61, 0xd87192, 0x972b53, 0xb63968, 0x444b60, 0xefede2]),
        _ => None,
    }
}

/// Car pitch, shell width and roof excluding rooftop air conditioners.
/// U Line uses the 26.14 m two-car pitch from the system description.
/// The shell and projecting coupler do not occupy the full pitch.
fn light_rail(code: &str) -> Option<[f64; 4]> {
    Some(match code {
        // Incheon 2. A two-car 34.4 m train with 1.30 m outside sliding doors.
        // https://www.ictr.or.kr/main/railway/major_facility/electric2.jsp
        "Kb" => [17.2, 2.65, 3.6, 3.],
        "Kj" => [13.07, 2.076, 3.483, 3.],
        "Kk" => [16.13, 3.2, 3.602, 2.],
        "Kn" => [9.64, 2.4, 3.5, 2.],
        _ => return None,
    })
}
fn lead_number(code: &str) -> Option<&'static str> {
    Some(match code {
        "K1" => "312025",
        "K2" => "2017",
        "K3" => "3016",
        "K4" => "4058",
        "K5" => line_five_car("5101", 0.),
        "K6" => "6017",
        "K7" => "7062",
        "K8" => "8017",
        "K9" => "9017",
        "Ka" => "1017",
        "Kb" => "2017",
        "Kc" => "321017",
        "Kd" => "351017",
        "Kf" => "361004",
        "Kg" => "D017",
        "Kh" => "371012",
        "Ki" => "391017",
        "Kj" => "A10",
        "Kk" => "105",
        "Kl" => "UL114",
        "Km" => "1117",
        "Kn" => "SL308",
        "Ko" => "A017",
        "Kp" => "1001A",
        _ => return None,
    })
}
fn fleet(code: &str) -> Option<TrainSpec> {
    if code == "KeX" {
        let paint = [0xe6eef2, 0xe98231, 0x305380, 0x305380, 0x426aa0, 0x818a99, 0xcccccc];
        let mut spec = car(code, "1000", "1101", 6., 20., 3.12, 3.75, 1.15, 1.435, 2., 1.3, paint);
        spec.doors = vec![-6.72, 6.72];
        return Some(spec);
    }
    if let Some(spec) = tokyo(code) {
        return Some(spec);
    }
    let row = stock::stock(code)?;
    let small = matches!(code.as_bytes(), [b'K', b'b' | b'j'..=b'n' | b'p', ..]);
    let [length, width, height, doors] = light_rail(code).unwrap_or(if small {
        [13.6, 2.65, 3.51, 2.]
    } else if code == "Ka" {
        [18., 2.8, 3.75, 4.]
    } else {
        [20., 3.12, 3.75, 4.]
    });
    let number = lead_number(code).map_or_else(|| format!("{}17", &row.series[..row.series.len() - 2]), str::to_owned);
    let paint = [row.body, row.band, row.accent, row.seats, row.seats, 0x858c93, 0xececea];
    let floor = if small { 0.98 } else { 1.15 };
    let mut spec = car(code, row.series, &number, row.cars as f64, length, width, height, floor, 1.435, doors, 1.3, paint);
    match code {
        // Approximate centre spacing from the equipment bays in the side views.
        // https://2427junction.com/koreaincheon02.html
        "Kb" => spec.doors = vec![-4.65, 0., 4.65],
        // GTX-A has three 1.3 m single-leaf plug doors per side. Approximate the
        // centre spacing from Hyundai Rotem's side elevation. Keep the 20 m pitch
        // between car centres (19.57 m body plus the inter-car gap in this model).
        // https://tech.hyundai-rotem.com/wp-content/uploads/2024/07/6-3.jpg
        "Ko" => {
            spec.doors = vec![-6.2, 0., 6.2];
            spec.height = 3.7;
        }
        "Ke" => spec.number = AIRPORT_CARS[0].into(),
        // Clear opening of the Innovia ART 200: 1,830 mm.
        // https://2427junction.com/koreaseoulyrtc1.html
        "Kk" => spec.door_width = 1.83,
        // https://2427junction.com/koreaseoului.html
        // https://2427junction.com/koreaseoulgp.html
        "Kl" => spec.door_width = 1.5,
        // The doors lie towards the coupled end. On 1209 and 1109 the distances from
        // there to the first door, on to the second and to the nose corner are as
        // 1.5, 3.3 and 2.3 widths of a door, put here on the 12.9 m of the side.
        // https://2427junction.com/61a-8gp02.jpg
        "Km" => {
            spec.door_width = 1.5;
            spec.doors = vec![-2.1, 3.9];
        }
        _ => {}
    }
    Some(spec)
}

/// AREX local set 223, airport end first. Car numbers skip positions 5 and 6.
pub const AIRPORT_CARS: [&str; 6] = ["2823", "2723", "2423", "2323", "2223", "2123"];
/// `route` and `calls` are station names.
pub fn airport_lead(route: &[&str], calls: &[&str], destination: &str) -> &'static str {
    let [from, to] = super::line5::ends(route, calls, destination);
    if destination == "서울역" || to >= 0 && from > to { AIRPORT_CARS[5] } else { AIRPORT_CARS[0] }
}
pub fn airport_car(lead: &str, index: f64) -> &'static str {
    AIRPORT_CARS[if lead == AIRPORT_CARS[5] { 5. - index } else { index } as usize]
}

pub const LINE_ONE_CARS: [&str; 4] = ["312025", "311047", "5111", "312014"];
/// Six-digit KORAIL cab cars use 0 and 9 for the car position. The
/// 5000-series set still carries the older 51xx / 50xx pair of numbers.
pub fn line_one_tail(lead: &str) -> String {
    if lead == "5111" { "5011".into() } else { format!("{}9{}", &lead[..3], &lead[4..]) }
}
/// Former SMRT sets run from the 0 end through the highest position to 1.
/// Seoul Metropolitan Rapid Transit, 직원이 알아야 할 Q&A (2016), 차량번호.
/// Line 8 omits positions 3 and 5.
fn positions(code: &str) -> &'static [f64] {
    match code {
        "K6" | "K7" => &[0., 7., 6., 5., 4., 3., 2., 1.],
        "K8" => &[0., 7., 6., 4., 2., 1.],
        _ => &[],
    }
}
/// `Number(text)` for station codes: digits or not a number.
fn number(text: Option<&str>) -> f64 {
    match text.map(str::trim) {
        Some("") => 0.,
        Some(text) => text.parse().unwrap_or(f64::NAN),
        None => f64::NAN,
    }
}
/// Exterior numbers on the outer loop (Gangbyeon) and on the two branches.
/// `calls` are station codes.
/// https://www.youtube.com/watch?v=Vn5fVbuJe6c&t=50s
/// https://www.youtube.com/watch?v=JtqHlg_QkOE&t=35s
/// https://www.youtube.com/watch?v=N1ENLCuaky0&t=8s
pub fn line_two_reverse(code: &str, calls: &[&str], destination: &str) -> bool {
    let (a, b) = (calls.first().copied(), calls.get(1).copied());
    if code == "K2" {
        let step = number(b) - number(a);
        return step == -1. || step == 42.;
    }
    if let (Some(a), Some(b)) = (a, b)
        && !a.is_empty()
        && !b.is_empty()
    {
        let origin = if code == "K2D" { "234" } else { "211" };
        let order = |s: &str| {
            if s == origin {
                0.
            } else if s.strip_prefix(origin).is_some_and(|rest| rest.starts_with('-')) {
                number(Some(&s[4..]))
            } else {
                f64::NAN
            }
        };
        let step = order(b) - order(a);
        if js::truthy(step) {
            return step < 0.;
        }
    }
    destination == if code == "K2D" { "신도림" } else { "성수" }
}
pub fn metro_car(spec: &TrainSpec, index: f64) -> Option<String> {
    let TrainSpec { code, number, .. } = spec;
    if code == "K5" {
        return Some(line_five_car(number, index).into());
    }
    let position = super::util::at(positions(code), index)?;
    Some(format!("{}{}{}", &number[..1], js::string(*position), &number[2..]))
}
pub fn rear_number(spec: &TrainSpec) -> String {
    let TrainSpec { code, number, count, .. } = spec;
    if code == "K1" {
        return line_one_tail(number);
    }
    if let Some(metro) = metro_car(spec, count - 1.) {
        return metro;
    }
    let last = js::string(count - 1.);
    match &**code {
        "Ke" => airport_car(number, count - 1.).into(),
        "KeX" => "1801".into(),
        "K2" => format!("2{}{}", if &number[1..2] == "0" { &last } else { "0" }, &number[2..]),
        "Kc" | "Kd" | "Kf" | "Kh" | "Ki" => format!("{}9{}", &number[..3], &number[4..]),
        "Kj" => "B10".into(),
        "Kl" => "UL214".into(),
        "Km" => "1217".into(),
        // SL108 + SL208 + SL308, Saetgang https://transphoto.org/articles/9190/?lang=de
        "Kn" => "SL108".into(),
        "Kp" => "1001B".into(),
        "Ka" | "Kb" | "Kg" => format!("{}1{}", &number[..1], &number[2..]),
        "K3" | "K4" | "K9" | "Ko" => format!("{}{last}{}", &number[..1], &number[2..]),
        _ => number.clone(),
    }
}
pub fn get_train_spec(code: &str, vehicle: Option<&str>) -> TrainSpec {
    let short = if code.starts_with('K') {
        &code[..code.len().min(2)]
    } else if code == "Mb" {
        "M"
    } else {
        code
    };
    let mut result = fleet(code).or_else(|| fleet(short)).unwrap_or_else(|| panic!("Unknown metro line {code}"));
    match code {
        "K1G" | "K2S" => result.count = 4.,
        "K2D" => result.count = 6.,
        _ => {}
    }
    if code == "K2S" {
        result.number = "2058".into()
    }
    if code == "K2D" {
        result.number = "2045".into();
        result.body = rgb(0xeeeeef)
    }
    if result.code == "K5" && vehicle == Some("5001") {
        result.number = "5001".into()
    }
    if result.code == "K1" {
        let number = LINE_ONE_CARS.into_iter().find(|n| Some(*n) == vehicle).unwrap_or("312025");
        result.number = number.into();
        result.series = if number == "5111" { "5000".into() } else { format!("{}000", &number[..3]) };
        result.body = rgb(match number {
            "312025" => 0xe7e6e2,
            "312014" => 0xa4a4a2,
            _ => 0xb3b4ae,
        })
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_car_has_its_doors_turned_round() {
        let f = get_train_spec("Km", None);
        assert_eq!(f.doors_of(0).collect::<Vec<_>>(), [-2.1, 3.9]);
        assert_eq!(f.doors_of(1).collect::<Vec<_>>(), [-3.9, 2.1]);
        // The train looks the same from both ends.
        let all: Vec<f64> = f.all_doors().collect();
        assert!(all.windows(2).all(|w| w[0] > w[1]), "{all:?}");
        assert!(all.iter().zip(all.iter().rev()).all(|(a, b)| (a + b).abs() < 1e-9), "{all:?}");
    }
    /// Some platforms use one table for every car of the other lines.
    #[test]
    fn only_the_gimpo_cars_have_uneven_ends() {
        for code in ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Ke", "KeX", "Kf", "Kg", "Kh", "Ki", "Kj", "Kk", "Kl", "Kn", "Ko", "Kp"] {
            let f = get_train_spec(code, None);
            assert!(f.doors_of(f.count as usize - 1).eq(f.doors.iter().copied()), "{code}: {:?}", f.doors);
        }
    }
}
