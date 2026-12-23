//! src/scene/stations/line2-signs.ts
use crate::canvas::{Ink, Pen, hex};
use crate::lines::Stop;
use crate::scene::sign_readings::reading;
use crate::scene::station_plaques::{INK, Panel, arrow, pill, spread, text};

const GREEN: Ink = hex(0x1b7547);
const PALE: Ink = hex(0xfafaf7);
const TONE: Ink = hex(0x0f8a4b);

/// Boards stand on two posts across the window band. A green strip carries
/// the neighbouring stops either side of a white capsule, or of a disc at
/// Sindaebang. The next stop is on the left from the platform side.
pub fn elevated_plaque(stop: &Stop) -> Option<Panel> {
    let extra = match &*stop.code {
        "209" | "210" | "211-1" | "211-2" | "212" | "215" | "231" => None,
        "213" => Some(["(광진구청)", "(Gwangjin-gu Office)"]),
        "214" => Some(["(동서울터미널)", "(Dongseoul Bus Terminal)"]),
        "232" => Some(["(원광디지털대)", "(Wonkwang Digital Univ.)"]),
        "233" => Some(["(구로구청)", "(Guro-gu Office)"]),
        _ => return None,
    };
    let disc = stop.code == "231";
    let h = if disc { 512. } else { 256. };
    let stop = stop.clone();
    Some(Panel::new(4.9, if disc { 1.225 } else { 0.6125 }, 2048., h, move |p, _, prev, next| {
        let mid = h / 2.;
        p.set_fill_style(hex(0xb5b6ad));
        p.fill_rect(0., mid - 51., 2048., 102.);
        p.set_fill_style(GREEN);
        p.fill_rect(0., mid - 46., 2048., 92.);
        for (near, x) in [(next, 60.), (prev, 1408.)] {
            let Some(near) = near else { continue };
            pill(p, x, mid - 27., 54., 54., 27., PALE);
            text(p, &near.code, x + 27., mid + 1., 24., 46., GREEN, 600, false);
            text(p, &near.name, x + 178., mid, 48., 220., PALE, 600, false);
            text(p, &near.en, x + 392., mid - 17., 24., 190., PALE, 600, false);
            text(p, reading(&near.name), x + 392., mid + 20., 18., 190., PALE, 500, false);
        }
        if next.is_some() {
            arrow(p, 612., mid, -1., 50., PALE);
        }
        if disc { round_board(p, &stop) } else { capsule(p, &stop, extra) }
    }))
}
fn round_board(p: &Pen, stop: &Stop) {
    pill(p, 784., 16., 480., 480., 240., GREEN);
    pill(p, 806., 38., 436., 436., 218., PALE);
    pill(p, 960., 62., 128., 128., 64., TONE);
    text(p, &stop.code, 1024., 128., 62., 108., PALE, 600, false);
    text(p, &stop.name, 1024., 252., 88., 330., INK, 600, false);
    text(p, &stop.en, 1024., 328., 46., 320., INK, 600, false);
    text(p, reading(&stop.name), 1024., 384., 32., 300., INK, 500, false);
}
fn capsule(p: &Pen, stop: &Stop, extra: Option<[&str; 2]>) {
    pill(p, 680., 6., 696., 244., 122., GREEN);
    pill(p, 704., 30., 648., 196., 98., PALE);
    pill(p, 730., 64., 128., 128., 64., TONE);
    text(p, &stop.code, 794., 130., 56., 112., PALE, 600, false);
    let (x, width) = if extra.is_some() { (1012., 270.) } else { (1094., 430.) };
    let name = if stop.name.chars().count() == 2 { &spread(&stop.name, "  ") } else { &stop.name };
    text(p, name, x, 88., 78., width, INK, 600, false);
    let en = if stop.code == "209" { "Hanyang Univ." } else { &stop.en };
    text(p, en, x, 150., 36., width, INK, 600, false);
    if let Some([name, en]) = extra {
        text(p, name, 1244., 94., 34., 186., INK, 600, false);
        text(p, en, 1244., 150., 24., 186., INK, 600, false);
    }
    text(p, reading(&stop.name), x + if extra.is_some() { 60. } else { 0. }, 194., 28., 400., INK, 500, false);
}
