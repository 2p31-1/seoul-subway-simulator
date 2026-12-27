//! ITX의 객실 안내 화면과 문 위, 문 옆의 그림판.
//!
//! 청춘의 단층은 천장에 화면 둘, 문 위에 화면 하나와 그림 네 개씩의 띠 둘이다(R0, C15).
//! 복층은 문의 오른쪽에 화면, 왼쪽에 그림 네 개짜리 판 둘이다(R2, C16, D11). 그림과 글자는 C21.
//! 화면 아래의 검은 띠에 노란 '이번역 : ', 초록 '용산'과 초록 '용 산 행'이 나온다(R0, C15, R2).
//! 그 위의 영상은 넣지 않고 운행 안내로 대신한다(추정). 크기는 문 너비와 견준 어림이다.
//! 화장실 표시등은 비었을 때의 흰색이다.
//! https://korearailway.com/%EC%97%B4%EC%B0%A8%EC%A2%85%EB%A5%98-itx-%EC%B2%AD%EC%B6%98/
//! https://ameblo.jp/matobisar/entry-12277933860.html
//!
//! 새마을은 문 위에 화면 하나, 왼쪽에 주황 숫자와 그림 셋, 오른쪽에 그림 셋이다(f05, g20, i04, c11).
//! 왼쪽 그림은 차마다 다르나 5호차 사진의 것으로 통일했다(추정).
//! https://ameblo.jp/takabone1/entry-12713861072.html
//! https://ameblo.jp/h916-kibiexp31/entry-12918433415.html
use super::super::guide::{GLOW, Ink, Panel, SCREEN, glasses, hang};
use super::super::{Align, canvas_map, color, hex};
use super::*;
use std::f64::consts::TAU;
use std::sync::Arc;

const SIGNS: Mat = mat("368 guide signs");
const ART: [f64; 2] = [1024., 360.];
/// 문틀의 윗변에서 천장까지. 그 사이에 화면과 그림 띠가 있다(C15).
pub(super) const HEADER: f64 = 0.45;
const PANEL: [f64; 2] = [0.46, 0.27];
const BESIDE: [f64; 2] = [0.54, 0.317];
const BLACK: u32 = 0x1c1d20;
const WHITE: u32 = 0xf2f3ef;

/// 화면 하나의 자리: 가운데, 보는 쪽(z), 크기와 놓인 모습.
#[derive(Clone, Copy, PartialEq)]
enum Mount {
    /// 천장에 매달려 앞뒤에서 보인다.
    Hung,
    /// 문 위.
    Above,
    /// 복층의 문 옆.
    Beside,
}
/// 화면마다 (모습, 문 쪽의 z나 매단 자리의 z, 객실을 보는 쪽, 천장의 높이).
fn mounts(car: Coach) -> Vec<(Mount, f64, f64, f64)> {
    let mut list = vec![];
    for bay in car.bays() {
        let [a, b] = bay.ends;
        for s in SIDES {
            let end = if s < 0. { a } else { b };
            if car.double() {
                list.extend([2.217, 4.252].map(|top| (Mount::Beside, end, -s, top)));
                continue;
            }
            // 짧은 별실의 운전실 쪽 벽에는 상자가 하나 더 붙어 있다.
            let cab = car.cab() && bay.rows == 3 && s < 0.;
            list.push((Mount::Above, if cab { end + 0.045 } else { end }, -s, 3.41));
            if bay.rows > 3 {
                list.push((Mount::Hung, (a + b) / 2. + s * (b - a) * 0.27, s, 3.41));
            }
        }
    }
    list
}
/// 벽의 겉에서 `out`만큼 나온 자리. 보는 사람의 오른쪽이 u다.
fn before(z: f64, d: f64, out: f64) -> impl Fn(f64, f64) -> V {
    move |u, y| [d * u, y, z + d * (0.0245 + out)]
}
const HUNG: [f64; 3] = [0.64, 0.355, 0.082];
/// 화면의 틀과 그림판의 바탕.
pub(super) fn frames(m: &CoachMesh, car: Coach) {
    for (mount, z, d, top) in mounts(car) {
        let arrows = |at: &dyn Fn(f64, f64) -> V, x: f64, y: f64| {
            for k in SIDES {
                let tip = at(k * (x + 0.022), y);
                let [low, high] = [-0.045, 0.045].map(|h| at(k * (x - 0.010), y + h));
                let (p, q) = if k > 0. { (high, low) } else { (low, high) };
                m.tri(indoor(0.5), rgb(0xa9abb4), tip, q, p);
            }
        };
        match mount {
            Mount::Hung => {
                let y = top - 0.02 - HUNG[1] / 2.;
                m.housing(indoor(0.52), LINER, [0., y, z], HUNG, 0.018, 'z', 2.);
                for face in SIDES {
                    arrows(&|u, y| [face * u, y, z + face * (HUNG[2] / 2. + 0.002)], 0.268, y);
                }
            }
            Mount::Above => {
                let at = before(z, d, 0.004);
                m.sheet(indoor(0.3), EDGE, &at, -PANEL[0] / 2. - 0.012, top - 0.372, PANEL[0] / 2. + 0.012, top - 0.078, None);
                for k in SIDES {
                    m.sheet(indoor(0.32), MASK, &at, k * 0.523 - 0.2535, top - 0.372, k * 0.523 + 0.2535, top - 0.238, None);
                }
            }
            Mount::Beside => {
                let y = top - 0.46;
                m.housing(indoor(0.5), rgb(0xc6d3d6), [d * 0.862, y, z + d * 0.034], [0.70, 0.42, 0.024], 0.012, 'z', 2.);
                arrows(&|u, y| before(z, d, 0.0235)(0.862 + u, y), 0.305, y);
                m.housing(indoor(0.5), rgb(0xc6d3d6), [-d * 0.748, y, z + d * 0.031], [0.35, 0.36, 0.018], 0.012, 'z', 2.);
                m.sheet(indoor(0.32), MASK, &before(z, d, 0.017), -0.748 - 0.14, y - 0.1425, -0.748 + 0.14, y + 0.1425, None);
                m.sheet(indoor(0.32), MASK, &before(z, d, 0.003), -1.078 - 0.13, y - 0.137, -1.078 + 0.13, y + 0.137, None);
            }
        }
    }
}
fn panels(car: Coach) -> Vec<Panel> {
    let mut list = vec![];
    for (mount, z, d, top) in mounts(car) {
        match mount {
            Mount::Hung => {
                for face in SIDES {
                    list.push(([0., top - 0.02 - HUNG[1] / 2., z + face * (HUNG[2] / 2. + 0.003)], face, PANEL));
                }
            }
            Mount::Above => list.push(([0., top - 0.225, z + d * 0.031], d, PANEL)),
            Mount::Beside => list.push(([d * 0.862, top - 0.46, z + d * 0.049], d, BESIDE)),
        }
    }
    list
}

// ---------------------------------------------------------------- 그림
/// 100 x 130인 칸: 그림과 그 밑의 글자.
fn cell(k: usize) -> [f64; 4] {
    [(4. + 104. * k as f64) / ART[0], 4. / ART[1], 100. / ART[0], 130. / ART[1]]
}
fn digit(car: usize) -> [f64; 4] {
    [(4. + 104. * (car - 1) as f64) / ART[0], 142. / ART[1], 100. / ART[0], 100. / ART[1]]
}
/// 새마을의 주황 숫자. 청춘의 것 밑에 있다.
fn amber(car: usize) -> [f64; 4] {
    [(4. + 104. * (car - 1) as f64) / ART[0], 248. / ART[1], 100. / ART[0], 100. / ART[1]]
}
/// 그림만, 밑의 글자는 빼고.
fn bare(k: usize) -> [f64; 4] {
    let [x, y, w, _] = cell(k);
    [x, y, w, 100. / ART[1]]
}
const ARROW: usize = 7;
const EXIT: usize = 0;
const SMOKE: usize = 1;
const BIN: usize = 2;
const CAN: usize = 3;
const BOTTLE: usize = 4;
const CHAIR: usize = 5;
const COUPLE: usize = 6;
/// 5 x 7 점의 숫자 1~8. 줄마다 다섯 자리.
const DOTS: [[u8; 7]; 8] = [
    [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
    [0b11111, 0b00001, 0b00001, 0b11111, 0b10000, 0b10000, 0b11111],
    [0b11111, 0b00001, 0b00001, 0b01111, 0b00001, 0b00001, 0b11111],
    [0b10001, 0b10001, 0b10001, 0b11111, 0b00001, 0b00001, 0b00001],
    [0b11111, 0b10000, 0b10000, 0b11111, 0b00001, 0b00001, 0b11111],
    [0b11111, 0b10000, 0b10000, 0b11111, 0b10001, 0b10001, 0b11111],
    [0b11111, 0b00001, 0b00001, 0b00010, 0b00100, 0b00100, 0b00100],
    [0b11111, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b11111],
];
fn person(ink: &Ink, [x, y]: [f64; 2], k: f64, skirt: bool, tone: u32) {
    let at = |u: f64, v: f64| [x + u * k, y + v * k];
    ink.disc(at(0., 0.), 5.5 * k, tone);
    if skirt {
        ink.area(tone, &[at(-5., 8.), at(5., 8.), at(13., 38.), at(-13., 38.)]);
    } else {
        ink.line(tone, 14. * k, &[at(0., 9.), at(0., 34.)]);
    }
    for s in SIDES {
        ink.line(tone, 5. * k, &[at(s * 7., 10.), at(s * 13., 30.)]);
        ink.line(tone, 6. * k, &[at(s * 4., 32.), at(s * 4., 60.)]);
    }
}
fn art() -> crate::texture::Texture {
    canvas_map(ART[0], ART[1], |c, w, h| {
        c.clear_rect(0., 0., w, h);
        let ink = Ink(c);
        c.set_text_align(Align::Center);
        for k in 0..8 {
            let x = 4. + 104. * k as f64;
            let at = |u: f64, v: f64| [x + u, 4. + v];
            let ground = match k {
                EXIT => 0x2ea04a,
                SMOKE => WHITE,
                _ => BLACK,
            };
            // 테두리는 바탕보다 조금 큰 흰 네모다.
            ink.block(WHITE, [x + 3., 7., 94., 94.], 13.);
            ink.block(ground, [x + 7., 11., 86., 86.], 10.);
            match k {
                EXIT => {
                    ink.block(WHITE, [x + 32., 20., 40., 68.], 0.);
                    let g = 0x2ea04a;
                    ink.disc(at(55., 27.), 6., g);
                    ink.line(g, 11., &[at(52., 37.), at(49., 56.)]);
                    ink.line(g, 5.5, &[at(54., 38.), at(66., 47.), at(74., 42.)]);
                    ink.line(g, 5.5, &[at(50., 38.), at(38., 44.), at(34., 55.)]);
                    ink.line(g, 7., &[at(50., 56.), at(61., 66.), at(63., 82.)]);
                    ink.line(g, 7., &[at(48., 56.), at(43., 70.), at(30., 74.)]);
                }
                SMOKE => {
                    ink.block(BLACK, [x + 26., 54., 38., 8.], 0.);
                    ink.block(BLACK, [x + 67., 54., 6., 8.], 0.);
                    ink.line(BLACK, 3., &[at(70., 46.), at(66., 40.), at(72., 35.), at(68., 28.)]);
                    c.set_stroke_style(hex(0xd22f36));
                    c.set_line_width(8.);
                    c.begin_path();
                    c.arc(x + 50., 54., 33., 0., TAU);
                    c.stroke();
                    ink.line(0xd22f36, 7., &[at(27., 27.), at(73., 73.)]);
                }
                BIN => {
                    person(&ink, at(62., 24.), 0.98, false, WHITE);
                    ink.line(WHITE, 4., &[at(54., 36.), at(40., 40.)]);
                    ink.line(WHITE, 3., &[at(20., 54.), at(24., 84.), at(41., 84.), at(45., 54.)]);
                    for (u, v) in [(33., 47.), (28., 60.), (36., 64.), (31., 74.), (37., 77.)] {
                        ink.disc(at(u, v), 2.4, WHITE);
                    }
                }
                CAN => {
                    ink.area(WHITE, &[at(24., 36.), at(45., 27.), at(74., 78.), at(52., 90.)]);
                    ink.disc(at(34.5, 31.), 9., WHITE);
                    ink.disc(at(34.5, 31.), 5., BLACK);
                    for (u, v) in [(16., 16.), (27., 12.), (38., 12.)] {
                        ink.line(WHITE, 2.5, &[at(u, v), at(29. + (u - 27.) * 0.35, 23.)]);
                    }
                    c.save();
                    c.translate(x + 51., 64.);
                    c.rotate(1.06);
                    ink.text("drink", [0., 0.], 19., 800, BLACK, 46.);
                    c.restore();
                }
                BOTTLE => {
                    ink.area(WHITE, &[at(12., 24.), at(38., 10.), at(56., 40.), at(34., 54.)]);
                    ink.line(WHITE, 13., &[at(50., 50.), at(58., 62.)]);
                    ink.line(BLACK, 2.5, &[at(30., 50.), at(54., 35.)]);
                    for (u, v, r) in [(63., 70., 5.), (59., 82., 3.5), (71., 83., 3.5)] {
                        ink.disc(at(u, v), r, WHITE);
                    }
                }
                CHAIR => {
                    ink.disc(at(38., 27.), 7., WHITE);
                    ink.line(WHITE, 9., &[at(38., 38.), at(39., 57.), at(58., 58.), at(67., 78.)]);
                    ink.line(WHITE, 5., &[at(39., 45.), at(54., 47.)]);
                    c.set_stroke_style(hex(WHITE));
                    c.set_line_width(5.);
                    c.begin_path();
                    c.arc(x + 40., 70., 19., 0.35, 4.2);
                    c.stroke();
                    person(&ink, at(66., 18.), 0.42, true, WHITE);
                    person(&ink, at(80., 18.), 0.42, false, WHITE);
                }
                ARROW => {
                    ink.line(0xff7a4a, 17., &[at(50., 48.), at(50., 82.)]);
                    ink.area(0xff7a4a, &[at(50., 20.), at(79., 52.), at(21., 52.)]);
                }
                _ => {
                    person(&ink, at(31., 22.), 1.02, true, WHITE);
                    person(&ink, at(68., 22.), 1.02, false, WHITE);
                }
            }
            let words = ["", "", "3·6호차", "3·6호차", "6호차", "3호차", "6호차", ""][k];
            ink.text(words, [x + 50., 119.], 23., 600, 0xd9dad6, 98.);
        }
        for (k, rows) in DOTS.iter().enumerate() {
            let x = 4. + 104. * k as f64;
            for (y, ground, lit) in [(142., 0x6f7069, 0xb4f51e), (248., 0x2c2a28, 0xffa83c)] {
                ink.block(ground, [x + 4., y + 4., 92., 92.], 12.);
                for (j, bits) in rows.iter().enumerate() {
                    for i in (0..5).filter(|i| bits >> (4 - i) & 1 == 1) {
                        ink.disc([x + 26. + 12. * i as f64, y + 14. + 12. * j as f64], 6.3, lit);
                    }
                }
            }
        }
    })
}
/// 문 위의 띠와 문 옆의 판에 붙는 그림.
fn signs(car: Coach) -> CoachMesh {
    let m = CoachMesh::new(false, false, false);
    for (mount, z, d, top) in mounts(car) {
        let put = |rect: [f64; 4], out: f64, [u, y]: [f64; 2], [w, h]: [f64; 2]| {
            let at = before(z, d, out);
            m.card(finish(0.4, 0., 0., 0.), rect, at(u - w / 2., y + h / 2.), at(u + w / 2., y + h / 2.), at(u + w / 2., y - h / 2.), at(u - w / 2., y - h / 2.));
        };
        match mount {
            Mount::Hung => {}
            Mount::Above => {
                let y = top - 0.305;
                put(digit(car.0), 0.006, [-0.523 - 0.183, y + 0.013], [0.095, 0.095]);
                for (i, k) in [CHAIR, COUPLE, BOTTLE].into_iter().enumerate() {
                    put(cell(k), 0.006, [-0.523 + (i as f64 - 0.5) * 0.122, y], [0.095, 0.1235]);
                }
                for (i, k) in [EXIT, SMOKE, BIN, CAN].into_iter().enumerate() {
                    put(cell(k), 0.006, [0.523 + (i as f64 - 1.5) * 0.122, y], [0.095, 0.1235]);
                }
            }
            Mount::Beside => {
                let y = top - 0.46;
                for (centre, out, set) in [(-1.078, 0.005, [Some(EXIT), Some(SMOKE), Some(BIN), Some(CAN)]), (-0.748, 0.019, [Some(BOTTLE), None, Some(CHAIR), Some(COUPLE)])] {
                    for (i, k) in set.into_iter().enumerate() {
                        let [u, v] = [centre + if i % 2 == 0 { -0.066 } else { 0.066 }, y + if i < 2 { 0.064 } else { -0.068 }];
                        match k {
                            Some(k) => put(cell(k), out, [u, v], [0.092, 0.1196]),
                            None => put(digit(car.0), out, [u, v + 0.013], [0.104, 0.104]),
                        }
                    }
                }
            }
        }
    }
    m
}
pub(in crate::train::express) fn furnish(kit: &Surfaces, on: bool) {
    super::super::guide::furnish(kit);
    kit.edit(SCREEN, false, |m| m.emissive_intensity = if on { GLOW } else { 0. });
    if !kit.has(SIGNS) {
        let map = Arc::new(art());
        let signs = Material {
            map: Some(map.clone()),
            color: color(0x909090),
            emissive: color(0xffffff),
            emissive_map: Some(map),
            transparent: true,
            depth_write: false,
            roughness: 0.5,
            polygon_offset: Some([-1., -2.]),
            ..Material::standard()
        };
        kit.set("368 guide signs", signs);
    }
    kit.edit(SIGNS, false, |m| m.emissive_intensity = if on { 0.8 } else { 0. });
}
pub(super) fn install(model: &mut Model, car: &mut Car, node: usize, coach: Coach) {
    let glass = CoachMesh::new(false, false, false);
    glasses(&glass, &panels(coach));
    hang(model, car, node, [(glass, SCREEN), (signs(coach), SIGNS)]);
}

/// 새마을의 두 문 위. 문의 z와 객실을 보는 쪽을 받는다.
pub(in crate::train::express) fn install_saemaeul(model: &mut Model, car: &mut Car, node: usize, number: usize, doors: [[f64; 2]; 2]) {
    let [plate, glass, signs] = [0, 1, 2].map(|_| CoachMesh::new(false, false, false));
    const SCREEN_SIZE: [f64; 2] = [0.36, 0.2115];
    let y = 3.108;
    for [z, d] in doors {
        let at = |out: f64| before(z, d, 0.0135 + out);
        glasses(&glass, &[([0., y, z + d * 0.0445], d, SCREEN_SIZE)]);
        let low = y - SCREEN_SIZE[1] / 2.;
        let put = |rect: [f64; 4], u: f64| {
            let (at, m, r) = (at(0.002), low + 0.052, 0.041);
            signs.card(finish(0.4, 0., 0., 0.), rect, at(u - r, m + r), at(u + r, m + r), at(u + r, m - r), at(u - r, m - r));
        };
        for [a, b] in [[-0.61, -0.21], [0.21, 0.51]] {
            plate.sheet(indoor(0.32), MASK, &at(0.), a, low, b, low + 0.104, None);
        }
        put(amber(number), -0.56);
        [BOTTLE, COUPLE, ARROW].into_iter().enumerate().for_each(|(i, k)| put(bare(k), -0.46 + 0.1 * i as f64));
        [EXIT, SMOKE, BIN].into_iter().enumerate().for_each(|(i, k)| put(bare(k), 0.26 + 0.1 * i as f64));
    }
    hang(model, car, node, [(plate, BODY[0]), (glass, SCREEN), (signs, SIGNS)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_saloon_has_screens_and_signs_inside_it() {
        for n in 1..=8 {
            let car = Coach(n);
            let list = panels(car);
            // 단층은 천장의 둘이 앞뒤로 넷에 문 위 둘, 복층은 층마다 둘, 1·8호차는 별실의 둘이 더 있다.
            assert_eq!(list.len(), if car.double() { 4 } else if car.cab() { 8 } else { 6 }, "{n}호차");
            for ([x, y, z], _, [w, h]) in list {
                let bay = car.bays().iter().find(|b| z > b.ends[0] && z < b.ends[1]).unwrap();
                let [floor, top] = if !car.double() { [ENTRY, 3.41] } else if y < 2.3 { [LOW, 2.217] } else { [HIGH, 4.252] };
                assert!(y + h / 2. < top && y - h / 2. > floor + 1.2, "{n}호차 {y}");
                // 통로 위의 화면 밑으로는 선 사람이 지나간다.
                assert!(x != 0. || y - h / 2. > floor + 1.79, "{n}호차 {y} {:?}", bay.ends);
                assert!(x.abs() + w / 2. < 1.25);
                // 복층의 화면 틀은 천장 옆의 환기 덮개(0.237) 밑이다.
                assert!(!car.double() || y + 0.21 < top - 0.237 - 0.01);
            }
            assert!(!signs(car).take().body.vertices.is_empty());
        }
    }
    #[test]
    fn the_information_switch_dims_the_screens_and_the_signs() {
        let kit = Surfaces::default();
        for on in [true, false, true] {
            furnish(&kit, on);
            for key in [SCREEN, SIGNS] {
                assert_eq!(kit.material(key).emissive_intensity > 0., on);
            }
        }
    }
}
