//! Six more square posters beside the four of `korean_signs::poster`. All are
//! invented: public notices and outings, without a trade name or a person.
use super::korean_signs::{poster, station_font};
use crate::canvas::{Align, Baseline, Cap, Font, Gradient, Ink, Pen, hex};
use crate::js;
use crate::material::WEB_LOOK;

pub const DESIGNS: usize = 10;

/// The four designs of a station. Neighbours have different ones.
pub fn campaigns(code: &str) -> [usize; 4] {
    if WEB_LOOK {
        return [0, 1, 2, 3];
    }
    let first = code.bytes().fold(0, |n, c| (n * 7 + c as usize) % DESIGNS);
    [0, 3, 6, 9].map(|step| (first + step) % DESIGNS)
}

const PALE: Ink = hex(0xfcfaf2);
const DARK: Ink = hex(0x1d242c);

fn ground(p: &Pen, top: u32, foot: u32) {
    let mut g = Gradient::linear(0., 0., 0., 512.);
    g.add_color_stop(0., hex(top));
    g.add_color_stop(1., hex(foot));
    p.set_fill_style(g);
    p.fill_rect(0., 0., 512., 512.);
}
fn text(p: &Pen, t: &str, y: f64, size: f64, color: Ink) {
    p.set_font(Font::new(station_font(false, t), 800, size));
    p.set_text_align(Align::Center);
    p.set_text_baseline(Baseline::Middle);
    p.set_fill_style(color);
    p.fill_text(t, 256., y, 459.);
}
fn fill(p: &Pen, [x, y, w, h]: [f64; 4], color: Ink) {
    p.set_fill_style(color);
    p.fill_rect(x, y, w, h);
}
fn disc(p: &Pen, x: f64, y: f64, r: f64, color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.arc(x, y, r, 0., js::PI * 2.);
    p.fill();
}
fn shape(p: &Pen, points: &[[f64; 2]], color: Ink) {
    p.set_fill_style(color);
    p.begin_path();
    p.move_to(points[0][0], points[0][1]);
    for [x, y] in &points[1..] {
        p.line_to(*x, *y);
    }
    p.close_path();
    p.fill();
}
fn line(p: &Pen, width: f64, color: Ink, path: impl FnOnce(&Pen)) {
    p.set_stroke_style(color);
    p.set_line_width(width);
    p.set_line_cap(Cap::Round);
    p.begin_path();
    path(p);
    p.stroke();
}

pub fn design(p: &Pen, id: usize) {
    match id {
        0..=3 => poster(p, id),
        4 => escalator(p),
        5 => palace(p),
        6 => tea(p),
        7 => stars(p),
        8 => concert(p),
        _ => cycling(p),
    }
}

fn escalator(p: &Pen) {
    ground(p, 0x0f8f7f, 0x0a6d68);
    text(p, "에스컬레이터에서는", 66., 42., PALE);
    text(p, "손잡이를 꼭", 142., 84., hex(0xffe27a));
    let steps: Vec<[f64; 2]> = (0..7).map(f64::from).flat_map(|i| [[70. + i * 54., 420. - i * 30.], [124. + i * 54., 420. - i * 30.]]).collect();
    shape(p, &[&steps[..], &[[448., 420.]]].concat(), hex(0xd7ece7));
    line(p, 16., DARK, |p| {
        p.move_to(66., 330.);
        p.line_to(430., 128. + 82.);
    });
    for (x, y, coat) in [(180., 300., 0xf2b84b), (290., 240., 0xe8694f)] {
        disc(p, x, y - 58., 19., hex(0xf3d3b5));
        p.set_fill_style(hex(coat));
        p.begin_path();
        p.round_rect(x - 20., y - 36., 40., 62., 14.);
        p.fill();
        fill(p, [x - 14., y + 20., 11., 40.], DARK);
        fill(p, [x + 3., y + 20., 11., 40.], DARK);
    }
    text(p, "걷거나 뛰지 말고 멈춰 서세요", 466., 32., PALE);
}
fn palace(p: &Pen) {
    ground(p, 0x141d44, 0x4a3f6e);
    disc(p, 66., 232., 30., hex(0xfff0bd));
    for i in (0..26).map(f64::from) {
        disc(p, (i * 97. + 31.) % 512., (i * 53. + 17.) % 210., 1.5 + i % 3. * 0.6, hex(0xf4efd8));
    }
    text(p, "달빛 아래", 70., 44., PALE);
    text(p, "고궁의 밤", 150., 92., hex(0xffdc8a));
    // Two tiled roofs with raised corners, over a lit colonnade.
    let roof = |y: f64, half: f64, high: f64| {
        p.set_fill_style(hex(0x232a36));
        p.begin_path();
        p.move_to(256. - half, y);
        p.quadratic_curve_to(256. - half * 0.62, y - high * 0.2, 256. - half * 0.5, y - high);
        p.line_to(256. + half * 0.5, y - high);
        p.quadratic_curve_to(256. + half * 0.62, y - high * 0.2, 256. + half, y);
        p.quadratic_curve_to(256., y + 14., 256. - half, y);
        p.fill();
    };
    fill(p, [146., 262., 220., 40.], hex(0xc9793b));
    roof(268., 170., 52.);
    fill(p, [106., 330., 300., 70.], hex(0xf0b35a));
    roof(338., 220., 46.);
    for i in (0..7).map(f64::from) {
        fill(p, [104. + i * 49., 336., 11., 64.], hex(0x8d2f2b));
    }
    fill(p, [70., 400., 372., 16.], hex(0xb9b3a7));
    fill(p, [40., 416., 432., 14.], hex(0x99938a));
    text(p, "천천히 걷는 저녁 산책", 470., 34., PALE);
}
fn tea(p: &Pen) {
    ground(p, 0xf6ead6, 0xe9cfa8);
    text(p, "쉬어 가는 오후", 66., 44., hex(0x6a4428));
    text(p, "따뜻한 차 한 잔", 142., 74., hex(0x8c3f26));
    for x in [212., 256., 300.] {
        line(p, 9., hex(0xc9a98a), |p| {
            p.move_to(x, 262.);
            p.bezier_curve_to(x - 24., 238., x + 24., 222., x, 196.);
        });
    }
    line(p, 18., hex(0x3f7f73), |p| p.arc(372., 326., 34., -js::PI * 0.5, js::PI * 0.6));
    p.set_fill_style(hex(0x3f7f73));
    p.begin_path();
    p.move_to(138., 280.);
    p.bezier_curve_to(142., 372., 190., 396., 256., 396.);
    p.bezier_curve_to(322., 396., 370., 372., 374., 280.);
    p.fill();
    p.set_fill_style(hex(0xb5652f));
    p.begin_path();
    p.ellipse(256., 281., 112., 17., 0., 0., js::PI * 2.);
    p.fill();
    p.set_fill_style(hex(0xfaf6ec));
    p.begin_path();
    p.ellipse(256., 408., 158., 17., 0., 0., js::PI * 2.);
    p.fill();
    text(p, "우리 동네 작은 찻집", 466., 34., hex(0x6a4428));
}
fn stars(p: &Pen) {
    ground(p, 0x07142e, 0x1f4a78);
    for i in (0..60).map(f64::from) {
        disc(p, (i * 137. + 11.) % 512., (i * 71. + 5.) % 400., 1.2 + i % 4. * 0.6, hex(0xdfeaff));
    }
    let bear = [[92., 250.], [156., 226.], [212., 244.], [262., 268.], [282., 322.], [372., 316.], [360., 252.]];
    line(p, 3., hex(0x7fa6d8), |p| {
        p.move_to(bear[0][0], bear[0][1]);
        for [x, y] in &bear[1..] {
            p.line_to(*x, *y);
        }
        p.line_to(bear[3][0], bear[3][1]);
    });
    for [x, y] in bear {
        disc(p, x, y, 8., hex(0xffe9a3));
    }
    text(p, "불을 끄고 올려다보는", 66., 42., PALE);
    text(p, "별 보는 밤", 146., 92., hex(0xffe9a3));
    p.set_fill_style(hex(0x050b18));
    p.begin_path();
    p.move_to(0., 512.);
    p.line_to(0., 404.);
    p.bezier_curve_to(120., 360., 210., 424., 310., 396.);
    p.bezier_curve_to(400., 372., 450., 400., 512., 384.);
    p.line_to(512., 512.);
    p.fill();
    text(p, "토요일 저녁, 뒷산 공원", 460., 36., PALE);
}
fn concert(p: &Pen) {
    ground(p, 0xf2f0ea, 0xf2f0ea);
    let colors = [0xe4572e, 0xf3a712, 0x2e86ab, 0x5b8e7d, 0x8e5572, 0x29335c];
    for i in 0..6 {
        let x = 46. + i as f64 * 72.;
        let h = [120., 190., 90., 160., 210., 130.][i];
        fill(p, [x, 412. - h, 60., h], hex(colors[i]));
    }
    line(p, 6., DARK, |p| {
        p.move_to(196., 226.);
        p.line_to(196., 330.);
        p.move_to(276., 206.);
        p.line_to(276., 310.);
        p.move_to(196., 226.);
        p.line_to(276., 206.);
    });
    line(p, 16., DARK, |p| {
        p.move_to(200., 236.);
        p.line_to(272., 218.);
    });
    disc(p, 178., 332., 21., DARK);
    disc(p, 258., 312., 21., DARK);
    text(p, "퇴근길에 만나는", 62., 44., DARK);
    text(p, "작은 음악회", 142., 90., hex(0xe4572e));
    text(p, "역 광장 무료 공연", 462., 38., DARK);
}
fn cycling(p: &Pen) {
    ground(p, 0xbfe6f5, 0xf5fbe6);
    for (x, y, r) in [(110., 218., 30.), (148., 206., 38.), (190., 220., 28.), (372., 232., 24.), (404., 222., 32.)] {
        disc(p, x, y, r, PALE);
    }
    shape(p, &[[0., 512.], [0., 372.], [512., 330.], [512., 512.]], hex(0x7dbb55));
    shape(p, &[[0., 446.], [0., 410.], [512., 368.], [512., 404.]], hex(0x5c6670));
    let (a, b) = ([176., 356.], [336., 343.]);
    for [x, y] in [a, b] {
        line(p, 8., DARK, |p| p.arc(x, y, 44., 0., js::PI * 2.));
    }
    line(p, 9., hex(0xe4572e), |p| {
        p.move_to(a[0], a[1]);
        p.line_to(222., 288.);
        p.line_to(304., 280.);
        p.line_to(250., 350.);
        p.line_to(a[0], a[1]);
        p.move_to(222., 288.);
        p.line_to(250., 350.);
        p.move_to(b[0], b[1]);
        p.line_to(300., 258.);
    });
    line(p, 9., DARK, |p| {
        p.move_to(278., 254.);
        p.line_to(314., 251.);
        p.move_to(200., 278.);
        p.line_to(236., 275.);
    });
    text(p, "강바람 따라", 62., 44., hex(0x23506b));
    text(p, "자전거 나들이", 140., 82., hex(0x1c7c54));
    text(p, "안전모는 꼭 쓰세요", 474., 36., PALE);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_never_repeat_a_design_at_one_station() {
        for first in 0..DESIGNS {
            let mut four = [0, 3, 6, 9].map(|step| (first + step) % DESIGNS);
            four.sort();
            assert!(four.windows(2).all(|q| q[0] < q[1]));
        }
        assert_eq!(campaigns("222"), [0, 1, 2, 3]);
    }
}
