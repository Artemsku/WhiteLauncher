use super::*;

use crate::components::ScrollArea;
use crate::i18n::t;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;
use crate::utils::capitalize;

#[derive(PartialEq)]
pub(super) struct CategorySidebar {
    pub(super) categories: Vec<String>,
    pub(super) selected: State<Vec<String>>,
}

impl Component for CategorySidebar {
    fn render(&self) -> impl IntoElement {
        let selected = self.selected;
        let list = rect().vertical().width(Size::fill()).spacing(1.).children(
            self.categories.clone().into_iter().map(move |cat| {
                let is_selected = selected.read().contains(&cat);
                let mut selected = selected;
                let cat_for_press = cat.clone();
                let on_toggle: EventHandler<()> = (move |()| {
                    let mut current = selected.read().clone();
                    if let Some(i) = current.iter().position(|c| c == &cat_for_press) {
                        current.remove(i);
                    } else {
                        current.push(cat_for_press.clone());
                    }
                    selected.set(current);
                })
                .into();
                CategoryRow {
                    name: cat.clone(),
                    selected: is_selected,
                    on_toggle,
                    key: DiffKey::None,
                }
                .key(cat)
                .into_element()
            }),
        );

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::flex(1.0))
            .spacing(8.)
            .child(
                label()
                    .text(t("oneclient.browser.index.categories"))
                    .font_size(text_size(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .letter_spacing(1.4)
                    .color(colors::fg_secondary()),
            )
            .child(
                ScrollArea::new()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .children([list.into_element()]),
            )
    }
}

#[derive(PartialEq)]
pub(super) struct CategoryRow {
    pub(super) name: String,
    pub(super) selected: bool,
    pub(super) on_toggle: EventHandler<()>,
    pub(super) key: DiffKey,
}

impl KeyExt for CategoryRow {
    fn key_mut(&mut self) -> &mut DiffKey {
        &mut self.key
    }
}

impl Component for CategoryRow {
    fn render(&self) -> impl IntoElement {
        let mut hovering = use_state(|| false);

        let a11y_id = use_a11y();
        let focus = use_focus(a11y_id);

        let selected = self.selected;
        let on_toggle = self.on_toggle.clone();
        let hovered = *hovering.read();
        let focused = focus().is_focused();
        let color = if selected || hovered || focused {
            colors::fg_primary()
        } else {
            colors::fg_secondary()
        };

        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(29.))
            .cross_align(Alignment::Center)
            .padding(Gaps::new_symmetric(0., 10.))
            .corner_radius(rounded(8.))
            .maybe(selected, |el| {
                el.background(colors::brand().with_a(40))
                    .border(border_all_color(1., colors::brand().with_a(115)))
            })
            .maybe(!selected && hovered, |el| {
                el.background(colors::ghost_overlay())
            })
            .a11y_id(a11y_id)
            .a11y_focusable(true)
            .a11y_role(AccessibilityRole::Button)
            .cursor(CursorIcon::Pointer)
            .on_pointer_enter(move |_| hovering.set(true))
            .on_pointer_leave(move |_| hovering.set(false))
            .on_press(move |_| on_toggle.call(()))
            .child(
                label()
                    .text(category_title(&self.name))
                    .font_size(text_size(12.))
                    .max_lines(1)
                    .font_weight(if selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .color(color),
            )
    }
}

fn category_title(name: &str) -> String {
    match name.to_ascii_lowercase().as_str() {
        "tech" => t("white.cat.tech").to_owned(),
        "magic" => t("white.cat.magic").to_owned(),
        "sci-fi" => t("white.cat.sci_fi").to_owned(),
        "adventure and rpg" => t("white.cat.adventure_and_rpg").to_owned(),
        "exploration" => t("white.cat.exploration").to_owned(),
        "mini game" => t("white.cat.mini_game").to_owned(),
        "quests" => t("white.cat.quests").to_owned(),
        "hardcore" => t("white.cat.hardcore").to_owned(),
        "map based" => t("white.cat.map_based").to_owned(),
        "small / light" => t("white.cat.small_light").to_owned(),
        "extra large" => t("white.cat.extra_large").to_owned(),
        "combat / pvp" => t("white.cat.combat_pvp").to_owned(),
        "multiplayer" => t("white.cat.multiplayer").to_owned(),
        "ftb official pack" => t("white.cat.ftb_official_pack").to_owned(),
        "skyblock" => t("white.cat.skyblock").to_owned(),
        "vanilla+" => t("white.cat.vanilla").to_owned(),
        "adventure" => t("white.cat.adventure").to_owned(),
        "challenging" => t("white.cat.challenging").to_owned(),
        "combat" => t("white.cat.combat").to_owned(),
        "kitchen sink" => t("white.cat.kitchen_sink").to_owned(),
        "lightweight" => t("white.cat.lightweight").to_owned(),
        "optimization" => t("white.cat.optimization").to_owned(),
        "technology" => t("white.cat.technology").to_owned(),
        "transportation" => t("white.cat.transportation").to_owned(),
        "utility" => t("white.cat.utility").to_owned(),
        "world generation" => t("white.cat.world_generation").to_owned(),
        "decoration" => t("white.cat.decoration").to_owned(),
        "economy" => t("white.cat.economy").to_owned(),
        "equipment" => t("white.cat.equipment").to_owned(),
        "food" => t("white.cat.food").to_owned(),
        "game mechanics" => t("white.cat.game_mechanics").to_owned(),
        "library" => t("white.cat.library").to_owned(),
        "management" => t("white.cat.management").to_owned(),
        "minigame" => t("white.cat.minigame").to_owned(),
        "mobs" => t("white.cat.mobs").to_owned(),
        "social" => t("white.cat.social").to_owned(),
        "storage" => t("white.cat.storage").to_owned(),
        "web" => t("white.cat.web").to_owned(),
        "performance" => t("white.cat.performance").to_owned(),
        "structures" => t("white.cat.structures").to_owned(),
        "armor, tools, and weapons" => t("white.cat.armor_tools_and_weapons").to_owned(),
        "server utility" => t("white.cat.server_utility").to_owned(),
        "miscellaneous" => t("white.cat.miscellaneous").to_owned(),
        "map and information" => t("white.cat.map_and_information").to_owned(),
        "cosmetic" => t("white.cat.cosmetic").to_owned(),
        "client" => t("white.cat.client").to_owned(),
        "server" => t("white.cat.server").to_owned(),
        "audio" => t("white.cat.audio").to_owned(),
        "food and farming" => t("white.cat.food_and_farming").to_owned(),
        "farming" => t("white.cat.farming").to_owned(),
        "realistic" => t("white.cat.realistic").to_owned(),
        "simple" => t("white.cat.simple").to_owned(),
        "themed" => t("white.cat.themed").to_owned(),
        "traditional" => t("white.cat.traditional").to_owned(),
        "fantasy" => t("white.cat.fantasy").to_owned(),
        "modded" => t("white.cat.modded").to_owned(),
        "gui" => t("white.cat.gui").to_owned(),
        "fonts" => t("white.cat.fonts").to_owned(),
        "environment" => t("white.cat.environment").to_owned(),
        "entities" => t("white.cat.entities").to_owned(),
        "models" => t("white.cat.models").to_owned(),
        "core api and library" => t("white.cat.core_api_and_library").to_owned(),
        "multiplayer only" => t("white.cat.multiplayer_only").to_owned(),
        "singleplayer" => t("white.cat.singleplayer").to_owned(),
        "survival" => t("white.cat.survival").to_owned(),
        "horror" => t("white.cat.horror").to_owned(),
        "puzzle" => t("white.cat.puzzle").to_owned(),
        "pvp" => t("white.cat.pvp").to_owned(),
        "vanilla" => t("white.cat.vanilla").to_owned(),
        "modpacks" => t("white.cat.modpacks").to_owned(),
        _ => capitalize(name).to_string(),
    }
}
