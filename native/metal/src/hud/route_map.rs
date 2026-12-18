//! Route browser in HUD design coordinates. Drawing and picking share the
//! projection and station list, including the active direction's stop order.
use super::{Bold, Canvas, Center, Left, MINT, MUTED, Medium, ORANGE, PANEL, WHITE};
use crate::{Route, map_data::MapData};
use glam::{Vec2, Vec2Swizzles, vec2};

const CENTER: Vec2 = vec2(640., 367.);
const HALF: Vec2 = vec2(640., 287.);
const SEA: u32 = 0x101c2a;

#[derive(Clone, Copy, Debug)]
pub struct MapView {
    pub route: usize,
    pub selected: usize,
    projection: Projection,
}

impl MapView {
    pub fn new(data: &MapData, route: usize, selected: usize) -> Self {
        Self {
            route,
            selected,
            projection: Projection::fit(data, route),
        }
    }

    /// Magnification relative to the fitted whole-route view (1 = fitted).
    pub fn zoom(&self, data: &MapData) -> f32 {
        self.projection.scale / Projection::fit(data, self.route).scale
    }

    pub fn reset(&mut self, data: &MapData) {
        self.projection = Projection::fit(data, self.route);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.projection.origin -= vec2(dx, dy) / self.projection.scale;
    }

    pub fn zoom_at(&mut self, factor: f32, x: f32, y: f32) {
        let p = &mut self.projection;
        let next = (p.scale * factor).clamp(0.002, 0.38);
        let anchor = vec2(x, y) - CENTER;
        p.origin += anchor * (1. / p.scale - 1. / next);
        p.scale = next;
    }

    pub fn locate(&mut self, data: &MapData, route: usize, selected: usize) {
        self.selected = selected;
        self.focus(route, data.courses[route].stations[selected]);
    }

    pub fn locate_train(&mut self, data: &MapData, route: usize, position: f64) {
        self.focus(route, data.courses[route].position(position as f32));
        self.projection.scale = 0.075;
    }

    fn focus(&mut self, route: usize, point: Vec2) {
        self.route = route;
        self.projection.scale = self.projection.scale.clamp(0.042, 0.092);
        self.projection.origin = point;
    }
}

#[derive(Clone, Copy, Debug)]
struct Projection {
    origin: Vec2,
    scale: f32,
}

impl Projection {
    fn fit(data: &MapData, route: usize) -> Self {
        let line = &data.courses[route];
        let mut lo = line.stations[0];
        let mut hi = lo;
        for &p in line.path.iter().chain(&line.stations) {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Self {
            origin: (lo + hi) * 0.5,
            scale: (vec2(1060., 452.) / (hi - lo).max(Vec2::ONE))
                .min_element()
                .min(0.18),
        }
    }

    fn screen(&self, p: Vec2) -> Vec2 {
        CENTER + (p - self.origin) * self.scale
    }

    fn path(&self, c: &mut Canvas, points: &[Vec2], width: i32, color: u32) {
        for pair in points.windows(2) {
            segment(c, self.screen(pair[0]), self.screen(pair[1]), width, color);
        }
    }
}

fn inside(p: Vec2, margin: f32) -> bool {
    (p - CENTER).abs().cmple(HALF - margin).all()
}

// Rasterize in physical pixels. Adjacent one-unit design-space rectangles
// leave visible seams when the window is scaled by a fractional amount.
fn segment(c: &mut Canvas, a: Vec2, b: Vec2, width: i32, color: u32) {
    let margin = Vec2::splat(width as f32);
    if a.max(b).cmplt(CENTER - HALF - margin).any() || a.min(b).cmpgt(CENTER + HALF + margin).any()
    {
        return;
    }
    let origin = vec2(c.origin.0, c.origin.1);
    let lo = (origin + (CENTER - HALF) * c.scale).round();
    let hi = (origin + (CENTER + HALF) * c.scale).round();
    let a = origin + a * c.scale;
    let b = origin + b * c.scale;
    let delta = (b - a).abs();
    let vertical = delta.y > delta.x;
    let (a, b) = if vertical { (a.yx(), b.yx()) } else { (a, b) };
    let (a, b) = if a.x <= b.x { (a, b) } else { (b, a) };
    let slope = (b.y - a.y) / (b.x - a.x).max(0.001);
    let radius = width as f32 * c.scale * 0.5;
    let normal = (1. + slope * slope).sqrt();
    let span = (radius + 0.5) * normal;
    let (lo, hi) = if vertical {
        (lo.yx(), hi.yx())
    } else {
        (lo, hi)
    };
    let start = (a.x - radius).floor().max(lo.x) as i32;
    let end = (b.x + radius).ceil().min(hi.x) as i32;
    for x in start..end {
        let px = x as f32 + 0.5;
        let mid = a.y + (px - a.x) * slope;
        let lower = (mid - span).floor().max(lo.y) as i32;
        let upper = (mid + span).ceil().min(hi.y) as i32;
        for y in lower..upper {
            let py = y as f32 + 0.5;
            let along = (px - a.x) + (py - a.y) * slope;
            let distance = if along < 0. {
                vec2(px - a.x, py - a.y).length()
            } else if along > (b.x - a.x) + (b.y - a.y) * slope {
                vec2(px - b.x, py - b.y).length()
            } else {
                (py - mid).abs() / normal
            };
            let coverage = (radius + 0.5 - distance).min(1.);
            let (u, v) = if vertical { (y, x) } else { (x, y) };
            if coverage == 1. {
                let i = (v * c.width + u) as usize * 4;
                c.pixels[i..i + 4].copy_from_slice(&((color << 8) | 255).to_be_bytes());
            } else if coverage > 0. {
                c.blend(u, v, color, coverage);
            }
        }
    }
}

fn dot(c: &mut Canvas, p: Vec2, r: i32, color: u32) {
    c.panel(
        p.x.round() as i32 - r,
        p.y.round() as i32 - r,
        2 * r,
        2 * r,
        r,
        color,
        255,
    );
}

fn mix(a: u32, b: u32, percent: u32) -> u32 {
    let channel = |shift: u32| -> u32 {
        (((a >> shift) & 255u32) * (100 - percent) + ((b >> shift) & 255u32) * percent) / 100
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Layer {
    Active,
    Branch,
    Other,
}

struct Marker {
    route: usize,
    stop: usize,
    point: Vec2,
    layer: Layer,
    transfer: bool,
    terminal: bool,
}

fn layers(routes: &[Route], data: &MapData, view: &MapView) -> Vec<(Layer, usize)> {
    let active = &routes[view.route];
    let branches = &data.courses[view.route].branches;
    let mut lines = vec![(Layer::Active, view.route)];
    lines.extend(branches.iter().map(|&i| (Layer::Branch, i)));
    for (i, route) in routes.iter().enumerate() {
        // Express and local share tracks; never show skipped local stops
        // as clickable express departures.
        if route.dir > 0
            && route.code != active.code
            && route.code != "K9X"
            && !(active.code == "K9X" && route.code == "K9")
            && !branches.contains(&i)
        {
            lines.push((Layer::Other, i));
        }
    }
    lines
}

fn markers(
    routes: &[Route],
    data: &MapData,
    lines: &[(Layer, usize)],
    p: &Projection,
) -> Vec<Marker> {
    let mut result: Vec<Marker> = Vec::new();
    for &(layer, route) in lines {
        let course = &data.courses[route];
        let stops = &routes[route].stops;
        for (stop, s) in stops.iter().enumerate() {
            let point = p.screen(course.stations[stop]);
            if !s.serve || !inside(point, 9.) {
                continue;
            }
            let transfer = !course.transfers[stop].is_empty();
            let terminal = stop == 0 || stop + 1 == stops.len();
            if layer == Layer::Other && p.scale < 0.016 && !transfer && !terminal {
                continue;
            }
            // At junctions prefer the active service, not a duplicate on
            // the shared trunk. Homonyms elsewhere remain distinct.
            if result.iter().any(|m| {
                m.point.distance_squared(point) < 81.
                    && routes[m.route].stops[m.stop].name == s.name
            }) {
                continue;
            }
            result.push(Marker {
                route,
                stop,
                point,
                layer,
                transfer,
                terminal,
            });
        }
    }
    result
}

pub fn hit(
    routes: &[Route],
    data: &MapData,
    view: &MapView,
    x: f32,
    y: f32,
) -> Option<(usize, usize)> {
    let point = vec2(x, y);
    if !inside(point, 0.) {
        return None;
    }
    markers(routes, data, &layers(routes, data, view), &view.projection)
        .into_iter()
        .map(|m| (m.point.distance_squared(point), m.route, m.stop))
        .filter(|m| m.0 <= 16. * 16.)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, route, stop)| (route, stop))
}

fn station(c: &mut Canvas, p: Vec2, color: u32, transfer: bool) {
    if transfer {
        dot(c, p, 8, WHITE);
        dot(c, p, 6, PANEL);
    } else {
        dot(c, p, 6, color);
    }
    dot(c, p, 3, WHITE);
}

fn train_icon(c: &mut Canvas, p: Vec2) {
    let x = p.x.round() as i32;
    let y = p.y.round() as i32;
    c.panel(x - 11, y - 12, 22, 24, 6, PANEL, 255);
    c.panel(x - 9, y - 10, 18, 20, 5, ORANGE, 255);
    c.panel(x - 6, y - 6, 12, 7, 2, PANEL, 255);
    for dx in [-5, 5] {
        c.panel(x + dx - 1, y + 4, 3, 3, 1, PANEL, 255);
    }
}

fn direction(c: &mut Canvas, data: &MapData, view: &MapView, p: &Projection, r: &Route) {
    let line = &data.courses[view.route];
    // Sample in travel order, including the reverse and circular services.
    let mut d = 50. / p.scale;
    while d < r.length {
        let pos = p.screen(line.position(d));
        if inside(pos, 12.)
            && line
                .stations
                .iter()
                .all(|&s| p.screen(s).distance(pos) > 17.)
        {
            let forward = (line.position(d + 10.) - line.position(d - 10.)).normalize_or_zero();
            for side in [-1., 1.] {
                let from = pos - forward * 4. + forward.perp() * side * 5.;
                segment(c, from, pos + forward * 3., 3, WHITE);
            }
            d += 96. / p.scale;
        }
        d += 22. / p.scale;
    }
}

struct Box2 {
    center: Vec2,
    half: Vec2,
}

impl Box2 {
    fn overlaps(&self, other: &Self) -> bool {
        (self.center - other.center)
            .abs()
            .cmplt(self.half + other.half + 2.)
            .all()
    }
}

fn labels(
    c: &mut Canvas,
    routes: &[Route],
    markers: &[Marker],
    selected: Vec2,
    train: Option<Vec2>,
    p: &Projection,
    path: &[Vec2],
) {
    let mut occupied = vec![
        Box2 {
            center: selected,
            half: Vec2::splat(16.),
        },
        Box2 {
            center: vec2(1163., 640.),
            half: vec2(117., 14.),
        },
    ];
    if let Some(center) = train {
        occupied.push(Box2 {
            center,
            half: Vec2::splat(13.),
        });
    }
    // Protect the line between stations too: a label across an empty stretch
    // of track would look like a break in service.
    for pair in path.windows(2) {
        let a = p.screen(pair[0]);
        let b = p.screen(pair[1]);
        if a.max(b).cmplt(CENTER - HALF).any() || a.min(b).cmpgt(CENTER + HALF).any() {
            continue;
        }
        let steps = (a.distance(b) / 9.).ceil().max(1.) as usize;
        for i in 0..steps {
            occupied.push(Box2 {
                center: a.lerp(b, i as f32 / steps as f32),
                half: Vec2::splat(4.),
            });
        }
    }
    for m in markers {
        if m.layer != Layer::Other || p.scale >= 0.03 {
            occupied.push(Box2 {
                center: m.point,
                half: Vec2::splat(if m.layer == Layer::Other { 3. } else { 7. }),
            });
        }
    }
    for m in markers {
        let active = m.layer == Layer::Active;
        if m.layer == Layer::Other && p.scale < 0.023 {
            continue;
        }
        let name = &routes[m.route].stops[m.stop].name;
        let chosen = active && m.point.distance_squared(selected) < 1.;
        let (size, color) = match m.layer {
            Layer::Active => (21., WHITE),
            Layer::Branch => (19., MUTED),
            Layer::Other => (17., 0xa3b9ce),
        };
        let half = vec2(
            (name.chars().count() as f32 * size * 0.42).ceil() + 5.,
            if chosen { 15. } else { 10. },
        );
        let pad = half + if chosen { 20. } else { 11. };
        for offset in [
            vec2(pad.x, 0.),
            vec2(-pad.x, 0.),
            vec2(0., -pad.y),
            vec2(0., pad.y),
            vec2(pad.x, -pad.y),
            vec2(-pad.x, -pad.y),
            vec2(pad.x, pad.y),
            vec2(-pad.x, pad.y),
        ] {
            let center = m.point + offset;
            let rect = Box2 { center, half };
            if (center - CENTER).abs().cmpgt(HALF - half - 2.).any()
                || occupied.iter().any(|b| b.overlaps(&rect))
            {
                continue;
            }
            let x = center.x.round() as i32;
            let y = center.y.round() as i32;
            let w = half.x as i32;
            let h = half.y as i32;
            c.panel(
                x - w,
                y - h,
                w * 2,
                h * 2,
                5,
                if chosen { MINT } else { SEA },
                255,
            );
            c.label(
                Center(x - w + 3..x + w - 3),
                y,
                size,
                if active { Bold } else { Medium },
                name,
                if chosen { PANEL } else { color },
            );
            occupied.push(rect);
            break;
        }
    }
}

fn header(
    c: &mut Canvas,
    routes: &[Route],
    data: &MapData,
    view: &MapView,
    train: Option<(usize, f64)>,
) {
    let r = &routes[view.route];
    let stop = &r.stops[view.selected];
    let heading = match (r.code.as_str(), r.dir) {
        ("K2", 1) => "내선순환".to_owned(),
        ("K2", _) => "외선순환".to_owned(),
        _ => format!(
            "{} 방면",
            r.stops.iter().rev().find(|s| s.serve).unwrap().name
        ),
    };
    c.panel(0, 0, 1280, 80, 0, 0x091320, 255);
    c.panel(20, 15, 8, 50, 4, r.color, 255);
    c.label(
        Left(42..323),
        26,
        28.,
        Bold,
        &format!("{}   {heading}", r.name),
        WHITE,
    );
    c.label(Left(42..323), 56, 20., Medium, &r.title, MUTED);
    dot(c, vec2(352., 26.), 9, MINT);
    c.label(
        Left(371..641),
        26,
        25.,
        Bold,
        &format!("선택   {}  {}", stop.code, stop.name),
        MINT,
    );
    let transfers = &data.courses[view.route].transfers[view.selected];
    if !transfers.is_empty() {
        let lines = transfers
            .iter()
            .map(|&i| routes[i].name.as_str())
            .collect::<Vec<_>>()
            .join(" · ");
        c.label(
            Left(371..641),
            56,
            19.,
            Medium,
            &format!("환승   {lines}"),
            MUTED,
        );
    } else {
        c.label(
            Left(371..641),
            56,
            19.,
            Medium,
            &format!("기점에서 {:.1} km", stop.d / 1000.),
            MUTED,
        );
    }
    if let Some((route, d)) = train {
        let live = &routes[route];
        let nearest = live
            .stops
            .iter()
            .filter(|s| s.serve)
            .min_by(|a, b| (a.d - d as f32).abs().total_cmp(&(b.d - d as f32).abs()))
            .unwrap();
        let distance = d as f32 - nearest.d;
        train_icon(c, vec2(683., 26.));
        c.label(
            Left(705..983),
            26,
            23.,
            Bold,
            &format!("현재 열차   {}", live.name),
            ORANGE,
        );
        let status = if distance.abs() <= 1.25 {
            format!("현재 역   {}", nearest.name)
        } else {
            format!(
                "{}   {:.0} m {}",
                nearest.name,
                distance.abs(),
                if distance < 0. { "전" } else { "통과" }
            )
        };
        c.label(Left(705..983), 56, 20., Medium, &status, WHITE);
    }
    station(c, vec2(1010., 26.), r.color, false);
    station(c, vec2(1010., 56.), r.color, true);
    c.label(Left(1027..1096), 26, 19., Medium, "정차역", WHITE);
    c.label(Left(1027..1096), 56, 19., Medium, "환승역", WHITE);
    c.panel(1110, 24, 23, 4, 2, mix(r.color, WHITE, 24), 255);
    c.label(Left(1144..1264), 26, 19., Medium, "분기 노선", MUTED);
    c.label(
        Left(1110..1264),
        56,
        18.,
        Medium,
        if c.touch {
            "드래그 이동 · 핀치 확대"
        } else {
            "드래그 이동 · 휠 확대"
        },
        MUTED,
    );
}

pub fn draw(
    c: &mut Canvas,
    routes: &[Route],
    data: &MapData,
    view: &MapView,
    train: Option<(usize, f64)>,
) {
    let p = view.projection;
    c.panel(0, 80, 1280, 574, 0, SEA, 255);
    for (layer, paths) in data.roads.iter().enumerate() {
        let (width, color) = match layer {
            0 if p.scale >= 0.065 => (1, 0x192939),
            1 if p.scale >= 0.025 => (2, 0x1e3042),
            2 => ((p.scale * 60.).clamp(1., 12.) as i32, 0x1b3950),
            3 => ((p.scale * 740.).clamp(4., 160.) as i32, 0x1a405b),
            _ => continue,
        };
        for path in paths {
            p.path(c, path, width, color);
        }
    }
    let lines = layers(routes, data, view);
    for &(layer, route) in lines.iter().rev() {
        let color = routes[route].color;
        let path = data.courses[route].path_at_zoom(p.scale);
        let (width, ink) = match layer {
            Layer::Active => {
                p.path(c, path, 11, 0x07101d);
                (7, mix(color, WHITE, 12))
            }
            Layer::Branch => (4, mix(color, WHITE, 24)),
            Layer::Other => (2, mix(color, SEA, 48)),
        };
        p.path(c, path, width, ink);
    }
    let r = &routes[view.route];
    direction(c, data, view, &p, r);
    let selected = p.screen(data.courses[view.route].stations[view.selected]);
    let live = train.map(|(i, d)| p.screen(data.courses[i].position(d as f32)));
    let mut stops = markers(routes, data, &lines, &p);
    stops.sort_by_key(|m| {
        (
            m.layer,
            m.route != view.route || m.stop != view.selected,
            !m.terminal,
            !m.transfer,
        )
    });
    for m in stops.iter().rev() {
        let color = routes[m.route].color;
        match m.layer {
            Layer::Active => station(c, m.point, color, m.transfer),
            Layer::Branch => dot(c, m.point, 4, MUTED),
            Layer::Other => {
                dot(c, m.point, 3, mix(color, SEA, 23));
                dot(c, m.point, 1, SEA);
            }
        }
    }
    labels(
        c,
        routes,
        &stops,
        selected,
        live,
        &p,
        data.courses[view.route].path_at_zoom(p.scale),
    );
    if inside(selected, 16.) {
        dot(c, selected, 16, MINT);
        dot(c, selected, 13, PANEL);
        dot(c, selected, 8, MINT);
    }
    if let Some(point) = live.filter(|&v| inside(v, 13.)) {
        train_icon(c, point);
    }
    c.panel(1046, 626, 234, 28, 0, PANEL, 255);
    c.label(
        Center(1050..1276),
        640,
        17.,
        Medium,
        "© OpenStreetMap contributors",
        MUTED,
    );
    header(c, routes, data, view, train);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_keeps_pointer_fixed_after_pan_and_at_limits() {
        let mut view = MapView {
            route: 3,
            selected: 7,
            projection: Projection {
                origin: Vec2::ZERO,
                scale: 0.1,
            },
        };
        view.pan(123., -41.);
        let cursor = vec2(725., 210.);
        let point = view.projection.origin + (cursor - CENTER) / view.projection.scale;
        for factor in [2., 100., 0.0001] {
            view.zoom_at(factor, cursor.x, cursor.y);
            let projected = view.projection.screen(point);
            assert!(projected.distance(cursor) < 0.01);
        }
        assert_eq!(view.projection.scale, 0.002);
    }

    #[test]
    fn header_and_footer_are_outside_map() {
        assert!(inside(CENTER, 16.));
        assert!(!inside(vec2(640., 79.), 0.));
        assert!(!inside(vec2(640., 655.), 0.));
    }
}
