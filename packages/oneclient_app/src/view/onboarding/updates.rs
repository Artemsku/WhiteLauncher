use crate::i18n::t;
use freya::prelude::*;
use freya::router::RouterContext;


use crate::components::IconType;
use crate::hooks::{use_dispatch, use_onboarding_selection};
use crate::routes::Route;
use crate::view::onboarding::{
    onboarding_default_nav, onboarding_illustration, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingUpdates;

impl Component for OnboardingUpdates {
    fn render(&self) -> impl IntoElement {
        let mut choice = use_onboarding_selection().automatic_updates;

        let dispatch = use_dispatch();
        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(20.)
            .child(step_heading(
                t("fork.updates.title"),
                t("fork.updates.description"),
            ))
            .into_element();
        onboarding_page(
            onboarding_illustration(IconType::DownloadCloud02),
            content,
            onboarding_default_nav(Some(Route::OnboardingPreferences {}), move |()| {
                let automatic = choice.read().unwrap_or(true);
                choice.set(Some(automatic));
                dispatch.edit_settings(|settings| settings.auto_update = automatic);
                let _ = RouterContext::get().replace(Route::OnboardingSummary {});
            }),
        )
    }
}
