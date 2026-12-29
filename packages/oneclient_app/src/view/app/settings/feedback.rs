use freya::prelude::*;

use crate::components::{Button, TextInput};
use crate::layout::{SettingsShell, SettingsTab};
use crate::theme::{colors, text_size};

#[derive(PartialEq)]
pub struct SettingsFeedback;

impl Component for SettingsFeedback {
    fn render(&self) -> impl IntoElement {
        SettingsShell::new(SettingsTab::Feedback, "Feedback")
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(4.)
                    .padding(Gaps::new(0., 0., 8., 0.))
                    .child(
                        label()
                            .text(crate::i18n::t("white.ui.help_us_improve_whitelauncher"))
                            .font_size(text_size(16.))
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(colors::fg_primary()),
                    )
                    .child(
                        label()
                            .text(crate::i18n::t("white.ui.tell_us_what_s_working_what_isn_t_and_what_you_d_lik"))
                            .font_size(text_size(12.))
                            .color(colors::fg_primary()),
                    ),
            )
            .child(feedback_box())
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .main_align(Alignment::End)
                    .padding(Gaps::new(12., 0., 0., 0.))
                    .child(
                        Button::new().primary().text(crate::i18n::t("white.ui.send_feedback")),
                    ),
            )
            .into_element()
    }
}

fn feedback_box() -> impl IntoElement {
    let feedback = use_state(String::new);

    TextInput::new(feedback)
        .width(Size::fill())
        .placeholder(crate::i18n::t("white.ui.write_your_feedback_here"))
        .height(Size::px(160.))
}
