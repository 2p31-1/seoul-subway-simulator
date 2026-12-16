//! Original geometry for identified apartment blocks, not a brand classifier.
//! Photo references inspected 2026-12-16 KST, details reviewed 2026-12-17.
//! No photo, lettering or logo is used as a texture.
//! Views establish the *types* of bays and roof silhouettes,
//! not surveyed dimensions, the current repaint, or every block's entrance.
//! The atlas still owns the footprint, height and storey count. The broader
//! southerly (or easterly) elevation is assumed to be the living-room side.
use super::{GRAIN, LIT, Mesh, Vec3, WINDOW, apartment_sites::Hit, hash, shade};

#[derive(Clone, Copy, PartialEq)]
enum Bays {
    Ribbon,    // full-width corridor on the reverse; one central stair
    Grid,      // continuous enclosed balconies, repeated narrow piers
    Paired,    // two living rooms flanked by smaller punched openings
    Tower,     // wrap the corner and separate the vertical wings
    CloseGrid, // Jangmi: fine, closely spaced balcony partitions
    Wings,     // Parkrio: broad peach flanks, pale central bay
    Wide,      // Hyundai 5: continuous banks of balcony glazing
    StairSlot, // Hyundai 2: narrow stacked lights between glass banks
    Gabled,    // Lotte: projecting stair with a pitched cap
    StoneBase, // Raemian: grey stair shafts and russet lower storeys
}

#[derive(Clone, Copy)]
enum Roof {
    Head,
    Visor,
    Ridge,
    Crown,
}

struct Design {
    bays: Bays,
    module: f32,
    core: f32,
    sill: f32,
    base_floors: i32,
    roof: Roof,
    wall: u32,
    accent: u32,
    plinth: u32,
}

// Site keys are OSM objects from apartment_sites, not neighbourhood or
// developer defaults. In particular, Jangmi, Parkrio and Hanmaeul don't
// acquire a brand. Repeated heads and the concealed rear elevations are
// approximations; the sources below are inspection links, not survey dates.
fn design(osm: &str, dong: Option<u16>) -> Option<Design> {
    use Bays::*;
    use Roof::*;
    // Group pitch (m), core width (m), balcony sill (fraction of a storey),
    // base storeys, roof silhouette, wall/core/base colours.
    let (bays, module, core, sill, base_floors, roof, wall, accent, plinth) = match osm {
        // Guui Hyundai 2: broad enclosed balconies, white webs, dark stair slots.
        // https://blog.naver.com/brave612/224346479730
        "w903231083" => (
            StairSlot, 17., 2.5, 0.19, 1, Head, 0xe5e5df, 0xd5d4cc, 0x938b80,
        ),
        // Hyundai Prime: recesses between balcony stacks; green-grey sashes.
        // https://blog.naver.com/next_chap/224358456238
        "w903231085" => (
            Paired, 22., 3.8, 0.23, 2, Visor, 0xe7e7e1, 0x939fa2, 0xb1aba2,
        ),
        // Jamsil Jugong 5, June 2020. Long gallery, single head, green
        // parapet. The second source also shows 511's square tower, green
        // awnings and narrow windows. 512–515 have similar short footprints
        // in the atlas; their individual elevations are not verified.
        // https://data.si.re.kr/photo/06R03205Da42000
        // https://blog.naver.com/leegh1224/222010159189
        "r6114969" if matches!(dong, Some(511..=515)) => {
            (Tower, 22., 4.3, 0.32, 1, Head, 0xdedcd4, 0x688d7f, 0xaaa79b)
        }
        "r6114969" => (
            Ribbon, 5.7, 5.6, 0.26, 1, Head, 0xdedcd4, 0x78978a, 0xaaa79b,
        ),
        // Jangmi 1/2: dense balcony grids and nearly blind ends. The 3rd
        // phase has taller opaque spandrels and a broader stair enclosure.
        // https://hogangnono.com/apt/1Xv7a
        // https://hogangnono.com/apt/1Xu6b
        // https://blog.naver.com/rthome/224419879708
        // https://blog.naver.com/jdancor/223898158401
        "r11845098" => (
            CloseGrid, 13., 1.5, 0.18, 1, Head, 0xe0dcd2, 0xbab4aa, 0x958b80,
        ),
        "w867120831" => (
            CloseGrid, 15., 1.9, 0.21, 1, Head, 0xe3dfd4, 0xc7beb3, 0xa6998d,
        ),
        "w614693466" => (
            CloseGrid, 16., 3.1, 0.31, 1, Head, 0xe4e2dc, 0xb6b6af, 0xa3a097,
        ),
        // Parkrio: peach vertical wings, double-height entrance surround.
        // https://blog.naver.com/horong_b/224497832659
        // https://hogangnono.com/apt/1Xyb5 (peach finish; not every block)
        "w471733248" => (Wings, 23., 4.6, 0.2, 2, Crown, 0xe8e2d7, 0xd3a18a, 0x94897d),
        // Dangsan Hyundai 5 has broad balcony strips; Hyundai 3 has narrow
        // stacks, warm end walls and a taller solid area under the windows.
        // https://blog.naver.com/beach055/224240612749
        // https://blog.naver.com/duuforme/223789324805
        "w992383688" => (Wide, 18., 2.4, 0.17, 2, Head, 0xe8e5df, 0xa29b94, 0x9d9589),
        "w469963442" => (
            Paired, 18., 3.2, 0.28, 1, Head, 0xe2dacb, 0xb3a48d, 0x968a79,
        ),
        // Raemian 4: grey shafts above russet stone. Central IPark:
        // dark corner panels and deep, raised rectangular roof screens.
        // https://blog.naver.com/horong_b/224348901532
        // https://data.si.re.kr/photo/04T05614da2000 (June 2010, roof context)
        "w503375744" => (
            StoneBase, 24., 4., 0.22, 2, Visor, 0xe3e1dc, 0x77767b, 0xa46b52,
        ),
        "w992380585" => (
            Tower, 20., 5.2, 0.25, 3, Crown, 0xe2e1df, 0x51565e, 0x766f68,
        ),
        // Hyosung 1/2: divided grey stair stacks vs. high side panels
        // with repeated horizontal joints and punched windows.
        // https://blog.naver.com/zeuseric/224183925607
        // https://blog.naver.com/tastegukbap/223940371297
        "w992380811" => (Grid, 14.5, 2.1, 0.2, 1, Head, 0xe6e4de, 0x928986, 0xa89d91),
        "w469618999" => (
            Paired, 20., 3.6, 0.24, 2, Head, 0xe2e1dc, 0x7d8183, 0x958d81,
        ),
        // Prugio: strip of stair lights between blue-grey balcony frames.
        // https://blog.naver.com/betterlife_for/224464743150
        "w1158626866" => (
            Paired, 21., 2.8, 0.16, 2, Visor, 0xe8e5dc, 0x768b91, 0x897563,
        ),
        // Sindorim Dongah 2, grey plinth, contrasting balcony bays.
        // https://blog.naver.com/kangpaek96/224310229720
        "w164656879" => (Grid, 16., 2.6, 0.22, 2, Visor, 0xe5e4df, 0x8c9295, 0x777a7f),
        // Guro Sindorim Hyundai and Lotte: slab with narrow stair windows
        // vs. pale balcony piers, gabled heads, beige paint on blind ends.
        // https://blog.naver.com/kangpaek96/224316171889
        // https://hogangnono.com/apt/1aH2f
        "w253001826" => (
            Paired, 19., 2.9, 0.27, 1, Head, 0xe0dfd8, 0xa4968e, 0x978778,
        ),
        "w964159894" => (
            Gabled, 17.5, 3.5, 0.15, 1, Ridge, 0xe5e7df, 0xbfb5a1, 0x9a9386,
        ),
        // Sindorim IPark: dark vertical inset, pale top surround.
        // https://hogangnono.com/apt/9Fh9d
        // https://blog.naver.com/destiny_woo/224449091171
        "w469022407" => (Tower, 18., 3.2, 0.3, 2, Visor, 0xe1ded9, 0x625d5c, 0x817469),
        // Gaebong Hanmaeul: tall dark piers with small pitched heads.
        // https://blog.naver.com/highstem/224153168406
        "w250002703" => (
            Paired, 22., 4.4, 0.19, 2, Ridge, 0xe5e4df, 0x666465, 0x948c81,
        ),
        // Hyundai: broad light slab; Hometown 2: taupe paired stair frames;
        // IPark: red-brown wings above a tall dark entrance zone.
        // https://blog.naver.com/dearfuturej/224481731675
        // https://blog.naver.com/luvdoyeon/224150499310
        // https://hogangnono.com/apt/1jh0d
        "r6878776" => (Grid, 19., 2.9, 0.21, 2, Head, 0xe9e8e2, 0x939393, 0xaaa096),
        "w565082140" => (
            Paired, 23., 3.4, 0.18, 2, Visor, 0xe7e5de, 0x998c83, 0x84786d,
        ),
        "w565082141" => (
            Tower, 22., 3.8, 0.24, 3, Crown, 0xe7e3da, 0x9c644e, 0x72675f,
        ),
        _ => return None,
    };
    Some(Design {
        bays,
        module,
        core,
        sill,
        base_floors,
        roof,
        wall,
        accent,
        plinth,
    })
}

impl Design {
    fn groups(&self, span: f32) -> i32 {
        if self.bays == Bays::Ribbon {
            1
        } else {
            (span / self.module).round().max(1.) as i32
        }
    }

    fn roof(&self, m: &mut Mesh, centre: Vec3, front: Vec3, span: f32, depth: f32) {
        let side = Vec3::Y.cross(front);
        let up = Vec3::Y;
        let groups = self.groups(span);
        let step = span / groups as f32;
        let width = (self.core + 1.4).min(step * 0.55);
        let length = (depth * 0.42).min(6.);
        for i in 0..groups {
            let x = (i as f32 + 0.5) * step - span * 0.5;
            // Align the gable with the rear stair instead of floating it
            // over the centre of the apartments.
            let setback = if self.bays == Bays::Gabled {
                (depth - length) * 0.5
            } else {
                depth * 0.21
            };
            let p = centre + side * x - front * setback;
            let height = match self.roof {
                Roof::Head => 2.5,
                Roof::Visor => 3.,
                Roof::Ridge => 1.8,
                Roof::Crown => 4.2,
            };
            m.cuboid(
                p + up * (height * 0.5),
                side,
                up,
                front,
                Vec3::new(width, height, length),
                self.wall,
            );
            let top = p + up * height;
            match self.roof {
                Roof::Head => (),
                Roof::Visor => m.cuboid(
                    top + up * 0.18,
                    side,
                    up,
                    front,
                    Vec3::new(width * 1.35, 0.36, length * 1.25),
                    self.accent,
                ),
                Roof::Crown => {
                    for sign in [-1., 1.] {
                        m.cuboid(
                            top + side * (width * 0.44 * sign) + up * 0.7,
                            side,
                            up,
                            front,
                            Vec3::new(width * 0.12, 1.4, length),
                            self.accent,
                        );
                    }
                    m.cuboid(
                        top + up * 1.6,
                        side,
                        up,
                        front,
                        Vec3::new(width, 0.4, length),
                        self.wall,
                    );
                }
                Roof::Ridge => {
                    let a = top - side * (width * 0.5);
                    let b = top + side * (width * 0.5);
                    let z = front * (length * 0.5);
                    let ridge = top + up * 1.45;
                    let cap = side * 0.12;
                    for (u, v) in [
                        (a, ridge - cap),
                        (ridge - cap, ridge + cap),
                        (ridge + cap, b),
                    ] {
                        m.quad(u - z, u + z, v + z, v - z, self.accent);
                    }
                    for sign in [-1., 1.] {
                        let p = top + z * sign;
                        let e = side * (width * 0.5 * sign);
                        let q = p + up * 1.45;
                        m.quad(p - e, p + e, q + cap * sign, q - cap * sign, self.wall);
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    m: &mut Mesh,
    complex: Hit,
    row: &[f32; 8],
    base: Vec3,
    axes: [Vec3; 2],
    h: f32,
    depth: f32,
    d: f32,
    observer: Vec3,
) -> bool {
    let [x, z, w, l, _, _, kind, levels] = *row;
    // A site polygon also encloses shops, parking decks and schools.
    // Some apartment complexes have no numbered building polygons at all.
    if (complex.dong.is_none() && kind != 1.) || w.min(l) < 4. || h < 6. || levels == 1. {
        return false;
    }
    let Some(design) = design(complex.site.osm, complex.dong) else {
        return false;
    };
    let [right, fwd] = axes;
    let up = Vec3::Y;
    m.cuboid(
        base + up * ((h - depth) * 0.5),
        right,
        up,
        fwd,
        Vec3::new(w, h + depth, l),
        design.wall | if d < 100. { GRAIN } else { 0 },
    );
    if d > 305. {
        return true;
    }
    let rows = (if levels > 0. { levels } else { h / 3. })
        .round()
        .clamp(2., 100.) as i32;
    let pitch = h / rows as f32;
    let (normal, span, thickness) = if w >= l { (fwd, w, l) } else { (right, l, w) };
    let front = if normal.z.abs() < 0.12 {
        normal * normal.x.signum()
    } else {
        normal * normal.z.signum()
    };
    if d < 210. || h > 38. {
        design.roof(m, base + up * h, front, span, thickness);
    }
    for end in [false, true] {
        let (axis, length, offset) = if end {
            (up.cross(front), thickness, span)
        } else {
            (front, span, thickness)
        };
        for out in [axis, -axis] {
            let facing = out.dot(observer - base);
            if facing < -0.45 * d {
                continue;
            }
            let face = Face {
                centre: base + out * (offset * 0.5),
                out,
                span: length,
                rows,
                pitch,
                near: d < 100. && facing > 0.12 * d && facing * 100. > d * d,
            };
            let base_top = design.base_floors.min(rows - 1) as f32;
            face.panel(m, 0., length, [0., base_top], 0.03, design.plinth);
            if base_top > 1. {
                face.panel(
                    m,
                    0.,
                    length,
                    [base_top - 0.08, base_top],
                    0.145,
                    shade(design.plinth, 0.76),
                );
            }
            if end && !matches!(design.bays, Bays::Tower | Bays::Wings) {
                face.end(m, &design);
            } else {
                face.balconies(m, &design, out == axis, hash(x as i32, z as i32));
            }
        }
    }
    true
}

struct Face {
    centre: Vec3,
    out: Vec3,
    span: f32,
    rows: i32,
    pitch: f32,
    near: bool,
}

impl Face {
    // Horizontal offsets are metres from the face centre, vertical offsets
    // are storeys. Keep even the outermost concrete return inside 24 cm.
    fn panel(&self, m: &mut Mesh, x: f32, width: f32, y: [f32; 2], relief: f32, color: u32) {
        let side = Vec3::Y.cross(self.out);
        let p = self.centre + side * x + self.out * relief;
        let edge = side * (width * 0.5);
        let a = p - edge + Vec3::Y * (y[0] * self.pitch);
        let b = p + edge + Vec3::Y * (y[0] * self.pitch);
        let rise = Vec3::Y * ((y[1] - y[0]) * self.pitch);
        m.quad(a, b, b + rise, a + rise, color);
    }

    fn pier(&self, m: &mut Mesh, x: f32, width: f32, relief: f32, color: u32) {
        self.panel(m, x, width, [0., self.rows as f32], relief, color);
        let side = Vec3::Y.cross(self.out);
        let rise = Vec3::Y * (self.pitch * self.rows as f32);
        for sign in [-1., 1.] {
            let p = self.centre + side * (x + sign * width * 0.5);
            let q = p + self.out * relief;
            let (a, b) = if sign < 0. { (p, q) } else { (q, p) };
            m.quad(a, b, b + rise, a + rise, shade(color, 0.78));
        }
    }

    fn end(&self, m: &mut Mesh, design: &Design) {
        let top = self.rows as f32;
        let s = self.span;
        match design.bays {
            Bays::Ribbon => {
                self.panel(m, 0., s, [top - 0.25, top], 0.06, design.accent);
            }
            Bays::Gabled => {
                // Broad unbroken painted strip, not a stack of stair windows.
                self.panel(m, -s * 0.23, s * 0.34, [0., top], 0.06, design.accent);
            }
            Bays::Grid | Bays::CloseGrid | Bays::Wide | Bays::StairSlot => {
                self.panel(m, -s * 0.31, s * 0.14, [0., top - 1.], 0.06, design.accent);
            }
            Bays::Paired | Bays::StoneBase => {
                self.pier(m, s * 0.34, s * 0.18, 0.16, design.accent);
                for n in 0..self.rows {
                    let y = n as f32;
                    self.panel(
                        m,
                        s * 0.34,
                        s * 0.08,
                        [y + 0.34, y + 0.82],
                        0.2,
                        WINDOW | 0x46565c,
                    );
                }
            }
            Bays::Tower | Bays::Wings => unreachable!("tower balconies wrap both axes"),
        }
    }

    fn balconies(&self, m: &mut Mesh, design: &Design, front: bool, seed: u32) {
        let corridor = !front && design.bays == Bays::Ribbon;
        let punched = !front
            && matches!(
                design.bays,
                Bays::Grid | Bays::Paired | Bays::Gabled | Bays::StoneBase
            );
        let groups = design.groups(self.span);
        let group = self.span / groups as f32;
        let divisions = match design.bays {
            Bays::Ribbon => (group / design.module).round().max(2.) as i32,
            Bays::Grid | Bays::Wide | Bays::StairSlot | Bays::Gabled => 2,
            Bays::Paired | Bays::StoneBase | Bays::CloseGrid => 4,
            Bays::Tower | Bays::Wings => 3,
        };
        let count = groups * divisions;
        let bay = self.span / count as f32;
        let gap: f32 = if punched {
            0.35
        } else if corridor {
            0.025
        } else if matches!(design.bays, Bays::Wide | Bays::StairSlot | Bays::CloseGrid) {
            0.045
        } else {
            0.085
        };
        let sill = if corridor {
            0.42
        } else if punched {
            0.36
        } else {
            design.sill
        };
        let left = -self.span * 0.5;
        let margin = bay * gap * 0.5;
        let edge = Vec3::Y.cross(self.out);
        let rise = Vec3::Y * (self.pitch * (0.91 - sill));
        // One gradient ribbon per floor in the middle distance. Shared
        // full-height webs mask the glass behind the solid parts of each bay.
        let panels = if self.near { count } else { 1 };
        let step = self.span / panels as f32;
        let width = step - margin * 2.;
        for n in 0..self.rows {
            let y = n as f32 + sill;
            for j in 0..panels {
                let x = left + step * j as f32 + margin;
                let a = self.centre + edge * x + self.out * 0.06 + Vec3::Y * (y * self.pitch);
                let b = a + edge * width;
                let glass = match hash(seed as i32, n * 101 + j) % 8 {
                    0..=1 => 0x8c999a,
                    2..=4 => 0x546971,
                    _ => 0x6b838b,
                };
                let flags = if width > 12. { WINDOW | LIT } else { WINDOW };
                let low = shade(glass, 0.75) | flags;
                let high = shade(glass, 1.25) | flags;
                m.tinted_quad([a, b, b + rise, a + rise], [low, low, high, high]);
                if self.near {
                    // Expose a horizontal concrete surface in front of the
                    // sash. It catches light independently of the rail.
                    let lip = self.out * 0.055;
                    m.quad(a, a + lip, b + lip, b, design.wall);
                    let panes = (width / 1.25).round().clamp(2., 6.) as i32;
                    for k in 1..panes {
                        let mid = x + width * k as f32 / panes as f32;
                        self.panel(m, mid, 0.065, [y, n as f32 + 0.91], 0.09, 0xe3e6e4);
                    }
                }
            }
            if corridor {
                // Keep the gallery rail continuous across the thin uprights,
                // but behind the centre stair. Avoid a second near-only sill.
                self.panel(m, 0., self.span, [y - 0.14, y], 0.15, design.accent);
            } else if self.near || design.bays == Bays::Wide {
                self.panel(
                    m,
                    0.,
                    self.span,
                    [y - 0.055, y],
                    0.115,
                    shade(design.wall, 0.82),
                );
                if !punched {
                    let rail = n as f32 + 0.45;
                    self.panel(m, 0., self.span, [rail, rail + 0.028], 0.105, 0xdce1dd);
                }
            }
        }
        for j in 1..count {
            let x = left + j as f32 * bay;
            let separator = j % divisions == 0;
            let width =
                if separator && !corridor && !matches!(design.bays, Bays::CloseGrid | Bays::Wide) {
                    gap.max(0.18)
                } else {
                    gap
                };
            if self.near && !corridor {
                self.pier(m, x, width * bay, 0.13, design.wall);
            } else {
                self.panel(m, x, width * bay, [0., self.rows as f32], 0.13, design.wall);
            }
        }
        if design.bays == Bays::Ribbon {
            self.panel(
                m,
                0.,
                self.span,
                [self.rows as f32 - 0.08, self.rows as f32],
                0.14,
                design.accent,
            );
        }
        if front
            && matches!(
                design.bays,
                Bays::Ribbon | Bays::CloseGrid | Bays::Wide | Bays::Gabled
            )
        {
            return;
        }
        for i in 0..groups {
            let x = left + (i as f32 + 0.5) * group;
            let core = design.core.min(group * 0.38);
            if design.bays == Bays::Wings {
                for sign in [-1., 1.] {
                    self.pier(
                        m,
                        x + sign * group * 0.41,
                        group * 0.16,
                        0.16,
                        design.accent,
                    );
                }
            }
            let color = if design.bays == Bays::Wings {
                design.wall
            } else {
                design.accent
            };
            let relief = if design.bays == Bays::Gabled {
                0.19
            } else {
                0.175
            };
            self.pier(m, x, core, relief, color);
            let top = self.rows as f32;
            let start = if design.bays == Bays::StoneBase {
                let courses = design.base_floors.min(self.rows - 1);
                self.panel(m, x, core, [0., courses as f32], 0.185, design.plinth);
                courses
            } else {
                1
            };
            if design.bays == Bays::StairSlot {
                // Thin, individual stair lights rather than a curtain wall.
                for n in 1..self.rows {
                    let y = n as f32;
                    self.panel(
                        m,
                        x,
                        core * 0.39,
                        [y + 0.14, y + 0.82],
                        0.21,
                        WINDOW | 0x41545b,
                    );
                }
            } else if !front || matches!(design.bays, Bays::Tower | Bays::Wings | Bays::StoneBase) {
                self.panel(
                    m,
                    x,
                    core * 0.46,
                    [start as f32, top - 0.15],
                    0.205,
                    WINDOW | 0x46575e,
                );
                if self.near {
                    for n in start..self.rows {
                        self.panel(
                            m,
                            x,
                            core * 0.48,
                            [n as f32, n as f32 + 0.23],
                            0.225,
                            design.wall,
                        );
                    }
                }
            } else if design.bays == Bays::Paired {
                for sign in [-1., 1.] {
                    self.panel(
                        m,
                        x + sign * core * 0.33,
                        core * 0.15,
                        [0., top],
                        0.2,
                        design.wall,
                    );
                }
            }
            if !front {
                let door = core.min(2.8);
                self.panel(m, x, door, [0., 0.82], 0.2, 0x334046);
                self.panel(m, x, door * 1.3, [0.82, 0.94], 0.24, design.plinth);
                if self.near {
                    self.panel(m, x, 0.085, [0., 0.82], 0.22, 0xc6c5bb);
                    if design.base_floors > 1 {
                        for sign in [-1., 1.] {
                            self.panel(
                                m,
                                x + sign * door * 0.58,
                                door * 0.14,
                                [0., 0.82],
                                0.225,
                                design.plinth,
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::apartment_sites::lookup;

    // Two actual rows from the atlas. Exercise the join as well as the
    // geometry: the square block must not inherit the long gallery.
    const SLAB: [f32; 8] = [10041., 5440., 107., 10., 2868., 45., 1., 15.];
    const TOWER: [f32; 8] = [10203., 5596., 22., 19., -2641., 45., 1., 15.];

    fn sample(row: &[f32; 8], d: f32) -> Mesh {
        let mut mesh = Mesh::default();
        let hit = lookup(row[0], row[1]).unwrap();
        assert!(draw(
            &mut mesh,
            hit,
            row,
            Vec3::ZERO,
            [Vec3::X, Vec3::Z],
            row[5],
            4.,
            d,
            -Vec3::Z * d
        ));
        for v in &mesh.vertices {
            let [x, y, z] = v.position;
            assert!(x.abs() <= row[2] * 0.5 + 0.241);
            assert!(z.abs() <= row[3] * 0.5 + 0.241);
            assert!((-4.001..=47.501).contains(&y));
        }
        mesh
    }

    #[test]
    fn jugong_slab_and_tower_keep_their_mapped_footprints() {
        for row in [SLAB, TOWER] {
            let hit = lookup(row[0], row[1]).unwrap();
            let style = design(hit.site.osm, hit.dong).unwrap();
            assert_eq!(style.bays == Bays::Tower, row == TOWER);
            let middle = sample(&row, 180.);
            let near = sample(&row, 65.);
            assert!(near.indices.len() > middle.indices.len());
            assert!(middle.indices.len() < 180 * 6);
            assert_eq!(sample(&row, 306.).indices.len(), 6 * 6);
            for n in 0..15 {
                let sill = if row == TOWER { style.sill } else { 0.42 };
                assert!(middle.vertices.iter().any(|v| {
                    (v.position[1] - (n as f32 + sill) * 3.).abs() < 0.001
                        && v.color & WINDOW == WINDOW
                }));
            }
        }
    }

    #[test]
    fn gallery_rails_run_full_span_but_lotte_ends_have_no_glass() {
        let face = Face {
            centre: Vec3::ZERO,
            out: Vec3::Z,
            span: SLAB[2],
            rows: 15,
            pitch: 3.,
            near: false,
        };
        let mut mesh = Mesh::default();
        let slab = design("r6114969", Some(521)).unwrap();
        face.balconies(&mut mesh, &slab, false, 0);
        let rails = mesh.vertices.chunks_exact(4).filter(|q| {
            q[0].color == slab.accent
                && (q[1].position[0] - q[0].position[0] - face.span).abs() < 0.001
                && (q[0].position[2] - 0.15).abs() < 0.001
        });
        assert_eq!(rails.count(), 15);
        let mut end = Mesh::default();
        face.end(&mut end, &design("w964159894", Some(105)).unwrap());
        assert!(!end.vertices.is_empty());
        assert!(end.vertices.iter().all(|v| v.color & WINDOW == 0));
    }

    #[test]
    fn not_every_building_inside_a_site_is_residential() {
        assert!(design("unmapped", None).is_none());
        let mut hit = lookup(SLAB[0], SLAB[1]).unwrap();
        hit.dong = None;
        let mut mesh = Mesh::default();
        let mut shop = SLAB;
        shop[6] = 3.;
        assert!(!draw(
            &mut mesh,
            hit,
            &shop,
            Vec3::ZERO,
            [Vec3::X, Vec3::Z],
            12.,
            2.,
            80.,
            Vec3::Z * 80.
        ));
        assert!(mesh.indices.is_empty());
    }
}
