//! The silver temporary hall opened on 31 October 2026. Dimensions inferred
//! from the sliding doors and cladding courses, not survey measurements.
use super::*;

const WIDTH: f64 = 12.;
const DEPTH: f64 = 22.;
const EAVE: f64 = 7.8;
const RIDGE: f64 = 10.44;
const LINK: f64 = 3.5;
const SKIN: u32 = 0xbbbfc1;
const SEAM: u32 = 0x9b9fa2;
const METAL: u32 = 0x98999a;
const INK: u32 = 0x373638;
const FRAME: u32 = 0x4a4d46;
const TINT: u32 = 0x333e46;
const CLEAR: u32 = 0xb4c9cd;
const TILE: u32 = 0xdcdad4;
const GUIDE: u32 = 0xe2b74e;

type Span = [f64; 2];

/// Viewed from the forecourt, u goes left from the link wall, v into the
/// building from the facade. The covered walk joins at (0, LINK, 0).
struct Hall<'a, 'b>(&'a Site<'b>);

impl Hall<'_, '_> {
    fn point(&self, [u, v, h]: [f64; 3]) -> [f64; 3] {
        [self.0.hall_t + (v - LINK), self.0.hall_x - u, self.0.ground + h]
    }

    fn block(&self, mat: Mat, [a, b]: Span, [c, d]: Span, [l, h]: Span, color: u32) {
        debug_assert!(a < b && c < d && l < h);
        let [t0, x1, y0] = self.point([a, c, l]);
        let [t1, x0, y1] = self.point([b, d, h]);
        self.0.part(mat, t0, t1, x0, x1, y0, y1, color);
    }

    fn sheet(&self, mat: Mat, p: [[f64; 3]; 4], color: u32) {
        self.0.sheet(mat, p.map(|q| self.point(q)), color);
    }

    fn front(&self, mat: Mat, [a, b]: Span, v: f64, [l, h]: Span, color: u32) {
        self.sheet(mat, [[a, v, l], [a, v, h], [b, v, h], [b, v, l]], color);
    }

    fn side(&self, mat: Mat, u: f64, [c, d]: Span, [l, h]: Span, color: u32) {
        let (c, d) = if u > 0. { (d, c) } else { (c, d) };
        self.sheet(mat, [[u, c, l], [u, d, l], [u, d, h], [u, c, h]], color);
    }

    fn floor(&self, [a, b]: Span, [c, d]: Span, h: f64, color: u32) {
        self.sheet(Mat::BASE, [[a, c, h], [a, d, h], [b, d, h], [b, c, h]], color);
    }

    fn rail(&self, a: [f64; 3], b: [f64; 3], w: f64, h: f64, color: u32) {
        self.0.bar(Mat::BASE, self.point(a), self.point(b), w, h, color);
    }

    // Alternate smooth panels and narrower rolled flutes. Split at openings
    // so neither the stripe nor the ribs cross glazing or the entrance.
    fn panel(&self, u: Span, [l, h]: Span) {
        self.block(Mat::BASE, u, [0., 0.16], [l, h], SKIN);
        for i in 0..10 {
            let y = i as f64 * 0.78 + 0.09;
            let base = y.max(l);
            let top = (y + 0.37).min(h);
            if top <= base {
                continue;
            }
            self.front(Mat::BASE, u, -0.009, [base, top], 0xadb1b4);
            if self.0.near {
                for j in 0..6 {
                    let rib = y + 0.013 + j as f64 * 0.061;
                    if rib >= base && rib + 0.017 <= top {
                        self.front(Mat::BASE, u, -0.017, [rib, rib + 0.017], 0x92989c);
                    }
                }
            }
        }
    }

    fn shell(&self) {
        let b = Mat::BASE;
        self.block(b, [0., WIDTH], [0., DEPTH], [-0.35, 0.], 0xbdbbbb);
        self.block(b, [0., WIDTH], [DEPTH - 0.16, DEPTH], [0., EAVE], SKIN);
        self.block(b, [WIDTH - 0.16, WIDTH], [0.16, DEPTH - 0.16], [0., EAVE], SKIN);
        // Full-height opening into the passage, 3.40 m wide under the lintel.
        let door = [LINK - 1.7, LINK + 1.7];
        for run in [[0.16, door[0]], [door[1], DEPTH - 0.16]] {
            self.block(b, [0., 0.16], run, [0., EAVE], SKIN);
        }
        self.block(b, [0., 0.16], door, [3., EAVE], SKIN);
        self.panel([0., 1.17], [0., EAVE]);
        self.panel([1.17, 2.22], [6.86, EAVE]);
        self.panel([2.22, 3.6], [0., EAVE]);
        self.panel([3.6, 8.4], [3.48, 5.55]);
        self.panel([3.6, 4.18], [5.55, 6.86]);
        self.panel([7.82, 8.4], [5.55, 6.86]);
        self.panel([3.6, 8.4], [6.86, EAVE]);
        self.panel([8.4, WIDTH], [0., EAVE]);

        // Gable end caps terminate beneath the cap flashing, avoiding a
        // zero-width quad at the apex. The roof continues over the fascia.
        for (v, a, c) in [(0., 0., 5.95), (DEPTH, WIDTH, 6.05)] {
            self.sheet(
                b,
                [
                    [a, v, EAVE],
                    [c, v, RIDGE - 0.022],
                    [WIDTH - c, v, RIDGE - 0.022],
                    [WIDTH - a, v, EAVE],
                ],
                SKIN,
            );
        }
        for i in 0..3 {
            let y = EAVE + 0.09 + i as f64 * 0.78;
            let a = (y - EAVE) / 0.44;
            let c = a + 0.37 / 0.44;
            self.sheet(
                b,
                [
                    [a, -0.009, y],
                    [c, -0.009, y + 0.37],
                    [WIDTH - c, -0.009, y + 0.37],
                    [WIDTH - a, -0.009, y],
                ],
                0xadb1b4,
            );
        }
        for (a, l, c, h) in [(-0.21, EAVE - 0.0924, 6., RIDGE), (6., RIDGE, WIDTH + 0.21, EAVE - 0.0924)] {
            self.sheet(
                b,
                [[a, -0.18, l], [a, DEPTH + 0.18, l], [c, DEPTH + 0.18, h], [c, -0.18, h]],
                0xa0a6a9,
            );
            for v in [-0.18, DEPTH + 0.18] {
                self.rail([a, v, l], [c, v, h], 0.115, 0.18, SEAM);
            }
        }
        self.block(b, [5.91, 6.09], [-0.24, DEPTH + 0.24], [RIDGE - 0.055, RIDGE + 0.076], 0xaeb4b6);
        for u in [-0.21, WIDTH + 0.21] {
            self.block(b, [u - 0.072, u + 0.072], [-0.2, DEPTH + 0.2], [EAVE - 0.22, EAVE - 0.045], SEAM);
        }
        for (u, bottom) in [(0.11_f64, 0.), (3.84, 4.86), (6., 6.86), (8.16, 4.86), (11.89, 0.)] {
            self.block(
                b,
                [u - 0.062, u + 0.062],
                [-0.06, 0.],
                [bottom, RIDGE - (u - 6.).abs() * 0.44],
                0xc8cccd,
            );
        }

        // Three dark upper panes and a tall pair beside the passage.
        self.block(b, [4.18, 7.82], [0.06, 0.13], [5.55, 6.86], TINT);
        for u in [4.218, 5.4, 6.6, 7.782] {
            self.block(b, [u - 0.038, u + 0.038], [-0.02, 0.06], [5.55, 6.86], FRAME);
        }
        for h in [5.55, 6.805] {
            self.block(b, [4.18, 7.82], [-0.036, -0.02], [h, h + 0.055], FRAME);
        }
        self.front(Mat::GLASS, [1.17, 2.22], 0.077, [0., 6.86], 0x788987);
        for u in [1.205, 1.695, 2.185] {
            self.block(b, [u - 0.035, u + 0.035], [0., 0.15], [0., 6.86], FRAME);
        }
        for i in 0..10 {
            let y = 0.755 * i as f64;
            self.block(b, [1.17, 2.22], [-0.028, 0.], [y, y + 0.065], FRAME);
        }

        // The long side in the construction view has two vertical windows
        // closest to the forecourt, then paired rows of small windows.
        for i in 0..10 {
            let y = i as f64 * 0.78 + 0.09;
            self.side(b, WIDTH + 0.008, [0., DEPTH], [y, y + 0.37], 0xadb1b4);
            let v = if y < 3. { door[1] } else { 0. };
            self.side(b, -0.008, [v, DEPTH], [y, y + 0.37], 0xadb1b4);
        }
        for i in 0..6 {
            let v = 1.9 + 3.52 * i as f64;
            let run = [v - 0.51, v + 0.51];
            let bottom = if i < 2 { 3.65 } else { 5.58 };
            for h in [[1.08, 2.15], [bottom, 6.85]] {
                self.side(b, WIDTH + 0.019, run, h, TINT);
                if self.0.near {
                    for y in h {
                        self.block(b, [WIDTH + 0.009, WIDTH + 0.085], run, [y - 0.044, y + 0.044], SEAM);
                    }
                    self.side(b, WIDTH + 0.026, [v - 0.026, v + 0.026], h, FRAME);
                }
            }
            if self.0.near {
                self.block(b, [11.99, WIDTH + 0.068], [v + 1.58, v + 1.72], [0., EAVE], 0xc8cccd);
            }
        }
    }

    fn porch(&self) {
        let b = Mat::BASE;
        // Stainless projection and dark fascia. The sign face is for the
        // station's lettering pass. The open leaves stack behind sidelights.
        self.block(b, [2.83, 9.17], [-2.10, 0.], [3.48, 4.86], 0xb0adae);
        self.block(b, [2.83, 9.17], [-2.138, -2.10], [3.97, 4.37], 0x454143);
        self.0.label(
            Sign::Entrance,
            [
                [9.17, -2.138, 3.97],
                [2.83, -2.138, 3.97],
                [2.83, -2.138, 4.37],
                [9.17, -2.138, 4.37],
            ]
            .map(|p| self.point(p)),
        );
        for span in [[3.6, 3.95], [8.05, 8.4]] {
            self.block(b, span, [-1.81, -1.53], [0., 3.48], METAL);
            self.block(b, span, [-0.1, 0.16], [0., 3.48], METAL);
            let u = (span[0] + span[1]) / 2.;
            let glass_span = if u < 6. { [-0.1, -1.53] } else { [-1.53, -0.1] };
            self.side(Mat::GLASS, u, glass_span, [0., 3.48], CLEAR);
            if self.0.near {
                self.block(b, [u - 0.029, u + 0.029], [-1.53, -0.1], [2.19, 2.37], METAL);
                self.block(b, [u - 0.031, u + 0.031], [-1.53, -0.1], [0., 0.09], METAL);
            }
        }
        self.block(b, [3.6, 8.4], [-1.81, 0.], [-0.19, 0.], 0xb8b5b3);
        for v in [-1.67, 0.06] {
            self.block(b, [3.95, 8.05], [v - 0.065, v + 0.065], [2.18, 2.39], 0xbfbfc1);
            self.front(Mat::GLASS, [3.95, 8.05], v, [2.39, 3.48], 0x93a6ab);
            for wing in [[3.95, 5.07], [6.93, 8.05]] {
                self.front(Mat::GLASS, wing, v, [0., 2.18], CLEAR);
                self.front(b, wing, v - 0.013, [0.97, 1.18], 0x516944);
                if self.0.near {
                    self.block(b, wing, [v - 0.043, v + 0.043], [0., 0.077], METAL);
                }
            }
            for u in [5.07, 6.93] {
                self.block(b, [u - 0.031, u + 0.031], [v - 0.049, v + 0.049], [0., 2.18], METAL);
                self.block(b, [u - 0.031, u + 0.031], [v - 0.049, v + 0.049], [2.39, 3.48], METAL);
            }
            if self.0.near {
                self.block(b, [5.91, 6.09], [v - 0.087, v - 0.065], [2.22, 2.26], INK);
                for u in [4.87, 7.13] {
                    self.block(b, [u - 0.024, u + 0.024], [v + 0.052, v + 0.095], [0., 2.18], 0xb3b6b5);
                }
            }
        }
        // Forecourt post with a square black exit sign.
        self.block(b, [10.58, 10.74], [-1.64, -1.48], [0., 2.04], 0x494544);
        self.block(b, [10.46, 10.86], [-1.76, -1.36], [2.04, 4.19], 0x393737);
        // Keep the number below the raised yellow cap on the close model.
        self.0.label(
            Sign::ExitNumber,
            [
                [10.86, -1.76, 2.04],
                [10.46, -1.76, 2.04],
                [10.46, -1.76, 3.80],
                [10.86, -1.76, 3.80],
            ]
            .map(|p| self.point(p)),
        );
        self.block(b, [10.4, 10.92], [-1.82, -1.30], [0., 0.10], INK);
        self.block(b, [0.7, 11.3], [-4.6, -1.81], [-0.13, 0.], 0xb9a49b);
        self.floor([5.85, 6.15], [-4.6, 0.], 0.012, GUIDE);
        if !self.0.near {
            return;
        }
        for i in 1..6 {
            let u = 2.83 + i as f64 * 6.34 / 6.;
            for h in [[3.48, 3.97], [4.37, 4.86]] {
                self.front(b, [u - 0.012, u + 0.012], -2.11, h, 0x908e8e);
            }
        }
        for u in [4.57, 7.43] {
            for v in [-1.98, -1.31, -0.47] {
                self.block(Mat::LAMP, [u - 0.067, u + 0.067], [v - 0.067, v + 0.067], [3.46, 3.48], 0xfff6dc);
            }
        }
        self.front(b, [4.91, 7.09], 0.047, [2.41, 2.76], INK);
        self.front(b, [3.63, 3.92], -1.823, [1.29, 1.74], TILE);
        self.front(b, [10.5, 10.82], -1.773, [3.84, 4.15], 0xd2a14c);
        // Blue tactile plan on a tilted metal easel to the left of the door.
        self.block(b, [7.84, 8.56], [-2.53, -2.03], [0., 0.07], TILE);
        self.block(b, [8.045, 8.355], [-2.39, -2.17], [0.07, 1.02], METAL);
        self.rail([7.77, -2.28, 1.01], [8.63, -2.28, 1.01], 0.13, 0.11, SKIN);
        self.sheet(
            b,
            [[7.72, -2.59, 0.92], [7.72, -1.97, 1.17], [8.68, -1.97, 1.17], [8.68, -2.59, 0.92]],
            TILE,
        );
        self.sheet(
            b,
            [[7.76, -2.55, 0.95], [7.76, -2.01, 1.168], [8.64, -2.01, 1.168], [8.64, -2.55, 0.95]],
            0x365d99,
        );
        for i in 0..22 {
            let u = 0.72 + i as f64 * 0.48;
            for j in 0..6 {
                if (i + j) % 2 == 0 {
                    let v = -4.6 + j as f64 * 0.465;
                    self.floor([u, u + 0.48], [v, v + 0.465], 0.006, 0xa97969);
                }
            }
        }
        for v in [-2.08, -0.29] {
            self.floor([5.54, 6.46], [v - 0.14, v + 0.14], 0.017, GUIDE);
        }
    }

    // Looking in from the sliding doors: a recessed passage on the left,
    // three different machines straight ahead, a grey pair of doors at right.
    // The back rooms are screened off; their plan is not known.
    fn lobby(&self) {
        let b = Mat::BASE;
        self.block(b, [0.16, 7.54], [6.84, 7.], [0., EAVE], TILE);
        self.block(b, [9.05, 11.84], [6.84, 7.], [0., EAVE], TILE);
        self.block(b, [7.54, 9.05], [6.84, 7.], [2.28, EAVE], TILE);
        for u in [7.54, 9.05] {
            self.block(b, [u - 0.05, u + 0.05], [7., 8.53], [0., 2.28], 0xc1beba);
        }
        self.block(b, [7.49, 9.1], [7., 8.53], [2.28, 2.38], 0xa7a5a0);
        self.block(b, [7.49, 9.1], [8.53, 8.63], [0., 2.38], 0x77736f);
        self.block(b, [10.27, 10.42], [0.16, 6.84], [0., EAVE], TILE);
        self.block(b, [0.16, 10.27], [0.16, 6.84], [7.19, 7.29], TILE);
        self.front(b, [2.86, 4.35], 6.81, [0., 2.28], 0x989699);
        self.front(b, [3.59, 3.62], 6.798, [0., 2.28], 0x504e50);
        self.floor([5.85, 6.15], [0., 5.69], 0.012, GUIDE);
        self.floor([0., 5.85], [LINK - 0.15, LINK + 0.15], 0.012, GUIDE);
        self.floor([5.4, 6.6], [5.69, 5.99], 0.012, GUIDE);
        self.floor([2.96, 3.26], [3.01, 3.99], 0.016, GUIDE);
        self.floor([5.7, 6.3], [3.2, 3.8], 0.016, GUIDE);
        // Stoneware joints. Stop at the top of the service openings.
        for i in 0..9 {
            let y = 2.38 + i as f64 * 0.54;
            self.front(b, [0.16, 10.27], 6.83, [y, y + 0.012], 0xbfc0bd);
        }
        for i in 0..18 {
            let u = 0.36 + i as f64 * 0.54;
            self.front(b, [u, u + 0.012], 6.827, [2.38, 7.19], 0xbfc0bd);
        }
        // Tile the interior face of the link wall around the clear opening.
        for span in [[0.16, LINK - 1.7], [LINK + 1.7, 6.84]] {
            self.side(b, 0.166, span, [0., 3.], TILE);
        }
        self.side(b, 0.166, [0.16, 6.84], [3., 7.19], TILE);
        for i in 0..13 {
            let h = 0.3 + i as f64 * 0.54;
            if h < 3. {
                for span in [[0.16, LINK - 1.7], [LINK + 1.7, 6.84]] {
                    self.side(b, 0.174, span, [h, h + 0.012], 0xbfc0bd);
                }
            } else {
                self.side(b, 0.174, [0.16, 6.84], [h, h + 0.012], 0xbfc0bd);
            }
        }
        for i in 0..12 {
            let v = 0.52 + i as f64 * 0.54;
            let base = if (LINK - 1.7..LINK + 1.7).contains(&v) { 3. } else { 0. };
            self.side(b, 0.179, [v, v + 0.012], [base, 7.19], 0xbfc0bd);
        }
        self.block(b, [0.16, 0.63], [0.16, 6.84], [4.01, 4.48], 0xd1d0c9);
        for v in [2.01, 4.99] {
            self.side(b, 0.186, [v - 0.31, v + 0.31], [3.91, 6.52], FRAME);
            for c in [v - 0.27, v + 0.025] {
                self.side(b, 0.192, [c, c + 0.245], [3.96, 6.47], 0xabbcc5);
            }
        }
        for span in [[2.74, 4.5], [4.74, 6.51], [7.39, 9.16]] {
            self.block(b, span, [6.69, 6.83], [2.51, 2.76], INK);
            let u = (span[0] + span[1]) / 2.;
            self.block(b, [u - 0.18, u + 0.18], [6.55, 6.84], [3.58, 3.7], METAL);
            self.block(Mat::LAMP, [u - 0.14, u + 0.14], [6.56, 6.73], [3.565, 3.58], 0xfff9ed);
        }
        for (u, w, body, screen) in [
            (6.78, 0.83, 0x343538, 0xc0d8e9),
            (5.64, 0.73, 0xb3a999, 0x576982),
            (4.94, 0.54, 0x9ea4a9, 0x454d5d),
        ] {
            self.block(b, [u - w / 2., u + w / 2.], [6.11, 6.78], [0., 1.78], body);
            self.block(b, [u - w * 0.46, u + w * 0.46], [6.07, 6.11], [0.93, 1.5], INK);
            self.front(Mat::LAMP, [u - w * 0.40, u + w * 0.40], 6.055, [1.01, 1.39], screen);
            self.front(b, [u - w * 0.38, u + w * 0.38], 6.09, [1.6, 1.73], 0x28334c);
            self.block(b, [u - w * 0.41, u + w * 0.41], [6.01, 6.11], [0.76, 0.89], METAL);
            self.front(b, [u - w * 0.2, u + w * 0.2], 6.094, [0.48, 0.61], 0x24262b);
        }
    }

    fn gates(&self) {
        let b = Mat::BASE;
        // Looking along the link: six gaps, wider accessible lane by the
        // full-height window. The tactile line passes between the middle pair.
        for (i, v) in [0.53, 1.55, 2.33, 3.11, 3.89, 4.67, 5.45].into_iter().enumerate() {
            let span = [v - 0.11, v + 0.11];
            self.block(b, [1.33, 2.65], span, [0.05, 0.93], METAL);
            self.block(b, [1.39, 2.59], [v - 0.09, v + 0.09], [0., 0.05], INK);
            self.block(b, [1.3, 2.68], [v - 0.104, v + 0.104], [0.93, 0.992], 0xbabbbd);
            self.side(b, 2.66, [v - 0.068, v + 0.068], [0.32, 0.71], 0x2b2c30);
            for u in [1.55, 2.43] {
                self.block(b, [u - 0.123, u + 0.123], [v - 0.082, v + 0.082], [0.992, 1.048], 0x494957);
                self.floor([u - 0.093, u + 0.093], [v - 0.064, v + 0.064], 1.052, 0x555795);
            }
            if i > 0 {
                self.block(b, [1.68, 2.30], [v - 0.137, v - 0.11], [0.32, 0.83], 0x303031);
                self.block(b, [1.75, 2.23], [v - 0.154, v - 0.137], [0.39, 0.76], 0xa42436);
            }
        }
        self.block(b, [1.3, 2.68], [0.25, 0.42], [0., 1.02], 0x81902e);
        self.side(b, 2.691, [0.26, 0.41], [0.28, 0.94], INK);
        for u in [1.43, 2.54] {
            self.rail([u, 0.53, 0.99], [u, 0.53, 1.21], 0.032, 0.032, FRAME);
        }
        self.rail([1.43, 0.53, 1.21], [2.54, 0.53, 1.21], 0.035, 0.035, FRAME);
        // Independent display post between gate cabinets, above the paths.
        self.rail([2.14, 4.43, 0.], [2.14, 4.43, 3.65], 0., 0.14, 0x25262a);
        self.rail([2.14, 4.43, 3.2], [2.14, 2.97, 3.2], 0.09, 0.09, INK);
        self.rail([2.14, 4.43, 3.51], [2.14, 3.10, 3.2], 0.048, 0.048, INK);
        for v in [3.24, 3.8] {
            self.block(b, [2.11, 2.17], [v - 0.032, v + 0.032], [3., 3.2], INK);
        }
        self.block(b, [2.055, 2.225], [3., 4.04], [2.33, 3.], 0x1c2026);
        self.side(b, 2.231, [3.052, 3.988], [2.386, 2.944], 0x24354c);
        self.side(b, 2.238, [3.052, 3.988], [2.86, 2.944], 0x375881);
        self.0.label(
            Sign::Monitor,
            [
                [2.231, 3.988, 2.386],
                [2.231, 3.052, 2.386],
                [2.231, 3.052, 2.944],
                [2.231, 3.988, 2.944],
            ]
            .map(|p| self.point(p)),
        );
        // The boarding header is separate from the electronic display.
        self.block(b, [0.16, 0.37], [1.65, 5.35], [2.34, 3.35], METAL);
        self.block(b, [0.37, 0.42], [1.66, 5.34], [2.44, 2.76], INK);
        self.0.label(
            Sign::Boarding,
            [[0.42, 5.34, 2.44], [0.42, 1.66, 2.44], [0.42, 1.66, 2.76], [0.42, 5.34, 2.76]].map(|p| self.point(p)),
        );
        for v in [1.75, 5.25] {
            self.block(b, [0.16, 0.34], [v - 0.05, v + 0.05], [0., 2.34], METAL);
            self.block(Mat::LAMP, [0.16, 0.43], [v - 0.16, v + 0.16], [3.66, 3.78], 0xfff9ef);
        }
    }
}

pub(super) fn draw(s: &Site<'_>) {
    let hall = Hall(s);
    hall.shell();
    hall.porch();
    if s.near {
        hall.lobby();
        hall.gates();
    }
}
