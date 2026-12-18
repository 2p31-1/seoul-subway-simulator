//! Station lettering, nameplates and hanging signs.
use super::*;

// Build the actual stop names from the local Korean typeface. One quad per
// horizontal ink run avoids a separate texture or text-rendering pipeline.
pub(super) fn inscription(
    m: &mut Mesh,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    height: f32,
    color: u32,
) {
    inscription_at_scale(m, text, origin, right, up, w, height, color, 1.);
}

pub(super) fn inscription_at_scale(
    m: &mut Mesh,
    text: &str,
    origin: Vec3,
    right: Vec3,
    up: Vec3,
    w: f32,
    height: f32,
    color: u32,
    scale: f32,
) {
    // Station names among these use the baked Seoul Namsan artwork.
    crate::fonts::name(
        m,
        Some(crate::fonts::Style::Seoul),
        text,
        origin,
        right,
        up,
        w,
        height,
        color,
        crate::fonts::INSCRIPTION * scale,
    );
}

pub(super) fn nameplate(
    m: &mut Mesh,
    route: &Route,
    stop: &Stop,
    f: Frame,
    p: f32,
    side: f32,
    compact: bool,
) {
    if korail_signs::nameplate(m, route, stop, f, p, side, compact) {
        return;
    }
    let korail = crate::fonts::korail_sign(&route.code, f.tunnel);
    let (w, h) = if compact { (0.91, 0.99) } else { (3.2, 0.81) };
    let y = 2.89;
    let line = if korail { 0x215780 } else { route.color };
    block(m, f, [p, y, 0.], [0.112, h + 0.08, w + 0.08], 0x242d37);
    block(m, f, [p - side * 0.065, y, 0.], [0.035, h, w], 0xe8e9df);
    block(
        m,
        f,
        [p - side * 0.089, y - h * 0.41, 0.],
        [0.03, h * 0.18, w],
        line,
    );
    let center = f.at(p - side * 0.105, y + 0.066, 0.);
    let face = crate::fonts::station(&route.code, f.tunnel);
    let style = crate::fonts::station_style(&route.code, f.tunnel);
    if compact {
        crate::fonts::name(
            m,
            style,
            &stop.name,
            center + f.up * 0.073,
            -f.f * side,
            f.up,
            w * 0.84,
            0.27,
            0x22272b,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &stop.code,
            center - f.up * 0.14,
            -f.f * side,
            f.up,
            w * 0.73,
            0.145,
            line,
            24.,
        );
    } else {
        crate::fonts::name(
            m,
            style,
            &stop.name,
            center - f.f * side * 0.295,
            -f.f * side,
            f.up,
            w * 0.69,
            0.373,
            0x22272b,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &stop.code,
            center + f.f * side * 1.14,
            -f.f * side,
            f.up,
            0.61,
            0.242,
            line,
            24.,
        );
    }
}

// Board centre height and two (platform inset, roof height) anchors.
pub(super) fn canopy_sign(stop: &str, deck: f32, roof: f32, gap: f32) -> (f32, [(f32, f32); 2]) {
    // Stay inside the continuous boarding-side lamps at Guui and Jamsillaru.
    let insets = match stop {
        "213" | "215" => [1.15, 2.63],
        _ => [0.85, 2.93],
    };
    let rods = insets.map(|d| {
        let mount = match stop {
            "210" => roof - 1.65 * d / deck,
            "212" => k2_konkuk::pitch(roof, gap, d),
            "213" => roof - 0.19 * (d + 0.4),
            "214" => roof + 1.05 * (deck - d) / (deck + 1.61 + gap * 0.5),
            "215" => roof - 0.78 * d / deck,
            "231" | "232" => k2_sindaebang_guro::pitch(roof, deck, d),
            "233" | "237" => k2_west_canopy::pitch(roof, d),
            _ => roof,
        };
        (d, mount)
    });
    // Ttukseom has a low suspended light along the middle of the board.
    let y = if stop == "210" { 4.83 } else { 4.98 };
    (y, rods)
}

// Passenger wayfinding hangs over the platform, not on the running side
// of the glass doors. A second face reads correctly on the return service.
pub(super) fn hanging_sign(
    m: &mut Mesh,
    route: &Route,
    s: &Stop,
    f: Frame,
    x: f32,
    y: f32,
    park: bool,
) {
    // Keep the board below the local fixtures and terminate its rods at the soffit.
    let floor = 1.13;
    let (y, z, mount) = match (route.code.as_str(), s.code.as_str()) {
        ("K1" | "K1S" | "K1D", "127") => (floor + 2.75, 1.64, floor + 3.26),
        ("K1" | "K1S" | "K1D", "128") => (floor + 2.87, 1.64, floor + 3.72),
        // Hang between the two recessed diffuser rows at Jongno 3-ga.
        ("K1" | "K1S" | "K1D", "130") => (floor + 2.98, 2.5, floor + 3.55),
        ("K1" | "K1S" | "K1D", "131") => (floor + 2.68, 1.64, floor + 3.6),
        ("K4", "410" | "411") => (4.34, 0., k4_north::TIE),
        ("K4", "412") => (4.65, 0., 6.89),
        ("K1" | "K1S" | "K1D", "116") => (4.65, 1.64, 6.25),
        (line, code) if k2_sinjeong::Hall::at(line, code).is_some() => {
            (floor + 2.65, 1.64, floor + k2_sinjeong::HEIGHT)
        }
        // One third of the five-metre bay aligns with Jangam's canopy crossbar.
        ("K7", "709") => (y, 5. / 3., OUTDOOR_ROOF - k7_jangam::SIGN_DROP),
        ("K7", "710") | ("K8", "821") => (y, 0., enclosed_shed::BEARING),
        ("Ke", "A11") => (4.04, 1.64, airport_t2::SOFFIT),
        ("Kb", "I201" | "I202") => (4.35, 1.64, incheon_skylight::LIGHT_RAIL),
        (code, stop) if kj_skylight::Hall::at(code, stop).is_some() => {
            (4.35, 0., OUTDOOR_ROOF - 0.23)
        }
        _ => (y, 1.64, y + 1.95),
    };
    let hangers = [(x - 1.04, mount), (x + 1.04, mount)];
    suspended_sign(m, route, s, f, x, y, z, hangers, park);
}

pub(super) fn suspended_sign(
    m: &mut Mesh,
    route: &Route,
    s: &Stop,
    f: Frame,
    x: f32,
    y: f32,
    z: f32,
    hangers: [(f32, f32); 2],
    park: bool,
) {
    if !park && korail_signs::suspended_sign(m, route, s, f, x, y, z, hangers, None) {
        return;
    }
    let color = if park { 0x5f7020 } else { route.color };
    let top = y + 0.39;
    for (rod, mount) in hangers {
        block(
            m,
            f,
            [rod, (top + mount) * 0.5, z],
            [0.049, mount - top, 0.049],
            0x51585a,
        )
    }
    block(m, f, [x, y, z], [3.13, 0.78, 0.141], 0x22272e);
    block(
        m,
        f,
        [x, y + 0.048, z],
        [3.05, 0.58, 0.158],
        if park { 0xdfe6dc } else { 0x1b2633 },
    );
    block(m, f, [x, y - 0.26, z], [3.04, 0.11, 0.162], color);
    for side in [-1., 1.] {
        let p = f.at(x, y + 0.035, z - side * 0.098);
        let r = f.r * side;
        let ink = if park { 0x18232e } else { LIT | 0xdce5df };
        let face = crate::fonts::station(&route.code, f.tunnel);
        crate::fonts::name(
            m,
            crate::fonts::station_style(&route.code, f.tunnel),
            &s.name,
            p + r * 0.36,
            r,
            f.up,
            2.11,
            0.375,
            ink,
            24.,
        );
        crate::fonts::lettering(
            m,
            face,
            &s.code,
            p - r * 1.03,
            r,
            f.up,
            0.66,
            0.29,
            ink,
            24.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canopy_signs_clear_lamps_and_reach_the_roof() {
        let (y, rods) = canopy_sign("213", 6.01, OUTDOOR_ROOF, 3.86);
        for (inset, mount) in rods {
            assert!(inset - 0.0245 > 0.84 + 0.16);
            assert!(mount > y + 0.39);
            assert!((mount - (6.344 - 0.19 * inset)).abs() < 0.001);
        }
        let (_, rods) = canopy_sign("212", 6.01, 7.3, 3.86);
        for (inset, mount) in rods {
            assert!((mount - (7.3 + 0.5 * (3.37 - inset) / 6.91)).abs() < 0.001);
        }
        let (_, rods) = canopy_sign("211-1", 6.01, OUTDOOR_ROOF, 3.86);
        assert!(rods.iter().all(|&(_, mount)| mount == OUTDOOR_ROOF));
        let (y, _) = canopy_sign("210", 6.01, OUTDOOR_ROOF, 3.86);
        let light_bottom = OUTDOOR_ROOF - 1.65 * 1.76 / 6.01 - 0.58 - 0.055 - 0.0175;
        assert!(y + 0.39 < light_bottom);
    }
}
