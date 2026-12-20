//! The signs macOS draws with Lucida Grande. iOS has neither that font nor
//! the same arrows, so they are laid out here in the same proportions as a
//! small TrueType font, and measured and drawn like the letters of any other.

/// Units of the em box, and the font's ascent and descent in them.
const EM: i16 = 2048;
const LINE: [i16; 2] = [1980, 432];

/// An advance and the corners of the one outline of a sign.
type Sign = (char, u16, &'static [[i16; 2]]);

#[rustfmt::skip]
const REGULAR: [Sign; 7] = [
    ('←', 2048, &[[210, 740], [642, 1172], [642, 814], [1814, 814], [1814, 666], [642, 666], [642, 308]]),
    ('↑', 1321, &[[661, 1604], [1093, 1172], [735, 1172], [735, 0], [587, 0], [587, 1172], [229, 1172]]),
    ('→', 2048, &[[1838, 740], [1406, 308], [1406, 666], [234, 666], [234, 814], [1406, 814], [1406, 1172]]),
    ('↓', 1321, &[[661, -124], [229, 308], [587, 308], [587, 1480], [735, 1480], [735, 308], [1093, 308]]),
    ('↵', 2048, &[[185, 740], [617, 1172], [617, 814], [1641, 814], [1641, 1592], [1789, 1592], [1789, 666], [617, 666], [617, 308]]),
    ('∙', 1295, &[[524, 469], [524, 716], [771, 716], [771, 469]]),
    ('▶', 1802, &[[164, 1679], [1654, 819], [164, -41]]),
];
#[rustfmt::skip]
const BOLD: [Sign; 7] = [
    ('←', 2048, &[[210, 740], [679, 1209], [679, 827], [1826, 827], [1826, 654], [679, 654], [679, 271]]),
    ('↑', 1480, &[[740, 1616], [1209, 1147], [827, 1147], [825, 0], [653, 0], [654, 1147], [271, 1147]]),
    ('→', 2048, &[[1838, 740], [1369, 271], [1369, 654], [222, 654], [222, 827], [1369, 827], [1370, 1209]]),
    ('↓', 1480, &[[739, 0], [271, 469], [653, 469], [654, 1616], [827, 1616], [826, 469], [1208, 469]]),
    ('↵', 2048, &[[210, 740], [679, 1209], [679, 827], [1653, 827], [1653, 1592], [1826, 1592], [1826, 654], [679, 654], [679, 271]]),
    ('∙', 1308, &[[494, 469], [494, 789], [815, 789], [815, 469]]),
    ('▶', 1802, &[[164, 1679], [1654, 819], [164, -41]]),
];

pub fn has(c: char) -> bool {
    REGULAR.iter().any(|s| s.0 == c)
}

/// The font file of one weight. Its glyphs stand in the order of the signs,
/// which is that of their code points, after an empty one.
pub fn font(bold: bool) -> Vec<u8> {
    let signs = if bold { &BOLD } else { &REGULAR };
    let count = signs.len() as u16 + 1;
    let words = |v: &[i16]| v.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
    let bounds = |points: &[[i16; 2]]| {
        let side = |k: usize| points.iter().map(move |p| p[k]);
        [side(0).min(), side(1).min(), side(0).max(), side(1).max()].map(|v| v.unwrap_or(0))
    };

    let (mut glyf, mut loca, mut hmtx) = (Vec::new(), words(&[0, 0]), words(&[EM, 0]));
    let mut cmap = words(&[0, 1, 3, 1, 0, 12]);
    let mut map: [Vec<u16>; 4] = Default::default();
    for (i, (c, advance, points)) in signs.iter().enumerate() {
        let b = bounds(points);
        glyf.extend(words(&[1, b[0], b[1], b[2], b[3], points.len() as i16 - 1, 0]));
        // Every corner is on the curve, with both steps in full length.
        glyf.extend(points.iter().map(|_| 1));
        for k in 0..2 {
            let mut last = 0;
            for p in *points {
                glyf.extend((p[k] - last).to_be_bytes());
                last = p[k];
            }
        }
        glyf.resize(glyf.len().next_multiple_of(4), 0);
        loca.extend((glyf.len() as u32 / 2).to_be_bytes()[2..].iter());
        hmtx.extend(words(&[*advance as i16, b[0]]));
        let code = *c as u16;
        map[0].push(code);
        map[1].push(code);
        map[2].push((i as u16 + 1).wrapping_sub(code));
        map[3].push(0);
    }
    // A segment for each sign, and the one which must be last.
    for (list, last) in map.iter_mut().zip([0xffff, 0xffff, 1, 0]) {
        list.push(last);
    }
    let segments = map[0].len() as u16;
    let power = 1 << segments.ilog2();
    let head = [segments * 2, power * 2, segments.ilog2() as u16, (segments - power) * 2];
    let table: Vec<u16> = [&head[..], &map[0], &[0], &map[1], &map[2], &map[3]].concat();
    cmap.extend([4, 6 + table.len() as u16 * 2, 0].map(u16::to_be_bytes).concat());
    cmap.extend(table.iter().flat_map(|v| v.to_be_bytes()));

    let all = bounds(&signs.iter().flat_map(|s| s.2).copied().collect::<Vec<_>>());
    let mut header = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x5f, 0x0f, 0x3c, 0xf5];
    header.extend(words(&[0, EM]));
    header.extend([0; 16]);
    header.extend(words(&all));
    header.extend(words(&[i16::from(bold), 8, 2, 0, 0]));
    let mut hhea = words(&[1, 0, LINE[0], -LINE[1], 0, EM]);
    hhea.extend(words(&[0, 0, all[2], 1, 0, 0, 0, 0, 0, 0, 0]));
    hhea.extend(count.to_be_bytes());
    let corners = signs.iter().map(|s| s.2.len()).max().unwrap() as i16;
    let mut maxp = words(&[1, 0, count as i16, corners, 1]);
    maxp.extend([0; 22]);
    maxp[14..16].copy_from_slice(&[0, 1]);
    let mut post = words(&[3, 0]);
    post.extend([0; 28]);

    let weight = if bold { "Bold" } else { "Regular" };
    let names = [(1, "Seoul Signs".to_string()), (2, weight.to_string()), (4, format!("Seoul Signs {weight}")), (6, format!("SeoulSigns-{weight}"))];
    let (mut name, mut letters) = (words(&[0, names.len() as i16, 6 + names.len() as i16 * 12]), Vec::new());
    for (id, value) in &names {
        let value: Vec<u8> = value.encode_utf16().flat_map(u16::to_be_bytes).collect();
        name.extend(words(&[3, 1, 0x409, *id, value.len() as i16, letters.len() as i16]));
        letters.extend(value);
    }
    name.extend(letters);

    let mut tables = [(b"cmap", cmap), (b"glyf", glyf), (b"head", header), (b"hhea", hhea), (b"hmtx", hmtx), (b"loca", loca), (b"maxp", maxp), (b"name", name), (b"post", post)];
    let sum = |bytes: &[u8]| {
        bytes.chunks(4).fold(0u32, |a, c| {
            let mut word = [0; 4];
            word[..c.len()].copy_from_slice(c);
            a.wrapping_add(u32::from_be_bytes(word))
        })
    };
    let mut out = vec![0, 1, 0, 0];
    out.extend(words(&[tables.len() as i16, 128, 3, tables.len() as i16 * 16 - 128]));
    let mut at = out.len() + tables.len() * 16;
    for (tag, bytes) in &mut tables {
        out.extend(*tag);
        for v in [sum(bytes), at as u32, bytes.len() as u32] {
            out.extend(v.to_be_bytes());
        }
        bytes.resize(bytes.len().next_multiple_of(4), 0);
        at += bytes.len();
    }
    for (_, bytes) in tables {
        out.extend(bytes);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ffi::*, font::descriptor};

    #[link(name = "CoreText", kind = "framework")]
    unsafe extern "C" {
        fn CTFontGetAdvancesForGlyphs(f: Ref, orientation: u32, glyphs: *const Glyph, out: *mut Point, n: isize) -> f64;
    }
    /// Corners, advance and line of a sign at the size of the em box.
    fn sign(font: &Cf, c: char) -> (Vec<[i64; 2]>, i64, [i64; 2]) {
        extern "C" fn corner(list: *mut std::ffi::c_void, e: *const Element) {
            let (list, e) = unsafe { (&mut *list.cast::<Vec<[i64; 2]>>(), &*e) };
            match e.kind {
                0 | 1 => list.push(unsafe { [(*e.points).x.round() as i64, (*e.points).y.round() as i64] }),
                4 => (),
                _ => panic!("a curve"),
            }
        }
        let (mut glyph, mut list, mut advance) = (0, Vec::new(), Point::default());
        assert!(unsafe { CTFontGetGlyphsForCharacters(font.0, &(c as u16), &mut glyph, 1) }, "{c}");
        let path = Cf::own(unsafe { CTFontCreatePathForGlyph(font.0, glyph, std::ptr::null()) }).unwrap();
        unsafe {
            CGPathApply(path.0, (&raw mut list).cast(), corner);
            CTFontGetAdvancesForGlyphs(font.0, 0, &glyph, &mut advance, 1);
        }
        // From where it starts and which way it goes round does not matter.
        list.sort();
        list.dedup();
        (list, advance.x.round() as i64, unsafe { [CTFontGetAscent(font.0), CTFontGetDescent(font.0)].map(|v| v.round() as i64) })
    }
    #[test]
    #[cfg(target_os = "macos")]
    fn signs_are_those_of_lucida_grande() {
        for (bold, name) in [(false, "LucidaGrande"), (true, "LucidaGrande-Bold")] {
            let make = |d: Cf| Cf::own(unsafe { CTFontCreateWithFontDescriptor(d.0, f64::from(EM), std::ptr::null()) }).unwrap();
            let ours = make(descriptor(&font(bold)));
            let attributes = dictionary(&[(unsafe { kCTFontNameAttribute }, &string(name))]);
            let system = make(Cf::own(unsafe { CTFontDescriptorCreateWithAttributes(attributes.0) }).unwrap());
            for (c, ..) in REGULAR {
                assert_eq!(sign(&ours, c), sign(&system, c), "{name} {c}");
            }
        }
    }
}
