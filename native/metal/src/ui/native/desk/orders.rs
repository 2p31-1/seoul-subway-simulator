//! Subtitles: the station while it has no voice, and the control room.
use super::*;
use crate::{
    core::{Span, widget::AMBER},
    touch::orders,
};

impl Desk<'_, '_> {
    /// `show.bare`: the buttons are those of `touch`, which has its own one to
    /// answer and its branches below the next stop. Returns the column.
    pub(super) fn subtitles(&mut self, show: &Show) -> Option<usize> {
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
        let style = Style {
            size: [Length::MaxContent, Auto],
            max: [Px((0.78 * width).min(40. * size)), Auto],
            text_align: Align::Center,
            wrap: Wrap::WordsAnywhere,
            ..PANEL.pad(sides(8., 14.)).text(t)
        };
        let mut top = (0.15 * height).clamp(98., 132.);
        let low = width > height && height <= 500.;
        if call.is_some() && small {
            // A low screen has room above the branches, a high one below them.
            if low {
                top = insets[0].max(6.) + 56.;
            } else if !self.s.branches.is_empty() {
                let tablet = width.min(height) >= 600.;
                top = top.max(insets[0].max(6.) + if tablet { 128. } else { 112. } + 50. * self.s.branches.len() as f32 + 8.);
            }
        }
        if message > 0. {
            top = top.max(message + 6.);
        }
        let z = if show.sample { 105 } else { 0 };
        let column = Style { align: Align::Center, z, ..COLUMN.gaps(6.) };
        let at = self.ui.tree.enter(column.absolute_at([Px(top), Px(0.), Auto, Px(0.)]));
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
        Some(at)
    }
}
