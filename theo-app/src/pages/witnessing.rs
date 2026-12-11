//! *Ministry › Public witnessing*: shifts (list or calendar), weekly presets with the people a
//! shift needs and who is available, shift supervisors, filling and assigning a month, sending,
//! and statistics. Same flow as meetings for field service.
//! Rules: `docs/model/m16-public-witnessing.md`.

use crate::people::{self, parse_date, Directory, Person};
use crate::prefs::{Preferences, WeekStart};
use crate::public_witnessing::{resize_slots, weekday_label, Fit, Needs, Role, ShiftDraft, ShiftVersion, Slot};
use crate::reports::{month_label, Ym};
use crate::service_meetings::{weekday_of, SendStatus};
use crate::state::use_app_state;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_i18n::tr;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

const PAGE: &str = "ministry/witnessing";
/// The people filters of the witness lists (supervisors, assign together, do not assign together).
const PICK_FACETS: [&str; 5] = [people::FACET_TYPE, people::FACET_APPOINTMENT, people::FACET_GROUP, people::FACET_GENDER, people::FACET_LABELS];
const F_LINKED: &str = "linked";

/// A yes/no filter of the witness lists: `label`, with `yes` and `no` as its values.
fn yes_no_facet<'a>(label: String, icon: Icon, yes: String, no: String, has: impl Fn(&Person) -> bool + 'a) -> people::ExtraFacet<'a> {
    people::ExtraFacet {
        def: (F_LINKED, label, icon, vec![("yes".into(), yes), ("no".into(), no)]),
        values: Box::new(move |p: &Person| vec![if has(p) { "yes" } else { "no" }.to_string()]),
    }
}

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

fn day_title(iso: &str) -> String {
    match (parse_date(iso), weekday_of(iso)) {
        (Some((_, m, d)), Some(w)) => tr!("service-day-title", weekday = weekday_label(w), day = d, month = theo_ui::month_name(m)),
        _ => iso.to_string(),
    }
}

fn week_order(prefs: &Preferences) -> Vec<u8> {
    let first = if prefs.week_start == WeekStart::Sunday { 0 } else { 1 };
    (0..7).map(|i| (first + i) % 7).collect()
}

fn names(dir: &Directory, prefs: &Preferences, slots: &[Slot]) -> String {
    slots.iter().filter_map(|s| s.person).filter_map(|p| dir.person(p)).map(|p| p.display_name(prefs)).collect::<Vec<_>>().join(", ")
}

fn status_tag(s: SendStatus) -> Option<Tag> {
    match s {
        SendStatus::Sent => None,
        SendStatus::NotSent => Some(Tag::new(tr("service-status-not-sent"), Tone::Warning).with_icon(Icon::Clock)),
        SendStatus::Changed => Some(Tag::new(tr("service-status-changed"), Tone::Warning).with_icon(Icon::Edit)),
        SendStatus::Removed => Some(Tag::new(tr("service-status-removed"), Tone::Error).with_icon(Icon::Trash)),
    }
}

fn filled_tag(filled: usize, places: usize) -> Tag {
    match (filled, places) {
        (0, _) => Tag::new(tr("service-nobody-yet"), Tone::Error).with_icon(Icon::Warning),
        (f, p) if f < p => Tag::new(tr!("service-people-filled", count = f, total = p), Tone::Warning).with_icon(Icon::Users),
        (_, p) => Tag::new(tr!("common-people-count", count = p), Tone::Success).with_icon(Icon::Users),
    }
}

/// "Choose a shift supervisor", "Choose a brother"… for an empty place.
fn choose_title(role: Role) -> String {
    tr(match role {
        Role::Supervisor => "service-choose-supervisor",
        Role::Man => "service-choose-brother",
        Role::Woman => "service-choose-sister",
        Role::Anyone => "service-choose-publisher",
    })
}

fn fit_tag(f: Fit) -> Option<Tag> {

    match f {
        Fit::Available => Some(Tag::new(f.label(), Tone::Success).with_icon(Icon::Check)),
        Fit::NotForThisSlot | Fit::BusyThatDay => Some(Tag::new(f.label(), Tone::Warning).with_icon(Icon::Clock)),
        Fit::Away => Some(Tag::new(f.label(), Tone::Error).with_icon(Icon::Absence)),
        Fit::NotSupervisor | Fit::WrongGender | Fit::NoPrivilege => None,
    }
}

/// `/app/ministry/witnessing`
#[component]
pub fn WitnessingPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let planner = state.can_write(PAGE);
    let dir = state.directory();
    let mut view = (state.pw_view)();
    // Presets have their own page now; an old "presets" choice falls back to the list.
    if view == "presets" || (!planner && view == "statistics") {
        view = "list".into();
    }
    let navigator = navigator();
    let month = (state.pw_month)().unwrap_or_else(this_month);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut confirm_send = use_signal(|| false);
    let mut confirm_clear = use_signal(|| false);
    let unsent = dir.unsent_shift_changes(month);
    let count = |s: SendStatus| unsent.iter().filter(|(_, x)| *x == s).count();
    let (new, changed, removed) = (count(SendStatus::NotSent), count(SendStatus::Changed), count(SendStatus::Removed));

    let on_fill = move |id: String| {
        if (id == "fill" || id == "fill-assign") && state.directory().shift_presets.iter().all(|p| !p.enabled) {
            toaster.error(tr("service-shifts-add-presets-first"));
            navigator.push(crate::Route::WitnessingPresetsPage {});
            return;
        }
        match id.as_str() {
            "fill" | "fill-assign" => {
                let r = state.update_directory(|d| d.fill_shift_month(month, id == "fill-assign"));
                // Whole sentences, one after the other.
                let mut text = match r.added {
                    0 => tr("service-shifts-filled-none"),
                    n => tr!("service-shifts-added", count = n),
                };
                if id == "fill-assign" {
                    text.push(' ');
                    text.push_str(&tr!("service-places-filled", count = r.assigned));
                }
                if !r.skipped_days.is_empty() {
                    text.push(' ');
                    text.push_str(&tr!("service-days-skipped", count = r.skipped_days.len()));
                }
                if r.empty > 0 {
                    toaster.show(Tone::Warning, format!("{text} {}", tr!("service-places-empty", count = r.empty)));
                } else {
                    toaster.success(text);
                }
            }
            "assign" => {
                let (a, left) = state.update_directory(|d| d.assign_shifts(month));
                if left > 0 {
                    toaster.show(Tone::Warning, format!("{} {}", tr!("service-places-filled", count = a), tr!("service-places-still-empty", count = left)));
                } else if a == 0 {
                    toaster.success(tr("service-every-place-filled"));
                } else {
                    toaster.success(tr!("service-places-filled", count = a));
                }
            }
            "clear" => confirm_clear.set(true),
            _ => {}
        }
    };

    let on_export = {
        let dir = dir.clone();
        let prefs = state.report_preferences();
        let congregation = congregation.clone();
        move |id: String| {
            let Some(format) = crate::export::Format::parse(&id) else { return };
            let rows: Vec<Vec<String>> = shown_shifts(&dir, month, planner)
                .into_iter()
                .filter(|(_, _, s)| *s != Some(SendStatus::Removed))
                .map(|(_, v, _)| {
                    let sup = v.slots.iter().find(|x| x.role == Role::Supervisor).and_then(|x| x.person).and_then(|p| dir.person(p)).map(|p| p.display_name(&prefs)).unwrap_or_default();
                    let others: Vec<String> = v.slots.iter().filter(|x| x.role != Role::Supervisor).filter_map(|x| x.person).filter_map(|p| dir.person(p)).map(|p| p.display_name(&prefs)).collect();
                    vec![day_title(&v.date), format!("{}–{}", v.start, v.end), v.place.clone(), sup, others.join(", ")]
                })
                .collect();
            if rows.is_empty() {
                toaster.error(tr("service-shifts-export-empty"));
                return;
            }
            let columns = [tr("common-date"), tr("common-time"), tr("service-place"), tr("service-role-supervisor"), tr("common-people")];
            let table = crate::export::Table {
                title: format!("{congregation} · {}", tr("common-public-witnessing")),
                subtitle: month_label(month),
                columns: columns.to_vec(),
                widths: vec![2.0, 1.2, 2.0, 1.6, 3.2],
                rows,
            };
            super::users::save_export(&table, format, &congregation, &format!("public-witnessing-{:04}-{:02}", month.0, month.1), toaster);
        }
    };
    let export = rsx! { super::users::ExportMenu { csv_description: tr("service-shifts-export-csv"), onselect: on_export } };
    let actions: Element = if !planner {
        export
    } else if view == "statistics" {
        rsx! { ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("service-shifts-schedules"), onclick: move |_| { navigator.push(crate::Route::WitnessingPresetsPage {}); } } }
    } else {
        rsx! {
            ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("service-shifts-schedules"), onclick: move |_| { navigator.push(crate::Route::WitnessingPresetsPage {}); } }
            {export}
            MenuButton {
                label: tr("service-fill-month"),
                icon: Icon::Magic,
                items: vec![
                    MenuItem::new("fill", tr("service-fill"), Icon::Calendar).with_description(tr("service-shifts-fill-help")),
                    MenuItem::new("fill-assign", tr("service-fill-and-assign"), Icon::Magic).with_description(tr("service-shifts-fill-assign-help")),
                    MenuItem::new("assign", tr("service-shifts-assign"), Icon::User).with_description(tr("service-shifts-assign-help")),
                    MenuItem::new("clear", tr("service-clear-month"), Icon::Trash).with_description(tr("service-shifts-clear-help")),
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
            ActionButton { action: Action::Add, label: tr("service-shifts-add"), onclick: move |_| editing.set(Some(None)) }
        }
    };

    rsx! {
        Page {
            title: tr("common-public-witnessing"),
            subtitle: tr!("service-witnessing-subtitle", congregation = congregation.as_str()),
            actions,
            StickyBar {
                Segmented {
                    value: view.clone(),
                    options: {
                        let mut o = vec![
                            Segment { value: "list".into(), label: tr("service-view-list"), icon: Some(Icon::Report) },
                            Segment { value: "calendar".into(), label: tr("service-view-calendar"), icon: Some(Icon::Calendar) },
                        ];
                        if planner {
                            o.push(Segment { value: "statistics".into(), label: tr("service-view-statistics"), icon: Some(Icon::Chart) });
                        }
                        o
                    },
                    onchange: move |v: String| state.pw_view.set(v),
                }
                if view == "list" {
                    MonthPicker {
                        value: month,
                        min: crate::reports::shift(this_month(), -24),
                        max: crate::reports::shift(this_month(), 12),
                        today: this_month(),
                        full_width: true,
                        onchange: move |m| state.pw_month.set(Some(m)),
                    }
                }
            }
            match view.as_str() {
                "statistics" => rsx! { StatisticsTab {} },
                _ => rsx! {
                    if planner {
                        Summary { month }
                    } else {
                        Text { tone: TextTone::Muted, {tr!("service-witnessing-intro", month = month_label(month))} }
                    }
                    if view == "calendar" {
                        ShiftsCalendar { month, planner, on_open: move |id| editing.set(Some(Some(id))) }
                    } else {
                        ShiftsList { month, planner, on_open: move |id| editing.set(Some(Some(id))) }
                    }
                },
            }
        }
        if let Some(id) = editing() {
            ShiftDialog { key: "{id:?}", id, month, onclose: move |_| editing.set(None) }
        }
        ConfirmDialog {
            open: confirm_send(),
            title: tr!("service-send-title", month = month_label(month)),
            message: {
                let mut parts = Vec::new();
                if new > 0 { parts.push(tr!("service-shifts-send-new", count = new)); }
                if changed > 0 { parts.push(tr!("service-shifts-send-changed", count = changed)); }
                if removed > 0 { parts.push(tr!("service-shifts-send-removed", count = removed)); }
                tr!("service-shifts-send-message", changes = parts.join(", "))
            },
            confirm: Action::Send,
            oncancel: move |_| confirm_send.set(false),
            onconfirm: move |_| {
                let n = state.update_directory(|d| d.send_shift_month(month));
                confirm_send.set(false);
                toaster.success(tr!("service-changes-sent", count = n));
            },
        }
        ConfirmDialog {
            open: confirm_clear(),
            title: tr!("service-clear-title", month = month_label(month)),
            message: tr("service-shifts-clear-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm_clear.set(false),
            onconfirm: move |_| {
                state.update_directory(|d| d.clear_shift_month(month));
                confirm_clear.set(false);
                toaster.success(tr("service-month-cleared"));
            },
        }
    }
}

#[component]
fn Summary(month: Ym) -> Element {
    let state = use_app_state();
    let dir = state.directory();
    let shifts: Vec<_> = dir.shifts_in(month).into_iter().filter(|s| !s.removed).collect();
    let unsent = dir.unsent_shift_changes(month).len();
    let empty: usize = shifts.iter().map(|s| s.filled()).map(|(f, p)| p - f).sum();
    let without_supervisor = if dir.witnessing.supervisors_on { shifts.iter().filter(|s| !s.has_supervisor()).count() } else { 0 };
    if shifts.is_empty() && unsent == 0 {
        return rsx! {
            Alert { tone: Tone::Info, title: tr!("service-nothing-planned", month = month_label(month)),
                {tr("service-shifts-nothing-help")}
            }
        };
    }
    let mut lines = Vec::new();
    if unsent > 0 {
        lines.push(tr!("service-shifts-unsent", count = unsent));
    }
    if empty > 0 {
        lines.push(tr!("service-places-without-anyone", count = empty));
    }
    if without_supervisor > 0 {
        lines.push(tr!("service-shifts-without-supervisor", count = without_supervisor));
    }
    if lines.is_empty() {
        return rsx! { Text { tone: TextTone::Small, {tr("service-shifts-all-done")} } };
    }
    rsx! {
        Alert { tone: Tone::Warning, title: "{month_label(month)}",
            Stack { gap: Gap::Xs,
                for (i, l) in lines.iter().enumerate() {
                    Text { key: "{i}", "{l}" }
                }
            }
        }
    }
}

/// (id, version shown, status for planners).
fn shown_shifts(dir: &Directory, month: Ym, planner: bool) -> Vec<(u32, ShiftVersion, Option<SendStatus>)> {
    if planner {
        dir.shifts_in(month).iter().map(|s| (s.id, s.current(), Some(s.status()))).collect()
    } else {
        dir.sent_shifts_in(month).into_iter().map(|(id, v)| (id, v, None)).collect()
    }
}

#[component]
fn ShiftsList(month: Ym, planner: bool, on_open: EventHandler<u32>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let supervisors_on = dir.witnessing.supervisors_on;
    let shown = shown_shifts(&dir, month, planner);
    if shown.is_empty() {
        return rsx! {
            EmptyState { icon: Icon::PublicWitnessing, title: tr("service-shifts-empty-title"), description: if planner { tr("service-shifts-empty-planner") } else { tr("service-appear-when-sent") } }
        };
    }
    rsx! {
        Grid { cols: 3, gap: Gap::Sm,
            for (id, v, status) in shown {
                {
                    let who = names(&dir, &prefs, &v.slots);
                    let filled = v.slots.iter().filter(|s| s.person.is_some()).count();
                    let mut tags = vec![filled_tag(filled, v.slots.len())];
                    match v.slots.iter().find(|s| s.role == Role::Supervisor && s.person.is_some()).and_then(|s| s.person).and_then(|p| dir.person(p)) {
                        Some(sup) => tags.push(Tag::new(sup.display_name(&prefs), Tone::Neutral).with_icon(Icon::Shield)),
                        None if supervisors_on => tags.push(Tag::new(tr("service-no-supervisor"), Tone::Warning).with_icon(Icon::Shield)),
                        None => {}
                    }
                    if let Some(t) = status.and_then(status_tag) {
                        tags.push(t);
                    }
                    rsx! {
                        RecordCard {
                            key: "{id}",
                            title: format!("{} · {}–{}", day_title(&v.date), v.start, v.end),
                            avatar: v.place.clone(),
                            subtitle: if who.is_empty() { v.place.clone() } else { format!("{} · {who}", v.place) },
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
fn ShiftsCalendar(month: Ym, planner: bool, on_open: EventHandler<u32>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let (y, m, d) = crate::prefs::today();
    let versions: Vec<(u32, ShiftVersion, Option<SendStatus>)> = if planner {
        dir.shifts.iter().filter(|s| !s.removed).map(|s| (s.id, s.current(), Some(s.status()))).collect()
    } else {
        dir.shifts.iter().filter_map(|s| s.sent.clone().map(|v| (s.id, v, None))).collect()
    };
    let entries: Vec<CalendarEntry> = versions
        .into_iter()
        .filter_map(|(id, v, status)| {
            let date = parse_date(&v.date)?;
            let filled = v.slots.iter().filter(|s| s.person.is_some()).count();
            let tone = match (filled, status) {
                (0, _) => Tone::Error,
                (f, _) if f < v.slots.len() => Tone::Warning,
                (_, Some(SendStatus::NotSent | SendStatus::Changed)) => Tone::Warning,
                _ => Tone::Info,
            };
            let who = names(&dir, &prefs, &v.slots);
            Some(CalendarEntry {
                id: id.to_string(),
                title: format!("{} {}", v.start, v.place),
                subtitle: format!("{}–{} · {}", v.start, v.end, if who.is_empty() { tr("service-nobody-yet") } else { who.clone() }),
                from: date,
                to: date,
                tone,
                icon: Icon::PublicWitnessing,
                detail: Some(if who.is_empty() { tr("service-nobody-yet") } else { who }),
            })
        })
        .collect();
    rsx! {
        if planner {
            Text { tone: TextTone::Small, {tr("service-shifts-calendar-legend")} }
        }
        Calendar {
            month,
            entries,
            today: (y, m, d),
            min: crate::reports::shift(this_month(), -24),
            max: crate::reports::shift(this_month(), 12),
            week_starts_sunday: prefs.week_start == WeekStart::Sunday,
            empty_text: tr("service-shifts-calendar-empty"),
            on_month: move |v| state.pw_month.set(Some(v)),
            on_select: move |id: String| {
                if planner && let Ok(id) = id.parse::<u32>() {
                    on_open.call(id);
                }
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The people of a shift: how many of each kind
// ---------------------------------------------------------------------------------------------

/// Number inputs for the people a shift needs (supervisors only when they are switched on).
#[component]
fn NeedsEditor(needs: Needs, supervisors_on: bool, onchange: EventHandler<Needs>, #[props(default)] error: Option<String>) -> Element {
    let roles: Vec<Role> = Role::ALL.into_iter().filter(|r| *r != Role::Supervisor || supervisors_on).collect();
    rsx! {
        Field { label: tr("service-people-per-shift"), error, help: needs.describe(),
            Grid { cols: 4, gap: Gap::Sm,
                for r in roles {
                    Field { key: "{r:?}", label: r.short_plural(),
                        TextInput {
                            kind: InputKind::Number,
                            value: needs.get(r).to_string(),
                            oninput: move |v: String| {
                                let n = v.trim().parse::<u8>().unwrap_or(0).min(9);
                                let mut x = needs;
                                x.set(r, n);
                                onchange.call(x);
                            },
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Presets and shift supervisors
// ---------------------------------------------------------------------------------------------

/// `/app/ministry/witnessing/presets`: the weekly shifts and the shift supervisors (planners).
#[component]
pub fn WitnessingPresetsPage() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut editing = use_signal(|| None::<Option<u32>>);
    let back = (tr("common-public-witnessing"), EventHandler::new(move |_| { navigator.push(crate::Route::WitnessingPage {}); }));
    if !state.can_write(PAGE) {
        return rsx! {
            Page { title: tr("service-shifts-schedules"), back,
                EmptyState { icon: Icon::Lock, title: tr("service-shifts-schedules-locked"), description: tr("service-shifts-presets-locked-help") }
            }
        };
    }
    rsx! {
        Page {
            title: tr("service-shifts-schedules"),
            subtitle: tr!("service-shifts-presets-subtitle", congregation = congregation.as_str()),
            back,
            actions: rsx! { ActionButton { action: Action::Add, label: tr("service-shifts-add-schedule"), onclick: move |_| editing.set(Some(None)) } },
            PresetsTab { on_open: move |id| editing.set(Some(Some(id))) }
        }
        if let Some(id) = editing() {
            PresetDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

#[component]
fn PresetsTab(on_open: EventHandler<u32>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let witnesses = dir.witnesses().len();
    let first = week_order(&prefs)[0];
    let presets = dir.shift_presets_sorted(first);
    let mut choosing = use_signal(|| false);
    let mut partners = use_signal(|| false);
    let mut apart = use_signal(|| false);
    let toaster = use_toaster();
    let settings = dir.witnessing.clone();
    rsx! {
        Text { tone: TextTone::Muted,
            {tr("service-shifts-presets-intro")}
        }
        if witnesses == 0 {
            Alert { tone: Tone::Warning, title: tr("service-shifts-nobody-can-take-part"),
                {tr("service-shifts-give-privilege")}
            }
        }
        Card { title: tr("service-role-supervisors"), icon: Icon::Shield,
            Switch {
                checked: settings.supervisors_on,
                label: tr("service-supervisors-switch"),
                description: tr("service-supervisors-switch-help"),
                onchange: move |on| state.update_directory(|d| d.set_supervisors_on(on)),
            }
            if settings.supervisors_on {
                Cluster { justify: Justify::Between,
                    Text { tone: TextTone::Small, {tr!("service-supervisors-count", count = settings.supervisors.len(), total = witnesses)} }
                    ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("service-choose-who"), onclick: move |_| choosing.set(true) }
                }
            }
        }
        Card { title: tr("service-together-title"), icon: Icon::Family,
            Switch {
                checked: settings.together_on,
                label: tr("service-together-switch"),
                description: tr("service-together-switch-help"),
                onchange: move |on| state.update_directory(|d| d.set_together_on(on)),
            }
            if settings.together_on {
                Cluster { justify: Justify::Between,
                    Text { tone: TextTone::Small, {tr!("service-together-count", count = settings.pairs.len())} }
                    Cluster {
                        ActionButton {
                            action: Action::Add,
                            variant: ButtonVariant::Secondary,
                            label: tr("service-together-families"),
                            onclick: move |_| {
                                let n = state.update_directory(|d| d.pair_families());
                                toaster.success(tr!("service-together-families-done", count = n));
                            },
                        }
                        ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("service-choose-who"), onclick: move |_| partners.set(true) }
                    }
                }
            }
        }
        Card { title: tr("service-apart-title"), icon: Icon::UserMinus,
            Text { tone: TextTone::Muted, {tr("service-apart-help")} }
            Cluster { justify: Justify::Between,
                Text { tone: TextTone::Small, {tr!("service-apart-count", count = settings.apart.len())} }
                ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("service-choose-who"), onclick: move |_| apart.set(true) }
            }
        }
        if presets.is_empty() {
            EmptyState { icon: Icon::Settings, title: tr("service-shifts-no-schedules-title"), description: tr("service-shifts-presets-example") }
        } else {
            Grid { cols: 3, gap: Gap::Sm,
                for p in presets {
                    {
                        let id = p.id;
                        let can = dir.witnesses().iter().filter(|w| p.available.contains(&w.id)).count();
                        let mut tags = vec![
                            Tag::new(p.needs.describe(), Tone::Neutral).with_icon(Icon::Users),
                            Tag::new(tr!("service-available-of-total", count = can, total = witnesses), if can < p.needs.total() as usize { Tone::Warning } else { Tone::Neutral }).with_icon(Icon::Check),
                        ];
                        if !p.enabled {
                            tags.insert(0, Tag::new(tr("service-off-not-filled"), Tone::Neutral).with_icon(Icon::Hide));
                        }
                        rsx! {
                            RecordCard {
                                key: "{id}",
                                title: p.label(),
                                avatar: p.weekday_name(),
                                subtitle: p.place.clone(),
                                tags,
                                onclick: move |_| on_open.call(id),
                            }
                        }
                    }
                }
            }
        }
        if choosing() {
            SupervisorsDialog { onclose: move |_| choosing.set(false) }
        }
        if partners() {
            PartnersDialog { onclose: move |_| partners.set(false) }
        }
        if apart() {
            PartnersDialog { apart: true, onclose: move |_| apart.set(false) }
        }
    }
}

/// Who may be assigned with whom: first a witness, then their partners (family first) and which
/// of them always go together. With `apart`: who is never put in a shift with whom.
#[component]
fn PartnersDialog(#[props(default)] apart: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut person = use_signal(|| None::<u32>);
    let mut chosen = use_signal(BTreeSet::<u32>::new);
    let mut always = use_signal(BTreeSet::<u32>::new);
    // Search and filters, of the witnesses and then of the people chosen for one of them.
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let linked = move |d: &crate::people::Directory, id: u32| if apart { d.apart_from(id) } else { d.partners_of(id) };
    let witnesses: Vec<&Person> = dir.witnesses();
    let name = |id: u32| dir.person(id).map(|p| p.display_name(&prefs)).unwrap_or_default();
    let Some(me) = person() else {
        let extra = [if apart {
            yes_no_facet(tr("service-apart-title"), Icon::UserMinus, tr("service-filter-kept-apart"), tr("service-filter-not-kept-apart"), |p| !dir.apart_from(p.id).is_empty())
        } else {
            yes_no_facet(tr("service-together-title"), Icon::Family, tr("service-filter-has-partners"), tr("service-filter-no-partner"), |p| !dir.partners_of(p.id).is_empty())
        }];
        let facets = people::facets_for(&dir, &witnesses, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &extra);
        let shown = people::filter_pool(&dir, &witnesses, &query(), &sel(), &extra, &prefs);
        let summary = tr!("common-of-total", shown = shown.len(), total = witnesses.len());
        let ids: Vec<u32> = shown.iter().map(|p| p.id).collect();
        let items: Vec<ListEntry> = shown
            .iter()
            .map(|p| {
                let with: Vec<String> = linked(&dir, p.id).into_iter().map(name).collect();
                let always = dir.always_with(p.id).len();
                ListEntry {
                    icon: Icon::User,
                    title: p.display_name(&prefs),
                    subtitle: match (with.is_empty(), apart) {
                        (true, _) => tr("service-together-nobody"),
                        (false, true) => tr!("service-apart-from", names = with.join(", ")),
                        (false, false) if always > 0 => tr!("service-together-with-always", names = with.join(", "), count = always),
                        (false, false) => tr!("service-together-with", names = with.join(", ")),
                    },
                    meta: String::new(),
                }
            })
            .collect();
        return rsx! {
            Dialog {
                open: true,
                onclose: move |_| onclose.call(()),
                title: if apart { tr("service-apart-title") } else { tr("service-together-title") },
                description: if apart { tr("service-apart-dialog-help") } else { tr("service-together-dialog-help") },
                actions: rsx! { ActionButton { action: Action::Cancel, label: tr("people-close"), onclick: move |_| onclose.call(()) } },
                Stack {
                    FilterBar {
                        query: query(),
                        on_query: move |q| query.set(q),
                        search_placeholder: tr("common-search-by-name"),
                        facets,
                        selected: sel(),
                        on_select: move |v| sel.set(v),
                        summary,
                    }
                    if items.is_empty() {
                        Text { tone: TextTone::Muted, {tr("service-filter-nobody")} }
                    }
                    ItemList {
                        items,
                        on_select: move |i: usize| {
                            if let Some(id) = ids.get(i).copied() {
                                let d = state.directory();
                                chosen.set(linked(&d, id).into_iter().collect());
                                always.set(d.always_with(id).into_iter().collect());
                                query.set(String::new());
                                sel.set(FilterSelection::new());
                                person.set(Some(id));
                            }
                        },
                    }
                }
            }
        };
    };
    // Their family first (the usual partners), then everyone else; the chosen ones stay findable
    // with the filter "Chosen".
    let family = dir.family_others(me);
    let pool: Vec<&Person> = witnesses.iter().copied().filter(|p| p.id != me).collect();
    let picked = chosen();
    let extra = [yes_no_facet(tr("service-filter-chosen"), Icon::Check, tr("service-filter-chosen-yes"), tr("service-filter-chosen-no"), move |p| picked.contains(&p.id))];
    let facets = people::facets_for(&dir, &pool, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &extra);
    let mut others = people::filter_pool(&dir, &pool, &query(), &sel(), &extra, &prefs);
    let summary = tr!("common-of-total", shown = others.len(), total = pool.len());
    if !apart {
        others.sort_by_key(|p| !family.contains(&p.id));
    }
    let rows: Vec<Row> = others
        .iter()
        .map(|p| {
            let row = Row::new(p.id.to_string(), p.display_name(&prefs));
            if family.contains(&p.id) && !apart { row.with_subtitle(tr("service-together-family")) } else { row }
        })
        .collect();
    let selected: BTreeSet<String> = chosen().iter().map(|p| p.to_string()).collect();
    // Partners chosen, by name: each gets an "always" switch.
    let mut partners: Vec<(u32, String)> = if apart { Vec::new() } else { chosen().iter().map(|p| (*p, name(*p))).collect() };
    partners.sort_by_cached_key(|(_, n)| crate::people::fold(n));
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if apart { tr!("service-apart-of", name = name(me)) } else { tr!("service-together-partners-of", name = name(me)) },
            description: if apart { tr("service-apart-people-help") } else { tr("service-together-partners-help") },
            actions: rsx! {
                ActionButton {
                    action: Action::Back,
                    onclick: move |_| {
                        query.set(String::new());
                        sel.set(FilterSelection::new());
                        person.set(None);
                    },
                }
                ActionButton {
                    action: Action::Save,
                    onclick: move |_| {
                        if apart {
                            state.update_directory(|d| d.set_apart(me, &chosen()));
                        } else {
                            state.update_directory(|d| d.set_partners(me, &chosen(), &always()));
                        }
                        toaster.success(tr("service-together-saved"));
                        query.set(String::new());
                        sel.set(FilterSelection::new());
                        person.set(None);
                    },
                }
            },
            Stack {
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary,
                }
                if rows.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-filter-nobody")} }
                }
                PickList {
                    rows,
                    selected,
                    on_toggle: move |pid: String| {
                        if let Ok(p) = pid.parse::<u32>() {
                            let mut c = chosen.write();
                            if !c.remove(&p) {
                                c.insert(p);
                            }
                        }
                    },
                }
                if !partners.is_empty() {
                    Card { title: tr("service-together-always-title"), icon: Icon::Family,
                        Text { tone: TextTone::Muted, {tr("service-together-always-help")} }
                        for (p, n) in partners {
                            Switch {
                                key: "{p}",
                                checked: always().contains(&p),
                                label: tr!("service-together-always-with", name = n),
                                onchange: move |on: bool| {
                                    let mut a = always.write();
                                    if on {
                                        a.insert(p);
                                    } else {
                                        a.remove(&p);
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SupervisorsDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut chosen = use_signal(|| dir.witnessing.supervisors.clone());
    let mut query = use_signal(String::new);
    let mut sel = use_signal(FilterSelection::new);
    let witnesses: Vec<&Person> = dir.witnesses();
    let picked = chosen();
    let extra = [yes_no_facet(tr("service-filter-supervisor"), Icon::Shield, tr("service-filter-supervisor-yes"), tr("service-filter-supervisor-no"), move |p| picked.contains(&p.id))];
    let facets = people::facets_for(&dir, &witnesses, &query(), &sel(), people::standard_facets(&dir, &PICK_FACETS), &extra);
    let shown = people::filter_pool(&dir, &witnesses, &query(), &sel(), &extra, &prefs);
    let summary = tr!("common-of-total", shown = shown.len(), total = witnesses.len());
    let rows: Vec<Row> = shown
        .iter()
        .map(|p| {
            let what = p.appointment.map(|a| a.label().to_string()).unwrap_or_else(|| p.publisher_type.label().to_string());
            Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(what)
        })
        .collect();
    let selected: BTreeSet<String> = chosen().iter().map(|p| p.to_string()).collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("service-role-supervisors"),
            description: tr("service-supervisors-dialog-description"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton {
                    action: Action::Save,
                    onclick: move |_| {
                        state.update_directory(|d| d.set_supervisors(chosen()));
                        toaster.success(tr("service-supervisors-saved"));
                        onclose.call(());
                    },
                }
            },
            Stack {
                Text { tone: TextTone::Small, {tr!("service-chosen-count", count = chosen().len())} }
                FilterBar {
                    query: query(),
                    on_query: move |q| query.set(q),
                    search_placeholder: tr("common-search-by-name"),
                    facets,
                    selected: sel(),
                    on_select: move |v| sel.set(v),
                    summary,
                }
                if rows.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-filter-nobody")} }
                }
                PickList {
                    rows,
                    selected,
                    on_toggle: move |pid: String| {
                        if let Ok(p) = pid.parse::<u32>() {
                            let mut c = chosen.write();
                            if !c.remove(&p) {
                                c.insert(p);
                            }
                        }
                    },
                }
            }
        }
    }
}

#[component]
fn PresetDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let supervisors_on = dir.witnessing.supervisors_on;
    let existing = id.and_then(|i| dir.shift_preset(i).cloned());
    let mut weekday = use_signal(|| existing.as_ref().map(|p| p.weekday).unwrap_or(2));
    let mut start = use_signal(|| existing.as_ref().map(|p| p.start.clone()).unwrap_or_else(|| "09:00".into()));
    let mut end = use_signal(|| existing.as_ref().map(|p| p.end.clone()).unwrap_or_else(|| "11:00".into()));
    let mut place = use_signal(|| existing.as_ref().map(|p| p.place.clone()).unwrap_or_default());
    let mut needs = use_signal(|| existing.as_ref().map(|p| p.needs).unwrap_or(Needs { supervisors: u8::from(supervisors_on), anyone: 2, ..Default::default() }));
    let mut available = use_signal(|| existing.as_ref().map(|p| p.available.clone()).unwrap_or_default());
    let mut enabled = use_signal(|| existing.as_ref().is_none_or(|p| p.enabled));
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm = use_signal(|| false);
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());

    let days: Vec<SelectOption> = week_order(&prefs).into_iter().map(|w| SelectOption::new(w.to_string(), theo_i18n::capitalize(&weekday_label(w)))).collect();
    let witnesses: Vec<&Person> = dir.witnesses();
    let rows: Vec<Row> = witnesses
        .iter()
        .map(|p| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.gender.label());
            if supervisors_on && dir.witnessing.supervisors.contains(&p.id) {
                r = r.with_tag(Tag::new(tr("service-role-supervisor-short"), Tone::Neutral).with_icon(Icon::Shield));
            }
            r
        })
        .collect();
    let ticked: BTreeSet<String> = witnesses.iter().filter(|p| available().contains(&p.id)).map(|p| p.id.to_string()).collect();
    let (can, all) = (ticked.len(), witnesses.len());
    let save = move |_| {
        match state.update_directory(|d| d.save_shift_preset(id, weekday(), &start(), &end(), &place(), needs(), available(), enabled())) {
            Ok(_) => {
                toaster.success(tr("service-shifts-schedule-saved"));
                onclose.call(());
            }
            Err(e) => errors.set(e),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("service-shifts-preset-title") } else { tr("service-shifts-add-schedule") },
            description: tr("service-shifts-preset-description"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                Grid { cols: 3,
                    Field { label: tr("common-day"), error: err("weekday"),
                        Select { value: weekday().to_string(), options: days, onchange: move |v: String| weekday.set(v.parse().unwrap_or(2)) }
                    }
                    Field { label: tr("service-start"), required: true, error: err("start"),
                        TextInput { kind: InputKind::Time, value: start(), oninput: move |v| start.set(v) }
                    }
                    Field { label: tr("service-end"), required: true, error: err("end"),
                        TextInput { kind: InputKind::Time, value: end(), oninput: move |v| end.set(v) }
                    }
                }
                Field { label: tr("service-place"), required: true, error: err("place"),
                    TextInput { value: place(), placeholder: tr("service-place-example-square"), oninput: move |v| place.set(v) }
                }
                NeedsEditor { needs: needs(), supervisors_on, error: err("needs"), onchange: move |n| needs.set(n) }
                Switch {
                    checked: enabled(),
                    label: tr("service-shifts-schedule-on"),
                    description: tr("service-shifts-preset-off-help"),
                    onchange: move |v| enabled.set(v),
                }
                Field { label: tr("service-who-is-available"), help: tr!("service-who-is-available-help", count = can, total = all),
                    if rows.is_empty() {
                        Text { tone: TextTone::Muted, {tr("service-shifts-nobody-has-privilege")} }
                    } else {
                        PickList {
                            rows,
                            selected: ticked,
                            on_toggle: move |pid: String| {
                                if let Ok(p) = pid.parse::<u32>() {
                                    let mut a = available.write();
                                    if !a.remove(&p) {
                                        a.insert(p);
                                    }
                                }
                            },
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("service-shifts-delete-schedule-title"),
            message: tr("service-shifts-delete-preset-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_shift_preset(i));
                }
                toaster.success(tr("service-shifts-schedule-deleted"));
                onclose.call(());
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// One shift
// ---------------------------------------------------------------------------------------------

#[component]
fn ShiftDialog(id: Option<u32>, month: Ym, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let supervisors_on = dir.witnessing.supervisors_on;
    let existing = id.and_then(|i| dir.shift(i).cloned());
    let default_date = if month == this_month() { people::today_iso() } else { format!("{:04}-{:02}-01", month.0, month.1) };
    let mut draft = use_signal(|| match &existing {
        Some(s) => ShiftDraft { date: s.date.clone(), start: s.start.clone(), end: s.end.clone(), place: s.place.clone(), preset: s.preset, slots: s.slots.clone() },
        None => ShiftDraft {
            date: default_date.clone(),
            start: "09:00".into(),
            end: "11:00".into(),
            place: String::new(),
            preset: None,
            slots: Vec::new(),
        },
    });
    let mut picking = use_signal(|| None::<usize>);
    // Places that were there before this dialog opened (a place added here and not filled goes away).
    let existing_places = existing.as_ref().map(|s| s.slots.len()).unwrap_or(0);
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm = use_signal(|| false);
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let d = draft();

    let first = week_order(&prefs)[0];
    let mut preset_options = vec![SelectOption::new("", tr("service-shifts-preset-none"))];
    preset_options.extend(dir.shift_presets_sorted(first).iter().map(|p| SelectOption::new(p.id.to_string(), format!("{} · {}", p.label(), p.place))));

    // The places: who, and whether they fit.
    let rows: Vec<Row> = d
        .slots
        .iter()
        .enumerate()
        .map(|(i, s)| match s.person.and_then(|p| dir.person(p)) {
            Some(p) => {
                let mut r = Row::new(i.to_string(), p.display_name(&prefs)).with_subtitle(s.role.label()).with_action();
                if let Some(t) = fit_tag(dir.shift_fit(p.id, s.role, &d.date, d.preset, id)).filter(|t| t.tone != Tone::Success) {
                    r = r.with_tag(t);
                }
                r
            }
            None => Row::new(i.to_string(), choose_title(s.role)).with_subtitle(tr("service-place-empty")),
        })
        .collect();
    let status = existing.as_ref().map(|s| s.status());
    let no_supervisor = supervisors_on && !d.slots.is_empty() && !d.slots.iter().any(|s| s.role == Role::Supervisor && s.person.is_some());
    // People kept apart who are in this shift together.
    let in_shift: Vec<u32> = d.slots.iter().filter_map(|s| s.person).collect();
    let apart: Vec<String> = dir
        .apart_in(&in_shift)
        .into_iter()
        .map(|(a, b)| {
            let n = |p: u32| dir.person(p).map(|p| p.display_name(&prefs)).unwrap_or_default();
            format!("{} – {}", n(a), n(b))
        })
        .collect();

    let save = move |_| {
        let d = draft();
        match state.update_directory(|dir| dir.save_shift(id, &d)) {
            Ok(_) => {
                toaster.success(if id.is_some() { tr("service-shifts-saved") } else { tr("service-shifts-added-one") });
                onclose.call(());
            }
            Err(e) => errors.set(e),
        }
    };

    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("service-shifts-dialog-title") } else { tr("service-shifts-add") },
            description: tr("service-shifts-dialog-description"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.as_ref().is_some_and(|s| !s.removed).then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                match status {
                    Some(SendStatus::Changed) => rsx! { Alert { tone: Tone::Warning, title: tr("service-changed-title"), {tr("service-shifts-still-sees-sent")} } },
                    Some(SendStatus::Removed) => rsx! {
                        Alert { tone: Tone::Error, title: tr("service-removed-title"),
                            Stack { gap: Gap::Sm,
                                Text { {tr("service-shifts-removed-help")} }
                                Cluster {
                                    ActionButton {
                                        action: Action::Undo,
                                        label: tr("service-keep-it"),
                                        onclick: move |_| {
                                            if let Some(i) = id {
                                                state.update_directory(|d| d.keep_shift(i));
                                            }
                                            toaster.success(tr("service-shifts-kept"));
                                            onclose.call(());
                                        },
                                    }
                                }
                            }
                        }
                    },
                    Some(SendStatus::NotSent) => rsx! { Text { tone: TextTone::Small, {tr("service-not-sent-help")} } },
                    _ => rsx! {},
                }
                Field { label: tr("service-shifts-schedule"),
                    Select {
                        value: d.preset.map(|p| p.to_string()).unwrap_or_default(),
                        options: preset_options,
                        onchange: move |v: String| {
                            let p = v.parse::<u32>().ok();
                            let preset = p.and_then(|p| state.directory().shift_preset(p).cloned());
                            let mut w = draft.write();
                            w.preset = p;
                            if let Some(s) = preset {
                                w.start = s.start;
                                w.end = s.end;
                                w.place = s.place;
                                w.slots = resize_slots(&w.slots, s.needs);
                            }
                        },
                    }
                }
                Grid { cols: 3,
                    Field { label: tr("common-date"), required: true, error: err("date"),
                        TextInput { kind: InputKind::Date, value: d.date.clone(), oninput: move |v| draft.write().date = v }
                    }
                    Field { label: tr("service-start"), required: true, error: err("start"),
                        TextInput { kind: InputKind::Time, value: d.start.clone(), oninput: move |v| draft.write().start = v }
                    }
                    Field { label: tr("service-end"), required: true, error: err("end"),
                        TextInput { kind: InputKind::Time, value: d.end.clone(), oninput: move |v| draft.write().end = v }
                    }
                }
                Field { label: tr("service-place"), required: true, error: err("place"),
                    TextInput { value: d.place.clone(), placeholder: tr("service-place-example-square"), oninput: move |v| draft.write().place = v }
                }
                Field { label: tr("service-who-takes-part"), error: err("slots"), help: tr("service-who-takes-part-help"),
                    if !rows.is_empty() {
                        RowList {
                            rows,
                            on_open: move |i: String| picking.set(i.parse().ok()),
                            action: (Icon::Close, Action::Remove.label()),
                            on_action: move |i: String| {
                                if let Ok(i) = i.parse::<usize>() {
                                    let mut w = draft.write();
                                    match w.slots.get(i).map(|s| s.person.is_some()) {
                                        Some(true) => w.slots[i].person = None,
                                        Some(false) => {
                                            w.slots.remove(i);
                                        }
                                        None => {}
                                    }
                                }
                            },
                        }
                    }
                }
                Cluster { gap: Gap::Sm,
                    ActionButton {
                        action: Action::Add,
                        variant: ButtonVariant::Secondary,
                        label: tr("service-add-person"),
                        onclick: move |_| {
                            let mut w = draft.write();
                            w.slots.push(Slot { role: Role::Anyone, person: None });
                            picking.set(Some(w.slots.len() - 1));
                        },
                    }
                    if supervisors_on {
                        ActionButton {
                            action: Action::Add,
                            variant: ButtonVariant::Secondary,
                            label: tr("service-add-supervisor"),
                            onclick: move |_| {
                                let mut w = draft.write();
                                w.slots.insert(0, Slot { role: Role::Supervisor, person: None });
                                picking.set(Some(0));
                            },
                        }
                    }
                }
                if no_supervisor {
                    Alert { tone: Tone::Warning, title: tr("service-no-shift-supervisor"),
                        {tr("service-no-shift-supervisor-help")}
                    }
                }
                if !apart.is_empty() {
                    Alert { tone: Tone::Warning, title: tr("service-apart-warning"),
                        {tr!("service-apart-warning-help", names = apart.join(", "))}
                    }
                }
            }
        }
        if let Some(i) = picking() {
            PersonPicker {
                key: "{i}",
                draft: draft(),
                shift: id,
                index: i,
                onpick: move |p: Option<u32>| {
                    if let Some(s) = draft.write().slots.get_mut(i) {
                        s.person = p;
                    }
                    picking.set(None);
                },
                onclose: move |_| {
                    let mut w = draft.write();
                    if w.slots.get(i).is_some_and(|s| s.person.is_none()) && w.slots.len() > existing_places {
                        w.slots.remove(i);
                    }
                    picking.set(None);
                },
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("service-shifts-delete-title"),
            message: if existing.as_ref().is_some_and(|s| s.sent.is_some()) { tr("service-delete-sent-message") } else { tr("service-delete-unsent-message") },
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_shift(i));
                }
                toaster.success(tr("service-shifts-deleted"));
                onclose.call(());
            },
        }
    }
}

/// Choose the person for one place: who fits first (with whether they are available), then the
/// other baptised publishers of the right gender, for when nobody fits.
#[component]
fn PersonPicker(draft: ShiftDraft, shift: Option<u32>, index: usize, onpick: EventHandler<Option<u32>>, onclose: EventHandler<()>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut query = use_signal(String::new);
    let Some(slot) = draft.slots.get(index).copied() else { return rsx! {} };
    let taken: BTreeSet<u32> = draft.slots.iter().enumerate().filter(|(i, _)| *i != index).filter_map(|(_, s)| s.person).collect();
    let tokens: Vec<String> = people::fold(&query()).split_whitespace().map(str::to_string).collect();
    let found = |p: &Person| {
        let hay = people::fold(&format!("{} {} {}", p.first_name, p.last_name, p.alias.as_deref().unwrap_or("")));
        tokens.iter().all(|t| hay.contains(t.as_str()))
    };
    // Kept apart from someone already in the shift: a warning, and further down the list.
    let apart: BTreeSet<u32> = taken.iter().flat_map(|t| dir.apart_from(*t)).collect();
    // Partners of someone already in the shift who can come: suggested first.
    let partners: BTreeSet<u32> = if dir.witnessing.together_on { taken.iter().flat_map(|t| dir.partners_of(*t)).filter(|p| !apart.contains(p)).collect() } else { BTreeSet::new() };
    let order = |f: Fit| match f {
        Fit::Available => 0,
        Fit::NotForThisSlot | Fit::BusyThatDay => 1,
        Fit::Away => 2,
        _ => 3,
    };
    let fits_role = |f: Fit| !matches!(f, Fit::WrongGender | Fit::NotSupervisor);
    let mut with: Vec<(&Person, Fit)> = dir
        .witnesses()
        .into_iter()
        .filter(|p| !taken.contains(&p.id) && found(p))
        .map(|p| (p, dir.shift_fit(p.id, slot.role, &draft.date, draft.preset, shift)))
        .filter(|(_, f)| fits_role(*f))
        .collect();
    with.sort_by_cached_key(|(p, f)| (order(*f).max(if apart.contains(&p.id) { 1 } else { 0 }), people::fold(&p.display_name(&prefs))));
    let (suggested, with): (Vec<_>, Vec<_>) = with.into_iter().partition(|(p, f)| *f == Fit::Available && partners.contains(&p.id));
    let privileged: BTreeSet<u32> = dir.witnesses().iter().map(|p| p.id).collect();
    let gender_ok = |p: &Person| match slot.role {
        Role::Man => p.gender == crate::people::Gender::Male,
        Role::Woman => p.gender == crate::people::Gender::Female,
        _ => true,
    };
    let mut others: Vec<&Person> = if slot.role == Role::Supervisor {
        Vec::new()
    } else {
        dir.people
            .iter()
            .filter(|p| p.moved_away.is_none() && p.publisher_type.is_baptised() && !privileged.contains(&p.id) && !taken.contains(&p.id) && gender_ok(p) && found(p))
            .collect()
    };
    others.sort_by_cached_key(|p| people::fold(&p.display_name(&prefs)));
    let row = |p: &Person, f: Fit| {
        let mut r = Row::new(p.id.to_string(), p.display_name(&prefs));
        if apart.contains(&p.id) {
            r = r.with_tag(Tag::new(tr("service-apart-tag"), Tone::Warning).with_icon(Icon::UserMinus));
        } else if let Some(t) = fit_tag(f) {
            r = r.with_tag(t);
        }
        r
    };
    let mut groups = Vec::new();
    if !suggested.is_empty() {
        groups.push(RowGroup { title: tr("service-together-suggested"), rows: suggested.iter().map(|(p, f)| row(p, *f)).collect() });
    }
    groups.extend([
        RowGroup { title: if slot.role == Role::Supervisor { tr("service-role-supervisors") } else { tr("common-public-witnessing") }, rows: with.iter().map(|(p, f)| row(p, *f)).collect() },
        RowGroup {
            title: tr("service-other-baptised"),
            rows: others
                .iter()
                .map(|p| {
                    let f = if dir.is_away_from_witnessing(p.id, &draft.date) { Fit::Away } else { Fit::NoPrivilege };
                    row(p, f).with_subtitle(p.publisher_type.label())
                })
                .collect(),
        },
    ]);
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: choose_title(slot.role),
            description: "{day_title(&draft.date)} · {draft.start}–{draft.end}",
            actions: rsx! { ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) } },
            Stack {
                TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("common-search-by-name"), oninput: move |v| query.set(v) }
                ChoiceList {
                    groups,
                    selected: slot.person.map(|p| p.to_string()),
                    none_label: tr("service-nobody-leave-empty"),
                    on_choose: move |c: Option<String>| onpick.call(c.and_then(|c| c.parse().ok())),
                }
            }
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
    let mut period = use_signal(|| "6".to_string());
    let months: i64 = if period() == "12" { 12 } else { 6 };
    let today = people::today_iso();
    let from = crate::events::add_days(&today, -months * 30).unwrap_or_else(|| today.clone());
    let (shifts, filled, places) = dir.shift_totals(&from, &today);
    let per_person = dir.shifts_per_person(&from, &today);
    let witnesses = per_person.len();
    let took_part = per_person.iter().filter(|r| r.shifts > 0).count();
    let none: Vec<String> = per_person.iter().filter(|r| r.shifts == 0).filter_map(|r| dir.person(r.person)).map(|p| p.display_name(&prefs)).collect();
    let top = per_person.first().map(|r| r.shifts).unwrap_or(0).max(1);
    let fill_pct = (filled * 100).checked_div(places).unwrap_or(0);
    let first = week_order(&prefs)[0];
    // Presets by how many can take part, fewest first.
    let mut presets: Vec<(String, String, usize, u8)> = dir
        .shift_presets_sorted(first)
        .iter()
        .map(|p| (p.label(), p.place.clone(), dir.witnesses().iter().filter(|w| p.available.contains(&w.id)).count(), p.needs.total()))
        .collect();
    presets.sort_by_key(|p| p.2);
    let busiest = per_person.first().filter(|r| r.shifts > 0).and_then(|r| dir.person(r.person).map(|p| (p.display_name(&prefs), r.shifts)));

    rsx! {
        Segmented {
            value: period(),
            options: vec![
                Segment { value: "6".into(), label: tr!("service-last-months", count = 6), icon: Some(Icon::Calendar) },
                Segment { value: "12".into(), label: tr!("service-last-months", count = 12), icon: Some(Icon::History) },
            ],
            onchange: move |v: String| period.set(v),
        }
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("service-stat-shifts"), value: shifts.to_string(), icon: Icon::PublicWitnessing, delta: tr("service-stat-sent-shifts") } }
            Card { StatTile { label: tr("service-stat-places-filled"), value: format!("{fill_pct}%"), icon: Icon::Check, delta: tr!("common-of-total", shown = filled, total = places) } }
            Card { StatTile { label: tr("service-stat-took-part"), value: tr!("common-of-total", shown = took_part, total = witnesses), icon: Icon::Users, delta: tr("service-stat-with-privilege") } }
            Card { StatTile { label: tr("service-shifts-per-person"), value: if witnesses > 0 { format!("{:.1}", filled as f64 / witnesses as f64) } else { "–".into() }, icon: Icon::User, delta: tr("service-stat-on-average") } }
        }
        Grid { cols: 2,
            Card { title: tr("service-shifts-per-person"), icon: Icon::Users,
                if per_person.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-nobody-has-privilege")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for r in per_person.iter() {
                            {
                                let name = dir.person(r.person).map(|p| p.display_name(&prefs)).unwrap_or_default();
                                let note = (r.as_supervisor > 0).then(|| tr!("service-as-supervisor-count", count = r.as_supervisor));
                                rsx! {
                                    ProgressRow {
                                        key: "{r.person}",
                                        label: name,
                                        detail: tr!("service-shifts-count", count = r.shifts),
                                        value: r.shifts as f64,
                                        max: top as f64,
                                        note,
                                        tone: if r.shifts == 0 { Tone::Warning } else { Tone::Neutral },
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Stack {
                Card { title: tr("service-shifts-availability-per-schedule"), icon: Icon::Settings,
                    if presets.is_empty() {
                        Text { tone: TextTone::Muted, {tr("service-shifts-no-schedules-yet")} }
                    } else {
                        Stack { gap: Gap::Sm,
                            Text { tone: TextTone::Small, {tr("service-fewest-first")} }
                            for (i, (label, place, can, need)) in presets.iter().enumerate() {
                                ProgressRow {
                                    key: "{i}",
                                    label: label.clone(),
                                    detail: tr!("service-available-of-total", count = *can, total = witnesses),
                                    value: *can as f64,
                                    max: witnesses.max(1) as f64,
                                    note: if (*can as u8) < *need { tr!("service-not-enough-for-shift", place = place.as_str()) } else { place.clone() },
                                    tone: if (*can as u8) < *need { Tone::Error } else if (*can as u8) < need * 2 { Tone::Warning } else { Tone::Success },
                                }
                            }
                        }
                    }
                }
                Card { title: tr("service-highlights"), icon: Icon::Sparkles,
                    ItemList {
                        items: {
                            let mut items = Vec::new();
                            if let (Some(low), Some(high)) = (presets.first(), presets.last()) {
                                items.push(ListEntry { icon: Icon::Warning, title: tr!("service-fewest-available", preset = low.0.as_str()), subtitle: format!("{} · {}", low.1, tr!("common-of-total", shown = low.2, total = witnesses)), meta: String::new() });
                                if presets.len() > 1 {
                                    items.push(ListEntry { icon: Icon::Check, title: tr!("service-most-available", preset = high.0.as_str()), subtitle: format!("{} · {}", high.1, tr!("common-of-total", shown = high.2, total = witnesses)), meta: String::new() });
                                }
                            }
                            if let Some((name, n)) = &busiest {
                                items.push(ListEntry { icon: Icon::User, title: tr!("service-most-shifts", name = name.as_str()), subtitle: tr!("service-shifts-in-last-months", count = *n, months = months), meta: String::new() });
                            }
                            if !none.is_empty() {
                                items.push(ListEntry {
                                    icon: Icon::Users,
                                    title: tr!("service-without-shift-count", count = none.len()),
                                    subtitle: none.iter().take(5).cloned().collect::<Vec<_>>().join(", ") + if none.len() > 5 { "…" } else { "" },
                                    meta: String::new(),
                                });
                            }
                            items
                        },
                    }
                }
            }
        }
    }
}
