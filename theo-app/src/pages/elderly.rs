//! *Users › Elderly care* (M-14): help for older or ill ones. Each task is one kind of help for one
//! person: a ride to the meetings, a care visit, or a kind the congregation adds. Every kind has
//! the people who may give it; a task has its weekdays, and the turns of each month are filled
//! from those people (around their absences) and sent, like the departments.

use crate::elderly::{BuiltInCare, CareFit, CareKind, CareTaskDraft, CareTurnVersion};
use crate::people::{self, Person};
use crate::prefs::{Preferences, WeekStart};
use crate::privileges::Privilege;
use crate::reports::{month_label, Ym};
use crate::service_meetings::{weekday_label, SendStatus};
use crate::state::use_app_state;
use crate::tasks::Repeat;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "users/elderly-care";
const FACET_KIND: &str = "care-kind";
/// Filters of the people lists in the dialog.
const PICK_FACETS: [&str; 4] = [people::FACET_TYPE, people::FACET_GROUP, people::FACET_GENDER, people::FACET_LABELS];

fn kind_icon(k: &CareKind) -> Icon {
    match k.built_in {
        Some(BuiltInCare::Transport) => Icon::Directions,
        Some(BuiltInCare::Visit) => Icon::Family,
        None => Icon::Task,
    }
}

fn day_text(prefs: &Preferences, iso: &str) -> String {
    people::parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

/// Weekday numbers (0 = Sunday) in the user's week order.
fn week_order(prefs: &Preferences) -> Vec<u8> {
    let first = if prefs.week_start == WeekStart::Sunday { 0 } else { 1 };
    (0..7).map(|i| (first + i) % 7).collect()
}

/// "Fridays and Sundays · 09:30".
fn days_text(prefs: &Preferences, days: &[u8], time: Option<&str>) -> String {
    let names: Vec<String> = week_order(prefs).into_iter().filter(|d| days.contains(d)).map(weekday_label).collect();
    match time {
        Some(t) => format!("{} · {t}", names.join(", ")),
        None => names.join(", "),
    }
}

/// The tag that says a planner's change is not sent yet (nothing for sent turns).
fn status_tag(s: SendStatus) -> Option<Tag> {
    match s {
        SendStatus::Sent => None,
        SendStatus::NotSent => Some(Tag::new(tr("service-status-not-sent"), Tone::Warning).with_icon(Icon::Clock)),
        SendStatus::Changed => Some(Tag::new(tr("service-status-changed"), Tone::Warning).with_icon(Icon::Edit)),
        SendStatus::Removed => Some(Tag::new(tr("service-status-removed"), Tone::Error).with_icon(Icon::Trash)),
    }
}

fn fit_tag(f: CareFit) -> Option<Tag> {
    match f {
        CareFit::Available => Some(Tag::new(f.label(), Tone::Success).with_icon(Icon::Check)),
        CareFit::BusyThatDay => Some(Tag::new(f.label(), Tone::Warning).with_icon(Icon::Calendar)),
        CareFit::Away => Some(Tag::new(f.label(), Tone::Error).with_icon(Icon::Absence)),
        CareFit::NotListed => None,
    }
}

/// `/app/users/elderly-care`
#[component]
pub fn ElderlyCarePage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let can_write = state.can_write(PAGE);
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut kinds_open = use_signal(|| false);
    let mut tab = use_signal(|| "help".to_string());
    let mut month = use_signal(this_month);
    let mut turn_open = use_signal(|| None::<Option<u32>>);
    let mut confirm_send = use_signal(|| false);
    let mut confirm_clear = use_signal(|| false);
    let mut exporting = use_signal(|| false);
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("account-nav-elderly-care"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let kinds = dir.care_kind_list();
    let today = people::today_iso();
    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let chosen_kinds: BTreeSet<String> = sel().get(FACET_KIND).cloned().unwrap_or_default();
    let name_of = |p: u32| dir.person(p).map(|x| x.display_name(&prefs)).unwrap_or_default();
    let matches_query = |t: &&crate::elderly::CareTask| {
        let helpers: Vec<String> = t.helpers.iter().map(|p| name_of(*p)).collect();
        let kind = dir.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
        let hay = people::fold(&format!("{} {} {} {}", name_of(t.person), kind, helpers.join(" "), t.notes.clone().unwrap_or_default()));
        tokens.iter().all(|x| hay.contains(x.as_str()))
    };
    let searched: Vec<&crate::elderly::CareTask> = dir.care_tasks.iter().filter(matches_query).collect();
    let facets = vec![Facet {
        id: FACET_KIND.into(),
        label: tr("users-care-kind"),
        icon: Icon::Tag,
        options: kinds
            .iter()
            .map(|k| FacetOption { value: k.id.to_string(), label: k.label(), count: searched.iter().filter(|t| t.kind == k.id).count() })
            .collect(),
    }];
    let mut shown: Vec<&crate::elderly::CareTask> = searched.into_iter().filter(|t| chosen_kinds.is_empty() || chosen_kinds.contains(&t.kind.to_string())).collect();
    shown.sort_by_cached_key(|t| (people::fold(&name_of(t.person)), t.kind));
    let total = dir.care_tasks.len();
    let shown_ids: Vec<u32> = shown.iter().map(|t| t.id).collect();
    let on_export = move |id: String| {
        let Some(format) = crate::export::Format::parse(&id) else { return };
        if shown_ids.is_empty() {
            toaster.error(tr("users-care-export-empty"));
            return;
        }
        let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
        super::users::save_export(&help_table(&state, &shown_ids), format, &congregation, "elderly-care", toaster);
    };
    let t = tab();
    let ym = month();
    let unsent = dir.unsent_care_changes(ym);
    let on_fill = move |id: String| match id.as_str() {
        "fill" | "fill-assign" => {
            if state.directory().care_tasks.iter().all(|t| t.days.is_empty()) {
                toaster.error(tr("users-care-turns-no-days"));
                return;
            }
            let r = state.update_directory(|d| d.fill_care_month(ym, id == "fill-assign"));
            let mut text = match r.added {
                0 => tr("users-care-turns-filled-none"),
                n => tr!("users-care-turns-added", count = n),
            };
            if id == "fill-assign" {
                text.push(' ');
                text.push_str(&tr!("users-care-turns-helpers-given", count = r.assigned));
            }
            if r.left > 0 {
                toaster.show(Tone::Warning, format!("{text} {}", tr!("users-care-turns-left", count = r.left)));
            } else {
                toaster.success(text);
            }
        }
        "assign" => {
            let (a, left) = state.update_directory(|d| d.assign_care_month(ym));
            let text = tr!("users-care-turns-helpers-given", count = a);
            if left > 0 {
                toaster.show(Tone::Warning, format!("{text} {}", tr!("users-care-turns-left", count = left)));
            } else {
                toaster.success(text);
            }
        }
        "unassign" => {
            state.update_directory(|d| d.unassign_care_month(ym));
            toaster.success(tr("users-care-turns-unassigned"));
        }
        "clear" => confirm_clear.set(true),
        _ => {}
    };
    let actions = if t == "stats" {
        rsx! {}
    } else if t == "help" {
        rsx! {
            super::users::ExportMenu { csv_description: tr("users-care-export-csv"), onselect: on_export }
            if can_write {
                ActionButton { action: Action::ManageLabels, label: tr("users-care-kinds"), onclick: move |_| kinds_open.set(true) }
                ActionButton { action: Action::Add, label: tr("users-care-add"), onclick: move |_| editing.set(Some(None)) }
            }
        }
    } else {
        rsx! {
            ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
            if can_write {
                MenuButton {
                    label: tr("service-fill-month"),
                    icon: Icon::Magic,
                    items: vec![
                        MenuItem::new("fill-assign", tr("service-fill-and-assign"), Icon::Magic).with_description(tr("users-care-turns-fill-assign-help")),
                        MenuItem::new("fill", tr("service-fill"), Icon::Calendar).with_description(tr("users-care-turns-fill-help")),
                        MenuItem::new("assign", tr("users-care-turns-assign"), Icon::User).with_description(tr("users-care-turns-assign-help")),
                        MenuItem::new("unassign", tr("users-care-turns-unassign"), Icon::UserMinus).with_description(tr("users-care-turns-unassign-help")),
                        MenuItem::new("clear", tr("service-clear-month"), Icon::Trash).with_description(tr("users-care-turns-clear-help")),
                    ],
                    onselect: on_fill,
                }
                ActionButton {
                    action: Action::Send,
                    variant: ButtonVariant::Secondary,
                    label: if unsent.is_empty() { tr("service-send") } else { tr!("service-send-count", count = unsent.len()) },
                    disabled: unsent.is_empty(),
                    onclick: move |_| confirm_send.set(true),
                }
                ActionButton { action: Action::Add, label: tr("users-care-turn-add"), onclick: move |_| turn_open.set(Some(None)) }
            }
        }
    };
    let tabs = rsx! {
        Segmented {
            value: t.clone(),
            options: vec![
                Segment { value: "help".into(), label: tr("users-care-tab-help"), icon: Some(Icon::Family) },
                Segment { value: "turns".into(), label: tr("users-care-tab-turns"), icon: Some(Icon::Report) },
                Segment { value: "calendar".into(), label: tr("service-view-calendar"), icon: Some(Icon::Calendar) },
                Segment { value: "stats".into(), label: tr("service-view-statistics"), icon: Some(Icon::Chart) },
            ],
            onchange: move |v: String| tab.set(v),
        }
    };
    if t == "stats" {
        return rsx! {
            Page {
                title: tr("account-nav-elderly-care"),
                subtitle: tr("users-care-subtitle"),
                actions,
                StickyBar { {tabs} }
                StatisticsTab {}
            }
        };
    }
    if t != "help" {
        return rsx! {
            Page {
                title: tr("account-nav-elderly-care"),
                subtitle: tr("users-care-subtitle"),
                actions,
                StickyBar {
                    {tabs}
                    if t == "turns" {
                        MonthPicker {
                            value: ym,
                            today: this_month(),
                            min: crate::reports::shift(this_month(), -24),
                            max: crate::reports::shift(this_month(), 12),
                            full_width: true,
                            onchange: move |m| month.set(m),
                        }
                    }
                }
                if t == "calendar" {
                    TurnsCalendar { month: ym, planner: can_write, on_month: move |m| month.set(m), on_open: move |id| turn_open.set(Some(Some(id))) }
                } else {
                    TurnsList { month: ym, planner: can_write, on_open: move |id| turn_open.set(Some(Some(id))) }
                }
            }
            if let Some(id) = turn_open() {
                TurnDialog { key: "{id:?}", id, month: ym, can_write, onclose: move |_| turn_open.set(None) }
            }
            if exporting() {
                super::departments::MonthsExportDialog {
                    title: tr("users-care-export-title"),
                    help: tr("users-care-export-turns-help"),
                    first: ym,
                    file: "elderly-care-turns".to_string(),
                    make: Callback::new(move |months: Vec<Ym>| turns_table(&state, &months, can_write)),
                    onclose: move |_| exporting.set(false),
                }
            }
            ConfirmDialog {
                open: confirm_send(),
                title: tr!("service-send-title", month = month_label(ym)),
                message: tr("users-care-turns-send-message"),
                confirm: Action::Send,
                oncancel: move |_| confirm_send.set(false),
                onconfirm: move |_| {
                    let n = state.update_directory(|d| d.send_care_month(ym));
                    confirm_send.set(false);
                    toaster.success(tr!("service-changes-sent", count = n));
                },
            }
            ConfirmDialog {
                open: confirm_clear(),
                title: tr!("service-clear-title", month = month_label(ym)),
                message: tr("users-care-turns-clear-message"),
                confirm: Action::Delete,
                oncancel: move |_| confirm_clear.set(false),
                onconfirm: move |_| {
                    state.update_directory(|d| d.clear_care_month(ym));
                    confirm_clear.set(false);
                    toaster.success(tr("service-month-cleared"));
                },
            }
        };
    }
    rsx! {
        Page {
            title: tr("account-nav-elderly-care"),
            subtitle: tr("users-care-subtitle"),
            actions,
            StickyBar {
                {tabs}
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("users-care-search"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary: tr!("users-care-count", shown = shown.len(), total = total),
                }
            }
            if shown.is_empty() {
                EmptyState {
                    icon: Icon::Family,
                    title: if total == 0 { tr("users-care-empty-title") } else { tr("users-care-no-match") },
                    description: tr("users-care-empty-description"),
                    action: if can_write {
                        Some(rsx! { ActionButton { action: Action::Add, label: tr("users-care-add"), onclick: move |_| editing.set(Some(None)) } })
                    } else {
                        None
                    },
                }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for t in shown.iter() {
                        {
                            let id = t.id;
                            let kind = dir.care_kind(t.kind);
                            let helpers: Vec<String> = t.helpers.iter().map(|p| name_of(*p)).collect();
                            let mut tags = Vec::new();
                            if let Some(k) = &kind {
                                tags.push(Tag::new(k.label(), Tone::Info).with_icon(kind_icon(k)));
                            }
                            if dir.care_eligible(t).is_empty() {
                                tags.push(Tag::new(tr("users-care-no-helper"), Tone::Warning).with_icon(Icon::Warning));
                            }
                            if !t.days.is_empty() {
                                tags.push(Tag::new(days_text(&prefs, &t.days, t.time.as_deref()), Tone::Neutral).with_icon(Icon::Calendar));
                            } else if let Some(s) = &t.schedule {
                                match s.next(&today) {
                                    Some((from, _)) => tags.push(Tag::new(day_text(&prefs, &from), Tone::Neutral).with_icon(Icon::Calendar)),
                                    None => tags.push(Tag::new(tr("territories-tasks-over"), Tone::Neutral).with_icon(Icon::Calendar)),
                                }
                                if s.repeat != Repeat::Never {
                                    tags.push(Tag::new(s.repeat.label(), Tone::Neutral).with_icon(Icon::Clock));
                                }
                            }
                            if let Some(v) = t.last_visit() {
                                tags.push(Tag::new(tr!("users-care-last", date = day_text(&prefs, &v.date)), Tone::Neutral).with_icon(Icon::Check));
                            }
                            let person = name_of(t.person);
                            rsx! {
                                RecordCard {
                                    key: "{id}",
                                    title: person.clone(),
                                    avatar: person,
                                    subtitle: if helpers.is_empty() { None } else { Some(tr!("users-care-helpers-list", names = helpers.join(", "))) },
                                    tags,
                                    onclick: move |_| editing.set(Some(Some(id))),
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            CareDialog { key: "{id:?}", id, can_write, onclose: move |_| editing.set(None) }
        }
        if kinds_open() {
            KindsDialog { onclose: move |_| kinds_open.set(false) }
        }
    }
}

/// The help shown on the Help tab, one line per help.
fn help_table(state: &crate::state::AppState, ids: &[u32]) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let name_of = |p: u32| dir.person(p).map(|x| x.display_name(&prefs)).unwrap_or_default();
    let rows: Vec<Vec<String>> = ids
        .iter()
        .filter_map(|id| dir.care_task(*id))
        .map(|t| {
            let helpers = if t.helpers.is_empty() { dir.care_eligible(t) } else { t.helpers.clone() };
            vec![
                name_of(t.person),
                dir.care_kind(t.kind).map(|k| k.label()).unwrap_or_default(),
                days_text(&prefs, &t.days, t.time.as_deref()),
                helpers.into_iter().map(name_of).collect::<Vec<_>>().join(", "),
                t.last_visit().map(|v| day_text(&prefs, &v.date)).unwrap_or_default(),
            ]
        })
        .collect();
    crate::export::Table {
        title: tr("account-nav-elderly-care"),
        subtitle: tr!("users-care-tasks-count", count = rows.len()),
        columns: vec![tr("users-care-person"), tr("users-care-kind"), tr("users-care-days"), tr("users-care-export-helpers"), tr("users-care-export-last")],
        widths: vec![2.0, 1.4, 1.8, 3.0, 1.3],
        rows,
    }
}

/// The turns of whole months, one line per turn. Planners get their plan; everyone else gets
/// what was sent.
fn turns_table(state: &crate::state::AppState, months: &[Ym], planner: bool) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let mut turns: Vec<(u32, CareTurnVersion)> = dir
        .care_turns
        .iter()
        .filter(|t| !(planner && t.removed))
        .filter_map(|t| if planner { Some((t.task, t.current())) } else { t.sent.clone().map(|v| (t.task, v)) })
        .filter(|(_, v)| people::parse_date(&v.date).is_some_and(|(y, m, _)| months.contains(&(y, m))))
        .collect();
    turns.sort_by(|a, b| (&a.1.date, &a.1.time).cmp(&(&b.1.date, &b.1.time)));
    let rows: Vec<Vec<String>> = turns
        .iter()
        .map(|(task, v)| {
            let t = dir.care_task(*task);
            let helpers: Vec<String> = v.helpers.iter().filter_map(|p| dir.person(*p)).map(|p| p.display_name(&prefs)).collect();
            vec![
                day_text(&prefs, &v.date),
                v.time.clone().unwrap_or_default(),
                t.and_then(|t| dir.care_kind(t.kind)).map(|k| k.label()).unwrap_or_default(),
                t.and_then(|t| dir.person(t.person)).map(|p| p.display_name(&prefs)).unwrap_or_default(),
                if helpers.is_empty() { tr("users-care-turn-no-helper") } else { helpers.join(", ") },
            ]
        })
        .collect();
    crate::export::Table {
        title: format!("{} · {}", tr("account-nav-elderly-care"), super::departments::months_range(months)),
        subtitle: String::new(),
        columns: vec![tr("common-date"), tr("common-time"), tr("users-care-kind"), tr("users-care-person"), tr("users-care-export-helpers")],
        widths: vec![1.8, 0.8, 1.4, 2.0, 3.0],
        rows,
    }
}

/// Figures of the sent turns and the recorded visits over the last months.
#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut period = use_signal(|| "6".to_string());
    let today = people::today_iso();
    let months: i32 = period().parse().unwrap_or(6);
    let from = crate::territories::add_months(&today, -months).unwrap_or_else(|| today.clone());
    let s = dir.care_stats(&from, &today);
    let name_of = |p: u32| dir.person(p).map(|x| x.display_name(&prefs)).unwrap_or_else(|| tr("common-unknown"));
    let helped = s.per_helper.iter().filter(|x| x.1 > 0).count();
    let top = s.per_helper.first().map(|x| x.1).unwrap_or(1).max(1);
    let top_kind = s.per_kind.first().map(|x| x.1).unwrap_or(1).max(1);
    let top_helped = s.per_helped.first().map(|x| x.1).unwrap_or(1).max(1);
    rsx! {
        Segmented {
            value: period(),
            options: vec![
                Segment { value: "3".into(), label: tr!("meetings-last-months", count = 3), icon: Some(Icon::Calendar) },
                Segment { value: "6".into(), label: tr!("meetings-last-months", count = 6), icon: Some(Icon::Calendar) },
                Segment { value: "12".into(), label: tr!("meetings-last-months", count = 12), icon: Some(Icon::History) },
            ],
            onchange: move |v: String| period.set(v),
        }
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("users-care-stat-turns"), value: s.turns.to_string(), icon: Icon::Report, delta: tr("users-care-stat-sent") } }
            Card { StatTile { label: tr("users-care-stat-short"), value: tr!("common-of-total", shown = s.short, total = s.turns), icon: Icon::Warning, delta: tr("users-care-stat-short-help") } }
            Card { StatTile { label: tr("users-care-stat-helped"), value: tr!("common-of-total", shown = helped, total = s.per_helper.len()), icon: Icon::Users, delta: tr("service-stat-who-may") } }
            Card { StatTile { label: tr("users-care-stat-visits"), value: s.visits.to_string(), icon: Icon::Check, delta: tr("users-care-stat-recorded") } }
        }
        Grid { cols: 2,
            Card { title: tr("users-care-stat-per-helper"), icon: Icon::Users,
                if s.per_helper.is_empty() {
                    Text { tone: TextTone::Muted, {tr("users-care-stat-nobody")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for (p, n) in s.per_helper.iter().take(30) {
                            ProgressRow {
                                key: "{p}",
                                label: name_of(*p),
                                detail: tr!("users-care-turns-count", count = *n),
                                value: *n as f64,
                                max: top as f64,
                                tone: if *n == 0 { Tone::Warning } else { Tone::Neutral },
                            }
                        }
                    }
                }
            }
            Stack {
                Card { title: tr("users-care-stat-per-kind"), icon: Icon::Chart,
                    if s.per_kind.is_empty() {
                        Text { tone: TextTone::Muted, {tr("users-care-stat-none")} }
                    } else {
                        Stack { gap: Gap::Sm,
                            for (k, n) in s.per_kind.iter() {
                                ProgressRow {
                                    key: "{k}",
                                    label: dir.care_kind(*k).map(|x| x.label()).unwrap_or_default(),
                                    detail: tr!("users-care-turns-count", count = *n),
                                    value: *n as f64,
                                    max: top_kind as f64,
                                }
                            }
                        }
                    }
                }
                Card { title: tr("users-care-stat-per-person"), icon: Icon::Family,
                    if s.per_helped.is_empty() {
                        Text { tone: TextTone::Muted, {tr("users-care-stat-none")} }
                    } else {
                        Stack { gap: Gap::Sm,
                            for (p, n) in s.per_helped.iter().take(15) {
                                ProgressRow {
                                    key: "{p}",
                                    label: name_of(*p),
                                    detail: tr!("users-care-turns-count", count = *n),
                                    value: *n as f64,
                                    max: top_helped as f64,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The people who may be helped: everyone still in the congregation.
fn helped_pool(dir: &crate::people::Directory) -> Vec<&Person> {
    dir.people.iter().filter(|p| p.moved_away.is_none()).collect()
}

#[component]
fn CareDialog(id: Option<u32>, can_write: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.care_task(i).cloned());
    let kinds = dir.care_kind_list();
    let first_kind = kinds.first().map(|k| k.id).unwrap_or(1);
    let mut kind = use_signal(|| existing.as_ref().map(|t| t.kind).unwrap_or(first_kind));
    let mut person = use_signal(|| existing.as_ref().map(|t| t.person.to_string()).unwrap_or_default());
    let mut helpers = use_signal(|| existing.as_ref().map(|t| t.helpers.iter().map(|p| p.to_string()).collect::<BTreeSet<_>>()).unwrap_or_default());
    let mut notes = use_signal(|| existing.as_ref().and_then(|t| t.notes.clone()).unwrap_or_default());
    let mut days = use_signal(|| existing.as_ref().map(|t| t.days.clone()).unwrap_or_default());
    let mut time = use_signal(|| existing.as_ref().and_then(|t| t.time.clone()).unwrap_or_default());
    let mut per_turn = use_signal(|| existing.as_ref().map(|t| t.per_turn).unwrap_or(1).to_string());
    let old_schedule = existing.as_ref().and_then(|t| t.schedule.clone());
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    // Who is helped: search and filters.
    let mut person_query = use_signal(String::new);
    let mut person_sel = use_signal(FilterSelection::new);
    // Who helps: people with the Elderly care privilege first.
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    // A visit or ride that took place.
    let today = people::today_iso();
    let mut visit_date = use_signal(|| today.clone());
    let mut visit_by = use_signal(String::new);
    let mut visit_note = use_signal(String::new);

    let pool = helped_pool(&dir);
    let person_facets = people::facets_for(&dir, &pool, &person_query(), &person_sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let person_shown: Vec<&Person> = people::filter_pool(&dir, &pool, &person_query(), &person_sel(), &[], &prefs);
    let person_summary = tr!("people-people-shown", shown = person_shown.len(), total = pool.len());
    let person_rows: Vec<Row> = person_shown.iter().map(|p| Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label())).collect();
    let person_groups = vec![RowGroup { title: tr("users-care-person"), rows: person_rows }];

    let helped: u32 = person().parse().unwrap_or(0);
    let helper_pool: Vec<&Person> = pool.iter().copied().filter(|p| p.id != helped).collect();
    let facets = people::facets_for(&dir, &helper_pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let mut current: Vec<&Person> = people::filter_pool(&dir, &helper_pool, &query(), &sel(), &[], &prefs);
    current.sort_by_cached_key(|p| (!helpers().contains(&p.id.to_string()), !p.privileges.contains(&Privilege::ElderlyCare), people::fold(&p.display_name(&prefs))));
    let summary = tr!("people-people-shown", shown = current.len(), total = helper_pool.len());
    let shown: Vec<String> = current.iter().map(|p| p.id.to_string()).collect();
    let rows: Vec<Row> = current
        .iter()
        .map(|p| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label());
            if p.privileges.contains(&Privilege::ElderlyCare) {
                r = r.with_tag(Tag::new(tr("people-privilege-elderly-care"), Tone::Info).with_icon(Icon::Family));
            }
            r
        })
        .collect();
    let order = week_order(&prefs);
    let kind_helpers: Vec<String> = dir.care_kind(kind()).map(|k| k.helpers).unwrap_or_default().iter().filter(|p| **p != helped).filter_map(|p| dir.person(*p)).map(|p| p.display_name(&prefs)).collect();
    let kind_options: Vec<SelectOption> = kinds.iter().map(|k| SelectOption::new(k.id.to_string(), k.label())).collect();
    let helper_options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("users-care-visit-by-nobody")))
        .chain(helpers().iter().filter_map(|h| h.parse::<u32>().ok()).filter_map(|h| dir.person(h)).map(|p| SelectOption::new(p.id.to_string(), p.display_name(&prefs))))
        .collect();
    let history: Vec<ListEntry> = existing
        .as_ref()
        .map(|t| {
            t.visits
                .iter()
                .rev()
                .map(|v| ListEntry {
                    icon: Icon::Check,
                    title: day_text(&prefs, &v.date),
                    subtitle: v.note.clone().unwrap_or_default(),
                    meta: v.by.and_then(|p| dir.person(p)).map(|p| p.display_name(&prefs)).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    let save = move |_| {
        let draft = CareTaskDraft {
            kind: kind(),
            person: person().parse().unwrap_or(0),
            helpers: helpers().iter().filter_map(|p| p.parse().ok()).collect(),
            // Set days of an older version stay until the task gets its weekdays.
            schedule: if days().is_empty() { old_schedule.clone() } else { None },
            notes: notes(),
            days: days(),
            time: time(),
            per_turn: per_turn().parse().unwrap_or(1),
        };
        if draft.person == 0 {
            error.set(Some(tr("users-care-error-person")));
            return;
        }
        match state.update_directory(|d| d.save_care_task(id, draft)) {
            Ok(_) => {
                toaster.success(tr("users-care-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let record = move |_| {
        let Some(task) = id else { return };
        let today = people::today_iso();
        let by = visit_by().parse().ok();
        match state.update_directory(|d| d.record_care_visit(task, &visit_date(), by, &visit_note(), &today)) {
            Ok(()) => {
                toaster.success(tr("users-care-visit-saved"));
                visit_note.set(String::new());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("users-care-dialog-title") } else { tr("users-care-add") },
            description: tr("users-care-dialog-description"),
            actions: if can_write {
                Some(rsx! {
                    EditActions {
                        on_save: save,
                        on_cancel: move |_| onclose.call(()),
                        on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                    }
                })
            } else {
                None
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("users-care-kind"), required: true,
                    Select { value: kind().to_string(), options: kind_options, onchange: move |v: String| { kind.set(v.parse().unwrap_or(1)); error.set(None); } }
                }
                Field { label: tr("users-care-person"), required: true, help: tr("users-care-person-help") }
                FilterBar {
                    query: person_query(),
                    on_query: move |q| person_query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets: person_facets,
                    selected: person_sel(),
                    on_select: move |v| person_sel.set(v),
                    summary: person_summary,
                }
                ChoiceList {
                    groups: person_groups,
                    selected: Some(person()).filter(|p| !p.is_empty()),
                    on_choose: move |v: Option<String>| { person.set(v.unwrap_or_default()); error.set(None); },
                }
                Field { label: tr("users-care-days"), help: tr("users-care-days-help"),
                    Cluster { gap: Gap::Xs,
                        for d in order.iter().copied() {
                            ChipToggle {
                                key: "{d}",
                                label: weekday_label(d),
                                selected: days().contains(&d),
                                onclick: move |_| {
                                    let mut w = days.write();
                                    match w.iter().position(|x| *x == d) {
                                        Some(i) => {
                                            w.remove(i);
                                        }
                                        None => w.push(d),
                                    }
                                    error.set(None);
                                },
                            }
                        }
                    }
                }
                Grid { cols: 2,
                    Field { label: tr("common-time"), help: tr("users-care-time-help"),
                        TextInput { kind: InputKind::Time, value: time(), oninput: move |v| { time.set(v); error.set(None); } }
                    }
                    Field { label: tr("users-care-per-turn"),
                        TextInput { kind: InputKind::Number, value: per_turn(), oninput: move |v| per_turn.set(v) }
                    }
                }
                Field { label: tr("users-care-notes"), help: tr("users-care-notes-help"),
                    TextArea { value: notes(), rows: 2, oninput: move |v| notes.set(v) }
                }
                Field {
                    label: tr("users-care-helpers"),
                    help: if helpers().is_empty() {
                        if kind_helpers.is_empty() { tr("users-care-helpers-none-for-kind") } else { tr!("users-care-helpers-from-kind", names = kind_helpers.join(", ")) }
                    } else {
                        tr!("territories-tasks-chosen", count = helpers().len())
                    },
                }
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary,
                }
                PickList {
                    rows,
                    selected: helpers(),
                    on_toggle: move |pid: String| {
                        let mut c = helpers.write();
                        if !c.remove(&pid) {
                            c.insert(pid);
                        }
                    },
                    on_all: move |on: bool| {
                        let mut c = helpers.write();
                        c.retain(|x| !shown.contains(x));
                        if on {
                            c.extend(shown.iter().cloned());
                        }
                    },
                }
                if existing.is_some() {
                    Divider { label: tr("users-care-history") }
                    if history.is_empty() {
                        Text { tone: TextTone::Muted, {tr("users-care-history-empty")} }
                    } else {
                        ItemList { items: history }
                    }
                    if can_write {
                        Grid { cols: 2,
                            Field { label: tr("users-care-visit-date"),
                                TextInput { kind: InputKind::Date, value: visit_date(), oninput: move |v| { visit_date.set(v); error.set(None); } }
                            }
                            Field { label: tr("users-care-visit-by"),
                                Select { value: visit_by(), options: helper_options, onchange: move |v| visit_by.set(v) }
                            }
                        }
                        Field { label: tr("users-care-visit-note"),
                            TextInput { value: visit_note(), oninput: move |v| visit_note.set(v) }
                        }
                        Cluster {
                            ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("users-care-visit-add"), onclick: record }
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("users-care-delete-title"),
            message: tr("users-care-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_care_task(i));
                }
                toaster.success(tr("users-care-deleted"));
                onclose.call(());
            },
        }
    }
}

/// The kinds of help: the built-in ones (renamed or not) and the congregation's own.
#[component]
fn KindsDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let kinds = dir.care_kind_list();
    let mut editing = use_signal(|| None::<u32>);
    let mut name = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut confirm_delete = use_signal(|| false);
    let mut chosen = use_signal(BTreeSet::<String>::new);
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let prefs = state.preferences();
    let pool = helped_pool(&dir);
    let facets = people::facets_for(&dir, &pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &[]);
    let mut current: Vec<&Person> = people::filter_pool(&dir, &pool, &query(), &sel(), &[], &prefs);
    current.sort_by_cached_key(|p| (!chosen().contains(&p.id.to_string()), !p.privileges.contains(&Privilege::ElderlyCare), people::fold(&p.display_name(&prefs))));
    let summary = tr!("people-people-shown", shown = current.len(), total = pool.len());
    let shown: Vec<String> = current.iter().map(|p| p.id.to_string()).collect();
    let rows: Vec<Row> = current
        .iter()
        .map(|p| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label());
            if p.privileges.contains(&Privilege::ElderlyCare) {
                r = r.with_tag(Tag::new(tr("people-privilege-elderly-care"), Tone::Info).with_icon(Icon::Family));
            }
            r
        })
        .collect();
    let entries: Vec<ListEntry> = kinds
        .iter()
        .map(|k| {
            let n = dir.care_tasks.iter().filter(|t| t.kind == k.id).count();
            ListEntry {
                icon: kind_icon(k),
                title: k.label(),
                subtitle: match (k.built_in.is_some(), k.helpers.len()) {
                    (_, h) if h > 0 => tr!("users-care-kind-helpers-count", count = h),
                    (true, _) => tr("users-care-kind-built-in"),
                    _ => String::new(),
                },
                meta: tr!("users-care-tasks-count", count = n),
            }
        })
        .collect();
    let options: Vec<SelectOption> = std::iter::once(SelectOption::new("", tr("users-care-kind-new"))).chain(kinds.iter().map(|k| SelectOption::new(k.id.to_string(), k.label()))).collect();
    let reset = move || {
        let (mut e, mut n, mut err, mut c) = (editing, name, error, chosen);
        e.set(None);
        n.set(String::new());
        err.set(None);
        c.set(BTreeSet::new());
    };
    let save = move |_| match state.update_directory(|d| {
        let id = d.save_care_kind(editing(), &name())?;
        d.set_care_kind_helpers(id, chosen().iter().filter_map(|p| p.parse().ok()).collect());
        Ok::<u32, String>(id)
    }) {
        Ok(_) => {
            toaster.success(tr("users-care-kind-saved"));
            reset();
        }
        Err(e) => error.set(Some(e)),
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("users-care-kinds"),
            description: tr("users-care-kinds-description"),
            Stack {
                ItemList { items: entries }
                Divider { label: tr("users-care-kind-edit") }
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("users-care-kind"),
                    Select {
                        value: editing().map(|i| i.to_string()).unwrap_or_default(),
                        options,
                        onchange: move |v: String| {
                            let id: Option<u32> = v.parse().ok();
                            editing.set(id);
                            let kind = id.and_then(|i| state.directory().care_kind(i));
                            name.set(kind.as_ref().map(|k| k.label()).unwrap_or_default());
                            chosen.set(kind.map(|k| k.helpers.iter().map(|p| p.to_string()).collect()).unwrap_or_default());
                            error.set(None);
                        },
                    }
                }
                Field { label: tr("common-name"), help: if editing().is_some_and(|i| i <= 2) { tr("users-care-kind-name-help") } else { String::new() },
                    TextInput { value: name(), placeholder: tr("users-care-kind-placeholder"), oninput: move |v| { name.set(v); error.set(None); } }
                }
                Field { label: tr("users-care-kind-helpers"), help: tr!("users-care-kind-helpers-help", count = chosen().len()) }
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary,
                }
                PickList {
                    rows,
                    selected: chosen(),
                    on_toggle: move |pid: String| {
                        let mut c = chosen.write();
                        if !c.remove(&pid) {
                            c.insert(pid);
                        }
                    },
                    on_all: move |on: bool| {
                        let mut c = chosen.write();
                        c.retain(|x| !shown.contains(x));
                        if on {
                            c.extend(shown.iter().cloned());
                        }
                    },
                }
                Cluster { gap: Gap::Sm,
                    ActionButton { action: if editing().is_some() { Action::Save } else { Action::Add }, variant: ButtonVariant::Secondary, onclick: save }
                    if editing().is_some() {
                        ActionButton { action: Action::Cancel, onclick: move |_| reset() }
                        ActionButton { action: Action::Delete, onclick: move |_| confirm_delete.set(true) }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm_delete(),
            title: tr!("users-care-kind-delete-title", name = name()),
            message: tr("users-care-kind-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_delete.set(false),
            onconfirm: move |_| {
                confirm_delete.set(false);
                if let Some(id) = editing() {
                    match state.update_directory(|d| d.delete_care_kind(id)) {
                        Ok(()) => reset(),
                        Err(e) => error.set(Some(e)),
                    }
                }
            },
        }
    }
}

/// The turns of a month: planners see them as they are (with what is not sent yet); everyone else
/// sees what was sent.
#[component]
fn TurnsList(month: Ym, planner: bool, on_open: EventHandler<u32>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let shown: Vec<(u32, u32, CareTurnVersion, Option<SendStatus>)> = if planner {
        dir.care_turns_in(month).iter().map(|t| (t.id, t.task, t.current(), Some(t.status()))).collect()
    } else {
        let mut v: Vec<(u32, u32, CareTurnVersion, Option<SendStatus>)> = dir
            .care_turns
            .iter()
            .filter_map(|t| t.sent.clone().map(|s| (t.id, t.task, s, None)))
            .filter(|(_, _, s, _)| people::parse_date(&s.date).is_some_and(|(y, m, _)| (y, m) == month))
            .collect();
        v.sort_by(|a, b| (&a.2.date, &a.2.time).cmp(&(&b.2.date, &b.2.time)));
        v
    };
    let without = shown.iter().filter(|(_, task, v, s)| *s != Some(SendStatus::Removed) && dir.care_task(*task).is_some_and(|t| v.helpers.len() < usize::from(t.per_turn.max(1)))).count();
    if shown.is_empty() {
        return rsx! {
            EmptyState {
                icon: Icon::Family,
                title: tr!("service-nothing-planned", month = month_label(month)),
                description: if planner { tr("users-care-turns-empty-planner") } else { tr("service-appear-when-sent") },
            }
        };
    }
    rsx! {
        if planner && without > 0 {
            Alert { tone: Tone::Warning, {tr!("users-care-turns-without", count = without)} }
        }
        Grid { cols: 3, gap: Gap::Sm,
            for (id, task, v, status) in shown {
                {
                    let t = dir.care_task(task);
                    let helped = t.and_then(|t| dir.person(t.person)).map(|p| p.display_name(&prefs)).unwrap_or_else(|| tr("common-unknown"));
                    let kind = t.and_then(|t| dir.care_kind(t.kind));
                    let names: Vec<String> = v.helpers.iter().filter_map(|p| dir.person(*p)).map(|p| p.display_name(&prefs)).collect();
                    let mut tags = Vec::new();
                    if let Some(k) = &kind {
                        tags.push(Tag::new(k.label(), Tone::Info).with_icon(kind_icon(k)));
                    }
                    if names.is_empty() {
                        tags.push(Tag::new(tr("users-care-turn-no-helper"), Tone::Error).with_icon(Icon::Warning));
                    } else {
                        tags.push(Tag::new(names.join(", "), Tone::Neutral).with_icon(Icon::User));
                    }
                    if let Some(tag) = status.and_then(status_tag) {
                        tags.push(tag);
                    }
                    let title = match &v.time {
                        Some(time) => format!("{} · {time}", day_text(&prefs, &v.date)),
                        None => day_text(&prefs, &v.date),
                    };
                    rsx! {
                        RecordCard {
                            key: "{id}",
                            title,
                            avatar: helped.clone(),
                            subtitle: helped,
                            tags,
                            onclick: move |_| if planner { on_open.call(id) },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TurnsCalendar(month: Ym, planner: bool, on_month: EventHandler<Ym>, on_open: EventHandler<u32>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let (y, m, d) = crate::prefs::today();
    let versions: Vec<(u32, u32, CareTurnVersion, Option<SendStatus>)> = if planner {
        dir.care_turns.iter().filter(|t| !t.removed).map(|t| (t.id, t.task, t.current(), Some(t.status()))).collect()
    } else {
        dir.care_turns.iter().filter_map(|t| t.sent.clone().map(|s| (t.id, t.task, s, None))).collect()
    };
    let entries: Vec<CalendarEntry> = versions
        .into_iter()
        .filter_map(|(id, task, v, status)| {
            let date = people::parse_date(&v.date)?;
            let t = dir.care_task(task)?;
            let helped = dir.person(t.person).map(|p| p.display_name(&prefs)).unwrap_or_default();
            let kind = dir.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
            let names: Vec<String> = v.helpers.iter().filter_map(|p| dir.person(*p)).map(|p| p.display_name(&prefs)).collect();
            let tone = match (names.is_empty(), status) {
                (true, _) => Tone::Error,
                (_, Some(SendStatus::NotSent | SendStatus::Changed)) => Tone::Warning,
                _ => Tone::Info,
            };
            let who = if names.is_empty() { tr("users-care-turn-no-helper") } else { names.join(", ") };
            Some(CalendarEntry {
                id: id.to_string(),
                title: format!("{}{helped}", v.time.as_ref().map(|t| format!("{t} ")).unwrap_or_default()),
                subtitle: format!("{kind} · {who}"),
                from: date,
                to: date,
                tone,
                icon: Icon::Family,
                detail: Some(who),
            })
        })
        .collect();
    rsx! {
        Calendar {
            month,
            entries,
            today: (y, m, d),
            min: crate::reports::shift(this_month(), -24),
            max: crate::reports::shift(this_month(), 12),
            week_starts_sunday: prefs.week_start == WeekStart::Sunday,
            empty_text: tr("users-care-turns-calendar-empty"),
            on_month: move |v| on_month.call(v),
            on_select: move |id: String| {
                if planner && let Ok(id) = id.parse::<u32>() {
                    on_open.call(id);
                }
            },
        }
    }
}

/// One turn: its day, time and helpers (the people who may give the help first, with whether
/// they can that day).
#[component]
fn TurnDialog(id: Option<u32>, month: Ym, can_write: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.care_turn(i).cloned());
    let tasks: Vec<crate::elderly::CareTask> = dir.care_tasks.clone();
    let default_date = if month == this_month() { people::today_iso() } else { format!("{:04}-{:02}-01", month.0, month.1) };
    let mut task = use_signal(|| existing.as_ref().map(|t| t.task).or_else(|| tasks.first().map(|t| t.id)).unwrap_or(0));
    let mut date = use_signal(|| existing.as_ref().map(|t| t.date.clone()).unwrap_or(default_date));
    let mut time = use_signal(|| existing.as_ref().and_then(|t| t.time.clone()).or_else(|| tasks.first().and_then(|t| t.time.clone())).unwrap_or_default());
    let mut chosen = use_signal(|| existing.as_ref().map(|t| t.helpers.iter().map(|p| p.to_string()).collect::<BTreeSet<String>>()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let task_options: Vec<SelectOption> = tasks
        .iter()
        .map(|t| {
            let helped = dir.person(t.person).map(|p| p.display_name(&prefs)).unwrap_or_default();
            let kind = dir.care_kind(t.kind).map(|k| k.label()).unwrap_or_default();
            SelectOption::new(t.id.to_string(), format!("{helped} · {kind}"))
        })
        .collect();
    let the_task = dir.care_task(task()).cloned();
    let probe = crate::elderly::CareTurn {
        id: id.unwrap_or(0),
        task: task(),
        date: date(),
        time: None,
        helpers: Vec::new(),
        sent: None,
        removed: false,
    };
    let eligible: BTreeSet<u32> = the_task.as_ref().map(|t| dir.care_eligible(t).into_iter().collect()).unwrap_or_default();
    let order = |f: CareFit| match f {
        CareFit::Available => 0,
        CareFit::BusyThatDay => 1,
        CareFit::Away => 2,
        CareFit::NotListed => 3,
    };
    let helped = the_task.as_ref().map(|t| t.person).unwrap_or(0);
    let mut people_rows: Vec<(&Person, CareFit)> = dir.people.iter().filter(|p| p.moved_away.is_none() && p.id != helped).map(|p| (p, dir.care_fit(p.id, &probe))).collect();
    people_rows.sort_by_cached_key(|(p, f)| (!chosen().contains(&p.id.to_string()), !eligible.contains(&p.id), order(*f), people::fold(&p.display_name(&prefs))));
    let rows: Vec<Row> = people_rows
        .iter()
        .map(|(p, f)| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs));
            if let Some(t) = fit_tag(*f) {
                r = r.with_tag(t);
            }
            if !eligible.contains(&p.id) {
                r = r.with_subtitle(tr("users-care-fit-not-listed"));
            }
            r
        })
        .collect();
    let all: Vec<String> = people_rows.iter().map(|(p, _)| p.id.to_string()).collect();
    let wanted = the_task.as_ref().map(|t| t.per_turn.max(1)).unwrap_or(1);
    let status = existing.as_ref().map(|t| t.status());
    let save = move |_| {
        let helpers: Vec<u32> = chosen().iter().filter_map(|p| p.parse().ok()).collect();
        match state.update_directory(|d| d.save_care_turn(id, task(), &date(), &time(), helpers)) {
            Ok(_) => {
                toaster.success(tr("users-care-turn-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("users-care-turn-title") } else { tr("users-care-turn-add") },
            description: tr!("users-care-turn-description", count = wanted),
            actions: if can_write {
                Some(rsx! {
                    EditActions {
                        on_save: save,
                        on_cancel: move |_| onclose.call(()),
                        on_delete: existing.as_ref().is_some_and(|t| !t.removed).then_some(EventHandler::new(move |_| confirm.set(true))),
                    }
                })
            } else {
                None
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                match status {
                    Some(SendStatus::Removed) => rsx! {
                        Alert { tone: Tone::Error, title: tr("service-removed-title"),
                            Stack { gap: Gap::Sm,
                                Text { {tr("users-care-turn-removed-help")} }
                                Cluster {
                                    ActionButton {
                                        action: Action::Undo,
                                        label: tr("service-keep-it"),
                                        onclick: move |_| {
                                            if let Some(i) = id {
                                                state.update_directory(|d| d.keep_care_turn(i));
                                            }
                                            onclose.call(());
                                        },
                                    }
                                }
                            }
                        }
                    },
                    Some(SendStatus::Changed) => rsx! { Text { tone: TextTone::Small, {tr("users-care-turn-changed-help")} } },
                    Some(SendStatus::NotSent) => rsx! { Text { tone: TextTone::Small, {tr("service-not-sent-help")} } },
                    _ => rsx! {},
                }
                if tasks.is_empty() {
                    Alert { tone: Tone::Info, {tr("users-care-turn-no-tasks")} }
                } else {
                    Field { label: tr("users-care-turn-task"), required: true,
                        Select {
                            value: task().to_string(),
                            options: task_options,
                            onchange: move |v: String| {
                                let t: u32 = v.parse().unwrap_or(0);
                                task.set(t);
                                if let Some(x) = state.directory().care_task(t).and_then(|x| x.time.clone()) {
                                    time.set(x);
                                }
                                error.set(None);
                            },
                        }
                    }
                }
                Grid { cols: 2,
                    Field { label: tr("common-date"), required: true,
                        TextInput { kind: InputKind::Date, value: date(), oninput: move |v| { date.set(v); error.set(None); } }
                    }
                    Field { label: tr("common-time"),
                        TextInput { kind: InputKind::Time, value: time(), oninput: move |v| { time.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("users-care-turn-helpers"), help: tr!("users-care-turn-helpers-help", chosen = chosen().len(), wanted = wanted) }
                PickList {
                    rows,
                    selected: chosen(),
                    on_toggle: move |pid: String| {
                        let mut c = chosen.write();
                        if !c.remove(&pid) {
                            c.insert(pid);
                        }
                    },
                    on_all: move |on: bool| {
                        let mut c = chosen.write();
                        c.retain(|x| !all.contains(x));
                        if on {
                            c.extend(all.iter().cloned());
                        }
                    },
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("users-care-turn-delete-title"),
            message: tr("users-care-turn-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_care_turn(i));
                }
                toaster.success(tr("users-care-turn-deleted"));
                onclose.call(());
            },
        }
    }
}
