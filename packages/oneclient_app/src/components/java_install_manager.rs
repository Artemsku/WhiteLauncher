use freya::prelude::*;
use oneclient_java::{AvailableJava, JavaVendor};

use crate::components::{Button, Dropdown, Icon, IconType, OverlayPopup, ScrollArea};
use crate::hooks::{java_runtimes, provider_versions, use_java_runtimes, use_provider_versions};
use crate::i18n::{t, tf};
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

fn providers() -> Vec<(JavaVendor, &'static str)> {
    let default = oneclient_java::vendors::default_vendor();
    let mut providers = vec![
        (
            JavaVendor::Microsoft,
            t("oneclient.components.java_install_manager.microsoft"),
        ),
        (
            JavaVendor::GraalVm,
            t("oneclient.components.java_install_manager.graalvm"),
        ),
        (JavaVendor::Zulu, "Azul Zulu"),
        (JavaVendor::Adoptium, "Adoptium · Eclipse Temurin"),
        (JavaVendor::Corretto, "Amazon Corretto"),
        (JavaVendor::Liberica, "BellSoft Liberica"),
        (JavaVendor::Mojang, "Mojang"),
    ];
    providers.sort_by_key(|(vendor, _)| *vendor != default);
    providers
}

/// Installs the exact package shown in the selected row.
#[derive(PartialEq)]
pub struct JavaInstallManager {
    suggested: Option<u32>,
    on_install: Option<EventHandler<AvailableJava>>,
    on_close: Option<EventHandler<()>>,
}

impl Default for JavaInstallManager {
    fn default() -> Self {
        Self::new()
    }
}

impl JavaInstallManager {
    pub fn new() -> Self {
        Self {
            suggested: None,
            on_install: None,
            on_close: None,
        }
    }

    pub fn suggested(mut self, major: Option<u32>) -> Self {
        self.suggested = major;
        self
    }

    pub fn on_install(mut self, handler: impl Into<EventHandler<AvailableJava>>) -> Self {
        self.on_install = Some(handler.into());
        self
    }

    pub fn on_close(mut self, handler: impl Into<EventHandler<()>>) -> Self {
        self.on_close = Some(handler.into());
        self
    }
}

impl Component for JavaInstallManager {
    fn render(&self) -> impl IntoElement {
        let providers = providers();
        let mut selected = use_state(|| 0usize);
        let mut filter = use_state(|| None::<u32>);
        let suggested = self.suggested;

        let idx = (*selected.read()).min(providers.len() - 1);
        let (vendor, _) = providers[idx].clone();

        let versions_query = use_provider_versions(vendor.clone());
        let (mut versions, loading) = provider_versions(&versions_query);
        let runtimes_query = use_java_runtimes();
        let runtimes = java_runtimes(&runtimes_query);

        let mut majors: Vec<u32> = versions.iter().map(|v| v.major).collect();
        majors.dedup();
        let show = suggested.or(*filter.read());
        if let Some(major) = show {
            versions.retain(|v| v.major == major);
        }
        if suggested.is_some() {
            versions.truncate(1);
        }
        let mut options = vec![t("white.java_all").to_owned()];
        options.extend(majors.iter().map(|v| format!("Java {v}")));
        let chosen = show.map_or_else(|| options[0].clone(), |v| format!("Java {v}"));

        let provider_labels: Vec<String> =
            providers.iter().map(|(_, name)| name.to_string()).collect();
        let current_label = provider_labels[idx].clone();

        let inner: Element = if loading {
            status_text(t("oneclient.components.java_install_manager.loading"))
        } else if versions.is_empty() {
            status_text(t("oneclient.components.java_install_manager.empty"))
        } else {
            let mut area = ScrollArea::new()
                .width(Size::fill())
                .height(Size::fill())
                .spacing(8.);
            for available in versions {
                let highlight = suggested == Some(available.major);
                let installed = runtimes.iter().any(|runtime| {
                    runtime.vendor == vendor
                        && runtime.major == available.major
                        && runtime
                            .version
                            .split(|c: char| !c.is_ascii_digit())
                            .filter_map(|v| v.parse::<u32>().ok())
                            .eq(available.package.java_version.iter().copied())
                });
                area = area.child(
                    VersionRow {
                        available,
                        suggested: highlight,
                        installed,
                        on_install: self.on_install.clone(),
                    }
                    .into_element(),
                );
            }
            area.into_element()
        };

        let list = rect()
            .width(Size::fill())
            .height(Size::px(280.))
            .child(inner)
            .into_element();

        let close_scrim = self.on_close.clone();
        let close_button = self.on_close.clone();

        OverlayPopup::new()
            .on_close(move |()| {
                if let Some(handler) = &close_scrim {
                    handler.call(());
                }
            })
            .child(
                rect()
                    .width(Size::window_percent(100.))
                    .height(Size::window_percent(100.))
                    .center()
                    .child(
                        rect()
                            .vertical()
                            .width(Size::px(600.))
                            .max_width(Size::window_percent(90.))
                            .spacing(16.)
                            .padding(Gaps::new_all(20.))
                            .corner_radius(rounded(16.))
                            .background(colors::page_elevated())
                            .border(border_all_color(1., colors::component_border()))
                            .child(
                                label()
                                    .text(t("oneclient.components.java_install_manager.title"))
                                    .font_size(text_size(18.))
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .color(colors::fg_primary()),
                            )
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(6.)
                                    .child(
                                        label()
                                            .text(t(
                                                "oneclient.components.java_install_manager.provider",
                                            ))
                                            .font_size(text_size(11.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .color(colors::fg_secondary()),
                                    )
                                    .child(
                                        rect().horizontal().width(Size::fill()).spacing(10.).content(Content::Flex)
                                            .child(Dropdown::new(current_label,provider_labels).width(Size::flex(1.)).height(Size::px(34.))
                                                .on_select(move |i:usize|{filter.set(None);selected.set(i);}))
                                            .maybe_child(suggested.is_none().then(||Dropdown::new(chosen,options)
                                                .width(Size::px(160.)).height(Size::px(34.))
                                                .on_select(move |i:usize|filter.set(i.checked_sub(1).and_then(|j|majors.get(j)).copied())).into_element())),
                                    ),
                            )
                            .child(list)
                            .child(
                                rect()
                                    .horizontal()
                                    .width(Size::fill())
                                    .main_align(Alignment::End)
                                    .child(
                                        Button::new()
                                            .ghost()
                                            .on_press(move |_| {
                                                if let Some(handler) = &close_button {
                                                    handler.call(());
                                                }
                                            })
                                            .text(t("oneclient.common.close")),
                                    ),
                            ),
                    ),
            )
            .into_element()
    }
}

fn status_text(text: &'static str) -> Element {
    rect()
        .width(Size::fill())
        .padding(Gaps::new_symmetric(16., 4.))
        .child(
            label()
                .text(text)
                .font_size(text_size(13.))
                .color(colors::fg_secondary()),
        )
        .into_element()
}

#[derive(PartialEq)]
struct VersionRow {
    available: std::sync::Arc<AvailableJava>,
    suggested: bool,
    installed: bool,
    on_install: Option<EventHandler<AvailableJava>>,
}

impl Component for VersionRow {
    fn render(&self) -> impl IntoElement {
        let package = std::sync::Arc::clone(&self.available);
        let major = self.available.major;
        let version = if package.package.vendor == JavaVendor::Mojang {
            package
                .package
                .name
                .trim_start_matches("mojang-")
                .to_owned()
        } else {
            self.available
                .package
                .java_version
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(".")
        };
        let on_install = self.on_install.clone();

        let mut title_row = rect()
            .horizontal()
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(
                label()
                    .text(tf(
                        "oneclient.components.java_install_manager.java_major",
                        &[&major],
                    ))
                    .font_size(text_size(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .color(colors::fg_primary()),
            );

        if self.suggested {
            title_row = title_row.child(
                rect()
                    .padding(Gaps::new_symmetric(2., 8.))
                    .corner_radius(rounded(6.))
                    .background(colors::brand())
                    .child(
                        label()
                            .text(t("oneclient.components.java_install_manager.suggested"))
                            .font_size(text_size(10.))
                            .font_weight(FontWeight::SEMI_BOLD)
                            .color(colors::on_brand()),
                    ),
            );
        }

        let action = if self.installed {
            Button::new()
                .secondary()
                .small()
                .disabled(true)
                .child(Icon::new(IconType::Check).size(13.))
                .text(t("oneclient.components.java_install_manager.installed"))
        } else {
            Button::new()
                .primary()
                .small()
                .on_press(move |_| {
                    if let Some(handler) = &on_install {
                        handler.call((*package).clone());
                    }
                })
                .child(Icon::new(IconType::Download01).size(13.))
                .text(t("oneclient.common.install"))
        };

        rect()
            .horizontal()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(12.)
            .padding(Gaps::new_symmetric(10., 12.))
            .corner_radius(rounded(10.))
            .background(colors::component_bg())
            .maybe(self.suggested, |el| {
                el.border(border_all_color(1., colors::brand()))
            })
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.0))
                    .spacing(2.)
                    .child(title_row)
                    .child(
                        label()
                            .text(version)
                            .font_size(text_size(11.))
                            .max_lines(1)
                            .color(colors::fg_secondary()),
                    ),
            )
            .child(action)
    }
}
