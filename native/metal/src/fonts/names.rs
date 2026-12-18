//! Whole station names baked by build.rs from locally installed signage
//! faces (Seoul Namsan, Korail). Only complete names of stations in the
//! route data, at the sizes their signs use, as merged ink spans or LED
//! cells: no font file, glyph outline or per-character table is embedded.
//! Built without the faces, the tables are empty and every name falls back
//! to run-time `lettering` with whatever face is installed.
use super::rules::Style;
use glam::Vec3;

// LABELS: (style, size × 4, name, width, height, first span, span count),
// sorted by (style, size, name). LEDS: (name, first cell, cell count).
include!(concat!(env!("OUT_DIR"), "/station_art.rs"));
static SPANS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/station_art.bin"));
static CELLS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/station_led.bin"));

/// One baked station name.
#[derive(Clone, Copy, Debug)]
pub struct Art {
    pub width: u16,
    pub height: u16,
    spans: &'static [u8],
}

fn key(size: f32) -> Option<u16> {
    let k = size * 4.;
    (k.fract() == 0. && (0. ..=u16::MAX as f32).contains(&k)).then_some(k as u16)
}

pub fn station_art(style: Style, size: f32, text: &str) -> Option<Art> {
    let found = key(size).and_then(|size| {
        LABELS
            .binary_search_by(|&(s, z, t, ..)| (s, z, t).cmp(&(style as u8, size, text)))
            .ok()
    });
    #[cfg(test)]
    LOG.with_borrow_mut(|log| log.push((Some(style), size, text.to_owned(), found.is_some())));
    let i = found?;
    let (_, _, _, width, height, first, count) = LABELS[i];
    Some(Art {
        width,
        height,
        spans: &SPANS[first as usize * 8..][..count as usize * 8],
    })
}

impl Art {
    pub fn spans(&self) -> impl Iterator<Item = [u16; 4]> + '_ {
        self.spans
            .chunks_exact(8)
            .map(|b| std::array::from_fn(|i| u16::from_le_bytes([b[2 * i], b[2 * i + 1]])))
    }

    pub fn draw(
        &self,
        m: &mut crate::Mesh,
        origin: Vec3,
        right: Vec3,
        up: Vec3,
        w: f32,
        h: f32,
        color: u32,
    ) {
        emit(
            m,
            self.width,
            self.height,
            self.spans(),
            origin,
            right,
            up,
            w,
            h,
            color,
        );
    }
}

/// Korail LED cells of a whole destination name, one `[u16; 16]` per syllable.
pub fn led(text: &str) -> Option<Vec<[u16; 16]>> {
    let found = LEDS.binary_search_by(|&(t, ..)| t.cmp(text));
    #[cfg(test)]
    LOG.with_borrow_mut(|log| log.push((None, 0., text.to_owned(), found.is_ok())));
    let i = found.ok()?;
    let (_, first, count) = LEDS[i];
    let bytes = &CELLS[first as usize * 32..][..count as usize * 32];
    Some(
        bytes
            .chunks_exact(32)
            .map(|c| std::array::from_fn(|r| u16::from_le_bytes([c[2 * r], c[2 * r + 1]])))
            .collect(),
    )
}

/// Fit the ink box into w × h about `origin`, one quad per span.
pub(super) fn emit(
    m: &mut crate::Mesh,
    width: u16,
    height: u16,
    spans: impl Iterator<Item = [u16; 4]>,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    h: f32,
    color: u32,
) {
    let (width, height) = (width as f32, height as f32);
    let k = (w / width).min(h / height);
    for [x0, y0, x1, y1] in spans {
        let p = origin
            + right * ((x0 as f32 - width * 0.5) * k)
            + up * ((height * 0.5 - y0 as f32) * k);
        let q = p + right * ((x1 - x0) as f32 * k);
        let down = -up * ((y1 - y0) as f32 * k);
        m.quad(p + down, q + down, q, p, color);
    }
}

// Every station-style lettering request on this thread: (style, size, text,
// drawn from artwork). Style None marks an LED field.
#[cfg(test)]
thread_local! {
    pub static LOG: std::cell::RefCell<Vec<(Option<Style>, f32, String, bool)>> =
        Default::default();
}

/// Requested and baked names per style and size, for the coverage report.
#[cfg(test)]
pub fn requested() -> impl Iterator<Item = (Style, f32, &'static str)> {
    REQUESTED
        .iter()
        .map(|&(s, z, t)| (style(s), z as f32 / 4., t))
}

#[cfg(test)]
pub fn requested_leds() -> &'static [&'static str] {
    REQUESTED_LEDS
}

#[cfg(test)]
fn style(s: u8) -> Style {
    if s == 0 { Style::Seoul } else { Style::Korail }
}

#[cfg(test)]
pub fn baked() -> impl Iterator<Item = (Style, f32, &'static str)> {
    LABELS
        .iter()
        .map(|&(s, z, t, ..)| (style(s), z as f32 / 4., t))
}

#[cfg(test)]
pub fn baked_leds() -> impl Iterator<Item = &'static str> {
    LEDS.iter().map(|&(t, ..)| t)
}
