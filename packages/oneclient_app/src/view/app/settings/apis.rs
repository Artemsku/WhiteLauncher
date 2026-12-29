use freya::prelude::*;

use super::settings_page;
use crate::Route;
use crate::components::{IconType, TextInput};
use crate::hooks::{use_dispatch, use_settings_snapshot};
use crate::i18n::t;
use crate::layout::SearchItem;
use crate::view::app::settings::{resettable, section_header, settings_row};

fn normalize(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[derive(PartialEq)]
pub struct SettingsApis;

impl Component for SettingsApis {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings_snapshot().settings;
        let dispatch = use_dispatch();

        let modrinth_key = use_state({
            let v = settings.modrinth_api_key.clone().unwrap_or_default();
            move || v
        });
        let curseforge_key = use_state({
            let v = settings.curseforge_api_key.clone().unwrap_or_default();
            move || v
        });
        let custom_api_endpoint = use_state({
            let v = settings.custom_api_endpoint.clone().unwrap_or_default();
            move || v
        });
        let custom_meta_url_base = use_state({
            let v = settings.custom_meta_url_base.clone().unwrap_or_default();
            move || v
        });
        let custom_plus_endpoint = use_state({
            let v = settings.custom_plus_endpoint.clone().unwrap_or_default();
            move || v
        });

        let auto = use_state(|| settings.white_auto_logs);
        let white_log_url = use_state(|| settings.white_log_url.clone());
        let white_assets = use_state(|| settings.white_assets.clone());
        let white_fml = use_state(|| settings.white_fml.clone());
        let white_agent = use_state(|| settings.white_agent.clone());
        let mut first = use_state(|| true);
        use_side_effect(move || {
            let modrinth = modrinth_key.read().clone();
            let curseforge = curseforge_key.read().clone();
            let endpoint = custom_api_endpoint.read().clone();
            let meta_url_base = custom_meta_url_base.read().clone();
            let plus_endpoint = custom_plus_endpoint.read().clone();
            let enabled = *auto.read();
            let white_log_url = white_log_url.read();
            let white_assets = white_assets.read();
            let white_fml = white_fml.read();
            let white_agent = white_agent.read();
            if *first.peek() {
                first.set(false);
                return;
            }
            dispatch.edit_settings(|settings| {
                settings.white_auto_logs = enabled;
                settings.white_log_url.clone_from(&*white_log_url);
                settings.white_assets.clone_from(&*white_assets);
                settings.white_fml.clone_from(&*white_fml);
                settings.white_agent.clone_from(&*white_agent);
                settings.modrinth_api_key = normalize(&modrinth);
                settings.curseforge_api_key = normalize(&curseforge);
                settings.custom_api_endpoint = normalize(&endpoint);
                settings.custom_meta_url_base = normalize(&meta_url_base);
                settings.custom_plus_endpoint = normalize(&plus_endpoint);
            });
        });

        settings_page()
            .child(section_header(t("oneclient.layout.settings.tab.apis")))
            .child(settings_row(
                IconType::Globe01,
                t("white.auto"),
                t("white.auto.help"),
                crate::components::toggle(auto),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("white.white_log_url"),
                t("white.white_log_url.help"),
                resettable(
                    TextInput::new(white_log_url)
                        .width(Size::px(280.))
                        .placeholder("https://api.mclo.gs"),
                    white_log_url,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("white.white_assets"),
                t("white.white_assets.help"),
                resettable(
                    TextInput::new(white_assets)
                        .width(Size::px(280.))
                        .placeholder("https://resources.download.minecraft.net"),
                    white_assets,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("white.white_fml"),
                t("white.white_fml.help"),
                resettable(
                    TextInput::new(white_fml)
                        .width(Size::px(280.))
                        .placeholder("https://files.prismlauncher.org/fmllibs"),
                    white_fml,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("white.white_agent"),
                t("white.white_agent.help"),
                resettable(
                    TextInput::new(white_agent)
                        .width(Size::px(280.))
                        .placeholder("WhiteLauncher/$LAUNCHER_VER"),
                    white_agent,
                    String::new(),
                ),
            ))
            .child(section_header(t(
                "oneclient.settings.apis.section.providers",
            )))
            .child(settings_row(
                IconType::Key01,
                "Modrinth",
                t("oneclient.settings.apis.modrinth_key.description"),
                resettable(
                    TextInput::new(modrinth_key)
                        .placeholder(t("oneclient.common.optional"))
                        .width(Size::px(220.)),
                    modrinth_key,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Key01,
                "CurseForge",
                t("oneclient.settings.apis.curseforge_key.description"),
                resettable(
                    TextInput::new(curseforge_key)
                        .placeholder(t("oneclient.common.default"))
                        .width(Size::px(220.)),
                    curseforge_key,
                    String::new(),
                ),
            ))
            .child(section_header(t(
                "oneclient.settings.apis.section.advanced",
            )))
            .child(settings_row(
                IconType::Globe01,
                t("oneclient.settings.apis.custom_endpoint.title"),
                t("oneclient.settings.apis.custom_endpoint.description"),
                resettable(
                    TextInput::new(custom_api_endpoint)
                        .placeholder(t("oneclient.common.default"))
                        .width(Size::px(220.)),
                    custom_api_endpoint,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("oneclient.settings.apis.meta_url_base.title"),
                t("oneclient.settings.apis.meta_url_base.description"),
                resettable(
                    TextInput::new(custom_meta_url_base)
                        .placeholder(t("oneclient.common.default"))
                        .width(Size::px(220.)),
                    custom_meta_url_base,
                    String::new(),
                ),
            ))
            .child(settings_row(
                IconType::Globe01,
                t("oneclient.settings.apis.custom_plus_endpoint.title"),
                t("oneclient.settings.apis.custom_plus_endpoint.description"),
                resettable(
                    TextInput::new(custom_plus_endpoint)
                        .placeholder(t("oneclient.common.default"))
                        .width(Size::px(220.)),
                    custom_plus_endpoint,
                    String::new(),
                ),
            ))
            .into_element()
    }
}

inventory::submit! {
    SearchItem {
        id: "apis.modrinth_key",
        icon: IconType::Key01,
        title: "oneclient.layout.search.apis.modrinth_key.title",
        description: "oneclient.settings.apis.modrinth_key.description",
        keywords: &["modrinth", "token", "api key", "pat"],
        route: Route::SettingsApis {},
    }
}

inventory::submit! {
    SearchItem {
        id: "apis.curseforge_key",
        icon: IconType::Key01,
        title: "oneclient.layout.search.apis.curseforge_key.title",
        description: "oneclient.settings.apis.curseforge_key.description",
        keywords: &["curseforge", "api key"],
        route: Route::SettingsApis {},
    }
}

inventory::submit! {
    SearchItem {
        id: "apis.custom_endpoint",
        icon: IconType::Globe01,
        title: "oneclient.settings.apis.custom_endpoint.title",
        description: "oneclient.settings.apis.custom_endpoint.description",
        keywords: &["endpoint", "api", "backend", "url"],
        route: Route::SettingsApis {},
    }
}

inventory::submit! {
    SearchItem {
        id: "apis.custom_plus_endpoint",
        icon: IconType::Globe01,
        title: "oneclient.settings.apis.custom_plus_endpoint.title",
        description: "oneclient.settings.apis.custom_plus_endpoint.description",
        keywords: &["endpoint", "poly+", "plus", "chat", "staging", "url"],
        route: Route::SettingsApis {},
    }
}

inventory::submit! {
    SearchItem {
        id: "apis.meta_url_base",
        icon: IconType::Globe01,
        title: "oneclient.settings.apis.meta_url_base.title",
        description: "oneclient.settings.apis.meta_url_base.description",
        keywords: &["meta", "metadata", "url", "mirror", "versions"],
        route: Route::SettingsApis {},
    }
}
