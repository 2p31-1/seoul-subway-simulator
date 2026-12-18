//! `src/scene/ballast.ts`.
use super::geometry::{Batch, P3, PI, ProfilePoint, Sweep, random, tint};
use super::materials::Surfaces;
use super::turnout::{Axis, rail_centre};
use crate::course::Course;
use crate::js;
use crate::three::*;

// A common PC sleeper and spring clip, based on the Korea National Railway
// track materials gallery (https://www.kr.or.kr/sub/info.do?m=05040301).
// The mould and wear are estimates, not a survey of individual sleepers.
const TIE_PITCH: f64 = 0.625;
/// `T.MathUtils.smoothstep`, whose steps differ from the one in lines.ts.
fn smoothstep(x: f64, min: f64, max: f64) -> f64 {
    if x <= min {
        return 0.;
    }
    if x >= max {
        return 1.;
    }
    let x = (x - min) / (max - min);
    x * x * (3. - 2. * x)
}
// Jeongok to Yeoncheon, cab view at 8650 / 8810 / 8970 s in vVKWyFbRGKY.
// The pale shoulders fade into older stone south of Jeongok. This is a
// colour estimate, not the surveyed extent of a track renewal.
fn pale_stone(c: &Course, d: f64) -> f64 {
    if c.line.train.code != "K1" || c.stations.is_empty() {
        return 0.;
    }
    let n = c.stations.len();
    let st = if c.stations[0].stop.code == "100-3" {
        c.stations.get(1)
    } else if c.stations[n - 1].stop.code == "100-3" {
        n.checked_sub(2).map(|i| &c.stations[i])
    } else {
        None
    };
    st.map_or(0., |st| 1. - smoothstep((d - st.d) * c.dir, 0., 1800.))
}
fn concrete_mould() -> BufferGeometry {
    // Retain box UVs and separate face normals, taper the sides, recess the
    // waist and leave flat seats either side of it for the rail pads.
    let shape = BoxGeometry(&[1., 1., 1., 8., 1., 1.]);
    let p = shape.attribute("position");
    for i in 0..p.count() {
        if p.get_y(i) < 0. {
            continue;
        }
        let x = p.get_x(i);
        let k = js::round(x.abs() * 8.) as usize;
        p.set_xyz(
            i,
            js::sign(x) * [0., 0.12, 0.218, 0.402, 0.497][k],
            [0.32, 0.32, 0.5, 0.5, 0.4][k],
            p.get_z(i) * if k < 2 { 0.72 } else { 0.86 },
        );
    }
    shape.compute_vertex_normals()
}
// Cast-in cylindrical shoulder. The middle leg runs down the barrel, the
// heel seats on the concrete and the toe bears on a pale insulating block.
fn clip_seat() -> BufferGeometry {
    let shoulder = BoxGeometry(&[1., 1., 1., 4., 1., 1.]);
    let points = shoulder.attribute("position");
    for i in 0..points.count() {
        if points.get_y(i) > 0. {
            let x = points.get_x(i);
            points.set_y(i, 0.5 - 1.55 * (x * x));
        }
    }
    shoulder.compute_vertex_normals();
    shoulder.scale(0.051, 0.05, 0.071).translate(0.102, -0.136, 0.);
    let toe = BoxGeometry(&[0.041, 0.015, 0.104]).translate(0.058, -0.124, 0.);
    let assembly = merge_geometries(&[shoulder, toe]).unwrap();
    let color = BufferAttribute::new(vec![0f32; assembly.attribute("position").count() * 3], 3);
    let iron = Color::of(0x654331);
    let insulator = Color::of(0xd4c499);
    for i in 0..color.count() {
        let c = if i < points.count() { iron } else { insulator };
        color.set_xyz(i, c.r, c.g, c.b);
    }
    assembly.set_attribute("color", color)
}
fn spring(segments: usize, radial: usize) -> BufferGeometry {
    let points = [
        [0.102, -0.131, -0.041],
        [0.102, -0.131, 0.043],
        [0.128, -0.118, 0.061],
        [0.147, -0.141, 0.027],
        [0.146, -0.151, 0.002],
        [0.135, -0.117, -0.043],
        [0.099, -0.093, -0.061],
        [0.065, -0.101, -0.047],
        [0.054, -0.108, -0.02],
        [0.054, -0.108, 0.028],
    ];
    let path = CatmullRomCurve3::new(points.map(|[x, y, z]| v3(x, y, z)).to_vec());
    TubeGeometry(&path, segments, 0.010, radial, false)
}
thread_local! {
    static CONCRETE_TIE: BufferGeometry = concrete_mould();
    static FLAT_BEARER: BufferGeometry = BoxGeometry(&[]);
    static SEAT: BufferGeometry = clip_seat();
    static SPRING: BufferGeometry = spring(16, 5);
    static DISTANT_SPRING: BufferGeometry = spring(8, 3);
    static STONE: BufferGeometry = OctahedronGeometry(1., 0);
    static CRUSHED: BufferGeometry = IcosahedronGeometry(1., 0);
}
pub fn concrete_tie() -> BufferGeometry {
    CONCRETE_TIE.with(Clone::clone)
}

pub fn line_one_sleeper(b: &Batch, d: f64, x: f64, extra: f64, g: f64) {
    let roll = b.frame(d).roll * b.course.layout_sign(d);
    let (sin, cos) = (js::sin(roll), js::cos(roll));
    let seed = random(js::imul(js::to_int32(js::round(d / TIE_PITCH)), 8039081) as f64);
    let concrete = tint(0x978f83, 0.72 + 0.26 * seed.next() + 0.074 * js::cos(d * 0.34) + 0.17 * pale_stone(&b.course, d));
    let flip = seed.next() < 0.5;
    // A single flat bearer spans both roads while a turnout opens.
    let shape = if js::truthy(extra) { FLAT_BEARER.with(Clone::clone) } else { concrete_tie() };
    b.place_r(
        &shape,
        "sleeper",
        d,
        x + extra * 0.5 * cos + 0.251 * sin,
        extra * 0.5 * sin - 0.251 * cos,
        2.47 + extra.abs(),
        0.18,
        0.26,
        concrete,
        if flip { PI } else { 0. },
        0.,
        if flip { -roll } else { roll },
    );
    for side in [-1., 1.] {
        let centre = side * g;
        let (u, v) = (x + centre * cos + 0.155 * sin, centre * sin - 0.155 * cos);
        b.box_r("rubber", d, u, v, 0.169, 0.012, 0.193, 0x382e26, 0., 0., roll);
    }
}

// The thin loops disappear into the cast shoulders at a distance. Keep
// them in the same near-field LOD as the loose stones, out of shadow maps.
fn spring_clips(b: &Batch, a: f64, z: f64, axis: Axis, layer: &Object3D, player: bool) {
    let start = (a / TIE_PITCH).ceil() as i64;
    let end = ((z - 1e-5) / TIE_PITCH).ceil() as i64;
    if end <= start {
        return;
    }
    let g = rail_centre(b.course.line.train.gauge);
    let part = Object3D();
    let shape = if player { SPRING.with(Clone::clone) } else { DISTANT_SPRING.with(Clone::clone) };
    let clips = InstancedMesh(&shape, &b.kit.material("base"), (end - start) as usize * 4);
    let seats = InstancedMesh(&SEAT.with(Clone::clone), &b.kit.vertex_material("base"), clips.instances().count.get());
    // Both meshes share one buffer of matrices.
    *seats.instances().matrix.borrow_mut() = clips.instances().matrix.borrow().clone();
    let mut n = 0;
    for i in start..end {
        let d = i as f64 * TIE_PITCH;
        let p = b.frame(d);
        let sign = b.course.layout_sign(d);
        let seed = random(js::imul(i as i32, 73191) as f64);
        let position = axis(d);
        if !player && position.abs() < 2.47 {
            continue;
        }
        for centre in [-g, g] {
            let at = *b.coord(d, position + centre * js::cos(p.roll), centre * sign * js::sin(p.roll)).sub(layer.position.get());
            part.position.set(at);
            for clip in [-1., 1.] {
                // A half turn about the banked normal mirrors the opposite clip.
                part.set_rotation_order(0., p.yaw + if clip > 0. { 0. } else { PI }, clip * p.roll, Order::YXZ);
                part.update_matrix();
                clips.set_matrix_at(n, &part.matrix.get());
                let green = seed.next() < 0.15 + 0.49 * pale_stone(&b.course, d);
                seats.set_color_at(n, tint(0xffffff, 0.44 + seed.next() * 0.38));
                clips.set_color_at(n, tint(if green { 0x385341 } else { 0x674533 }, 0.61 + seed.next() * 0.51));
                n += 1;
            }
        }
    }
    clips.instances().count.set(n);
    seats.instances().count.set(n);
    clips.receive_shadow.set(true);
    seats.receive_shadow.set(true);
    clips.add(&seats);
    let near = layer.lod().levels.borrow()[0].object.clone();
    near.add(&clips);
}

/// Edge of the square `ballast_texels` in pixels.
const BALLAST_SIZE: usize = 512;
// Seamless crushed stone. The nearest two jittered cell centres describe
// an angular grain and its joints. All lengths below are in texture pixels.
/// RGBA colour (sRGB) and normal map, row by row.
pub fn ballast_texels() -> [Vec<u8>; 2] {
    const SIZE: usize = BALLAST_SIZE;
    const GRID: i32 = 32;
    let pitch = SIZE as f64 / GRID as f64;
    let seed = random(7361.);
    struct Cell {
        x: f64,
        y: f64,
        tone: f64,
        rust: f64,
        angle: f64,
    }
    let cells: Vec<Cell> = (0..GRID * GRID)
        .map(|_| Cell {
            x: seed.next(),
            y: seed.next(),
            tone: 83. + seed.next() * 63. + seed.next() * 37.,
            rust: js::pow(seed.next(), 6.),
            angle: seed.next() * 6.28,
        })
        .collect();
    let mut pixels = vec![0u8; SIZE * SIZE * 4];
    let mut normals = vec![0u8; SIZE * SIZE * 4];
    // Uint8Array truncates; nothing here is negative.
    let byte = |v: f64| js::to_int32(v) as u8;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (a, b) = (x as f64 / pitch, y as f64 / pitch);
            let i = (y * SIZE + x) * 4;
            let (mut closest, mut next) = (f64::INFINITY, f64::INFINITY);
            let (mut c, mut dx, mut dy) = (&cells[0], 0., 0.);
            let (row, column) = (b.floor() as i32 - 1, a.floor() as i32 - 1);
            for r in (row..).take_while(|r| *r as f64 <= b + 1.) {
                for q in (column..).take_while(|q| *q as f64 <= a + 1.) {
                    let point = &cells[(((r + GRID) % GRID) * GRID + (q + GRID) % GRID) as usize];
                    let (u, v) = (a - q as f64 - point.x, b - r as f64 - point.y);
                    let rr = u * u + v * v;
                    if rr < closest {
                        next = closest;
                        closest = rr;
                        (c, dx, dy) = (point, u, v);
                    } else if rr < next {
                        next = rr;
                    }
                }
            }
            let edge = js::min(1., (next - closest) * 5.);
            let facet = ((js::atan2(dy, dx) + c.angle) * 0.83).floor() / 0.83 - c.angle;
            let (nx, ny) = (js::cos(facet), js::sin(facet));
            let shade = (c.tone + (seed.next() - 0.5) * 43.) * (1. + 0.13 * ny - 0.08 * nx) * (0.55 + 0.45 * edge);
            pixels[i] = byte(js::min(255., shade * (1. + c.rust * 0.19)));
            pixels[i + 1] = byte(js::min(255., shade * (0.98 - c.rust * 0.13)));
            pixels[i + 2] = byte(js::min(255., shade * (0.98 - c.rust * 0.3)));
            normals[i] = byte(128. + nx * 68.);
            normals[i + 1] = byte(128. + ny * 68.);
            normals[i + 2] = 228;
            normals[i + 3] = 255;
            pixels[i + 3] = 255;
        }
    }
    [pixels, normals]
}
pub fn ballast(kit: &Surfaces) -> &'static str {
    let key = "ballast";
    if kit.has(key) {
        return key;
    }
    let [pixels, normals] = ballast_texels();
    let texture = |bytes: Vec<u8>| {
        let t = kit.keep(DataTexture(bytes, BALLAST_SIZE, BALLAST_SIZE, Format::Rgba, PixelType::UnsignedByte));
        t.repeat_wrapping().edit(|t| {
            t.min_filter = Filter::LinearMipmapLinear;
            t.mag_filter = Filter::Linear;
            t.generate_mipmaps = true;
            t.anisotropy = 8.;
        });
        t.needs_update();
        t
    };
    let map = texture(pixels);
    map.edit(|t| t.srgb = true);
    let normal_map = texture(normals);
    let m = MeshStandardMaterial(|m| {
        m.map = Some(map);
        m.normal_map = Some(normal_map);
        m.roughness = 0.94;
    });
    kit.set(key, m);
    key
}

// Main track, in metres. The grain size is independent of the rail batch
// length. Darken the ballast next to sleeper ends and under the rail feet,
// leaving the less contaminated stone on the shoulders a little lighter.
#[rustfmt::skip]
const BED_PROFILE: [ProfilePoint; 19] = [
    P3(-1.93, -0.414, 0.46), P3(-1.67, -0.343, 0.84), P3(-1.43, -0.233, 1.08), P3(-1.26, -0.206, 1.12),
    P3(-1.08, -0.209, 0.94), P3(-0.89, -0.219, 0.78), P3(-0.75, -0.236, 0.54), P3(-0.59, -0.217, 0.77),
    P3(-0.36, -0.213, 0.95), P3(0., -0.21, 0.89), P3(0.36, -0.213, 0.95), P3(0.59, -0.217, 0.77),
    P3(0.75, -0.236, 0.54), P3(0.89, -0.219, 0.78), P3(1.08, -0.209, 0.94), P3(1.26, -0.206, 1.12),
    P3(1.43, -0.233, 1.08), P3(1.67, -0.343, 0.84), P3(1.93, -0.414, 0.46),
];
// Keep UVs local even 100 km into a run. At a reset the shader has
// completed exactly 25 texture repeats and 166 sleeper intervals.
const WEATHER_PERIOD: f64 = 166. * TIE_PITCH;
const TILE: f64 = WEATHER_PERIOD / 25.;
fn half() -> f64 {
    BED_PROFILE[..10].windows(2).fold(0., |n, p| n + js::hypot(&[p[1][0] - p[0][0], p[1][1] - p[0][1]]))
}
fn track_stone(kit: &Surfaces) -> &'static str {
    let key = "track-ballast";
    if kit.has(key) {
        return key;
    }
    let texture = |label: &str| {
        let t = kit.keep(kit.load(&format!("materials/gravel_floor_02_{label}.jpg")));
        t.repeat_wrapping().edit(|t| t.anisotropy = if label == "Diffuse" { 8. } else { 4. });
        t
    };
    let map = texture("Diffuse");
    map.edit(|t| t.srgb = true);
    let normal_map = texture("nor_gl");
    let m = MeshStandardMaterial(|m| {
        m.map = Some(map);
        m.normal_map = Some(normal_map);
        m.normal_scale = Vector2::new(0.96, 0.96);
        m.roughness = 0.94;
    });
    kit.set(key, m);
    let material = kit.vertex_material(key);
    material.set_program_key("seoul-ballast");
    material.on_before_compile(ballast_shader);
    key
}
fn ballast_shader(shader: &mut Shader) {
    // Offset both existing maps together in the vertex stage. The physical
    // coordinates for pad shadows stay independent of the texture warp.
    let metres = "varying vec2 vBedMetres;\n";
    shader.vertex_shader = metres.to_string()
        + &js::replace(
            &shader.vertex_shader,
            "#include <uv_vertex>",
            &format!(
                "
      #include <uv_vertex>
      vBedMetres=uv*{};
      vec2 drift=.16*sin(position.xz*.19+position.zx*.11)
        +.08*cos(position.zx*.31-position.xz*.17);
      vMapUv+=drift;
      vNormalMapUv+=drift;
    ",
                js::string(TILE)
            ),
        );
    let color = format!(
        "
      #include <map_fragment>
      vec2 metre=vBedMetres;
      float across=abs(metre.x-{half});
      float grain=sampledDiffuseColor.g;
      float railDistance=abs(across-.751);
      float stain=1.-smoothstep(.035,.34,railDistance+.14*(grain-.3));
      float tie=abs(fract(metre.y/{tie}+.5)-.5)*{tie};
      float shadow=(1.-smoothstep(.095,.165,tie))*(1.-smoothstep(1.21,1.31,across));
      float foot=1.-smoothstep(.026,.13,railDistance);
      vec3 tint=mix(vec3(.99,1.,1.05),vec3(.96,.67,.50),stain);
      float phase=metre.y*{phase};
      float weathering=.99+.073*sin(phase*10.+across*2.1)+.057*cos(phase*4.-metre.x*5.);
      diffuseColor.rgb=(diffuseColor.rgb*.98+.011)*tint*weathering*(1.-.47*shadow)*(1.-.32*foot);
    ",
        half = js::to_fixed(half(), 5),
        tie = js::string(TIE_PITCH),
        phase = js::string(2. * PI / WEATHER_PERIOD),
    );
    let mut text = js::replace(&shader.fragment_shader, "#include <map_fragment>", &color);
    text = js::replace(
        &text,
        "#include <roughnessmap_fragment>",
        "
      #include <roughnessmap_fragment>
      roughnessFactor-=.19*smoothstep(.12,.63,grain);
    ",
    );
    text = js::replace(
        &text,
        "#include <normal_fragment_maps>",
        "
      // WeatherEffects reduces roughness only on exposed, rain-wet faces
      // at this hook. Keep dry stone, platform cover and snow unchanged.
      float dryStone=roughnessFactor;
      #include <normal_fragment_maps>
      float sheen=max(dryStone-roughnessFactor,0.)*smoothstep(.10,.44,grain);
      roughnessFactor=max(.2,roughnessFactor-.31*sheen);
      normal=normalize(mix(normal,nonPerturbedNormal,.52*sheen));
    ",
    );
    shader.fragment_shader = metres.to_string() + &text;
}

fn surface_height(x: f64) -> f64 {
    for i in 10..BED_PROFILE.len() {
        let [right, y, _] = BED_PROFILE[i];
        if x > right {
            continue;
        }
        let [left, h, _] = BED_PROFILE[i - 1];
        return h + (y - h) * (x - left) / (right - left);
    }
    BED_PROFILE[BED_PROFILE.len() - 1][1]
}

// A sparse layer of angular fragments breaks the straight edge of the
// textured shoulder. All fragments in a streamed batch share one mesh.
pub fn track_bed(b: &Batch, a: f64, z: f64, axis: Axis, player: bool, dim: f64) {
    let c = &*b.course;
    let origin = (a / WEATHER_PERIOD).floor() * WEATHER_PERIOD;
    let pale = pale_stone(c, (a + z) / 2.);
    // The Gyeongin four-track section (vVKWyFbRGKY, 2155–2405 s) has a
    // common dusty grey-brown fill. Reserve lighter stone for the north.
    let tone = *Color::of(0xa99f92).lerp(Color::of(0xc3bfb8), pale);
    let profile = if js::truthy(pale) {
        BED_PROFILE.map(|[x, y, k]| [x, y, k * (1. + pale * (0.08 + 0.30 * smoothstep(x.abs(), 0.87, 1.31)))])
    } else {
        BED_PROFILE
    };
    b.sweep_with(
        track_stone(&b.kit),
        a,
        z,
        &profile,
        tone,
        TILE,
        1.65,
        Sweep { shift: Some(axis), lum: Some(&|_, _, _| dim), banked: true, uv_origin: origin, ..Sweep::default() },
    );
    let detail = c.line.train.gauge > 0.;
    if !player && !detail {
        return;
    }
    let start = (a / TIE_PITCH).floor() as i64;
    let end = (z / TIE_PITCH).ceil() as i64;
    if start == end {
        return;
    }
    // Nearby parallel roads retain the same stone palette and rail hardware.
    // Only the number of loose fragments and viewing distance change.
    let dense = player && detail;
    let [count, in_crib, between_rails] = if dense { [24, 14, 8] } else { [9, 5, 3] };
    let layer = LOD();
    let rock = Object3D();
    layer.position.set(b.coord((a + z) / 2., axis((a + z) / 2.), 0.));
    b.group.add(&layer);
    let shape = if dense { CRUSHED.with(Clone::clone) } else { STONE.with(Clone::clone) };
    let chips = InstancedMesh(&shape, &b.kit.material("base"), (end - start) as usize * count);
    layer.add_level(&chips, 0., 0.);
    layer.add_level(&Group(), if player { 82. } else { 54. }, 0.1);
    chips.receive_shadow.set(true);
    if detail {
        spring_clips(b, a, z, axis, &layer, player);
    }
    let mut index = 0;
    for i in start..end {
        let seed = random(js::imul(i as i32, 3176891) as f64);
        let centre = i as f64 * TIE_PITCH;
        for j in 0..count {
            let side = if seed.next() < 0.5 { -1. } else { 1. };
            let crib = j < in_crib;
            let x = side
                * if j < between_rails {
                    seed.next() * 0.57
                } else if crib {
                    0.91 + seed.next() * 0.31
                } else {
                    1.27 + seed.next() * 0.36
                };
            let d = centre + if crib { 0.163 + seed.next() * 0.299 } else { seed.next() * TIE_PITCH };
            // Approximate the 22.4–63 mm grading in KRCS A015 07. Bias the
            // visible layer towards mid-sized chips, with part of each buried.
            let radius = 0.0112 + 0.0101 * (seed.next() + seed.next());
            let color = if seed.next() < 0.16 {
                0x796454
            } else if seed.next() < 0.43 {
                0x908e89
            } else {
                0x635e58
            };
            let light = dim * (0.77 + seed.next() * 0.57) * (1. + pale * 0.48);
            rock.set_rotation(seed.next() * 0.7, seed.next() * PI, seed.next() * 0.8);
            if d < a || d >= z {
                continue;
            }
            let position = axis(d);
            if !player && position.abs() < 2.47 {
                continue;
            }
            let roll = b.frame(d).roll * c.layout_sign(d);
            let (sin, cos) = (js::sin(roll), js::cos(roll));
            let y = surface_height(x.abs()) - radius * 0.23;
            let at = *b.coord(d, position + x * cos - y * sin, y * cos + x * sin).sub(layer.position.get());
            rock.position.set(at);
            rock.set_scale(radius, radius * 0.72, radius * 0.86);
            rock.update_matrix();
            chips.set_matrix_at(index, &rock.matrix.get());
            chips.set_color_at(index, tint(color, light));
            index += 1;
        }
    }
    chips.instances().count.set(index);
}
