//! Subtitles: the station while it has no voice, and the control room.
use super::*;
use crate::{
    core::{Span, widget::AMBER},
    touch::{orders, trip::Talk},
};

impl Desk<'_, '_> {
    /// What the control room can be asked, with the digit for each, below the
    /// buttons at the upper edge.
    pub(super) fn topics(&mut self) {
        let Some((reports, talk)) = self.talk.zip(self.t.talk.as_ref()) else { return };
        let mut rows: Vec<_> = talk.page(reports).enumerate().map(|(i, t)| (Act::Topic(t.id), i + 1, &*t.label, !talk.busy)).collect();
        if talk.turns(reports) {
            rows.push((Act::TopicPage, 0, Talk::turn(reports), true));
        }
        let panel = Style { column: true, align: Align::Auto, z: 40, min: [Px(178.), Auto], size: [Length::MaxContent, Auto], ..PANEL.pad(all(5.)).gaps(1.).margin(6., 0., 0., 0.) };
        let at = self.ui.tree.enter(panel.absolute_at([Part(1.), Px(0.), Auto, Auto]));
        for (act, digit, label, on) in rows {
            let h = self.ui.over(act);
            let ink = if act == Act::TopicPage { css("#8fd0ff") } else { PAPER };
            let style = Style { opacity: if on { 1. } else { 0.44 }, ..ROW.gaps(9.).height(27.).pad(sides(0., 8.)).round(8.).fill(Color::CLEAR.mix(css("#ffffff16"), h)) };
            self.ui.control(act, on, style, |ui| {
                // The digits end at 9.
                let digit = if digit < 10 { digit.to_string() } else { String::new() };
                ui.text(Style { text_align: Align::Center, ..BLOCK.width(10.).fixed().text(Type::new(12., 700., css("#96a5b6")).tabular()) }, &digit);
                ui.text(BLOCK.text(Type::new(13., 560., ink)).nowrap(), label);
            });
        }
        self.ui.tree.leave(at);
    }

    /// `show.bare`: the buttons are those of `touch`, which has its own one to
    /// answer and its branches below the next stop. Returns the column and
    /// whether it begins below these.
    pub(super) fn subtitles(&mut self, show: &Show) -> Option<(usize, bool)> {
        let (small, insets, message) = (show.bare, show.insets, show.message);
        let call = orders::call(self.t, self.s.rate);
        // Also without the words the driver has to answer.
        let answer = call.as_ref().is_some_and(|c| c.open) && !small;
        // Passengers hear the radio in the cab alone.
        let heard = self.t.mode == Mode::Drive || self.s.view == View::Cab;
        let call = call.filter(|_| heard && !show.mute_radio);
        let caption = if show.sample && self.s.caption.is_empty() { "자막이 이 높이에 나옵니다." } else { &self.s.caption };
        if call.is_none() && caption.is_empty() && !answer {
            return None;
        }
        let Window { width, height, .. } = self.w;
        let size = (0.012 * width).clamp(12., 16.);
        let t = Type::new(size, 400., PAPER).line(1.5);
        // In a low window the panel to drive with reaches up beside them.
        let beside = if self.w.flat() && !small { 2. * (self.w.console().0 + self.w.pad() + 6.) } else { 0. };
        // On a short upright phone there is no room between the branches and
        // the lever, only beside the lever.
        let rows = insets[0].max(6.) + 120. + 50. * self.s.branches.len() as f32;
        let lever = show.lever.filter(|_| small && self.t.mode == Mode::Drive);
        // The station and the control room at once take twice the room.
        let tall = if call.is_some() && !caption.is_empty() { 270. } else { 120. };
        let reached = lever.filter(|l| rows + tall > l.y);
        let narrow = height >= width && width < 700. && reached.is_some();
        let beam = lever.map_or(0., |l| l.w) + 6.;
        // With the doors open their button is 190 above the edge. If both do
        // not fit there, the driver sees what has to be answered.
        let caption = if narrow && call.is_some() && rows + 200. > height - insets[2] - 190. { "" } else { caption };
        let [left, right] = match (narrow, self.s.lefty) {
            (false, _) => [0.; 2],
            (true, true) => [insets[3].max(10.) + beam, insets[1]],
            (true, false) => [insets[3], insets[1].max(10.) + beam],
        };
        let widest = match reached {
            _ if narrow => width - left - right - 16.,
            // In the middle, as wide as the lever leaves it.
            Some(l) => (0.78 * width).min(width - 2. * (width - l.x).min(l.right()) - 16.),
            None => 0.78 * width,
        };
        let style = Style {
            size: [Length::MaxContent, Auto],
            max: [Px(widest.min(40. * size).min(width - beside)), Auto],
            text_align: Align::Center,
            wrap: Wrap::WordsAnywhere,
            ..PANEL.pad(sides(8., 14.)).text(t)
        };
        let mut top = (0.15 * height).clamp(98., 132.);
        let low = width > height && height <= 500.;
        let mut below = false;
        if call.is_some() && small {
            // A low screen has room above the branches, a high one below them.
            if low {
                top = insets[0].max(6.) + 56.;
            } else if !self.s.branches.is_empty() {
                below = true;
                let tablet = width.min(height) >= 600.;
                top = top.max(insets[0].max(6.) + if tablet { 128. } else { 112. } + 50. * self.s.branches.len() as f32 + 8.);
            }
        }
        if message > 0. {
            top = top.max(message + 6.);
        }
        let z = if show.sample { 105 } else { 0 };
        let column = Style { align: Align::Center, z, ..COLUMN.gaps(6.) };
        let at = self.ui.tree.enter(column.absolute_at([Px(top), Px(right), Auto, Px(left)]));
        if !caption.is_empty() {
            self.ui.text(style, caption);
        }
        if let Some(call) = &call {
            let who = t.weight(700.).color(css("#8fd0ff"));
            self.ui.rich(style, &[Span(call.who, who), Span("  ", t), Span(call.text, t)]);
        }
        if answer {
            let back = AMBER.mix(css("#ffcd76"), self.ui.over(Act::Answer));
            let button = MIDDLE.height(34.).gaps(8.).pad(sides(0., 14.)).round(9.).fill(back);
            let ink = css("#201807");
            self.ui.control(Act::Answer, true, button, |ui| {
                ui.text(BLOCK.text(Type::new(13., 700., ink)).nowrap(), "복창");
                let plate = KEY.height(20.).text(KEY.text.size(11.).color(ink)).line(1., ink);
                key(ui, plate, "Enter");
            });
        }
        self.ui.tree.leave(at);
        Some((at, below))
    }
}
