//! Short messages on top of the image.

use std::time::{Duration, Instant};

use eframe::egui::{
    Align2, Area, Button, Context, Frame, Id, Label, Order, Rect, RichText, Ui, vec2,
};
use egui_phosphor::regular as icons;

use wordportrait_core::Error;

use crate::{buttons::name_button, renderer::too_large, theme::success_color};

/// How long good news stays. Problems stay until they are dismissed.
const DISPLAY_TIME: Duration = Duration::from_secs(6);

const WIDTH: f32 = 340.0;

/// A message about something that has ended.
pub struct Notice {
    text: String,
    is_problem: bool,
    since: Instant,
}

impl Notice {
    /// Something worked.
    pub fn success(text: String) -> Self {
        Self { text, is_problem: false, since: Instant::now() }
    }

    /// Something went wrong.
    pub fn error(error: &anyhow::Error) -> Self {
        Self::warning(match error.downcast_ref() {
            Some(&Error::ImageTooLarge { actual, limit }) => {
                format!("{} Then open it again.", too_large(actual, limit))
            }
            _ => format!("{error:#}"),
        })
    }

    /// Something worked, but not as well as it should.
    pub fn warning(text: String) -> Self {
        Self { text, is_problem: true, since: Instant::now() }
    }

    /// Draws the notice into the corner of `canvas` and clears it when it is over.
    pub fn show(slot: &mut Option<Self>, context: &Context, canvas: Rect) {
        let Some(notice) = slot else {
            return;
        };

        let mut is_over = false;
        if !notice.is_problem {
            let left = DISPLAY_TIME.saturating_sub(notice.since.elapsed());
            is_over = left.is_zero();
            context.request_repaint_after(left);
        }

        Area::new(Id::unique("notice"))
            .order(Order::Foreground)
            .pivot(Align2::RIGHT_BOTTOM)
            .fixed_pos(canvas.right_bottom() - vec2(16.0, 16.0))
            .show(context, |ui| {
                Frame::popup(ui.style())
                    .inner_margin(12.0)
                    .show(ui, |ui| is_over |= notice.show_content(ui));
            });

        if is_over {
            *slot = None;
        }
    }

    /// Returns whether the notice was dismissed.
    fn show_content(&self, ui: &mut Ui) -> bool {
        let (icon, color) = if self.is_problem {
            (icons::WARNING_CIRCLE, ui.visuals().error_fg_color)
        } else {
            (icons::CHECK_CIRCLE, success_color(ui.visuals()))
        };

        ui.set_max_width(WIDTH);
        ui.horizontal_top(|ui| {
            ui.label(RichText::new(icon).color(color).size(18.0));
            ui.scope(|ui| {
                ui.set_max_width(WIDTH - 80.0);
                ui.add(Label::new(&self.text).wrap());
            });
            let close = ui.add(Button::new(icons::X).frame(false));
            name_button(&close, "Dismiss");
            close.clicked()
        })
        .inner
    }
}
