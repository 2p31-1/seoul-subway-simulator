//! Polygon triangulation, after mapbox/earcut 3 as bundled in three.js.
//! The linked list lives in an arena; `NONE` stands for null.
const NONE: usize = usize::MAX;

struct Node {
    i: usize,
    x: f64,
    y: f64,
    prev: usize,
    next: usize,
    z: i32,
    prev_z: usize,
    next_z: usize,
    steiner: bool,
}
#[derive(Default)]
struct Ear {
    n: Vec<Node>,
    triangles: Vec<usize>,
    min: (f64, f64),
    inv_size: f64,
}

pub fn earcut(data: &[f64], holes: &[usize]) -> Vec<usize> {
    let mut e = Ear::default();
    let outer_len = holes.first().map_or(data.len(), |h| h * 2);
    let mut outer = e.linked_list(data, 0, outer_len, true);
    if outer == NONE || e.n[outer].next == e.n[outer].prev {
        return vec![];
    }
    if !holes.is_empty() {
        outer = e.eliminate_holes(data, holes, outer);
    }
    if data.len() > 160 {
        let (mut x0, mut y0) = (data[0], data[1]);
        let (mut x1, mut y1) = (x0, y0);
        for p in data[2..outer_len].chunks_exact(2) {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        e.min = (x0, y0);
        let size = (x1 - x0).max(y1 - y0);
        e.inv_size = if size != 0. { 32767. / size } else { 0. };
    }
    e.earcut_linked(outer, 0);
    e.triangles
}

fn signed_area(data: &[f64], start: usize, end: usize) -> f64 {
    let mut sum = 0.;
    let mut j = end - 2;
    for i in (start..end).step_by(2) {
        sum += (data[j] - data[i]) * (data[i + 1] + data[j + 1]);
        j = i;
    }
    sum
}
fn sign(v: f64) -> i32 {
    if v > 0. {
        1
    } else if v < 0. {
        -1
    } else {
        0
    }
}
#[allow(clippy::too_many_arguments)]
fn point_in_triangle(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, px: f64, py: f64) -> bool {
    (cx - px) * (ay - py) >= (ax - px) * (cy - py)
        && (ax - px) * (by - py) >= (bx - px) * (ay - py)
        && (bx - px) * (cy - py) >= (cx - px) * (by - py)
}

impl Ear {
    fn node(&mut self, i: usize, x: f64, y: f64) -> usize {
        self.n.push(Node { i, x, y, prev: NONE, next: NONE, z: 0, prev_z: NONE, next_z: NONE, steiner: false });
        self.n.len() - 1
    }
    fn insert(&mut self, i: usize, x: f64, y: f64, last: usize) -> usize {
        let p = self.node(i, x, y);
        if last == NONE {
            self.n[p].prev = p;
            self.n[p].next = p;
        } else {
            let next = self.n[last].next;
            self.n[p].next = next;
            self.n[p].prev = last;
            self.n[next].prev = p;
            self.n[last].next = p;
        }
        p
    }
    fn remove(&mut self, p: usize) {
        let Node { prev, next, prev_z, next_z, .. } = self.n[p];
        self.n[next].prev = prev;
        self.n[prev].next = next;
        if prev_z != NONE {
            self.n[prev_z].next_z = next_z;
        }
        if next_z != NONE {
            self.n[next_z].prev_z = prev_z;
        }
    }
    fn linked_list(&mut self, data: &[f64], start: usize, end: usize, clockwise: bool) -> usize {
        if start >= end {
            return NONE;
        }
        let mut last = NONE;
        if clockwise == (signed_area(data, start, end) > 0.) {
            for i in (start..end).step_by(2) {
                last = self.insert(i / 2, data[i], data[i + 1], last);
            }
        } else {
            for i in (start..end).step_by(2).rev() {
                last = self.insert(i / 2, data[i], data[i + 1], last);
            }
        }
        if last != NONE && self.equals(last, self.n[last].next) {
            let next = self.n[last].next;
            self.remove(last);
            last = next;
        }
        last
    }
    fn filter_points(&mut self, start: usize, end: usize) -> usize {
        if start == NONE {
            return start;
        }
        let mut end = if end == NONE { start } else { end };
        let mut p = start;
        loop {
            let mut again = false;
            let Node { prev, next, steiner, .. } = self.n[p];
            if !steiner && (self.equals(p, next) || self.area(prev, p, next) == 0.) {
                self.remove(p);
                end = prev;
                p = prev;
                if p == self.n[p].next {
                    break;
                }
                again = true;
            } else {
                p = next;
            }
            if !again && p == end {
                break;
            }
        }
        end
    }
    fn earcut_linked(&mut self, mut ear: usize, pass: u8) {
        if ear == NONE {
            return;
        }
        if pass == 0 && self.inv_size != 0. {
            self.index_curve(ear);
        }
        let mut stop = ear;
        while self.n[ear].prev != self.n[ear].next {
            let Node { prev, next, .. } = self.n[ear];
            let cut = if self.inv_size != 0. { self.is_ear_hashed(ear) } else { self.is_ear(ear) };
            if cut {
                self.triangles.extend([self.n[prev].i, self.n[ear].i, self.n[next].i]);
                self.remove(ear);
                ear = self.n[next].next;
                stop = ear;
                continue;
            }
            ear = next;
            if ear == stop {
                match pass {
                    0 => {
                        let p = self.filter_points(ear, NONE);
                        self.earcut_linked(p, 1);
                    }
                    1 => {
                        let p = self.filter_points(ear, NONE);
                        let p = self.cure_local_intersections(p);
                        self.earcut_linked(p, 2);
                    }
                    _ => self.split_earcut(ear),
                }
                break;
            }
        }
    }
    /// The box of a candidate ear, or none when its corner is reflex.
    fn corner(&self, ear: usize) -> Option<(usize, usize, [f64; 4])> {
        let Node { prev: a, next: c, .. } = self.n[ear];
        if self.area(a, ear, c) >= 0. {
            return None;
        }
        let (a1, b1, c1) = (&self.n[a], &self.n[ear], &self.n[c]);
        Some((
            a,
            c,
            [
                a1.x.min(b1.x).min(c1.x),
                a1.y.min(b1.y).min(c1.y),
                a1.x.max(b1.x).max(c1.x),
                a1.y.max(b1.y).max(c1.y),
            ],
        ))
    }
    /// A reflex point `p` inside the ear a, ear, c.
    fn blocks(&self, p: usize, a: usize, ear: usize, c: usize, [x0, y0, x1, y1]: [f64; 4]) -> bool {
        let (q, a1, b1, c1) = (&self.n[p], &self.n[a], &self.n[ear], &self.n[c]);
        q.x >= x0
            && q.x <= x1
            && q.y >= y0
            && q.y <= y1
            && !(a1.x == q.x && a1.y == q.y)
            && point_in_triangle(a1.x, a1.y, b1.x, b1.y, c1.x, c1.y, q.x, q.y)
            && self.area(q.prev, p, q.next) >= 0.
    }
    fn is_ear(&self, ear: usize) -> bool {
        let Some((a, c, bounds)) = self.corner(ear) else { return false };
        let mut p = self.n[c].next;
        while p != a {
            if self.blocks(p, a, ear, c, bounds) {
                return false;
            }
            p = self.n[p].next;
        }
        true
    }
    fn is_ear_hashed(&self, ear: usize) -> bool {
        let Some((a, c, bounds)) = self.corner(ear) else { return false };
        let min_z = self.z_order(bounds[0], bounds[1]);
        let max_z = self.z_order(bounds[2], bounds[3]);
        let mut p = self.n[ear].prev_z;
        while p != NONE && self.n[p].z >= min_z {
            if p != a && p != c && self.blocks(p, a, ear, c, bounds) {
                return false;
            }
            p = self.n[p].prev_z;
        }
        let mut p = self.n[ear].next_z;
        while p != NONE && self.n[p].z <= max_z {
            if p != a && p != c && self.blocks(p, a, ear, c, bounds) {
                return false;
            }
            p = self.n[p].next_z;
        }
        true
    }
    fn cure_local_intersections(&mut self, mut start: usize) -> usize {
        let mut p = start;
        loop {
            let a = self.n[p].prev;
            let next = self.n[p].next;
            let b = self.n[next].next;
            if !self.equals(a, b) && self.intersects(a, p, next, b) && self.locally_inside(a, b) && self.locally_inside(b, a) {
                self.triangles.extend([self.n[a].i, self.n[p].i, self.n[b].i]);
                self.remove(p);
                let next = self.n[p].next;
                self.remove(next);
                p = b;
                start = b;
            }
            p = self.n[p].next;
            if p == start {
                break;
            }
        }
        self.filter_points(p, NONE)
    }
    fn split_earcut(&mut self, start: usize) {
        let mut a = start;
        loop {
            let mut b = self.n[self.n[a].next].next;
            while b != self.n[a].prev {
                if self.n[a].i != self.n[b].i && self.is_valid_diagonal(a, b) {
                    let c = self.split_polygon(a, b);
                    let a = self.filter_points(a, self.n[a].next);
                    let c = self.filter_points(c, self.n[c].next);
                    self.earcut_linked(a, 0);
                    self.earcut_linked(c, 0);
                    return;
                }
                b = self.n[b].next;
            }
            a = self.n[a].next;
            if a == start {
                break;
            }
        }
    }
    fn eliminate_holes(&mut self, data: &[f64], holes: &[usize], mut outer: usize) -> usize {
        let mut queue = vec![];
        for (i, hole) in holes.iter().enumerate() {
            let end = holes.get(i + 1).map_or(data.len(), |h| h * 2);
            let list = self.linked_list(data, hole * 2, end, false);
            if list == self.n[list].next {
                self.n[list].steiner = true;
            }
            queue.push(self.leftmost(list));
        }
        let slope = |p: usize| {
            let next = &self.n[self.n[p].next];
            (next.y - self.n[p].y) / (next.x - self.n[p].x)
        };
        crate::js::sort_by(&mut queue, |a, b| {
            let mut result = self.n[*a].x - self.n[*b].x;
            if result == 0. {
                result = self.n[*a].y - self.n[*b].y;
                if result == 0. {
                    result = slope(*a) - slope(*b);
                }
            }
            result
        });
        for hole in queue {
            let bridge = self.find_hole_bridge(hole, outer);
            if bridge != NONE {
                let reverse = self.split_polygon(bridge, hole);
                self.filter_points(reverse, self.n[reverse].next);
                outer = self.filter_points(bridge, self.n[bridge].next);
            }
        }
        outer
    }
    fn find_hole_bridge(&self, hole: usize, outer: usize) -> usize {
        let mut p = outer;
        let Node { x: hx, y: hy, .. } = self.n[hole];
        let mut qx = f64::NEG_INFINITY;
        let mut m = NONE;
        if self.equals(hole, p) {
            return p;
        }
        loop {
            let next = self.n[p].next;
            let (a, b) = (&self.n[p], &self.n[next]);
            if self.equals(hole, next) {
                return next;
            } else if hy <= a.y && hy >= b.y && b.y != a.y {
                let x = a.x + (hy - a.y) * (b.x - a.x) / (b.y - a.y);
                if x <= hx && x > qx {
                    qx = x;
                    m = if a.x < b.x { p } else { next };
                    if x == hx {
                        return m;
                    }
                }
            }
            p = next;
            if p == outer {
                break;
            }
        }
        if m == NONE {
            return NONE;
        }
        let stop = m;
        let Node { x: mx, y: my, .. } = self.n[m];
        let mut tan_min = f64::INFINITY;
        p = m;
        loop {
            let q = &self.n[p];
            if hx >= q.x
                && q.x >= mx
                && hx != q.x
                && point_in_triangle(if hy < my { hx } else { qx }, hy, mx, my, if hy < my { qx } else { hx }, hy, q.x, q.y)
            {
                let tan = (hy - q.y).abs() / (hx - q.x);
                let better = tan < tan_min
                    || tan == tan_min
                        && (q.x > self.n[m].x || q.x == self.n[m].x && self.sector_contains_sector(m, p));
                if self.locally_inside(p, hole) && better {
                    m = p;
                    tan_min = tan;
                }
            }
            p = q.next;
            if p == stop {
                break;
            }
        }
        m
    }
    fn sector_contains_sector(&self, m: usize, p: usize) -> bool {
        self.area(self.n[m].prev, m, self.n[p].prev) < 0. && self.area(self.n[p].next, m, self.n[m].next) < 0.
    }
    fn index_curve(&mut self, start: usize) {
        let mut p = start;
        loop {
            if self.n[p].z == 0 {
                self.n[p].z = self.z_order(self.n[p].x, self.n[p].y);
            }
            self.n[p].prev_z = self.n[p].prev;
            self.n[p].next_z = self.n[p].next;
            p = self.n[p].next;
            if p == start {
                break;
            }
        }
        let tail = self.n[p].prev_z;
        self.n[tail].next_z = NONE;
        self.n[p].prev_z = NONE;
        // The merge sort of the original is stable, so any stable sort
        // links the nodes in the same order.
        let mut order = vec![];
        while p != NONE {
            order.push(p);
            p = self.n[p].next_z;
        }
        order.sort_by_key(|p| self.n[*p].z);
        for (k, p) in order.iter().enumerate() {
            self.n[*p].prev_z = if k == 0 { NONE } else { order[k - 1] };
            self.n[*p].next_z = order.get(k + 1).copied().unwrap_or(NONE);
        }
    }
    fn z_order(&self, x: f64, y: f64) -> i32 {
        let spread = |v: i32| {
            let v = (v | v << 8) & 0x00FF00FF;
            let v = (v | v << 4) & 0x0F0F0F0F;
            let v = (v | v << 2) & 0x33333333;
            (v | v << 1) & 0x55555555
        };
        let x = spread(crate::js::to_int32((x - self.min.0) * self.inv_size));
        let y = spread(crate::js::to_int32((y - self.min.1) * self.inv_size));
        x | y << 1
    }
    fn leftmost(&self, start: usize) -> usize {
        let (mut p, mut best) = (start, start);
        loop {
            let (a, b) = (&self.n[p], &self.n[best]);
            if a.x < b.x || a.x == b.x && a.y < b.y {
                best = p;
            }
            p = a.next;
            if p == start {
                return best;
            }
        }
    }
    fn is_valid_diagonal(&self, a: usize, b: usize) -> bool {
        let (p, q) = (&self.n[a], &self.n[b]);
        self.n[p.next].i != q.i
            && self.n[p.prev].i != q.i
            && !self.intersects_polygon(a, b)
            && (self.locally_inside(a, b)
                && self.locally_inside(b, a)
                && self.middle_inside(a, b)
                && (self.area(p.prev, a, q.prev) != 0. || self.area(a, q.prev, b) != 0.)
                || self.equals(a, b) && self.area(p.prev, a, p.next) > 0. && self.area(q.prev, b, q.next) > 0.)
    }
    fn area(&self, p: usize, q: usize, r: usize) -> f64 {
        let (p, q, r) = (&self.n[p], &self.n[q], &self.n[r]);
        (q.y - p.y) * (r.x - q.x) - (q.x - p.x) * (r.y - q.y)
    }
    fn equals(&self, a: usize, b: usize) -> bool {
        self.n[a].x == self.n[b].x && self.n[a].y == self.n[b].y
    }
    fn intersects(&self, p1: usize, q1: usize, p2: usize, q2: usize) -> bool {
        let o1 = sign(self.area(p1, q1, p2));
        let o2 = sign(self.area(p1, q1, q2));
        let o3 = sign(self.area(p2, q2, p1));
        let o4 = sign(self.area(p2, q2, q1));
        o1 != o2 && o3 != o4
            || o1 == 0 && self.on_segment(p1, p2, q1)
            || o2 == 0 && self.on_segment(p1, q2, q1)
            || o3 == 0 && self.on_segment(p2, p1, q2)
            || o4 == 0 && self.on_segment(p2, q1, q2)
    }
    fn on_segment(&self, p: usize, q: usize, r: usize) -> bool {
        let (p, q, r) = (&self.n[p], &self.n[q], &self.n[r]);
        q.x <= p.x.max(r.x) && q.x >= p.x.min(r.x) && q.y <= p.y.max(r.y) && q.y >= p.y.min(r.y)
    }
    fn intersects_polygon(&self, a: usize, b: usize) -> bool {
        let (ai, bi) = (self.n[a].i, self.n[b].i);
        let mut p = a;
        loop {
            let next = self.n[p].next;
            let (i, j) = (self.n[p].i, self.n[next].i);
            if i != ai && j != ai && i != bi && j != bi && self.intersects(p, next, a, b) {
                return true;
            }
            p = next;
            if p == a {
                return false;
            }
        }
    }
    fn locally_inside(&self, a: usize, b: usize) -> bool {
        let Node { prev, next, .. } = self.n[a];
        if self.area(prev, a, next) < 0. {
            self.area(a, b, next) >= 0. && self.area(a, prev, b) >= 0.
        } else {
            self.area(a, b, prev) < 0. || self.area(a, next, b) < 0.
        }
    }
    fn middle_inside(&self, a: usize, b: usize) -> bool {
        let px = (self.n[a].x + self.n[b].x) / 2.;
        let py = (self.n[a].y + self.n[b].y) / 2.;
        let mut inside = false;
        let mut p = a;
        loop {
            let q = &self.n[p];
            let n = &self.n[q.next];
            if (q.y > py) != (n.y > py) && n.y != q.y && px < (n.x - q.x) * (py - q.y) / (n.y - q.y) + q.x {
                inside = !inside;
            }
            p = q.next;
            if p == a {
                return inside;
            }
        }
    }
    fn split_polygon(&mut self, a: usize, b: usize) -> usize {
        let a2 = self.node(self.n[a].i, self.n[a].x, self.n[a].y);
        let b2 = self.node(self.n[b].i, self.n[b].x, self.n[b].y);
        let an = self.n[a].next;
        let bp = self.n[b].prev;
        self.n[a].next = b;
        self.n[b].prev = a;
        self.n[a2].next = an;
        self.n[an].prev = a2;
        self.n[b2].next = a2;
        self.n[a2].prev = b2;
        self.n[bp].next = b2;
        self.n[b2].prev = bp;
        b2
    }
}
