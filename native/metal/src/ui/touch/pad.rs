//! Where the buttons to walk and to fly are, and how large they can be: the
//! directions as a pad under one thumb, and what jumps or climbs alone under
//! the other.
use super::{
    draw::Area,
    frame::{Fly, Screen},
    lever::Lever,
};

/// Side of a button at 100%.
const CELL: f32 = 52.;
/// A finger does not meet smaller ones for sure. Only a player who chooses
/// less gets less.
const LEAST: f32 = 44.;
pub const SMALLEST: f32 = 0.8;
pub const LARGEST: f32 = 2.;
/// What the words and buttons need between the two.
const MIDDLE: f32 = 150.;

/// The room for the pad.
pub(super) struct Space {
    /// Edges beside the lever.
    pub x0: f32,
    pub x1: f32,
    /// Lower edges of the pad and of the buttons which stand alone.
    pub bottom: f32,
    pub base: f32,
    /// Nothing goes above this.
    pub ceiling: f32,
    pub lefty: bool,
    /// The words stand beside the pad and not above it.
    pub beside: bool,
    /// Width of the words on the pad.
    pub words: f32,
}
/// Numbers of the columns and the rows, and the height of what stands on
/// them.
#[derive(Clone, Copy)]
pub(super) struct Form {
    pub columns: usize,
    pub rows: usize,
    pub head: f32,
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pad {
    pub cell: f32,
    /// With its head.
    pub area: Area,
    /// From below.
    pub alone: Vec<Area>,
}
impl Pad {
    /// Side of a button which stands alone.
    fn side(cell: f32) -> f32 {
        (cell * 52. / 44.).round()
    }
}
impl Space {
    pub fn new(s: &Screen, [x0, x1]: [f32; 2], bottom: f32, free: f32, branches: usize, lefty: bool) -> Self {
        let ceiling = if s.short() {
            free
        } else {
            // The branches, and the words above the pad.
            let words = if s.landscape() || s.tablet() { 0. } else { 100. };
            (s.insets[0].max(6.) + 128. + 50. * branches as f32).max(free) + words
        };
        let base = s.height - s.insets[2].max(8.);
        Self { x0, x1, bottom, base, ceiling, lefty, beside: s.landscape() || s.tablet(), words: 0. }
    }
    fn place(&self, cell: f32, form: Form, alone: usize) -> Pad {
        let (w, h) = (self.words.max(form.columns as f32 * cell), form.head + form.rows as f32 * cell);
        let x = if self.lefty { self.x1 - w } else { self.x0 };
        let side = Pad::side(cell);
        let far = if self.lefty { self.x0 } else { self.x1 - side };
        let alone = (0..alone).map(|i| Area::new(far, self.base - side - i as f32 * (side + 8.), side, side));
        Pad { cell, area: Area::new(x, self.bottom - h, w, h), alone: alone.collect() }
    }
    fn holds(&self, pad: &Pad, taken: &[Area]) -> bool {
        let across = self.x1 - self.x0;
        let side = pad.alone.first().map_or(0., |a| a.w);
        let middle = across - 170_f32.max(pad.area.w + 12.) - side - 18.;
        let own = |a: &Area| a.y >= self.ceiling && !taken.iter().any(|t| t.meets(*a));
        pad.area.w <= across
            && (!self.beside || middle >= MIDDLE)
            && own(&pad.area)
            && pad.alone.iter().all(|a| own(a) && !a.meets(pad.area.grow(6., 0.)))
    }
    /// The first form with the size which was chosen, or the one that comes
    /// closest to it.
    pub fn fit(&self, size: f32, forms: &[Form], alone: usize, taken: &[Area]) -> (usize, Pad) {
        let wanted = (CELL * size.clamp(SMALLEST, LARGEST)).round();
        let least = LEAST.min(wanted);
        let mut cell = wanted;
        while cell > least {
            for (i, form) in forms.iter().enumerate() {
                let pad = self.place(cell, *form, alone);
                if self.holds(&pad, taken) {
                    return (i, pad);
                }
            }
            cell -= 1.;
        }
        let pads = || forms.iter().map(|form| self.place(least, *form, alone));
        let i = pads().position(|pad| self.holds(&pad, taken)).unwrap_or(forms.len() - 1);
        (i, self.place(least, forms[i], alone))
    }
}

/// How large the buttons to walk would be, for the settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub buttons: Vec<(Fly, Area)>,
    /// The screen has no room for the size which was chosen.
    pub cut: bool,
}
impl Sample {
    pub fn new(s: &Screen, lefty: bool) -> Self {
        let ([left, right], beam) = (s.sides(), Lever::new(s, lefty).area.w);
        let [x0, x1] = if lefty { [left + beam + 12., s.width - right] } else { [left, s.width - right - beam - 4.] };
        // Above the row of the sheets and the speed.
        let above = 50. + if s.tablet() { 76. } else { 60. };
        let mut space = Space::new(s, [x0, x1], 0., s.insets[0].max(6.) + 76., 0, lefty);
        space.bottom = space.base - above;
        use Fly::*;
        let forms = [vec![Some(Run), Some(Forward), None, Some(Left), Some(Crouch), Some(Right), None, Some(Back)], vec![Some(Run), Some(Forward), Some(Crouch), None, Some(Left), Some(Back), Some(Right)]];
        let sizes = [(3, 3), (4, 2)].map(|(columns, rows)| Form { columns, rows, head: 0. });
        let from = usize::from(s.height <= 380.);
        let (i, pad) = space.fit(s.pad, &sizes[from..], 1, &[]);
        let columns = sizes[from + i].columns;
        let at = |n: usize| Area::new(pad.area.x + (n % columns) as f32 * pad.cell, pad.area.y + (n / columns) as f32 * pad.cell, pad.cell, pad.cell);
        let cells = forms[from + i].iter().enumerate().filter_map(|(n, m)| Some(((*m)?, at(n))));
        let buttons = cells.chain([(Up, pad.alone[0])]).collect();
        Self { buttons, cut: pad.cell < (CELL * s.pad).round() }
    }
}
