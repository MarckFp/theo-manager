//! *Ministry › Territories*: assigning territories (available, assigned with the late ones, and
//! the registry), the territories with their maps, statistics, and the settings (late limit,
//! map provider, categories and labels). A territory has its own page (map, do-not-calls,
//! history) and an editor (map drawing). Publishers see the territories they have.
//! Rules: `docs/model/m07-territories.md`.

use crate::territories::Tiles as _;
use crate::people::LabelTone as _;
use crate::people::{parse_date, today_iso, Directory, Label, LabelColor};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use crate::territories::{
    days_between, duration_label, from_camera, from_map_shapes, import_shapes, months_text, to_camera, to_map_shapes, DoNotCall, MapProvider, ShapeKind, TagKind, Territory, TerritoryAssignment,
    TerritoryDraft,
};
use crate::Route;
use dioxus::prelude::*;

/// Where *My location* last found the user, on this device only (never in the congregation's
/// data), rounded to about 100 m: maps with nothing else to show, and new territories, start there.
const SPOT_KEY: &str = "theo-manager.map-spot";

/// The map view at the remembered spot, if any.
fn remembered_spot() -> Option<MapCamera> {
    let text = crate::platform::device_get(SPOT_KEY)?;
    let (lat, lon) = text.split_once(',')?;
    let center = GeoPoint::new(lat.trim().parse().ok()?, lon.trim().parse().ok()?);
    Some(MapCamera { center, zoom: 15 })
}

fn remember_spot(p: GeoPoint) {
    crate::platform::device_set(SPOT_KEY, Some(&format!("{:.3},{:.3}", p.lat, p.lon)));
}
use std::collections::BTreeSet;
use theo_ui::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

pub(crate) const PAGE: &str = "ministry/territories";

fn date(prefs: &Preferences, iso: &str) -> String {
    parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

fn name(dir: &Directory, prefs: &Preferences, person: u32) -> String {
    dir.person(person).map(|p| p.display_name(prefs)).unwrap_or_else(|| tr("territories-unknown-person"))
}

fn tag_of(l: &Label, icon: Icon) -> Tag {
    Tag::new(l.name.clone(), l.color.tone()).with_icon(icon)
}

/// Category and label tags of a territory.
fn territory_tags(dir: &Directory, t: &Territory) -> Vec<Tag> {
    let mut tags = Vec::new();
    if let Some(c) = t.category.and_then(|c| dir.territory_tag(TagKind::Category, c)) {
        tags.push(tag_of(c, Icon::Map));
    }
    for l in t.labels.iter().filter_map(|l| dir.territory_tag(TagKind::Label, *l)) {
        tags.push(tag_of(l, Icon::Tag));
    }
    tags
}

/// The labels of an assignment as tags.
fn assignment_tags(dir: &Directory, a: &TerritoryAssignment) -> Vec<Tag> {
    a.labels.iter().filter_map(|l| dir.territory_tag(TagKind::Assignment, *l)).map(|l| tag_of(l, Icon::Tag)).collect()
}

/// "Assigned for more than 120 days (about 4 months)."
fn late_rule(dir: &Directory) -> String {
    let d = dir.territory_settings.late_days;
    tr!("territories-late-rule", days = d, months = months_text(d))
}

/// Tap to put assignment labels on or off.
#[component]
fn AssignmentLabelsField(selected: BTreeSet<u32>, onchange: EventHandler<BTreeSet<u32>>) -> Element {
    let state = use_app_state();
    let labels = state.directory().assignment_labels.clone();
    if labels.is_empty() {
        return rsx! {};
    }
    rsx! {
        Field { label: tr("common-labels"), help: tr("territories-assignment-labels-help"),
            Cluster { gap: Gap::Sm,
                for l in labels {
                    {
                        let on = selected.contains(&l.id);
                        let sel = selected.clone();
                        rsx! {
                            TagToggle {
                                key: "{l.id}",
                                label: l.name.clone(),
                                tone: l.color.tone(),
                                selected: on,
                                onclick: move |_| {
                                    let mut next = sel.clone();
                                    if !next.remove(&l.id) {
                                        next.insert(l.id);
                                    }
                                    onchange.call(next);
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

fn dnc_tag(t: &Territory) -> Option<Tag> {
    match t.do_not_calls.len() {
        0 => None,
        n => Some(Tag::new(tr!("territories-dnc-count", count = n), Tone::Error).with_icon(Icon::DoNotCall)),
    }
}

/// "available", "assigned" or "late".
fn status_of(dir: &Directory, t: &Territory, today: &str) -> &'static str {
    match dir.current_assignment(t.id) {
        None => "available",
        Some(a) if dir.is_late(a, today) => "late",
        Some(_) => "assigned",
    }
}

const FACET_CATEGORY: &str = "category";
const FACET_LABEL: &str = "label";
const FACET_STATUS: &str = "status";

fn matches_query(dir: &Directory, prefs: &Preferences, t: &Territory, q: &str) -> bool {
    let q = crate::people::fold(q.trim());
    if q.is_empty() {
        return true;
    }
    let mut hay = vec![t.title.clone(), t.description.clone().unwrap_or_default()];
    hay.extend(t.do_not_calls.iter().map(|d| d.address.clone()));
    hay.extend(t.shapes.iter().filter_map(|s| s.title.clone()));
    if let Some(a) = dir.current_assignment(t.id) {
        hay.push(name(dir, prefs, a.person));
    }
    hay.iter().any(|h| crate::people::fold(h).contains(&q))
}

fn matches_facet(dir: &Directory, t: &Territory, today: &str, facet: &str, chosen: &BTreeSet<String>) -> bool {
    if chosen.is_empty() {
        return true;
    }
    match facet {
        FACET_CATEGORY => chosen.contains(&t.category.map(|c| c.to_string()).unwrap_or_else(|| "none".into())),
        FACET_LABEL => t.labels.iter().any(|l| chosen.contains(&l.to_string())),
        FACET_STATUS => {
            let s = status_of(dir, t, today);
            chosen.contains(s) || (s == "late" && chosen.contains("assigned"))
        }
        _ => true,
    }
}

/// The territories that pass the search and filters (all but `except`).
fn filtered<'a>(dir: &'a Directory, prefs: &Preferences, query: &str, sel: &FilterSelection, except: Option<&str>) -> Vec<&'a Territory> {
    let today = today_iso();
    dir.territories_sorted()
        .into_iter()
        .filter(|t| matches_query(dir, prefs, t, query))
        .filter(|t| sel.iter().filter(|(f, _)| Some(f.as_str()) != except).all(|(f, chosen)| matches_facet(dir, t, &today, f, chosen)))
        .collect()
}

fn facets(dir: &Directory, prefs: &Preferences, query: &str, sel: &FilterSelection) -> Vec<Facet> {
    let today = today_iso();
    let count = |facet: &str, value: &str| {
        let one: BTreeSet<String> = std::iter::once(value.to_string()).collect();
        filtered(dir, prefs, query, sel, Some(facet)).iter().filter(|t| matches_facet(dir, t, &today, facet, &one)).count()
    };
    let mut out = Vec::new();
    out.push(Facet {
        id: FACET_STATUS.into(),
        label: tr("common-status"),
        icon: Icon::Assignment,
        options: [("available", "territories-status-available"), ("assigned", "territories-status-assigned"), ("late", "territories-status-late")]
            .iter()
            .map(|(v, l)| FacetOption { value: v.to_string(), label: tr(l), count: count(FACET_STATUS, v) })
            .collect(),
    });
    if !dir.territory_categories.is_empty() {
        let mut options: Vec<FacetOption> = dir.territory_categories.iter().map(|c| FacetOption { value: c.id.to_string(), label: c.name.clone(), count: count(FACET_CATEGORY, &c.id.to_string()) }).collect();
        options.push(FacetOption { value: "none".into(), label: tr("territories-no-category"), count: count(FACET_CATEGORY, "none") });
        out.push(Facet { id: FACET_CATEGORY.into(), label: tr("territories-category"), icon: Icon::Map, options });
    }
    if !dir.territory_labels.is_empty() {
        out.push(Facet {
            id: FACET_LABEL.into(),
            label: tr("territories-label"),
            icon: Icon::Tag,
            options: dir.territory_labels.iter().map(|c| FacetOption { value: c.id.to_string(), label: c.name.clone(), count: count(FACET_LABEL, &c.id.to_string()) }).collect(),
        });
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Cards (PDF)
// ---------------------------------------------------------------------------------------------

const CARD_W: f64 = 1000.0;
const CARD_H: f64 = 680.0;

/// Builds the card of a territory: reads the map tiles into an image when maps are on.
async fn card_of(dir: &Directory, prefs: &Preferences, congregation: &str, t: &Territory) -> crate::territory_card::Card {
    let tiles = dir.territory_settings.tiles();
    let pts: Vec<GeoPoint> = t.shapes.iter().flat_map(|s| s.points.iter().map(|p| GeoPoint::new(p.lat, p.lon))).collect();
    let max = tiles.as_ref().map(|t| t.max_zoom).unwrap_or(19);
    let cam = t.view.map(to_camera).or_else(|| fit_camera(&pts, CARD_W, CARD_H, max)).or_else(|| dir.territory_settings.home.map(to_camera));
    let (jpeg, shapes) = match cam {
        Some(cam) => {
            let jpeg = match &tiles {
                Some(src) => crate::platform::render_tiles(&tile_grid(src, cam, CARD_W, CARD_H), CARD_W as u32, CARD_H as u32).await,
                None => None,
            };
            let shapes = t
                .shapes
                .iter()
                .map(|s| (s.kind, s.points.iter().map(|p| to_pixels(cam, CARD_W, CARD_H, GeoPoint::new(p.lat, p.lon))).collect(), s.title.clone(), crate::territory_card::marker_rgb(s.color)))
                .collect();
            (jpeg, shapes)
        }
        None => (None, Vec::new()),
    };
    let labels: Vec<String> = t.labels.iter().filter_map(|l| dir.territory_tag(TagKind::Label, *l)).map(|l| l.name.clone()).collect();
    crate::territory_card::Card {
        title: t.title.clone(),
        congregation: congregation.into(),
        category: t.category.and_then(|c| dir.territory_tag(TagKind::Category, c)).map(|c| c.name.clone()).unwrap_or_default(),
        labels: labels.join(" · "),
        description: t.description.clone(),
        do_not_calls: t
            .do_not_calls
            .iter()
            .map(|d| {
                let mut parts = vec![d.address.clone()];
                parts.extend(d.note.clone());
                parts.extend(d.date.as_deref().map(|x| date(prefs, x)));
                parts.join(" · ")
            })
            .collect(),
        url: t.url.clone(),
        printed: tr!("territories-card-printed", date = date(prefs, &today_iso())),
        map: crate::territory_card::CardMap { jpeg, width: CARD_W, height: CARD_H, shapes, attribution: tiles.map(|t| t.attribution).unwrap_or_default() },
    }
}

/// Saves the cards of `ids` as one PDF.
fn export_cards(ids: Vec<u32>, file: String, toaster: Toaster) {
    let state = use_app_state();
    let dir = state.directory();
    let prefs = state.preferences();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    if ids.is_empty() {
        toaster.error(tr("territories-nothing-to-print"));
        return;
    }
    toaster.show(Tone::Info, tr!("territories-preparing-cards", count = ids.len()));
    spawn(async move {
        let mut cards = Vec::new();
        for id in ids {
            if let Some(t) = dir.territory(id) {
                cards.push(card_of(&dir, &prefs, &congregation, t).await);
            }
        }
        let bytes = crate::territory_card::cards_pdf(&cards);
        let name = format!("{}-{file}.pdf", crate::people::fold(&congregation).replace(' ', "-"));
        match crate::platform::save_file(&name, "application/pdf", &bytes) {
            Ok(m) => toaster.success(m),
            Err(m) => toaster.error(m),
        }
    });
}

fn registry_table(dir: &Directory, prefs: &Preferences, congregation: &str, list: &[&Territory]) -> crate::export::Table {
    let mut rows = Vec::new();
    for t in list {
        let history = dir.territory_history(t.id);
        if history.is_empty() {
            rows.push(vec![t.title.clone(), tr("territories-never-assigned"), String::new(), String::new(), String::new(), String::new()]);
        }
        for a in history {
            let days = days_between(&a.assigned, a.completed.as_deref().unwrap_or(&today_iso())).unwrap_or(0);
            rows.push(vec![
                t.title.clone(),
                name(dir, prefs, a.person),
                date(prefs, &a.assigned),
                a.completed.as_deref().map(|c| date(prefs, c)).unwrap_or_else(|| tr("territories-still-assigned")),
                days.to_string(),
                assignment_tags(dir, a).into_iter().map(|t| t.label).collect::<Vec<_>>().join(", "),
            ]);
        }
    }
    crate::export::Table {
        title: tr!("territories-registry-export-title", congregation = congregation),
        subtitle: tr!("territories-registry-export-subtitle", date = date(prefs, &today_iso())),
        columns: ["common-territory", "common-publisher", "territories-column-assigned", "territories-column-completed", "territories-column-days", "common-labels"].iter().map(|s| tr(s)).collect(),
        widths: vec![1.0, 2.0, 1.3, 1.3, 0.6, 1.8],
        rows,
    }
}

// ---------------------------------------------------------------------------------------------
// The page
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/territories`
#[component]
pub fn TerritoriesPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let navigator = navigator();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("common-territories"),
                EmptyState { icon: Icon::Lock, title: tr("territories-only-servant-title"), description: tr("territories-only-servant-description") }
            }
        };
    }
    let writer = state.can_write(PAGE);
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let tab = (state.terr_tab)();
    let part = (state.terr_part)();
    let query = (state.terr_query)();
    let sel = (state.terr_filters)();
    let list = filtered(&dir, &prefs, &query, &sel, None);
    let available = list.iter().filter(|t| dir.current_assignment(t.id).is_none()).count();
    let assigned = list.len() - available;
    let late = list.iter().filter(|t| status_of(&dir, t, &today) == "late").count();
    let ids: Vec<u32> = list.iter().map(|t| t.id).collect();
    let summary = tr!("territories-count", shown = list.len(), total = dir.territories.len());
    let facets = facets(&dir, &prefs, &query, &sel);

    let on_export = {
        let dir = dir.clone();
        let prefs = state.report_preferences();
        let congregation = congregation.clone();
        let ids = ids.clone();
        move |id: String| {
            if id == "cards" {
                export_cards(ids.clone(), "territory-cards".into(), toaster);
                return;
            }
            // Maps for other apps (Google Earth, My Maps, QGIS, OsmAnd…): the shapes only.
            if id == "geojson" || id == "kml" {
                let list: Vec<&Territory> = ids.iter().filter_map(|i| dir.territory(*i)).collect();
                let stem = crate::people::fold(&congregation).replace(' ', "-");
                let (name, mime, text) = if id == "kml" {
                    (format!("{stem}-territories.kml"), "application/vnd.google-earth.kml+xml", crate::territories::territories_kml(&dir, &list, &congregation))
                } else {
                    (format!("{stem}-territories.geojson"), "application/geo+json", crate::territories::territories_geojson(&dir, &list))
                };
                match crate::platform::save_file(&name, mime, text.as_bytes()) {
                    Ok(msg) => toaster.success(msg),
                    Err(msg) => toaster.error(msg),
                }
                return;
            }
            let Some(format) = id.strip_prefix("registry-").and_then(crate::export::Format::parse) else { return };
            let list: Vec<&Territory> = ids.iter().filter_map(|i| dir.territory(*i)).collect();
            let table = registry_table(&dir, &prefs, &congregation, &list);
            super::users::save_export(&table, format, &congregation, "territory-registry", toaster);
        }
    };
    let export = rsx! {
        MenuButton {
            label: tr("territories-export"),
            icon: Icon::Download,
            items: vec![
                MenuItem::new("cards", tr("territories-export-cards"), Icon::FilePdf).with_description(tr("territories-export-cards-description")),
                MenuItem::new("registry-pdf", tr("territories-export-registry-pdf"), Icon::FilePdf).with_description(tr("territories-export-registry-pdf-description")),
                MenuItem::new("geojson", tr("territories-export-geojson"), Icon::Map).with_description(tr("territories-export-geojson-description")),
                MenuItem::new("kml", tr("territories-export-kml"), Icon::Map).with_description(tr("territories-export-kml-description")),
            ],
            onselect: on_export,
        }
    };
    let actions = rsx! {
        if writer {
            ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("common-settings"), onclick: move |_| { navigator.push(Route::TerritorySettingsPage {}); } }
        }
        {export}
        if writer {
            ActionButton { action: Action::Add, label: tr("territories-add"), onclick: move |_| { navigator.push(Route::TerritoryNew {}); } }
        }
    };
    let late_text = late_rule(&dir);

    rsx! {
        Page {
            title: tr("common-territories"),
            subtitle: tr!("territories-page-subtitle", congregation = congregation.as_str()),
            actions,
            StickyBar {
                Segmented {
                    value: tab.clone(),
                    options: vec![
                        Segment { value: "assignments".into(), label: tr("common-assignments"), icon: Some(Icon::Assignment) },
                        Segment { value: "territories".into(), label: tr("common-territories"), icon: Some(Icon::Map) },
                        Segment { value: "statistics".into(), label: tr("territories-tab-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| state.terr_tab.set(v),
                }
                if tab == "assignments" {
                    Segmented {
                        value: part.clone(),
                        options: vec![
                            Segment { value: "assigned".into(), label: if late > 0 { tr!("territories-part-assigned-late", count = assigned, late = late) } else { tr!("territories-part-assigned", count = assigned) }, icon: Some(Icon::User) },
                            Segment { value: "available".into(), label: tr!("territories-part-available", count = available), icon: Some(Icon::Check) },
                            Segment { value: "registry".into(), label: tr("territories-registry"), icon: Some(Icon::History) },
                        ],
                        onchange: move |v: String| state.terr_part.set(v),
                    }
                }
            }
            if dir.territories.is_empty() {
                EmptyState {
                    icon: Icon::Map,
                    title: tr("territories-empty-title"),
                    description: if writer { tr("territories-empty-writer") } else { tr("territories-empty-reader") },
                }
            } else if tab == "statistics" {
                StatisticsTab {}
            } else {
                FilterBar {
                    query: query.clone(),
                    on_query: move |q| state.terr_query.set(q),
                    search_placeholder: tr("territories-search"),
                    facets,
                    selected: sel.clone(),
                    on_select: move |s| state.terr_filters.set(s),
                    summary,
                }
                if tab == "territories" {
                    TerritoriesTab { ids: ids.clone() }
                } else {
                    match part.as_str() {
                        "available" => rsx! { AvailablePart { ids: ids.clone(), writer } },
                        "registry" => rsx! { RegistryPart { ids: ids.clone(), writer } },
                        _ => rsx! {
                            if late > 0 {
                                Alert { tone: Tone::Warning, title: tr!("territories-late-count", count = late),
                                    {tr!("territories-late-shown-first", rule = late_text.as_str())}
                                }
                            }
                            AssignedPart { ids: ids.clone(), writer }
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn AvailablePart(ids: Vec<u32>, writer: bool) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let mut assigning = use_signal(|| None::<u32>);
    // Longest since it was worked first; never worked before everything.
    let mut list: Vec<(&Territory, Option<String>)> = ids.iter().filter_map(|i| dir.territory(*i)).filter(|t| dir.current_assignment(t.id).is_none()).map(|t| (t, dir.last_completed(t.id))).collect();
    list.sort_by(|a, b| a.1.cmp(&b.1));
    if list.is_empty() {
        return rsx! { EmptyState { icon: Icon::Check, title: tr("territories-all-assigned-title"), description: tr("territories-all-assigned-description") } };
    }
    rsx! {
        Text { tone: TextTone::Small, {tr("territories-available-order")} }
        Grid { cols: 3, gap: Gap::Sm,
            for (t, last) in list {
                {
                    let id = t.id;
                    let mut tags = territory_tags(&dir, t);
                    if let Some(d) = dnc_tag(t) {
                        tags.push(d);
                    }
                    let subtitle = match &last {
                        Some(l) => tr!("territories-last-completed-ago", date = date(&prefs, l), duration = duration_label(days_between(l, &today).unwrap_or(0))),
                        None => tr("territories-never-completed"),
                    };
                    rsx! {
                        RecordCard {
                            key: "{id}",
                            title: tr!("territories-territory-title", title = t.title.as_str()),
                            avatar: t.title.clone(),
                            subtitle,
                            tags,
                            onclick: move |_| if writer { assigning.set(Some(id)) } else { navigator.push(Route::TerritoryDetail { id }); },
                        }
                    }
                }
            }
        }
        if let Some(t) = assigning() {
            AssignDialog { territory: t, onclose: move |_| assigning.set(None) }
        }
    }
}

#[component]
fn AssignedPart(ids: Vec<u32>, writer: bool) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let mut returning = use_signal(|| None::<u32>);
    let mut list: Vec<(&Territory, &crate::territories::TerritoryAssignment)> = ids.iter().filter_map(|i| dir.territory(*i)).filter_map(|t| dir.current_assignment(t.id).map(|a| (t, a))).collect();
    // Late first, then the oldest.
    list.sort_by(|a, b| (!dir.is_late(a.1, &today), &a.1.assigned).cmp(&(!dir.is_late(b.1, &today), &b.1.assigned)));
    if list.is_empty() {
        return rsx! { EmptyState { icon: Icon::Map, title: tr("territories-none-assigned-title"), description: tr("territories-none-assigned-description") } };
    }
    rsx! {
        Grid { cols: 3, gap: Gap::Sm,
            for (t, a) in list {
                {
                    let id = t.id;
                    let aid = a.id;
                    let days = days_between(&a.assigned, &today).unwrap_or(0);
                    let mut tags = Vec::new();
                    if dir.is_late(a, &today) {
                        tags.push(Tag::new(tr!("territories-late-for", duration = duration_label(days)), Tone::Error).with_icon(Icon::Warning));
                    } else {
                        tags.push(Tag::new(duration_label(days), Tone::Neutral).with_icon(Icon::Clock));
                    }
                    tags.extend(assignment_tags(&dir, a));
                    tags.extend(territory_tags(&dir, t));
                    if let Some(d) = dnc_tag(t) {
                        tags.push(d);
                    }
                    rsx! {
                        RecordCard {
                            key: "{id}",
                            title: tr!("territories-territory-title", title = t.title.as_str()),
                            avatar: t.title.clone(),
                            subtitle: tr!("territories-person-since", name = name(&dir, &prefs, a.person), date = date(&prefs, &a.assigned)),
                            tags,
                            onclick: move |_| if writer { returning.set(Some(aid)) } else { navigator.push(Route::TerritoryDetail { id }); },
                        }
                    }
                }
            }
        }
        if let Some(a) = returning() {
            ReturnDialog { assignment: a, onclose: move |_| returning.set(None) }
        }
    }
}

#[component]
fn RegistryPart(ids: Vec<u32>, writer: bool) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    let mut editing = use_signal(|| None::<Option<u32>>);
    let list: Vec<&Territory> = ids.iter().filter_map(|i| dir.territory(*i)).collect();
    let columns: Vec<(String, String)> = list
        .iter()
        .map(|t| {
            let sub = match dir.last_completed(t.id) {
                Some(l) => tr!("territories-last-completed", date = date(&prefs, &l)),
                None => tr("territories-never-completed"),
            };
            (tr!("territories-territory-title", title = t.title.as_str()), sub)
        })
        .collect();
    let history: Vec<Vec<crate::territories::TerritoryAssignment>> = list.iter().map(|t| dir.territory_history(t.id).into_iter().cloned().collect()).collect();
    let cells: Vec<Vec<MatrixCell>> = history
        .iter()
        .map(|h| {
            h.iter()
                .map(|a| MatrixCell {
                    title: name(&dir, &prefs, a.person),
                    detail: match &a.completed {
                        Some(c) => format!("{} – {}", date(&prefs, &a.assigned), date(&prefs, c)),
                        None => tr!("territories-since", date = date(&prefs, &a.assigned)),
                    },
                    tone: match &a.completed {
                        Some(_) => Tone::Neutral,
                        None if dir.is_late(a, &today) => Tone::Error,
                        None => Tone::Info,
                    },
                    tags: assignment_tags(&dir, a),
                })
                .collect()
        })
        .collect();
    rsx! {
        Cluster { justify: Justify::Between,
            Text { tone: TextTone::Small, {tr("territories-registry-help")} }
            if writer {
                ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("territories-add-past-assignment"), onclick: move |_| editing.set(Some(None)) }
            }
        }
        MatrixTable {
            columns,
            cells,
            empty: tr("territories-never-assigned"),
            caption: tr("territories-registry-title"),
            on_select: if writer {
                Some(EventHandler::new(move |(c, r): (usize, usize)| {
                    if let Some(a) = history.get(c).and_then(|h| h.get(r)) {
                        editing.set(Some(Some(a.id)));
                    }
                }))
            } else {
                None
            },
        }
        if let Some(id) = editing() {
            AssignmentDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

#[component]
fn TerritoriesTab(ids: Vec<u32>) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let today = today_iso();
    // Without map images there is no map: the list only.
    let maps_on = dir.territory_settings.maps_on;
    let view = if maps_on { (state.terr_view)() } else { "list".to_string() };
    let list: Vec<&Territory> = ids.iter().filter_map(|i| dir.territory(*i)).collect();
    let shapes: Vec<MapShape> = list
        .iter()
        .flat_map(|t| {
            let tone = match status_of(&dir, t, &today) {
                "available" => MapTone::Success,
                "late" => MapTone::Error,
                _ => MapTone::Info,
            };
            let id = t.id.to_string();
            let title = t.title.clone();
            t.shapes.iter().filter(|s| s.kind == ShapeKind::Area).enumerate().map(move |(i, s)| MapShape {
                id: id.clone(),
                kind: theo_ui::ShapeKind::Area,
                points: s.points.iter().map(|p| GeoPoint::new(p.lat, p.lon)).collect(),
                label: if i == 0 { title.clone() } else { String::new() },
                tone,
            })
        })
        .collect();
    rsx! {
        if maps_on {
            Segmented {
                value: view.clone(),
                options: vec![
                    Segment { value: "list".into(), label: tr("territories-view-list"), icon: Some(Icon::Report) },
                    Segment { value: "map".into(), label: tr("territories-view-map"), icon: Some(Icon::Map) },
                ],
                onchange: move |v: String| state.terr_view.set(v),
            }
        }
        if list.is_empty() {
            EmptyState { icon: Icon::Search, title: tr("territories-no-match-title"), description: tr("territories-no-match-description") }
        } else if view == "map" {
            MapView {
                tiles: dir.territory_settings.tiles(),
                shapes,
                fallback: dir.territory_settings.home.map(to_camera).or_else(remembered_spot),
                size: MapSize::Lg,
                on_locate: remember_spot,
                locate_on_start: true,
                on_select: move |id: String| {
                    if let Ok(id) = id.parse::<u32>() {
                        navigator.push(Route::TerritoryDetail { id });
                    }
                },
            }
            Text { tone: TextTone::Small, {tr("territories-map-legend")} }
        } else {
            Grid { cols: 3, gap: Gap::Sm,
                for t in list {
                    {
                        let id = t.id;
                        let mut tags = territory_tags(&dir, t);
                        if let Some(d) = dnc_tag(t) {
                            tags.push(d);
                        }
                        if t.areas() == 0 {
                            tags.push(Tag::new(tr("territories-no-area"), Tone::Warning).with_icon(Icon::Map));
                        }
                        let status = match dir.current_assignment(id) {
                            Some(a) if dir.is_late(a, &today) => tr!("territories-person-late", name = name(&dir, &prefs, a.person)),
                            Some(a) => name(&dir, &prefs, a.person),
                            None => tr("territories-status-available"),
                        };
                        rsx! {
                            RecordCard {
                                key: "{id}",
                                title: tr!("territories-territory-title", title = t.title.as_str()),
                                avatar: t.title.clone(),
                                subtitle: status,
                                tags,
                                onclick: move |_| { navigator.push(Route::TerritoryDetail { id }); },
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Dialogs: assign, return, correct the registry
// ---------------------------------------------------------------------------------------------

/// Filters of the publisher list, as in the other assignments (type, appointment, group…).
const PICK_FACETS: [&str; 5] = [crate::people::FACET_TYPE, crate::people::FACET_APPOINTMENT, crate::people::FACET_GROUP, crate::people::FACET_GENDER, crate::people::FACET_LABELS];

/// Chooses the publisher of a territory: search and filters like the other assignments, people
/// without a territory first, how many each has, and who is away.
#[component]
fn PublisherPicker(selected: String, onchange: EventHandler<String>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let today = today_iso();
    let pool: Vec<&crate::people::Person> = dir.territory_people();
    let facets = crate::people::facets_for(&dir, &pool, &query(), &sel(), crate::people::standard_facets(&dir, &PICK_FACETS), &[]);
    let shown: Vec<&crate::people::Person> = crate::people::filter_pool(&dir, &pool, &query(), &sel(), &[], &prefs);
    let summary = tr!("people-people-shown", shown = shown.len(), total = pool.len());
    let row = |p: &&crate::people::Person| {
        let n = dir.my_territories(p.id).len();
        let mut r = Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(if n == 0 { tr("territories-has-none") } else { tr!("territories-has-count", count = n) });
        if dir.is_away(p.id, &today) {
            r = r.with_tag(Tag::new(tr("meetings-away"), Tone::Error).with_icon(Icon::Absence));
        }
        r
    };
    let groups: Vec<RowGroup> = vec![
        RowGroup { title: tr("territories-group-without"), rows: shown.iter().filter(|p| dir.my_territories(p.id).is_empty()).map(row).collect() },
        RowGroup { title: tr("territories-group-with"), rows: shown.iter().filter(|p| !dir.my_territories(p.id).is_empty()).map(row).collect() },
    ]
    .into_iter()
    .filter(|g| !g.rows.is_empty())
    .collect();
    rsx! {
        FilterBar {
            query: query(),
            on_query: move |q| query.set(q),
            search_placeholder: tr("common-search-by-name"),
            facets,
            selected: sel(),
            on_select: move |v| sel.set(v),
            summary,
        }
        if groups.is_empty() {
            Text { tone: TextTone::Muted, {tr("territories-no-publisher-match")} }
        } else {
            ChoiceList {
                groups,
                selected: (!selected.is_empty()).then(|| selected.clone()),
                on_choose: move |v: Option<String>| onchange.call(v.unwrap_or_default()),
            }
        }
    }
}

#[component]
fn AssignDialog(territory: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut person = use_signal(String::new);
    let mut when = use_signal(today_iso);
    let mut labels = use_signal(BTreeSet::<u32>::new);
    let mut error = use_signal(|| None::<String>);
    let Some(t) = dir.territory(territory).cloned() else { return rsx! {} };
    let last = dir.last_completed(territory);
    let save = move |_| {
        let Ok(p) = person().parse::<u32>() else {
            error.set(Some(tr("territories-choose-publisher-error")));
            return;
        };
        let chosen = labels();
        match state.update_directory(|d| d.assign_territory(territory, p, &when()).inspect(|id| d.set_assignment_labels(*id, &chosen))) {
            Ok(_) => {
                toaster.success(tr("territories-assigned-toast"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("territories-assign-title", title = t.title.as_str()),
            description: match &last {
                Some(l) => tr!("territories-last-completed-sentence", date = date(&prefs, l)),
                None => tr("territories-never-completed-sentence"),
            },
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, label: tr("territories-assign"), onclick: save }
            },
            Stack {
                if !t.do_not_calls.is_empty() {
                    Alert { tone: Tone::Error, title: tr!("territories-dnc-count", count = t.do_not_calls.len()), {tr("territories-dnc-remind")} }
                }
                Field { label: tr("common-publisher"), required: true, error: error() }
                PublisherPicker { selected: person(), onchange: move |v| { person.set(v); error.set(None); } }
                Field { label: tr("territories-assigned-on"),
                    TextInput { kind: InputKind::Date, value: when(), oninput: move |v| when.set(v) }
                }
                AssignmentLabelsField { selected: labels(), onchange: move |l| labels.set(l) }
                TextLink { icon: Icon::ArrowRight, onclick: move |_| { navigator.push(Route::TerritoryDetail { id: territory }); }, {tr("territories-open-territory")} }
            }
        }
    }
}

#[component]
fn ReturnDialog(assignment: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut when = use_signal(today_iso);
    let mut error = use_signal(|| None::<String>);
    let mut correcting = use_signal(|| false);
    let mut labels = use_signal(|| dir.territory_assignment(assignment).map(|a| a.labels.clone()).unwrap_or_default());
    let Some(a) = dir.territory_assignment(assignment).cloned() else { return rsx! {} };
    let Some(t) = dir.territory(a.territory).cloned() else { return rsx! {} };
    let today = today_iso();
    let days = days_between(&a.assigned, &today).unwrap_or(0);
    let late = dir.is_late(&a, &today);
    let save = move |_| match state.update_directory(|d| {
        d.set_assignment_labels(assignment, &labels());
        d.complete_territory(assignment, &when())
    }) {
        Ok(()) => {
            toaster.success(tr("territories-completed-toast"));
            onclose.call(());
        }
        Err(e) => error.set(Some(e)),
    };
    if correcting() {
        return rsx! { AssignmentDialog { id: Some(assignment), onclose: move |_| onclose.call(()) } };
    }
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("territories-territory-title", title = t.title.as_str()),
            description: tr!("territories-has-it-since", name = name(&dir, &prefs, a.person), date = date(&prefs, &a.assigned), duration = duration_label(days)),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Done, label: tr("territories-completed"), onclick: save }
            },
            Stack {
                if late {
                    Alert { tone: Tone::Error, title: tr("territories-status-late"), {late_rule(&dir)} }
                }
                Field { label: tr("territories-completed-on"), error: error(), help: tr("territories-completed-help"),
                    TextInput { kind: InputKind::Date, value: when(), oninput: move |v| { when.set(v); error.set(None); } }
                }
                AssignmentLabelsField { selected: labels(), onchange: move |l| labels.set(l) }
                Cluster { gap: Gap::Md,
                    TextLink { icon: Icon::Edit, onclick: move |_| correcting.set(true), {tr("territories-correct-assignment")} }
                    TextLink { icon: Icon::ArrowRight, onclick: move |_| { navigator.push(Route::TerritoryDetail { id: t.id }); }, {tr("territories-open-territory")} }
                }
            }
        }
    }
}

/// Adds a past assignment (`id` None) or corrects a line of the registry.
#[component]
fn AssignmentDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.territory_assignment(i).cloned());
    let mut territory = use_signal(|| existing.as_ref().map(|a| a.territory.to_string()).unwrap_or_default());
    let mut person = use_signal(|| existing.as_ref().map(|a| a.person.to_string()).unwrap_or_default());
    let mut assigned = use_signal(|| existing.as_ref().map(|a| a.assigned.clone()).unwrap_or_default());
    let mut completed = use_signal(|| existing.as_ref().and_then(|a| a.completed.clone()).unwrap_or_default());
    let mut labels = use_signal(|| existing.as_ref().map(|a| a.labels.clone()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let mut territories = vec![SelectOption::new("", tr("territories-choose-territory"))];
    territories.extend(dir.territories_sorted().iter().map(|t| SelectOption::new(t.id.to_string(), tr!("territories-territory-title", title = t.title.as_str()))));
    let save = move |_| {
        let (Ok(t), Ok(p)) = (territory().parse::<u32>(), person().parse::<u32>()) else {
            error.set(Some(tr("territories-choose-both")));
            return;
        };
        let done = completed();
        let done = (!done.trim().is_empty()).then_some(done);
        let chosen = labels();
        let r = state.update_directory(|d| match id {
            Some(i) => d.update_territory_assignment(i, p, &assigned(), done.as_deref()).inspect(|_| d.set_assignment_labels(i, &chosen)),
            None => d.assign_territory(t, p, &assigned()).and_then(|i| {
                d.set_assignment_labels(i, &chosen);
                match done.as_deref() {
                    Some(c) => d.complete_territory(i, c).inspect_err(|_| d.delete_territory_assignment(i)),
                    None => Ok(()),
                }
            }),
        });
        match r {
            Ok(()) => {
                toaster.success(tr("territories-registry-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if id.is_some() { tr("territories-correct-title") } else { tr("territories-add-past-assignment") },
            description: tr("territories-assignment-dialog-description"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: id.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if id.is_none() {
                    Field { label: tr("common-territory"), required: true,
                        Select { value: territory(), options: territories, onchange: move |v| territory.set(v) }
                    }
                }
                Field { label: tr("common-publisher"), required: true }
                PublisherPicker { selected: person(), onchange: move |v| person.set(v) }
                Grid { cols: 2,
                    Field { label: tr("territories-assigned-on"), required: true,
                        TextInput { kind: InputKind::Date, value: assigned(), oninput: move |v| assigned.set(v) }
                    }
                    Field { label: tr("territories-completed-on"), help: tr("territories-completed-empty-help"),
                        TextInput { kind: InputKind::Date, value: completed(), oninput: move |v| completed.set(v) }
                    }
                }
                AssignmentLabelsField { selected: labels(), onchange: move |l| labels.set(l) }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("territories-delete-line-title"),
            message: tr("territories-delete-line-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_territory_assignment(i));
                }
                confirm.set(false);
                toaster.success(tr("territories-line-deleted"));
                onclose.call(());
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Statistics
// ---------------------------------------------------------------------------------------------

#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut period = use_signal(|| "12".to_string());
    let today = today_iso();
    let from = match period().as_str() {
        "12" => crate::territories::add_months(&today, -12),
        "24" => crate::territories::add_months(&today, -24),
        _ => None,
    };
    let s = dir.territory_stats(from.as_deref());
    let per_person = dir.territories_per_person(from.as_deref());
    let top = per_person.iter().map(|r| r.1 + r.2).max().unwrap_or(1).max(1);
    let coverage = (s.covered * 100).checked_div(s.total).unwrap_or(0);
    let per_tag = |kind: TagKind| -> Vec<(String, usize, Tone)> {
        let mut v: Vec<(String, usize, Tone)> = dir
            .territory_tags(kind)
            .iter()
            .map(|l| {
                let n = dir.territories.iter().filter(|t| if kind == TagKind::Category { t.category == Some(l.id) } else { t.labels.contains(&l.id) }).count();
                (l.name.clone(), n, l.color.tone())
            })
            .collect();
        if kind == TagKind::Category {
            let none = dir.territories.iter().filter(|t| t.category.is_none()).count();
            if none > 0 {
                v.push((tr("territories-no-category"), none, Tone::Neutral));
            }
        }
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        v
    };
    let categories = per_tag(TagKind::Category);
    let labels = per_tag(TagKind::Label);
    // Not worked the longest (available or assigned): never first.
    let mut waiting: Vec<(String, Option<String>)> = dir.territories_sorted().iter().map(|t| (t.title.clone(), dir.last_completed(t.id))).collect();
    waiting.sort_by(|a, b| a.1.cmp(&b.1));
    let total = s.total.max(1);
    // Chooses the wording of the period in the texts below.
    let pk = match period().as_str() {
        "12" => "last12",
        "24" => "last24",
        _ => "all",
    };

    rsx! {
        Segmented {
            value: period(),
            options: vec![
                Segment { value: "12".into(), label: tr("territories-stats-last-12"), icon: Some(Icon::Calendar) },
                Segment { value: "24".into(), label: tr("territories-stats-last-24"), icon: Some(Icon::History) },
                Segment { value: "all".into(), label: tr("common-all"), icon: Some(Icon::Chart) },
            ],
            onchange: move |v: String| period.set(v),
        }
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("common-territories"), value: s.total.to_string(), icon: Icon::Map, delta: tr!("territories-stats-assigned-available", assigned = s.assigned, available = s.total - s.assigned) } }
            Card { StatTile { label: tr("territories-status-late"), value: s.late.to_string(), icon: Icon::Warning, delta: tr!("territories-stats-over-days", days = dir.territory_settings.late_days), trend: if s.late > 0 { Trend::Down } else { Trend::Flat } } }
            Card { StatTile { label: tr("territories-stats-average"), value: s.average_days.map(duration_label).unwrap_or_else(|| "–".into()), icon: Icon::Clock, delta: tr!("territories-stats-completed-in-period", period = pk, count = s.completed) } }
            Card { StatTile { label: tr("territories-stats-covered"), value: format!("{coverage}%"), icon: Icon::Check, delta: tr!("territories-stats-covered-in-period", period = pk, covered = s.covered, total = s.total) } }
        }
        Grid { cols: 2,
            Stack {
                Card { title: tr("territories-stats-per-category"), icon: Icon::Map,
                    if categories.is_empty() {
                        Text { tone: TextTone::Muted, {tr("territories-stats-no-categories")} }
                    } else {
                        Stack { gap: Gap::Sm,
                            for (i, (label, n, tone)) in categories.iter().enumerate() {
                                ProgressRow { key: "{i}", label: label.clone(), detail: format!("{n}"), value: *n as f64, max: total as f64, tone: *tone }
                            }
                        }
                    }
                }
                Card { title: tr("territories-stats-per-label"), icon: Icon::Tag,
                    if labels.is_empty() {
                        Text { tone: TextTone::Muted, {tr("territories-stats-no-labels")} }
                    } else {
                        Stack { gap: Gap::Sm,
                            for (i, (label, n, tone)) in labels.iter().enumerate() {
                                ProgressRow { key: "{i}", label: label.clone(), detail: format!("{n}"), value: *n as f64, max: total as f64, tone: *tone }
                            }
                        }
                    }
                }
            }
            Stack {
                Card { title: tr("territories-stats-not-worked"), icon: Icon::History,
                    ItemList {
                        items: waiting
                            .iter()
                            .take(6)
                            .map(|(title, last)| ListEntry {
                                icon: if last.is_none() { Icon::Warning } else { Icon::Map },
                                title: tr!("territories-territory-title", title = title.as_str()),
                                subtitle: match last {
                                    Some(l) => tr!("territories-last-completed", date = date(&prefs, l)),
                                    None => tr("territories-never-completed"),
                                },
                                meta: last.as_deref().and_then(|l| days_between(l, &today)).map(duration_label).unwrap_or_default(),
                            })
                            .collect::<Vec<_>>(),
                    }
                }
                {
                    let per_label = dir.assignments_per_label(from.as_deref());
                    let top_label = per_label.iter().map(|x| x.1).max().unwrap_or(1).max(1);
                    rsx! {
                        Card { title: tr("territories-stats-per-assignment-label"), icon: Icon::Tag,
                            if per_label.is_empty() {
                                Text { tone: TextTone::Muted, {tr("territories-stats-no-assignment-labels")} }
                            } else {
                                Stack { gap: Gap::Sm,
                                    Text { tone: TextTone::Small, {tr!("territories-stats-given-out", period = pk)} }
                                    for (l, n) in per_label.iter() {
                                        if let Some(label) = dir.territory_tag(TagKind::Assignment, *l) {
                                            ProgressRow { key: "{l}", label: label.name.clone(), detail: format!("{n}"), value: *n as f64, max: top_label as f64, tone: label.color.tone() }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Card { title: tr("territories-stats-per-publisher"), icon: Icon::Users,
                    if per_person.is_empty() {
                        Text { tone: TextTone::Muted, {tr!("territories-stats-nobody", period = pk)} }
                    } else {
                        Stack { gap: Gap::Sm,
                            Text { tone: TextTone::Small, {tr!("territories-stats-per-publisher-help", period = pk)} }
                            for (p, done, now) in per_person.iter().take(12) {
                                ProgressRow {
                                    key: "{p}",
                                    label: name(&dir, &prefs, *p),
                                    detail: tr!("territories-stats-done", count = *done),
                                    value: (*done + *now) as f64,
                                    max: top as f64,
                                    note: (*now > 0).then(|| tr!("territories-stats-has-now", count = *now)),
                                    tone: Tone::Neutral,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// One territory
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/territories/:id`: the map, the do-not-calls, details and history. Also for the
/// publisher who has it (from *My territories*).
#[component]
pub fn TerritoryDetail(id: u32) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let navigator = navigator();
    let prefs = state.preferences();
    let dir = state.directory();
    let reader = state.can_read(PAGE);
    let writer = state.can_write(PAGE);
    let mine = state.sees_own_territories() && state.me().is_some_and(|me| dir.has_territory(me, id));
    let mut assigning = use_signal(|| false);
    let mut returning = use_signal(|| None::<u32>);
    let back = if reader {
        (tr("common-territories"), EventHandler::new(move |_| { navigator.push(Route::TerritoriesPage {}); }))
    } else {
        (tr("reports-widget-my-territories"), EventHandler::new(move |_| { navigator.push(Route::MyTerritoriesPage {}); }))
    };
    let Some(t) = dir.territory(id).cloned().filter(|_| reader || mine) else {
        return rsx! {
            Page { title: tr("common-territory"), back,
                EmptyState { icon: Icon::Lock, title: tr("territories-not-available-title"), description: tr("territories-not-available-description") }
            }
        };
    };
    let today = today_iso();
    let current = dir.current_assignment(id).cloned();
    let history: Vec<crate::territories::TerritoryAssignment> = dir.territory_history(id).into_iter().filter(|a| a.completed.is_some()).cloned().collect();
    let tags = territory_tags(&dir, &t);
    let subtitle = {
        let mut parts: Vec<String> = Vec::new();
        if let Some(c) = t.category.and_then(|c| dir.territory_tag(TagKind::Category, c)) {
            parts.push(c.name.clone());
        }
        parts.push(match &current {
            Some(a) => tr!("territories-held-since", name = name(&dir, &prefs, a.person), date = date(&prefs, &a.assigned)),
            None => tr("territories-status-available"),
        });
        parts.join(" · ")
    };
    let title = t.title.clone();
    // Directions to the middle of the territory, in the device's map app.
    let directions = {
        let areas: Vec<&crate::territories::Point> = t.shapes.iter().filter(|s| s.kind == ShapeKind::Area).flat_map(|s| s.points.iter()).collect();
        let pts: Vec<&crate::territories::Point> = if areas.is_empty() { t.shapes.iter().flat_map(|s| s.points.iter()).collect() } else { areas };
        (!pts.is_empty()).then(|| {
            let n = pts.len() as f64;
            let lat = pts.iter().map(|p| p.lat).sum::<f64>() / n;
            let lon = pts.iter().map(|p| p.lon).sum::<f64>() / n;
            crate::platform::directions_url(lat, lon, &tr!("territories-territory-title", title = t.title.as_str()))
        })
    };
    rsx! {
        Page {
            title: tr!("territories-territory-title", title = t.title.as_str()),
            subtitle,
            back,
            actions: rsx! {
                if let Some(href) = directions.clone() {
                    LinkButton { href, label: tr("territories-directions"), icon: Icon::Directions }
                }
                ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, label: tr("territories-card-pdf"), onclick: move |_| export_cards(vec![id], format!("territory-{}", crate::people::fold(&title).replace(' ', "-")), toaster) }
                if writer {
                    ActionButton { action: Action::Edit, onclick: move |_| { navigator.push(Route::TerritoryEdit { id }); } }
                }
            },
            if !t.do_not_calls.is_empty() {
                Alert { tone: Tone::Error, title: tr!("territories-dnc-title", count = t.do_not_calls.len()),
                    Stack { gap: Gap::Xs,
                        for (i, d) in t.do_not_calls.iter().enumerate() {
                            Text { key: "{i}",
                                strong { "{d.address}" }
                                if let Some(n) = &d.note { " · {n}" }
                                if let Some(x) = &d.date { " · {date(&prefs, x)}" }
                            }
                        }
                    }
                }
            }
            if !tags.is_empty() {
                Cluster { gap: Gap::Sm,
                    for (i, tg) in tags.iter().enumerate() {
                        Badge { key: "{i}", tone: tg.tone, icon: tg.icon.unwrap_or(Icon::Tag), "{tg.label}" }
                    }
                }
            }
            if dir.territory_settings.maps_on && t.shapes.is_empty() {
                Alert { tone: Tone::Info, title: tr("territories-no-map-title"), if writer { {tr("territories-no-map-writer")} } else { {tr("territories-no-map-reader")} } }
            }
            if dir.territory_settings.maps_on {
            MapView {
                tiles: dir.territory_settings.tiles(),
                shapes: to_map_shapes(&t.shapes),
                camera: t.view.map(to_camera),
                fallback: dir.territory_settings.home.map(to_camera).or_else(remembered_spot),
                size: MapSize::Lg,
                on_locate: remember_spot,
                on_save_view: if writer {
                    Some(EventHandler::new(move |cam: MapCamera| {
                        state.update_directory(|d| d.set_territory_view(id, Some(from_camera(cam))));
                        toaster.success(tr("territories-view-saved"));
                    }))
                } else {
                    None
                },
            }
            }
            Grid { cols: 2,
                Card { title: tr("common-details"), icon: Icon::Note,
                    Stack { gap: Gap::Sm,
                        match &t.description {
                            Some(d) => rsx! { Text { "{d}" } },
                            None => rsx! { Text { tone: TextTone::Muted, {tr("territories-no-description")} } },
                        }
                        if let Some(u) = t.url.clone() {
                            ExternalLink { href: u.clone(), "{u}" }
                        }
                        {
                            let markers: Vec<String> = t.shapes.iter().filter(|s| s.kind == ShapeKind::Marker).filter_map(|s| s.title.clone()).collect();
                            rsx! {
                                if !markers.is_empty() {
                                    Text { tone: TextTone::Small, {tr!("territories-markers", list = markers.join(" · "))} }
                                }
                            }
                        }
                    }
                }
                Card { title: tr("common-assignment"), icon: Icon::Assignment,
                    Stack { gap: Gap::Sm,
                        match &current {
                            Some(a) => {
                                let late = dir.is_late(a, &today);
                                let aid = a.id;
                                rsx! {
                                    Cluster { justify: Justify::Between,
                                        Text { strong { "{name(&dir, &prefs, a.person)}" } " · " {tr!("territories-since-date", date = date(&prefs, &a.assigned))} }
                                        if late {
                                            Badge { tone: Tone::Error, icon: Icon::Warning, {tr("territories-status-late")} }
                                        }
                                    }
                                    if writer {
                                        Cluster { gap: Gap::Sm,
                                            ActionButton { action: Action::Done, variant: ButtonVariant::Secondary, label: tr("territories-completed-ellipsis"), onclick: move |_| returning.set(Some(aid)) }
                                        }
                                    }
                                }
                            }
                            None => rsx! {
                                Text { tone: TextTone::Muted, {tr("territories-available-sentence")} }
                                if writer {
                                    Cluster { gap: Gap::Sm,
                                        ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("territories-assign-ellipsis"), onclick: move |_| assigning.set(true) }
                                    }
                                }
                            },
                        }
                        if reader {
                            if history.is_empty() {
                                Text { tone: TextTone::Small, {tr("territories-never-completed-sentence")} }
                            } else {
                                ItemList {
                                    items: history
                                        .iter()
                                        .take(8)
                                        .map(|a| ListEntry {
                                            icon: Icon::History,
                                            title: name(&dir, &prefs, a.person),
                                            subtitle: {
                                                let mut t = format!("{} – {}", date(&prefs, &a.assigned), a.completed.as_deref().map(|c| date(&prefs, c)).unwrap_or_default());
                                                for l in assignment_tags(&dir, a) {
                                                    t.push_str(&format!(" · {}", l.label));
                                                }
                                                t
                                            },
                                            meta: a.completed.as_deref().and_then(|c| days_between(&a.assigned, c)).map(duration_label).unwrap_or_default(),
                                        })
                                        .collect::<Vec<_>>(),
                                }
                            }
                        }
                    }
                }
            }
        }
        if assigning() {
            AssignDialog { territory: id, onclose: move |_| assigning.set(false) }
        }
        if let Some(a) = returning() {
            ReturnDialog { assignment: a, onclose: move |_| returning.set(None) }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Editor
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/territories/new`
#[component]
pub fn TerritoryNew() -> Element {
    rsx! { TerritoryEditor { id: None } }
}

/// `/app/ministry/territories/:id/edit`
#[component]
pub fn TerritoryEdit(id: u32) -> Element {
    rsx! { TerritoryEditor { key: "{id}", id: Some(id) } }
}

#[component]
fn TerritoryEditor(id: Option<u32>) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let toaster = use_toaster();
    let dir = state.directory();
    let existing = id.and_then(|n| dir.territory(n).cloned());
    let mut draft = use_signal(|| existing.as_ref().map(TerritoryDraft::from_territory).unwrap_or_default());
    // Without shapes yet (a new territory), the map starts where the user last was: territories
    // made one after another are usually close together.
    let start_spot = use_hook(|| if draft.peek().shapes.is_empty() { remembered_spot() } else { None });
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm_delete = use_signal(|| false);
    let mut managing = use_signal(|| None::<TagKind>);
    // Re-creates the map after an import, so it fits the new shapes.
    let mut map_key = use_signal(|| 0u32);
    let back_to = move || match id {
        Some(id) => Route::TerritoryDetail { id },
        None => Route::TerritoriesPage {},
    };
    let back = (if id.is_some() { tr("common-territory") } else { tr("common-territories") }, EventHandler::new(move |_| { navigator.push(back_to()); }));
    if !state.can_write(PAGE) {
        return rsx! {
            Page { title: tr("common-territory"), back,
                EmptyState { icon: Icon::Lock, title: tr("territories-only-servant-edit-title"), description: tr("territories-ask-write-access") }
            }
        };
    }
    if id.is_some() && existing.is_none() {
        return rsx! {
            Page { title: tr("territories-not-found-page"), back,
                EmptyState { icon: Icon::Search, title: tr("territories-not-found-title"), description: tr("territories-not-found-description") }
            }
        };
    }
    let d = draft();
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let mut save = move || {
        let d = draft();
        match state.update_directory(|dir| dir.save_territory(id, &d)) {
            Ok(saved) => {
                toaster.success(if id.is_some() { tr("territories-saved") } else { tr("territories-added") });
                navigator.replace(Route::TerritoryDetail { id: saved });
            }
            Err(e) => {
                toaster.error(e.first().map(|x| x.1.clone()).unwrap_or_default());
                errors.set(e);
            }
        }
    };
    let mut categories = vec![SelectOption::new("", tr("territories-no-category"))];
    categories.extend(dir.territory_categories.iter().map(|c| SelectOption::new(c.id.to_string(), c.name.clone())));
    let others: Vec<MapShape> = dir
        .territories
        .iter()
        .filter(|o| Some(o.id) != id)
        .flat_map(|o| o.shapes.iter().filter(|s| s.kind == ShapeKind::Area).map(|s| MapShape { id: String::new(), kind: theo_ui::ShapeKind::Area, points: s.points.iter().map(|p| GeoPoint::new(p.lat, p.lon)).collect(), label: o.title.clone(), tone: MapTone::Muted }))
        .collect();
    let counts = (
        d.shapes.iter().filter(|s| s.kind == ShapeKind::Area).count(),
        d.shapes.iter().filter(|s| s.kind == ShapeKind::Line).count(),
        d.shapes.iter().filter(|s| s.kind == ShapeKind::Marker).count(),
    );
    let geojson_title = d.title.clone();
    let shape_counts = tr!("territories-shape-counts", areas = counts.0, lines = counts.1, markers = counts.2);
    rsx! {
        Page {
            title: existing.as_ref().map(|t| tr!("territories-edit-title", title = t.title.as_str())).unwrap_or_else(|| tr("territories-new-title")),
            subtitle: tr("territories-editor-subtitle"),
            back,
            actions: rsx! {
                if id.is_some() {
                    ActionButton { action: Action::Delete, variant: ButtonVariant::Secondary, onclick: move |_| confirm_delete.set(true) }
                }
                ActionButton { action: Action::Cancel, variant: ButtonVariant::Secondary, onclick: move |_| { navigator.push(back_to()); } }
                ActionButton { action: Action::Save, onclick: move |_| save() }
            },
            Card { title: tr("common-territory"), icon: Icon::Map,
                Grid { cols: 2,
                    Field { label: tr("territories-title-field"), required: true, error: err("title"), help: tr("territories-title-help"),
                        TextInput { value: d.title.clone(), placeholder: tr("territories-title-placeholder"), oninput: move |v| { draft.write().title = v; errors.write().retain(|e| e.0 != "title"); } }
                    }
                    Field { label: tr("territories-category"),
                        Select { value: d.category.map(|c| c.to_string()).unwrap_or_default(), options: categories, onchange: move |v: String| draft.write().category = v.parse().ok() }
                    }
                }
                Field { label: tr("common-labels"),
                    Stack { gap: Gap::Sm,
                        if dir.territory_labels.is_empty() {
                            Text { tone: TextTone::Muted, {tr("territories-no-labels")} }
                        } else {
                            Cluster { gap: Gap::Sm,
                                for l in dir.territory_labels.iter().cloned() {
                                    TagToggle {
                                        key: "{l.id}",
                                        label: l.name.clone(),
                                        tone: l.color.tone(),
                                        selected: d.labels.contains(&l.id),
                                        onclick: move |_| {
                                            let mut w = draft.write();
                                            if !w.labels.remove(&l.id) {
                                                w.labels.insert(l.id);
                                            }
                                        },
                                    }
                                }
                            }
                        }
                        Cluster { gap: Gap::Sm,
                            ActionButton { action: Action::ManageLabels, variant: ButtonVariant::Ghost, label: tr("territories-categories"), onclick: move |_| managing.set(Some(TagKind::Category)) }
                            ActionButton { action: Action::ManageLabels, variant: ButtonVariant::Ghost, label: tr("common-labels"), onclick: move |_| managing.set(Some(TagKind::Label)) }
                        }
                    }
                }
                Field { label: tr("common-description"),
                    TextArea { value: d.description.clone(), rows: 3, placeholder: tr("territories-description-placeholder"), oninput: move |v| draft.write().description = v }
                }
                Field { label: tr("territories-link"), error: err("url"), help: tr("territories-link-help"),
                    TextInput { kind: InputKind::Url, value: d.url.clone(), placeholder: "https://", oninput: move |v| { draft.write().url = v; errors.write().retain(|e| e.0 != "url"); } }
                }
            }
            if dir.territory_settings.maps_on {
            Card { title: tr("territories-map"), icon: Icon::Area,
                Text { tone: TextTone::Small,
                    {tr("territories-draw-help")}
                }
{
                rsx! { MapView {
                    key: "{map_key}",
                    tiles: dir.territory_settings.tiles(),
                    shapes: to_map_shapes(&d.shapes),
                    background: others,
                    camera: d.view.map(to_camera).or(start_spot),
                    fallback: dir.territory_settings.home.map(to_camera).or_else(remembered_spot),
                    size: MapSize::Lg,
                    on_locate: remember_spot,
                    locate_on_start: true,
                    on_change: move |shapes: Vec<MapShape>| draft.write().shapes = from_map_shapes(&shapes),
                    on_save_view: move |cam: MapCamera| {
                        draft.write().view = Some(from_camera(cam));
                        toaster.success(tr("territories-default-view-set"));
                    },
                } }
                }
                Cluster { justify: Justify::Between,
                    Text { tone: TextTone::Small,
                        "{shape_counts} · "
                        if d.view.is_some() { {tr("territories-default-view-chosen")} } else { {tr("territories-default-view-fit")} }
                    }
                    Cluster { gap: Gap::Sm,
                        if d.view.is_some() {
                            ActionButton { action: Action::Undo, variant: ButtonVariant::Ghost, label: tr("territories-fit-shapes"), onclick: move |_| draft.write().view = None }
                        }
                        FileButton {
                            label: tr("territories-import"),
                            icon: Icon::Upload,
                            accept: ".geojson,.json,.kml",
                            on_file: move |(_, bytes): (String, Vec<u8>)| {
                                match import_shapes(&String::from_utf8_lossy(&bytes)) {
                                    Ok(shapes) => {
                                        let n = shapes.len();
                                        draft.write().shapes.extend(shapes);
                                        map_key += 1;
                                        toaster.success(tr!("territories-imported", count = n));
                                    }
                                    Err(e) => toaster.error(e),
                                }
                            },
                        }
                        if id.is_some() {
                            ActionButton {
                                action: Action::Export,
                                variant: ButtonVariant::Ghost,
                                label: "GeoJSON",
                                onclick: move |_| {
                                    if let Some(json) = id.and_then(|i| state.directory().territory_geojson(i)) {
                                        let file = format!("territory-{}.geojson", crate::people::fold(&geojson_title).replace(' ', "-"));
                                        match crate::platform::save_file(&file, "application/geo+json", json.as_bytes()) {
                                            Ok(m) => toaster.success(m),
                                            Err(m) => toaster.error(m),
                                        }
                                    }
                                },
                            }
                        }
                    }
                }
            }
            }
            Card { title: tr("territories-do-not-call"), icon: Icon::DoNotCall,
                Text { tone: TextTone::Small, {tr("territories-dnc-help")} }
                if let Some(e) = err("do_not_calls") {
                    Alert { tone: Tone::Error, "{e}" }
                }
                for (i, x) in d.do_not_calls.iter().enumerate() {
                    Grid { key: "{i}", cols: 3,
                        Field { label: tr("common-address"), required: true,
                            TextInput { value: x.address.clone(), placeholder: tr("territories-address-placeholder"), oninput: move |v| if let Some(r) = draft.write().do_not_calls.get_mut(i) { r.address = v } }
                        }
                        Field { label: tr("common-note"),
                            TextInput { value: x.note.clone().unwrap_or_default(), placeholder: tr("common-optional"), oninput: move |v: String| if let Some(r) = draft.write().do_not_calls.get_mut(i) { r.note = Some(v) } }
                        }
                        Field { label: tr("territories-dnc-since"),
                            Cluster { gap: Gap::Sm,
                                TextInput { kind: InputKind::Date, value: x.date.clone().unwrap_or_default(), oninput: move |v: String| if let Some(r) = draft.write().do_not_calls.get_mut(i) { r.date = Some(v) } }
                                IconButton { icon: Icon::Trash, label: tr("territories-remove-address"), onclick: move |_| { draft.write().do_not_calls.remove(i); } }
                            }
                        }
                    }
                }
                Cluster {
                    ActionButton {
                        action: Action::Add,
                        variant: ButtonVariant::Secondary,
                        label: tr("territories-add-address"),
                        onclick: move |_| draft.write().do_not_calls.push(DoNotCall { date: Some(today_iso()), ..Default::default() }),
                    }
                }
            }
            Cluster { justify: Justify::End,
                ActionButton { action: Action::Cancel, variant: ButtonVariant::Secondary, onclick: move |_| { navigator.push(back_to()); } }
                ActionButton { action: Action::Save, onclick: move |_| save() }
            }
        }
        if let Some(kind) = managing() {
            ManageTagsDialog { kind, onclose: move |_| managing.set(None) }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr("territories-delete-title"),
            message: tr("territories-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_territory(i));
                }
                confirm_delete.set(false);
                toaster.success(tr("territories-deleted"));
                navigator.replace(Route::TerritoriesPage {});
            },
        }
    }
}

/// Add, rename, recolour and delete the categories (or labels) of territories.
#[component]
fn ManageTagsDialog(kind: TagKind, onclose: EventHandler<()>) -> Element {
    let kind_is_category = kind == TagKind::Category;
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let mut editing = use_signal(|| None::<u32>);
    let mut text = use_signal(String::new);
    let mut color = use_signal(|| LabelColor::Blue.value().to_string());
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let tags = dir.territory_tags(kind).clone();
    let title = tr(match kind {
        TagKind::Category => "territories-tags-categories-title",
        TagKind::Label => "territories-tags-labels-title",
        TagKind::Assignment => "territories-tags-assignment-title",
    });
    let entries: Vec<ListEntry> = tags
        .iter()
        .map(|l| {
            let used = match kind {
                TagKind::Category => tr!("territories-territories-count", count = dir.territories.iter().filter(|t| t.category == Some(l.id)).count()),
                TagKind::Label => tr!("territories-territories-count", count = dir.territories.iter().filter(|t| t.labels.contains(&l.id)).count()),
                TagKind::Assignment => tr!("territories-assignments-count", count = dir.territory_assignments.iter().filter(|a| a.labels.contains(&l.id)).count()),
            };
            ListEntry { icon: if kind_is_category { Icon::Map } else { Icon::Tag }, title: l.name.clone(), subtitle: format!("{} · {used}", l.color.label()), meta: String::new() }
        })
        .collect();
    let mut reset = move || {
        editing.set(None);
        text.set(String::new());
        color.set(LabelColor::Blue.value().to_string());
        error.set(None);
    };
    let save = move |_| {
        let id = editing();
        match state.update_directory(|d| d.save_territory_tag(kind, id, &text(), LabelColor::parse(&color()))) {
            Ok(_) => {
                toaster.success(tr("common-saved"));
                reset();
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let color_options: Vec<(String, String, Tone)> = LabelColor::ALL.iter().map(|c| (c.value().to_string(), c.label().to_string(), c.tone())).collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr(match kind {
                TagKind::Category => "territories-tags-category-description",
                TagKind::Label => "territories-tags-label-description",
                TagKind::Assignment => "territories-tags-assignment-description",
            }),
            actions: rsx! { ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) } },
            Stack { gap: Gap::Lg,
                if entries.is_empty() {
                    Text { tone: TextTone::Muted, {tr("territories-none-yet")} }
                } else {
                    ItemList {
                        items: entries,
                        on_select: move |i: usize| {
                            if let Some(l) = state.directory().territory_tags(kind).get(i).cloned() {
                                editing.set(Some(l.id));
                                text.set(l.name);
                                color.set(l.color.value().to_string());
                                error.set(None);
                            }
                        },
                    }
                }
                Card { title: tr(match (editing().is_some(), kind_is_category) { (true, true) => "territories-tag-change-category", (true, false) => "territories-tag-change-label", (false, true) => "territories-tag-new-category", (false, false) => "territories-tag-new-label" }), icon: Icon::Tag,
                    Grid { cols: 2,
                        Field { label: tr("common-name"), required: true, error: error(),
                            TextInput { value: text(), placeholder: tr(match kind {
                                TagKind::Category => "territories-tag-placeholder-category",
                                TagKind::Label => "territories-tag-placeholder-label",
                                TagKind::Assignment => "territories-tag-placeholder-assignment",
                            }), oninput: move |v| { text.set(v); error.set(None); } }
                        }
                        Field { label: tr("territories-colour"),
                            ColorPicker { value: color(), options: color_options, onchange: move |v| color.set(v) }
                        }
                    }
                    Cluster { gap: Gap::Sm,
                        ActionButton { action: if editing().is_some() { Action::Save } else { Action::Add }, variant: ButtonVariant::Secondary, label: if editing().is_some() { tr("territories-save") } else { tr("territories-add-tag") }, onclick: save }
                        if editing().is_some() {
                            ActionButton { action: Action::Cancel, onclick: move |_| reset() }
                            ActionButton { action: Action::Delete, onclick: move |_| confirm.set(true) }
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: if kind_is_category { tr("territories-tag-delete-category") } else { tr("territories-tag-delete-label") },
            message: if kind == TagKind::Assignment { tr("territories-tag-delete-assignment-message") } else { tr("territories-tag-delete-territory-message") },
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(id) = editing() {
                    state.update_directory(|d| d.delete_territory_tag(kind, id));
                }
                confirm.set(false);
                reset();
                toaster.success(tr("common-deleted"));
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/territories/settings`: late limit, map provider, categories and labels.
#[component]
pub fn TerritorySettingsPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let navigator = navigator();
    let dir = state.directory();
    let settings = dir.territory_settings.clone();
    let mut privacy = use_signal(|| false);
    let mut managing = use_signal(|| None::<TagKind>);
    let back = (tr("common-territories"), EventHandler::new(move |_| { navigator.push(Route::TerritoriesPage {}); }));
    if !state.can_write(PAGE) {
        return rsx! {
            Page { title: tr("common-settings"), back,
                EmptyState { icon: Icon::Lock, title: tr("territories-settings-only-servant"), description: tr("territories-ask-write-access") }
            }
        };
    }
    let choices: Vec<Choice> = MapProvider::ALL
        .iter()
        .map(|p| Choice { value: p.value().into(), title: p.label(), description: p.description(), icon: if *p == MapProvider::EsriImagery { Icon::Globe } else { Icon::Layers } })
        .collect();
    let preview: Vec<MapShape> = dir.territories.iter().flat_map(|t| t.shapes.iter().filter(|s| s.kind == ShapeKind::Area).map(|s| MapShape { id: String::new(), kind: theo_ui::ShapeKind::Area, points: s.points.iter().map(|p| GeoPoint::new(p.lat, p.lon)).collect(), label: t.title.clone(), tone: MapTone::Primary })).collect();
    let summary = |kind: TagKind| -> String {
        let l = dir.territory_tags(kind);
        if l.is_empty() { tr("territories-none-yet") } else { l.iter().map(|x| x.name.clone()).collect::<Vec<_>>().join(", ") }
    };
    rsx! {
        Page {
            title: tr("common-settings"),
            subtitle: tr("territories-settings-subtitle"),
            back,
            Card { title: tr("territories-settings-late-card"), icon: Icon::Clock,
                Field {
                    label: tr("territories-settings-late-after"),
                    help: tr!(
                        "territories-settings-late-help",
                        days = settings.late_days,
                        months = months_text(settings.late_days),
                        usual = crate::territories::LATE_DAYS,
                        usual_months = months_text(crate::territories::LATE_DAYS)
                    ),
                    TextInput {
                        kind: InputKind::Count,
                        value: settings.late_days.to_string(),
                        oninput: move |v: String| {
                            if let Ok(n) = v.parse::<u16>() && (1..=730).contains(&n) {
                                state.update_directory(|d| d.territory_settings.late_days = n);
                            }
                        },
                    }
                }
            }
            Card { title: tr("territories-map"), icon: Icon::Map,
                Switch {
                    checked: settings.maps_on,
                    label: tr("territories-settings-show-images"),
                    description: tr("territories-settings-show-images-off"),
                    onchange: move |on: bool| {
                        if on {
                            privacy.set(true);
                        } else {
                            state.update_directory(|d| d.territory_settings.maps_on = false);
                        }
                    },
                }
                if settings.maps_on {
                    Field { label: tr("territories-settings-provider"), help: tr("territories-settings-provider-help"),
                        ChoiceCards { value: settings.provider.value().to_string(), choices, onchange: move |v: String| state.update_directory(|d| d.territory_settings.provider = MapProvider::parse(&v)) }
                    }
                    Field { label: tr("territories-settings-preview"), help: tr("territories-settings-preview-help"),
                        MapView {
                            key: "{settings.provider.value()}",
                            tiles: settings.tiles(),
                            shapes: preview,
                            camera: settings.home.map(to_camera),
                            fallback: remembered_spot(),
                            size: MapSize::Md,
                            on_locate: remember_spot,
                            locate_on_start: true,
                            on_save_view: move |cam: MapCamera| {
                                state.update_directory(|d| d.territory_settings.home = Some(from_camera(cam)));
                                toaster.success(tr("territories-settings-home-saved"));
                            },
                        }
                    }
                }
                Text { tone: TextTone::Small, {tr("territories-settings-privacy")} }
            }
            Grid { cols: 2,
                Card { title: tr("territories-categories"), icon: Icon::Map,
                    Text { tone: TextTone::Small, {tr!("territories-settings-categories-text", list = summary(TagKind::Category))} }
                    ActionButton { action: Action::ManageLabels, variant: ButtonVariant::Ghost, label: tr("territories-settings-manage-categories"), onclick: move |_| managing.set(Some(TagKind::Category)) }
                }
                Card { title: tr("common-labels"), icon: Icon::Tag,
                    Text { tone: TextTone::Small, {tr!("territories-settings-labels-text", list = summary(TagKind::Label))} }
                    ActionButton { action: Action::ManageLabels, variant: ButtonVariant::Ghost, label: tr("territories-settings-manage-labels"), onclick: move |_| managing.set(Some(TagKind::Label)) }
                }
            }
            Card { title: tr("territories-settings-assignment-labels"), icon: Icon::Assignment,
                Text { tone: TextTone::Small, {tr!("territories-settings-assignment-labels-text", list = summary(TagKind::Assignment))} }
                ActionButton { action: Action::ManageLabels, variant: ButtonVariant::Ghost, label: tr("territories-settings-manage-assignment-labels"), onclick: move |_| managing.set(Some(TagKind::Assignment)) }
            }
        }
        if let Some(kind) = managing() {
            ManageTagsDialog { kind, onclose: move |_| managing.set(None) }
        }
        ConfirmDialog {
            open: privacy(),
            title: tr("territories-settings-maps-title"),
            message: tr("territories-settings-maps-message"),
            confirm: Action::Apply,
            oncancel: move |_| privacy.set(false),
            onconfirm: move |_| {
                state.update_directory(|d| d.territory_settings.maps_on = true);
                privacy.set(false);
                toaster.success(tr("territories-settings-maps-on"));
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Home widgets
// ---------------------------------------------------------------------------------------------

/// The territories `me` has now, as list rows (id, row): the widget and *My territories*.
fn my_rows(dir: &Directory, prefs: &Preferences, me: u32) -> Vec<(u32, ListEntry)> {
    let today = today_iso();
    dir.my_territories(me)
        .into_iter()
        .map(|(a, t)| {
            let late = dir.is_late(a, &today);
            let mut sub = tr!("territories-since", date = date(prefs, &a.assigned));
            if !t.do_not_calls.is_empty() {
                sub.push_str(" · ");
                sub.push_str(&tr!("territories-dnc-count", count = t.do_not_calls.len()));
            }
            (t.id, ListEntry { icon: if late { Icon::Warning } else { Icon::Map }, title: tr!("territories-territory-title", title = t.title.as_str()), subtitle: sub, meta: if late { tr("territories-status-late") } else { String::new() } })
        })
        .collect()
}

/// *My territories* (`/app/me/territories`, D-103): the territories I have now, to read; one
/// opens its page. Needs *See their own territories* or access to *Territories*.
#[component]
pub fn MyTerritoriesPage() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let back = (tr("common-home"), EventHandler::new(move |_| { navigator.push(Route::Dashboard {}); }));
    let title = tr("reports-widget-my-territories");
    let Some(me) = state.me() else {
        return rsx! {
            Page { title, back,
                EmptyState { icon: Icon::Map, title: tr("reports-not-linked-title"), description: tr("territories-widget-not-linked") }
            }
        };
    };
    if !state.sees_own_territories() {
        return rsx! {
            Page { title, back,
                EmptyState { icon: Icon::Lock, title: tr("account-no-access-title"), description: tr("territories-widget-no-permission") }
            }
        };
    }
    let dir = state.directory();
    let mine = my_rows(&dir, &prefs, me);
    let ids: Vec<u32> = mine.iter().map(|m| m.0).collect();
    rsx! {
        Page { title, subtitle: tr("territories-my-subtitle"), back,
            if mine.is_empty() {
                EmptyState { icon: Icon::Map, title: tr("territories-widget-none"), description: tr("territories-my-none-help") }
            } else {
                Card {
                    ItemList {
                        items: mine.into_iter().map(|m| m.1).collect::<Vec<_>>(),
                        on_select: move |i: usize| {
                            if let Some(id) = ids.get(i) {
                                navigator.push(Route::TerritoryDetail { id: *id });
                            }
                        },
                    }
                }
            }
        }
    }
}

/// "My territories": the territories I have now. Tapping one opens its page.
#[component]
pub fn MyTerritoriesWidget(
    /// How many rows fit in the widget.
    capacity: usize,
) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let Some(me) = state.me() else {
        return rsx! { Text { tone: TextTone::Muted, {tr("territories-widget-not-linked")} } };
    };
    if !state.sees_own_territories() {
        return rsx! { Text { tone: TextTone::Muted, {tr("territories-widget-no-permission")} } };
    }
    let dir = state.directory();
    let mine = my_rows(&dir, &prefs, me);
    if mine.is_empty() {
        return rsx! { Text { tone: TextTone::Muted, {tr("territories-widget-none")} } };
    }
    let total = mine.len();
    let shown = if total > capacity { capacity.saturating_sub(1).max(1) } else { total };
    let mine: Vec<(u32, ListEntry)> = mine.into_iter().take(shown).collect();
    let ids: Vec<u32> = mine.iter().map(|m| m.0).collect();
    rsx! {
        ItemList {
            compact: true,
            items: mine.into_iter().map(|m| m.1).collect::<Vec<_>>(),
            on_select: move |i: usize| {
                if let Some(id) = ids.get(i) {
                    navigator.push(Route::TerritoryDetail { id: *id });
                }
            },
        }
        if total > shown {
            Text { tone: TextTone::Small, {tr!("territories-widget-more", count = total - shown)} }
        }
    }
}

/// "Territories": how many are assigned and late.
pub fn territories_widget_values(dir: &Directory) -> (String, String, bool) {
    let s = dir.territory_stats(None);
    let delta = tr!("territories-widget-late", count = s.late);
    (format!("{} / {}", s.assigned, s.total), delta, s.late == 0)
}
