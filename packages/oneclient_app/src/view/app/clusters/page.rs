use std::path::PathBuf;

use freya::prelude::*;
use freya::router::RouterContext;

use oneclient_core::clusters::Cluster;
use oneclient_core::settings::ViewLayout;

use crate::components::ClusterMenuTarget;
use crate::components::{
    ART_PREVIEW_EDGE, Button, Dropdown, DynamicArt, FilterMenu, FilterOption, Icon, IconType,
    InstanceRow, ScrollArea, Segment, SegmentedControl, TabBar, TabItem, TextInput, VersionCard,
    open_folder_button,
};
use crate::hooks::{
    use_active_cluster_id, use_clusters, use_dispatch, use_game_snapshot, use_launcher,
    use_view_state,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::{
    border_all_color, fixed_grid, grid_columns_for_width, last_played_label, window_logical_size,
};
use crate::utils::{format_duration, version_sort_key};
use crate::view::app::clusters::CreateInstanceModal;
use crate::view::app::{launch_button_state, launch_syncing, use_shared_dir_taken};

const PAGE_PADDING: Gaps = Gaps::new(12., 28., 28., 28.);
const COLUMN_GAP_PX: f32 = 24.;
const CARD_GAP_PX: f32 = 10.;
const ROW_GAP_PX: f32 = 8.;
const CARD_HEIGHT_PX: f32 = 150.;
const ROW_HEIGHT_PX: f32 = 56.;
const MAX_CARD_WIDTH_PX: f32 = 300.;
const MAX_ROW_WIDTH_PX: f32 = 480.;
const SIDEBAR_WIDTH_PX: f32 = 360.;
const COMPACT_SIDEBAR_WIDTH_PX: f32 = 300.;
const COMPACT_BELOW_PX: f32 = 1000.;
const INLINE_SEARCH_MIN_PX: f32 = 700.;
const SEARCH_WIDTH_PX: f32 = 220.;
const TOOLBAR_HEIGHT_PX: f32 = 44.;
const ART_MAX_HEIGHT_PX: f32 = 200.;
const ART_MIN_SIDEBAR_PX: f32 = 420.;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Filter {
    All,
    OneClient,
    Custom,
}

impl Filter {
    pub(crate) const ALL: [Filter; 3] = [Filter::All, Filter::OneClient, Filter::Custom];

    pub(crate) fn shows(self, section: Filter) -> bool {
        self == Filter::All || self == section
    }

    pub(crate) fn of(cluster: &Cluster) -> Self {
        if !cluster.is_isolated() {
            Filter::OneClient
        } else {
            Filter::Custom
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Filter::All => t("oneclient.clusters.page.filter.all"),
            Filter::OneClient => "WhiteClient",
            Filter::Custom => "WhiteLauncher",
        }
    }
}

pub(crate) fn cluster_matches(cluster: &Cluster, loaders: &[String], needle: &str) -> bool {
    (loaders.is_empty() || loaders.contains(&cluster.mc_loader.to_string()))
        && (needle.is_empty()
            || format!(
                "{} {} {}",
                cluster.name, cluster.mc_version, cluster.mc_loader
            )
            .to_lowercase()
            .contains(needle))
}

pub(crate) fn loader_options(clusters: &[&Cluster]) -> Vec<String> {
    let mut loaders: Vec<String> = clusters.iter().map(|c| c.mc_loader.to_string()).collect();
    loaders.sort();
    loaders.dedup();
    loaders
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sort {
    RecentFirst,
    OldestFirst,
    NameAsc,
    NameDesc,
    VersionNewest,
    VersionOldest,
}

impl Sort {
    const ALL: [Sort; 6] = [
        Sort::RecentFirst,
        Sort::OldestFirst,
        Sort::NameAsc,
        Sort::NameDesc,
        Sort::VersionNewest,
        Sort::VersionOldest,
    ];

    fn label(self) -> &'static str {
        match self {
            Sort::RecentFirst => t("oneclient.clusters.page.sort.recent"),
            Sort::OldestFirst => t("oneclient.clusters.page.sort.oldest"),
            Sort::NameAsc => t("oneclient.clusters.page.sort.name_asc"),
            Sort::NameDesc => t("oneclient.clusters.page.sort.name_desc"),
            Sort::VersionNewest => t("oneclient.clusters.page.sort.version_newest"),
            Sort::VersionOldest => t("oneclient.clusters.page.sort.version_oldest"),
        }
    }
}

#[derive(PartialEq)]
pub struct Clusters;

impl Component for Clusters {
    fn render(&self) -> impl IntoElement {
        let clusters_query = use_clusters();
        let mut active_id = use_active_cluster_id();
        let client_game = use_game_snapshot();
        let mut show_create = use_state(|| false);
        let mut selected = use_state(|| None::<i64>);
        let query = use_state(String::new);
        let loaders = use_state(Vec::<String>::new);
        let sort = use_state(|| Sort::RecentFirst);
        let layout = use_view_state("clusters").layout;
        let mut group = use_state(|| None::<String>);
        let mut editing = use_state(|| false);
        let mut draft = use_state(String::new);
        let mut rename = use_state(|| None::<String>);
        let mut body_width =
            use_state(|| window_logical_size().width - PAGE_PADDING.left() - PAGE_PADDING.right());
        let client = matches!(freya::router::use_route::<Route>(), Route::Home {});
        let settings_radio = freya::radio::use_radio(crate::state::AppChannel::Settings);
        let app = settings_radio.read();
        let settings = &app.settings.settings;
        let groups = &settings.white_groups;
        let actions = use_dispatch();

        // Borrow the current result. The grid retains only visible text, artwork handles and IDs.
        let reader = clusters_query.read();
        let result = reader.state();
        let all = result.ok().map_or(&[][..], Vec::as_slice);
        let mut items: Vec<&Cluster> = all
            .iter()
            .filter(|c| c.kind.uses_bundles() == client)
            .collect();
        let width = *body_width.read();
        let sidebar_w = if width < COMPACT_BELOW_PX {
            COMPACT_SIDEBAR_WIDTH_PX
        } else {
            SIDEBAR_WIDTH_PX
        };
        let page = rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::fill())
            .padding(PAGE_PADDING)
            .content(Content::Flex)
            .spacing(COLUMN_GAP_PX)
            .on_sized(move |event: Event<SizedEventData>| {
                let w = event.data().area.width() - PAGE_PADDING.left() - PAGE_PADDING.right();
                if (w - *body_width.peek()).abs() > 0.5 {
                    body_width.set(w);
                }
            });
        let left = rect()
            .vertical()
            .width(Size::flex(1.))
            .height(Size::fill())
            .spacing(14.)
            .content(Content::Flex);
        let chosen = (*selected.read()).or(*active_id.read());
        if client {
            items.sort_by(|a, b| compare_versions(&a.mc_version, &b.mc_version, true));
            let Some(current) = items
                .iter()
                .copied()
                .find(|c| Some(c.id) == chosen)
                .or_else(|| items.first().copied())
            else {
                return page.child(label().text(t("oneclient.clusters.page.syncing")));
            };
            let mut sidebar = Sidebar::base(current, sidebar_w);
            sidebar.title = current.mc_version.clone();
            sidebar.subtitle.clear();
            sidebar.meta = vec![
                (
                    t("oneclient.clusters.page.meta.playtime"),
                    white_time(current.overall_played.as_secs()),
                ),
                (
                    t("oneclient.clusters.page.meta.last_played"),
                    last_played_label(current.last_played),
                ),
            ];
            let total = items
                .iter()
                .map(|c| c.overall_played.as_secs())
                .sum::<u64>();
            let rows = items
                .iter()
                .map(|c| {
                    let id = c.id;
                    let active = id == current.id;
                    let live = client_game.is_active(id);
                    rect()
                        .key(id.to_string())
                        .horizontal()
                        .width(Size::fill())
                        .height(Size::px(58.))
                        .cross_align(Alignment::Center)
                        .content(Content::Flex)
                        .padding(Gaps::new_symmetric(0., 18.))
                        .corner_radius(rounded(12.))
                        .cursor(CursorIcon::Pointer)
                        .background(if active {
                            colors::brand()
                        } else {
                            colors::page_elevated()
                        })
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            rect().width(Size::flex(1.)).child(
                                label()
                                    .text(c.mc_version.clone())
                                    .font_size(text_size(17.))
                                    .font_weight(FontWeight::SEMI_BOLD)
                                    .color(if active {
                                        colors::on_brand()
                                    } else {
                                        colors::fg_primary()
                                    }),
                            ),
                        )
                        .child(
                            label()
                                .text(white_time(c.overall_played.as_secs()))
                                .font_size(text_size(13.))
                                .color(if active {
                                    colors::on_brand()
                                } else {
                                    colors::fg_secondary()
                                }),
                        )
                        .child(rect().width(Size::px(12.)))
                        .child(
                            Button::new()
                                .secondary()
                                .icon()
                                .tooltip(t(if live {
                                    "oneclient.layout.cluster.tab.live_log"
                                } else {
                                    "oneclient.clusters.page.instance_settings"
                                }))
                                .on_press(move |_| {
                                    selected.set(Some(id));
                                    *active_id.write() = Some(id);
                                    let route = if live {
                                        Route::ProcessLogs { cluster_id: id }
                                    } else {
                                        Route::ClusterSettings { cluster_id: id }
                                    };
                                    let _ = RouterContext::get().push(route);
                                })
                                .child(Icon::new(IconType::Settings01).size(16.)),
                        )
                        .on_press(move |_| selected.set(Some(id)))
                        .into_element()
                })
                .collect::<Vec<Element>>();
            return page
                .child(
                    left.child(
                        label()
                            .text(format!("{}: {}", t("fork.white.total"), white_time(total)))
                            .font_size(text_size(17.))
                            .color(colors::fg_primary()),
                    )
                    .child(
                        ScrollArea::new()
                            .width(Size::fill())
                            .height(Size::flex(1.))
                            .spacing(8.)
                            .append_children(rows),
                    ),
                )
                .child(sidebar);
        }

        items.sort_by(|a, b| crate::utils::compare_recent_activity(a, b));
        let active = group.read();
        let group_name = active.as_deref();
        let needle = query.read().trim().to_lowercase();
        let picked = loaders.read();
        let available = loader_options(&items);
        let visible = shown(&items, *sort.read(), |c| {
            group_name.is_none_or(|name| settings.white_group(c.id).unwrap_or("") == name)
                && cluster_matches(c, &picked, &needle)
        });
        let current = visible
            .iter()
            .copied()
            .find(|c| Some(c.id) == chosen)
            .or_else(|| visible.first().copied());
        let grid = *layout.read() == ViewLayout::Grid;
        let (max_w, h, gap) = if grid {
            (MAX_CARD_WIDTH_PX, CARD_HEIGHT_PX, CARD_GAP_PX)
        } else {
            (MAX_ROW_WIDTH_PX, ROW_HEIGHT_PX, ROW_GAP_PX)
        };
        let main_w = if current.is_some() {
            width - sidebar_w - COLUMN_GAP_PX
        } else {
            width
        };
        let columns = grid_columns_for_width(main_w.max(1.), max_w, gap).max(1);
        let cards = visible
            .iter()
            .map(|c| {
                let id = c.id;
                let is_selected = current.is_some_and(|s| s.id == id);
                let on_press = move |_| selected.set(Some(id));
                let menu = Some(ClusterMenuTarget::for_cluster(c, true));
                if grid {
                    VersionCard::for_instance(c, is_selected, on_press)
                        .menu(menu)
                        .into_element()
                } else {
                    InstanceRow::new(c, is_selected, on_press)
                        .menu(menu)
                        .into_element()
                }
            })
            .collect::<Vec<Element>>();
        let mut names = vec![
            t("oneclient.clusters.page.filter.all").to_string(),
            t("white.ungrouped").to_string(),
        ];
        names.extend(groups.keys().cloned());
        let selected_name = match group_name {
            None => names[0].clone(),
            Some("") => names[1].clone(),
            Some(n) => n.to_string(),
        };
        let menu = Dropdown::new(selected_name, names)
            .width(Size::px(164.))
            .height(Size::px(34.))
            .outlined()
            .on_select(move |i: usize| {
                let app = settings_radio.read();
                group.set(match i {
                    0 => None,
                    1 => Some(String::new()),
                    _ => app
                        .settings
                        .settings
                        .white_groups
                        .keys()
                        .nth(i - 2)
                        .cloned(),
                });
            });
        let header = rect()
            .horizontal()
            .width(Size::fill())
            .content(Content::Flex)
            .cross_align(Alignment::Center)
            .spacing(8.)
            .child(menu)
            .child(
                Button::new()
                    .secondary()
                    .icon()
                    .tooltip(t("white.new_group"))
                    .child(Icon::new(IconType::Plus).size(16.))
                    .on_press(move |_| {
                        draft.set(String::new());
                        rename.set(None);
                        editing.set(true);
                    }),
            )
            .maybe_child(group_name.filter(|s| !s.is_empty()).map(|name| {
                let name = name.to_owned();
                Button::new()
                    .secondary()
                    .text(t("white.rename"))
                    .on_press(move |_| {
                        draft.set(name.clone());
                        rename.set(Some(name.clone()));
                        editing.set(true);
                    })
                    .into_element()
            }))
            .child(rect().width(Size::flex(1.)))
            .child(
                Button::new()
                    .primary()
                    .text(t("oneclient.clusters.page.new_instance"))
                    .child(Icon::new(IconType::Plus).size(16.))
                    .on_press(move |_| show_create.set(true)),
            );
        let editor = (*editing.read()).then(|| {
            let raw = draft.read();
            let name = raw.trim();
            let valid = !name.is_empty()
                && name.chars().count() <= 40
                && !name.chars().any(char::is_control)
                && !groups.keys().any(|g| {
                    g.to_lowercase() == name.to_lowercase() && rename.read().as_ref() != Some(g)
                })
                && ![
                    t("white.ungrouped"),
                    t("oneclient.clusters.page.filter.all"),
                ]
                .contains(&name);
            let edit = actions.clone();
            rect()
                .horizontal()
                .width(Size::fill())
                .content(Content::Flex)
                .spacing(8.)
                .child(
                    rect().width(Size::flex(1.)).child(
                        TextInput::new(draft)
                            .width(Size::fill())
                            .placeholder(t("white.group_name")),
                    ),
                )
                .child(
                    Button::new()
                        .secondary()
                        .text(t("oneclient.common.cancel"))
                        .on_press(move |_| editing.set(false)),
                )
                .child(
                    Button::new()
                        .primary()
                        .enabled(valid)
                        .text(t("oneclient.common.save"))
                        .on_press(move |_| {
                            let value = draft.peek().trim().to_owned();
                            let previous = rename.peek().clone();
                            edit.edit_settings(|s| {
                                let members = previous
                                    .as_ref()
                                    .and_then(|n| s.white_groups.remove(n))
                                    .unwrap_or_default();
                                s.white_groups.insert(value.clone(), members);
                            });
                            group.set(Some(value));
                            editing.set(false);
                        }),
                )
                .into_element()
        });
        let tools = rect()
            .horizontal()
            .width(Size::fill())
            .content(Content::Flex)
            .spacing(8.)
            .child(search_input(query, Size::flex(1.)))
            .child(filter_menu(&available, loaders, sort))
            .child(layout_toggle(layout));
        let content = if cards.is_empty() {
            label()
                .text(if items.is_empty() {
                    t("fork.white.empty")
                } else if group_name.is_some() && needle.is_empty() && picked.is_empty() {
                    t("white.empty_group")
                } else {
                    t("oneclient.clusters.page.no_matches")
                })
                .color(colors::fg_secondary())
                .font_size(text_size(14.))
                .into_element()
        } else {
            fixed_grid(cards, columns, h, gap)
        };
        let sidebar = current.map(|c| {
            let id = c.id;
            let mut side = Sidebar::for_instance(c, sidebar_w);
            let mut options = vec![t("white.ungrouped").to_owned()];
            options.extend(groups.keys().cloned());
            let title = settings
                .white_group(id)
                .unwrap_or(t("white.ungrouped"))
                .to_owned();
            side.picker = Some(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(6.)
                    .child(
                        label()
                            .text(t("white.group"))
                            .font_size(text_size(12.))
                            .color(colors::fg_secondary()),
                    )
                    .child(
                        Dropdown::new(title, options)
                            .width(Size::fill())
                            .outlined()
                            .on_select(move |idx: usize| {
                                actions.edit_settings(|s| {
                                    let target = idx
                                        .checked_sub(1)
                                        .and_then(|i| s.white_groups.keys().nth(i))
                                        .cloned()
                                        .unwrap_or_default();
                                    s.white_assign(id, &target);
                                });
                            }),
                    )
                    .into_element(),
            );
            side.into_element()
        });
        page.child(
            left.child(header).maybe_child(editor).child(tools).child(
                ScrollArea::new()
                    .width(Size::fill())
                    .height(Size::flex(1.))
                    .scrollbar_gutter(true)
                    .child(content),
            ),
        )
        .maybe_child(sidebar)
        .maybe_child((*show_create.read()).then(|| {
            CreateInstanceModal::new(move |()| show_create.set(false))
                .personal(true)
                .group(group_name.unwrap_or("").to_owned())
                .into_element()
        }))
    }
}

pub(crate) fn shown<'a>(
    list: &[&'a Cluster],
    sort: Sort,
    keep: impl Fn(&Cluster) -> bool,
) -> Vec<&'a Cluster> {
    let mut list: Vec<&Cluster> = list.iter().copied().filter(|c| keep(c)).collect();
    match sort {
        Sort::RecentFirst => {}
        Sort::OldestFirst => list.reverse(),
        Sort::NameAsc => list.sort_by_cached_key(|c| c.name.to_lowercase()),
        Sort::NameDesc => list.sort_by_cached_key(|c| std::cmp::Reverse(c.name.to_lowercase())),
        Sort::VersionNewest => {
            list.sort_by(|a, b| compare_versions(&a.mc_version, &b.mc_version, true))
        }
        Sort::VersionOldest => {
            list.sort_by(|a, b| compare_versions(&a.mc_version, &b.mc_version, false))
        }
    }
    list
}

/// Orders Minecraft versions numerically, so `1.21.10` comes after `1.21.2`, and versions that
/// don't parse, like snapshots, go last either way
fn compare_versions(a: &str, b: &str, newest_first: bool) -> std::cmp::Ordering {
    let key = |version: &str| Some(version_sort_key(version)).filter(|key| *key != (0, 0, 0));
    match (key(a), key(b)) {
        (Some(a), Some(b)) if newest_first => b.cmp(&a),
        (Some(a), Some(b)) => a.cmp(&b),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}

fn cluster_caption(cluster: &Cluster) -> String {
    format!("{} \u{b7} {}", cluster.mc_version, cluster.mc_loader)
}

fn bottom_border() -> Border {
    Border::new()
        .fill(colors::component_border())
        .width(BorderWidth {
            top: 0.,
            right: 0.,
            bottom: 1.,
            left: 0.,
        })
}

pub(crate) fn section_header(title: &str, caption: &str) -> Element {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(10.)
        .child(
            label()
                .text(title.to_string())
                .font_size(text_size(14.))
                .font_weight(FontWeight::MEDIUM)
                .color(colors::fg_primary()),
        )
        .child(
            label()
                .text(caption.to_string())
                .font_size(text_size(12.))
                .color(colors::fg_secondary()),
        )
        .into_element()
}

pub(crate) fn toolbar(
    tabs: impl IntoIterator<Item = TabItem>,
    query: State<String>,
    inline_filters: Option<Element>,
) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .height(Size::px(TOOLBAR_HEIGHT_PX))
        .cross_align(Alignment::Center)
        .content(Content::Flex)
        .border(bottom_border())
        .child(
            TabBar::new()
                .width(Size::auto())
                .height(Size::fill())
                .spacing(24.)
                .font_size(text_size(14.))
                .tabs(tabs),
        )
        .child(rect().width(Size::flex(1.0)))
        .maybe_child(inline_filters.map(|filters| {
            rect()
                .horizontal()
                .spacing(8.)
                .child(search_input(query, Size::px(SEARCH_WIDTH_PX)))
                .child(filters)
                .into_element()
        }))
}

pub(crate) fn filter_menu(
    available: &[String],
    mut loaders: State<Vec<String>>,
    mut sort: State<Sort>,
) -> Element {
    let picked = loaders.read().clone();
    let sort_by = *sort.read();

    FilterMenu::new(!picked.is_empty() || sort_by != Sort::RecentFirst)
        .section(
            t("oneclient.clusters.page.sort_by"),
            Sort::ALL.map(|option| {
                FilterOption::new(option.label(), sort_by == option, move |()| {
                    sort.set(option)
                })
            }),
        )
        .section(
            t("oneclient.clusters.page.loader"),
            available.iter().map(|loader| {
                let name = loader.clone();
                FilterOption::new(loader.clone(), picked.contains(loader), move |()| {
                    let mut next = loaders.peek().clone();
                    if next.contains(&name) {
                        next.retain(|l| *l != name);
                    } else {
                        next.push(name.clone());
                    }
                    loaders.set(next);
                })
            }),
        )
        .into_element()
}

fn layout_toggle(layout: State<ViewLayout>) -> Element {
    SegmentedControl::new(layout)
        .height(34.)
        .icon_size(15.)
        .equal_width(34.)
        .segment(Segment::new(ViewLayout::List).icon(IconType::ParagraphWrap))
        .segment(Segment::new(ViewLayout::Grid).icon(IconType::DotsGrid))
        .into_element()
}

pub(crate) fn search_input(query: State<String>, width: Size) -> Element {
    TextInput::new(query)
        .search()
        .clearable()
        .width(width)
        .height(Size::px(34.))
        .placeholder(t("oneclient.clusters.page.search"))
        .leading(
            Icon::new(IconType::SearchMd)
                .size(14.)
                .color(colors::fg_secondary())
                .into_element(),
        )
        .into_element()
}

#[derive(Clone, PartialEq)]
struct Sidebar {
    width: f32,
    cluster_id: i64,
    uses_bundles: bool,
    art: DynamicArt,
    type_label: &'static str,
    title: String,
    subtitle: String,
    description: Option<String>,
    meta: Vec<(&'static str, String)>,
    folder: Option<PathBuf>,
    picker: Option<Element>,
}

impl Sidebar {
    fn base(cluster: &Cluster, width: f32) -> Self {
        Self {
            width,
            cluster_id: cluster.id,
            uses_bundles: cluster.uses_bundles(),
            art: DynamicArt::library(cluster).max_edge(ART_PREVIEW_EDGE),
            type_label: "WhiteClient",
            title: cluster.name.clone(),
            subtitle: cluster_caption(cluster),
            description: None,
            meta: vec![
                ("Minecraft", cluster.mc_version.clone()),
                (
                    t("oneclient.clusters.page.loader"),
                    cluster.mc_loader.to_string(),
                ),
                (
                    t("oneclient.clusters.page.meta.last_played"),
                    last_played_label(cluster.last_played),
                ),
            ],
            folder: cluster.dir().ok(),
            picker: None,
        }
    }

    fn for_instance(cluster: &Cluster, width: f32) -> Self {
        let mut sidebar = Self::base(cluster, width);
        sidebar.type_label = if cluster.linked_modpack_hash.is_some() {
            t("oneclient.clusters.page.type.modpack")
        } else {
            t("oneclient.clusters.page.type.custom")
        };
        sidebar.description = cluster.description.clone();
        sidebar.meta.push((
            t("oneclient.clusters.page.meta.playtime"),
            format_duration(i64::try_from(cluster.overall_played.as_secs()).unwrap_or(i64::MAX)),
        ));
        sidebar
    }
}

impl Component for Sidebar {
    fn render(&self) -> impl IntoElement {
        let mut sidebar_height = use_state(|| 0f32);
        let mut active_id = use_active_cluster_id();
        let dispatch = use_dispatch();
        let game = use_game_snapshot();
        let launcher = use_launcher();

        let cluster_id = self.cluster_id;
        let syncing = launch_syncing(&launcher, self.uses_bundles);
        let (shared_dir_taken, launch_tooltip) = use_shared_dir_taken(cluster_id);
        let art_height = if self.uses_bundles {
            None
        } else {
            art_height_for(*sidebar_height.read())
        };
        let top_padding = if art_height.is_some() { 4. } else { 22. };

        rect()
            .width(Size::px(self.width))
            .min_width(Size::px(self.width))
            .height(Size::fill())
            .vertical()
            .content(Content::Flex)
            .corner_radius(rounded(20.))
            .background(colors::page_elevated())
            .border(border_all_color(1., colors::component_border()))
            .overflow(Overflow::Clip)
            .on_sized(move |event: Event<SizedEventData>| {
                let height = event.data().area.height();
                if (*sidebar_height.peek() - height).abs() > 0.5 {
                    *sidebar_height.write() = height;
                }
            })
            .maybe_child(
                art_height.map(|height| sidebar_art(self.art.clone(), self.type_label, height)),
            )
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .content(Content::Flex)
                    .padding(Gaps::new(top_padding, 22., 22., 22.))
                    .spacing(18.)
                    .child(
                        ScrollArea::new()
                            .width(Size::fill())
                            .height(Size::flex(1.0))
                            .scrollbar_gutter(true)
                            .spacing(18.)
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::fill())
                                    .spacing(4.)
                                    .child(
                                        label()
                                            .text(self.title.clone())
                                            .font_size(text_size(24.))
                                            .font_weight(FontWeight::SEMI_BOLD)
                                            .color(colors::fg_strong()),
                                    )
                                    .child(
                                        label()
                                            .text(self.subtitle.clone())
                                            .font_size(text_size(13.))
                                            .color(colors::fg_secondary()),
                                    ),
                            )
                            .append_children(self.picker.clone())
                            .child(meta_list(&self.meta))
                            .append_children(self.description.clone().map(|text| {
                                label()
                                    .text(text)
                                    .font_size(text_size(12.))
                                    .color(colors::fg_secondary())
                                    .into_element()
                            })),
                    )
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .content(Content::Flex)
                            .spacing(8.)
                            .child(play_button(
                                cluster_id,
                                dispatch,
                                launch_button_state(&game, cluster_id, syncing, shared_dir_taken),
                                launch_tooltip,
                            ))
                            .maybe_child((!self.uses_bundles).then(|| {
                                Button::new()
                                    .secondary()
                                    .icon()
                                    .tooltip(t("oneclient.clusters.page.instance_settings"))
                                    .on_press(move |_| {
                                        *active_id.write() = Some(cluster_id);
                                        let _ = RouterContext::get()
                                            .push(Route::ClusterSettings { cluster_id });
                                    })
                                    .child(Icon::new(IconType::Settings01).size(16.))
                                    .into_element()
                            }))
                            .maybe_child(self.folder.clone().map(open_folder_button)),
                    ),
            )
    }
}

fn sidebar_art(art: DynamicArt, type_label: &str, height: f32) -> Element {
    rect()
        .width(Size::fill())
        .height(Size::px(height))
        .child(
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .position(Position::new_absolute())
                .child(art),
        )
        .child(
            rect()
                .width(Size::fill())
                .height(Size::fill())
                .position(Position::new_absolute())
                .layer(Layer::Relative(3))
                .background(
                    LinearGradient::new()
                        .angle(0.)
                        .stop((colors::page_elevated().with_a(0), 40.))
                        .stop((colors::page_elevated().with_a(242), 100.)),
                ),
        )
        .child(
            rect()
                .position(Position::new_absolute().top(14.).left(14.))
                .layer(Layer::Relative(4))
                .padding(Gaps::new_symmetric(5., 10.))
                .corner_radius(rounded(8.))
                .background(Color::from_af32rgb(0.66, 11, 16, 19))
                .child(
                    label()
                        .text(type_label.to_string())
                        .font_size(text_size(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .color(colors::on_media()),
                ),
        )
        .into_element()
}

fn meta_list(meta: &[(&'static str, String)]) -> Element {
    rect()
        .vertical()
        .width(Size::fill())
        .children(meta.iter().map(|(key, value)| {
            rect()
                .horizontal()
                .width(Size::fill())
                .main_align(Alignment::SpaceBetween)
                .padding(Gaps::new_symmetric(9., 0.))
                .border(bottom_border())
                .child(
                    label()
                        .text(key.to_string())
                        .font_size(text_size(13.))
                        .color(colors::fg_secondary()),
                )
                .child(
                    label()
                        .text(value.clone())
                        .font_size(text_size(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .color(colors::fg_primary()),
                )
                .into_element()
        }))
        .into_element()
}

fn art_height_for(sidebar_height: f32) -> Option<f32> {
    if sidebar_height <= 0. {
        return Some(ART_MAX_HEIGHT_PX);
    }
    if sidebar_height < ART_MIN_SIDEBAR_PX {
        return None;
    }
    Some((sidebar_height * 0.32).min(ART_MAX_HEIGHT_PX))
}

fn play_button(
    cluster_id: i64,
    dispatch: crate::Actions,
    state: (&'static str, bool),
    tooltip: Option<String>,
) -> impl IntoElement {
    let (label, enabled) = state;
    Button::new()
        .primary()
        .width(Size::flex(1.))
        .enabled(enabled)
        .map(tooltip.filter(|_| !enabled), Button::tooltip)
        .on_press(move |_| {
            if enabled {
                dispatch.launch_cluster(cluster_id);
            }
        })
        .text(label)
}

fn white_time(seconds: u64) -> String {
    format!(
        "{} {} {} {} {} {}",
        seconds / 86400,
        t("fork.white.days"),
        seconds / 3600 % 24,
        t("fork.white.hours"),
        seconds / 60 % 60,
        t("fork.white.minutes")
    )
}

#[cfg(test)]
mod version_sort_tests {
    use super::compare_versions;

    fn sorted(newest_first: bool) -> Vec<&'static str> {
        let mut list = vec![
            "1.21.10", "26.1.2", "1.8.9", "25w14a", "1.21.2", "26.3", "1.21",
        ];
        list.sort_by(|a, b| compare_versions(a, b, newest_first));
        list
    }

    #[test]
    fn versions_sort_by_number_not_by_text() {
        assert_eq!(
            sorted(true),
            [
                "26.3", "26.1.2", "1.21.10", "1.21.2", "1.21", "1.8.9", "25w14a"
            ]
        );
        assert_eq!(
            sorted(false),
            [
                "1.8.9", "1.21", "1.21.2", "1.21.10", "26.1.2", "26.3", "25w14a"
            ]
        );
    }
}
