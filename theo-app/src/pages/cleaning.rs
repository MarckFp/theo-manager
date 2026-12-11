//! *Departments › Cleaning*: cleaning schedules (when, and who: the field service groups in turn,
//! chosen people, or any publisher), the coming times with who cleans, changes of single times,
//! and statistics. Who manages it is the page's permission; anyone can take part.
//! Rules: `theo-core/src/cleaning.rs`.

use super::departments::{day_title, meeting_weekday, months_range, MonthsExportDialog};
use crate::people::{today_iso, Directory, Person};
use crate::prefs::Preferences;
use crate::reports::Ym;
use crate::state::use_app_state;
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_core::cleaning::{CleaningChange, CleaningSchedule, CleaningTime, CleaningWhen, CleaningWho};
use theo_core::duties::Meeting;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

const PAGE: &str = "departments/cleaning";

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

fn name(dir: &Directory, prefs: &Preferences, id: u32) -> String {
    dir.person(id).map(|p| p.display_name(prefs)).unwrap_or_else(|| tr("common-unknown"))
}

fn group_name(dir: &Directory, id: u32) -> String {
    dir.groups.iter().find(|g| g.id == id).map(|g| g.name.clone()).unwrap_or_else(|| tr("common-unknown"))
}

fn weekday_name(wd: u8) -> String {
    theo_i18n::weekday_name(usize::from(wd.min(6)))
}

fn nth_label(nth: u8) -> String {
    tr(match nth {
        1 => "service-cleaning-nth-1",
        2 => "service-cleaning-nth-2",
        3 => "service-cleaning-nth-3",
        4 => "service-cleaning-nth-4",
        _ => "service-cleaning-nth-last",
    })
}

/// "After the midweek and weekend meetings", "Every 2 weeks on Monday", "Every first Tuesday".
fn when_text(w: &CleaningWhen) -> String {
    match w {
        CleaningWhen::AfterMeetings { midweek: Some(_), weekend: Some(_) } => tr("service-cleaning-after-both"),
        CleaningWhen::AfterMeetings { midweek: Some(_), .. } => tr("service-cleaning-after-midweek"),
        CleaningWhen::AfterMeetings { .. } => tr("service-cleaning-after-weekend"),
        CleaningWhen::EveryWeeks { weeks: 1, weekday } => tr!("service-cleaning-every-week", weekday = weekday_name(*weekday)),
        CleaningWhen::EveryWeeks { weeks, weekday } => tr!("service-cleaning-every-weeks", count = *weeks, weekday = weekday_name(*weekday)),
        CleaningWhen::Monthly { nth, weekday } => tr!("service-cleaning-monthly", nth = nth_label(*nth), weekday = weekday_name(*weekday)),
    }
}

fn who_text(dir: &Directory, w: &CleaningWho) -> String {
    match w {
        CleaningWho::Groups { order, .. } => tr!("service-cleaning-who-groups", count = order.len(), names = order.iter().map(|g| group_name(dir, *g)).collect::<Vec<_>>().join(", ")),
        CleaningWho::People { people, per_time } => tr!("service-cleaning-who-people", count = people.len(), per = *per_time),
        CleaningWho::Everyone { per_time } => tr!("service-cleaning-who-everyone", per = *per_time),
    }
}

/// `/app/departments/cleaning`
#[component]
pub fn CleaningPage() -> Element {
    let state = use_app_state();
    if !state.can_read(PAGE) {
        return rsx! {
            Page { title: tr("service-department-cleaning"),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(PAGE);
    // Cleaning "after the meetings" follows the congregation's meeting days (also for data made
    // before the days were kept): planners keep them up to date.
    let mut writer = state;
    use_hook(move || {
        let days = (meeting_weekday(&writer, Meeting::Midweek) as u8, meeting_weekday(&writer, Meeting::Weekend) as u8);
        if planner && writer.directory().cleaning.meeting_days != Some(days) {
            writer.update_directory(|d| d.cleaning.meeting_days = Some(days));
        }
    });
    let dir = state.directory();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "times".to_string());
    let mut month = use_signal(this_month);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut exporting = use_signal(|| false);
    let t = tab();
    let none = dir.cleaning.schedules.is_empty();
    rsx! {
        Page {
            title: tr("service-department-cleaning"),
            subtitle: tr!("service-cleaning-subtitle", congregation = congregation),
            actions: rsx! {
                if !none {
                    ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
                }
                if planner {
                    ActionButton { action: Action::Add, label: tr("service-cleaning-add"), onclick: move |_| editing.set(Some(None)) }
                }
            },
            StickyBar {
                Segmented {
                    value: t.clone(),
                    options: vec![
                        Segment { value: "times".into(), label: tr("service-cleaning-times"), icon: Some(Icon::Calendar) },
                        Segment { value: "schedules".into(), label: tr("service-cleaning-schedules"), icon: Some(Icon::Cleaning) },
                        Segment { value: "statistics".into(), label: tr("meetings-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
                if t == "times" {
                    MonthPicker { value: month(), min: crate::reports::shift(this_month(), -12), max: crate::reports::shift(this_month(), 12), today: this_month(), full_width: true, onchange: move |m| month.set(m) }
                }
            }
            if none {
                EmptyState {
                    icon: Icon::Cleaning,
                    title: tr("service-cleaning-none"),
                    description: tr(if planner { "service-cleaning-none-help-planner" } else { "service-cleaning-none-help" }),
                    action: planner.then(|| rsx! { ActionButton { action: Action::Add, label: tr("service-cleaning-add"), onclick: move |_| editing.set(Some(None)) } }),
                }
            } else {
                match t.as_str() {
                    "schedules" => rsx! { SchedulesTab { planner, on_edit: move |id: u32| editing.set(Some(Some(id))) } },
                    "statistics" => rsx! { StatisticsTab {} },
                    _ => rsx! { TimesTab { month: month(), planner } },
                }
            }
        }
        if let Some(id) = editing() {
            ScheduleDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
        if exporting() {
            MonthsExportDialog {
                title: tr!("service-export-title", what = tr("service-department-cleaning")),
                help: tr("service-export-cleaning-help"),
                first: month(),
                file: "cleaning".to_string(),
                make: Callback::new(move |months: Vec<Ym>| cleaning_table(&state, &months)),
                onclose: move |_| exporting.set(false),
            }
        }
    }
}

/// The cleaning times of whole months: date, time, schedule, who (a group with its members, or
/// the people) and whether the time was changed or cancelled.
fn cleaning_table(state: &crate::state::AppState, months: &[Ym]) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let (Some(first), Some(last)) = (months.first(), months.last()) else {
        return crate::export::Table { title: String::new(), subtitle: String::new(), columns: Vec::new(), widths: Vec::new(), rows: Vec::new() };
    };
    let from = format!("{:04}-{:02}-01", first.0, first.1);
    let to = crate::territories::add_months(&format!("{:04}-{:02}-01", last.0, last.1), 1).and_then(|n| crate::events::add_days(&n, -1)).unwrap_or_else(|| from.clone());
    let rows: Vec<Vec<String>> = dir
        .cleaning_times(&from, &to)
        .iter()
        .map(|t| {
            let s = dir.cleaning_schedule(t.schedule).cloned().unwrap_or_default();
            let who = match t.group {
                _ if t.cancelled => String::new(),
                Some(g) => format!("{}: {}", group_name(&dir, g), t.people.iter().filter(|p| !t.away.contains(p)).map(|p| name(&dir, &prefs, *p)).collect::<Vec<_>>().join(", ")),
                None => t.people.iter().map(|p| name(&dir, &prefs, *p)).collect::<Vec<_>>().join(", "),
            };
            let note = if t.cancelled {
                tr("service-cleaning-cancelled")
            } else if t.changed {
                tr("service-cleaning-changed")
            } else {
                String::new()
            };
            vec![day_title(&prefs, &t.date), s.time.as_ref().map(|x| prefs.format_hhmm(x)).unwrap_or_default(), s.name, who, note]
        })
        .collect();
    crate::export::Table {
        title: format!("{} · {}", state.active_congregation().map(|c| c.name).unwrap_or_default(), tr("service-department-cleaning")),
        subtitle: months_range(months),
        columns: vec![tr("common-date"), tr("common-time"), tr("service-cleaning-schedule"), tr("service-cleaning-who"), tr("common-notes")],
        widths: vec![1.6, 0.6, 1.6, 4.0, 1.0],
        rows,
    }
}

#[component]
fn TimesTab(month: Ym, planner: bool) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut changing = use_signal(|| None::<(u32, String)>);
    let from = format!("{:04}-{:02}-01", month.0, month.1);
    let to = crate::territories::add_months(&from, 1).and_then(|n| crate::events::add_days(&n, -1)).unwrap_or_else(|| from.clone());
    let times = dir.cleaning_times(&from, &to);
    let today = today_iso();
    rsx! {
        if times.is_empty() {
            Text { tone: TextTone::Muted, {tr("service-cleaning-no-times")} }
        }
        Grid { cols: 2,
            for t in times.iter() {
                {
                    let s = dir.cleaning_schedule(t.schedule).cloned().unwrap_or_default();
                    let key = format!("{}-{}", t.schedule, t.date);
                    let who = time_who(&dir, &prefs, t);
                    let mut tags: Vec<Tag> = Vec::new();
                    if t.cancelled {
                        tags.push(Tag::new(tr("service-cleaning-cancelled"), Tone::Neutral).with_icon(Icon::Close));
                    } else if t.changed {
                        tags.push(Tag::new(tr("service-cleaning-changed"), Tone::Info).with_icon(Icon::Edit));
                    }
                    if !t.away.is_empty() {
                        tags.push(Tag::new(tr!("service-cleaning-away", count = t.away.len()), Tone::Warning).with_icon(Icon::Absence));
                    }
                    if t.date < today {
                        tags.push(Tag::new(tr("service-cleaning-past"), Tone::Neutral));
                    }
                    let mut subtitle = s.name.clone();
                    if let Some(time) = &s.time {
                        subtitle = format!("{subtitle} · {}", prefs.format_hhmm(time));
                    }
                    let (sid, date) = (t.schedule, t.date.clone());
                    rsx! {
                        RecordCard {
                            key: "{key}",
                            title: day_title(&prefs, &t.date),
                            avatar: s.name.clone(),
                            subtitle: Some(format!("{subtitle} · {who}")),
                            tags,
                            onclick: move |_| if planner { changing.set(Some((sid, date.clone()))) },
                        }
                    }
                }
            }
        }
        if let Some((schedule, date)) = changing() {
            ChangeDialog { key: "{schedule}-{date}", schedule, date, onclose: move |_| changing.set(None) }
        }
    }
}

/// "Group 2 (11)" or the people's names.
fn time_who(dir: &Directory, prefs: &Preferences, t: &CleaningTime) -> String {
    if t.cancelled {
        return tr("service-cleaning-cancelled");
    }
    match t.group {
        Some(g) => tr!("service-cleaning-group-people", group = group_name(dir, g), count = t.people.len()),
        None if t.people.is_empty() => tr("common-nobody"),
        None => t.people.iter().map(|p| name(dir, prefs, *p)).collect::<Vec<_>>().join(", "),
    }
}

/// Changes one time: another group, other people, cancelled, or back to the schedule.
#[component]
fn ChangeDialog(schedule: u32, date: String, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let s = dir.cleaning_schedule(schedule).cloned().unwrap_or_default();
    let now = dir.cleaning_times(&date, &date).into_iter().find(|t| t.schedule == schedule);
    let groups_mode = matches!(s.who, CleaningWho::Groups { .. });
    let mut group = use_signal(|| now.as_ref().and_then(|t| t.group).map(|g| g.to_string()).unwrap_or_default());
    let mut people = use_signal(|| now.as_ref().filter(|t| t.group.is_none()).map(|t| t.people.iter().map(|p| p.to_string()).collect::<BTreeSet<_>>()).unwrap_or_default());
    let mut query = use_signal(String::new);
    let group_options: Vec<SelectOption> = dir.groups.iter().map(|g| SelectOption::new(g.id.to_string(), g.name.clone())).collect();
    let q = crate::people::fold(&query());
    let mut pool: Vec<&Person> = dir.people.iter().filter(|p| p.moved_away.is_none() && p.publisher_type.is_publisher()).filter(|p| q.is_empty() || crate::people::fold(&p.display_name(&prefs)).contains(&q)).collect();
    pool.sort_by_cached_key(|p| (!people().contains(&p.id.to_string()), crate::people::fold(&p.display_name(&prefs))));
    let rows: Vec<Row> = pool
        .iter()
        .map(|p| {
            let mut r = Row::new(p.id.to_string(), p.display_name(&prefs));
            if dir.is_away(p.id, &date) {
                r = r.with_tag(Tag::new(tr("meetings-away"), Tone::Error).with_icon(Icon::Absence));
            }
            r
        })
        .collect();
    let d1 = date.clone();
    let d2 = date.clone();
    let d3 = date.clone();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: day_title(&prefs, &date),
            description: tr!("service-cleaning-change-help", schedule = s.name.clone()),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton {
                    action: Action::Save,
                    onclick: move |_| {
                        let change = if groups_mode {
                            CleaningChange { group: group().parse().ok(), ..Default::default() }
                        } else {
                            CleaningChange { people: people().iter().filter_map(|p| p.parse().ok()).collect(), ..Default::default() }
                        };
                        state.update_directory(|d| d.set_cleaning_change(schedule, &d1, Some(change)));
                        toaster.success(tr("service-cleaning-change-saved"));
                        onclose.call(());
                    },
                }
            },
            Stack {
                if groups_mode {
                    Field { label: tr("service-cleaning-group"),
                        Select { value: group(), options: group_options, onchange: move |v| group.set(v) }
                    }
                } else {
                    TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("common-search-by-name"), oninput: move |v| query.set(v) }
                    PickList {
                        rows,
                        selected: people(),
                        on_toggle: move |pid: String| {
                            let mut c = people.write();
                            if !c.remove(&pid) {
                                c.insert(pid);
                            }
                        },
                    }
                }
                Cluster { gap: Gap::Sm,
                    ActionButton {
                        action: Action::Delete,
                        variant: ButtonVariant::Ghost,
                        label: tr("service-cleaning-cancel-time"),
                        onclick: move |_| {
                            state.update_directory(|d| d.set_cleaning_change(schedule, &d2, Some(CleaningChange { cancelled: true, ..Default::default() })));
                            onclose.call(());
                        },
                    }
                    if now.as_ref().is_some_and(|t| t.changed) {
                        ActionButton {
                            action: Action::Undo,
                            variant: ButtonVariant::Ghost,
                            label: tr("service-cleaning-undo-change"),
                            onclick: move |_| {
                                state.update_directory(|d| d.set_cleaning_change(schedule, &d3, None));
                                onclose.call(());
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SchedulesTab(planner: bool, on_edit: EventHandler<u32>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    rsx! {
        Grid { cols: 2,
            for s in dir.cleaning.schedules.iter() {
                {
                    let id = s.id;
                    let mut items = vec![
                        StatItem::new(tr("service-cleaning-when"), when_text(&s.when)),
                        StatItem::new(tr("service-cleaning-who"), who_text(&dir, &s.who)),
                        StatItem::new(tr("common-from"), crate::people::parse_date(&s.start).map(|d| prefs.format_date(d)).unwrap_or_default()),
                    ];
                    if let Some(u) = &s.until {
                        items.push(StatItem::new(tr("territories-tasks-until"), crate::people::parse_date(u).map(|d| prefs.format_date(d)).unwrap_or_default()));
                    }
                    if let Some(t) = &s.time {
                        items.push(StatItem::new(tr("common-time"), prefs.format_hhmm(t)));
                    }
                    rsx! {
                        Card { key: "{id}", title: s.name.clone(), icon: Icon::Cleaning,
                            StatList { items }
                            if let Some(n) = &s.notes {
                                Text { tone: TextTone::Small, "{n}" }
                            }
                            if planner {
                                TextLink { icon: Icon::Edit, onclick: move |_| on_edit.call(id), {tr("action-edit")} }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Adds or changes a schedule: when (after the meetings, every few weeks, monthly) and who
/// (groups in turn, chosen people, or anyone).
#[component]
fn ScheduleDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let mw = meeting_weekday(&state, Meeting::Midweek) as u8;
    let we = meeting_weekday(&state, Meeting::Weekend) as u8;
    let existing = id.and_then(|i| dir.cleaning_schedule(i).cloned());
    let mut s = use_signal(|| existing.clone().unwrap_or_else(|| CleaningSchedule { start: today_iso(), when: CleaningWhen::AfterMeetings { midweek: Some(mw), weekend: Some(we) }, ..Default::default() }));
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let mut query = use_signal(String::new);
    let cur = s();
    let when_kind = match cur.when {
        CleaningWhen::AfterMeetings { .. } => "after",
        CleaningWhen::EveryWeeks { .. } => "weeks",
        CleaningWhen::Monthly { .. } => "monthly",
    };
    let who_kind = match cur.who {
        CleaningWho::Groups { .. } => "groups",
        CleaningWho::People { .. } => "people",
        CleaningWho::Everyone { .. } => "everyone",
    };
    let weekdays: Vec<SelectOption> = (0..7u8).map(|w| SelectOption::new(w.to_string(), theo_i18n::capitalize(&weekday_name(w)))).collect();
    let nths: Vec<SelectOption> = (1..=5u8).map(|n| SelectOption::new(n.to_string(), nth_label(n))).collect();
    let counts: Vec<SelectOption> = (1..=12u8).map(|n| SelectOption::new(n.to_string(), n.to_string())).collect();
    let all_groups: Vec<(u32, String)> = dir.groups.iter().map(|g| (g.id, g.name.clone())).collect();
    let q = crate::people::fold(&query());
    let chosen_people: BTreeSet<String> = match &cur.who {
        CleaningWho::People { people, .. } => people.iter().map(|p| p.to_string()).collect(),
        _ => BTreeSet::new(),
    };
    let mut pool: Vec<&Person> = dir.people.iter().filter(|p| p.moved_away.is_none() && p.publisher_type.is_publisher()).filter(|p| q.is_empty() || crate::people::fold(&p.display_name(&prefs)).contains(&q)).collect();
    pool.sort_by_cached_key(|p| (!chosen_people.contains(&p.id.to_string()), crate::people::fold(&p.display_name(&prefs))));
    let people_rows: Vec<Row> = pool.iter().map(|p| Row::new(p.id.to_string(), p.display_name(&prefs)).with_subtitle(p.publisher_type.label())).collect();
    let chosen_groups: BTreeSet<String> = match &cur.who {
        CleaningWho::Groups { order, .. } => order.iter().map(|g| g.to_string()).collect(),
        _ => BTreeSet::new(),
    };
    let group_rows: Vec<Row> = all_groups.iter().map(|(g, n)| Row::new(g.to_string(), n.clone())).collect();
    let save = move |_| match state.update_directory(|d| d.save_cleaning_schedule(s())) {
        Ok(_) => {
            toaster.success(tr("service-cleaning-saved"));
            onclose.call(());
        }
        Err(e) => error.set(Some(e)),
    };
    let per_time = match &cur.who {
        CleaningWho::People { per_time, .. } | CleaningWho::Everyone { per_time } => *per_time,
        CleaningWho::Groups { each, .. } => *each,
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("service-cleaning-edit") } else { tr("service-cleaning-add") },
            description: tr("service-cleaning-dialog-help"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("common-name"), required: true,
                    TextInput { value: cur.name.clone(), placeholder: tr("service-cleaning-name-placeholder"), oninput: move |v| { s.write().name = v; error.set(None); } }
                }
                Field { label: tr("service-cleaning-when"),
                    Segmented {
                        value: when_kind.to_string(),
                        options: vec![
                            Segment { value: "after".into(), label: tr("service-cleaning-when-after"), icon: Some(Icon::Meetings) },
                            Segment { value: "weeks".into(), label: tr("service-cleaning-when-weeks"), icon: Some(Icon::Calendar) },
                            Segment { value: "monthly".into(), label: tr("service-cleaning-when-monthly"), icon: Some(Icon::Report) },
                        ],
                        onchange: move |v: String| {
                            s.write().when = match v.as_str() {
                                "after" => CleaningWhen::AfterMeetings { midweek: Some(mw), weekend: Some(we) },
                                "monthly" => CleaningWhen::Monthly { nth: 1, weekday: 5 },
                                _ => CleaningWhen::EveryWeeks { weeks: 1, weekday: 5 },
                            };
                        },
                    }
                }
                match cur.when.clone() {
                    CleaningWhen::AfterMeetings { midweek, weekend } => rsx! {
                        Grid { cols: 2,
                            Switch { checked: midweek.is_some(), label: Meeting::Midweek.label(), onchange: move |v: bool| s.write().when = CleaningWhen::AfterMeetings { midweek: v.then_some(mw), weekend } }
                            Switch { checked: weekend.is_some(), label: Meeting::Weekend.label(), onchange: move |v: bool| s.write().when = CleaningWhen::AfterMeetings { midweek, weekend: v.then_some(we) } }
                        }
                    },
                    CleaningWhen::EveryWeeks { weeks, weekday } => rsx! {
                        Grid { cols: 2,
                            Field { label: tr("service-cleaning-every-how-many"),
                                Select { value: weeks.to_string(), options: counts.clone(), onchange: move |v: String| s.write().when = CleaningWhen::EveryWeeks { weeks: v.parse().unwrap_or(1), weekday } }
                            }
                            Field { label: tr("service-cleaning-weekday"),
                                Select { value: weekday.to_string(), options: weekdays.clone(), onchange: move |v: String| s.write().when = CleaningWhen::EveryWeeks { weeks, weekday: v.parse().unwrap_or(0) } }
                            }
                        }
                    },
                    CleaningWhen::Monthly { nth, weekday } => rsx! {
                        Grid { cols: 2,
                            Field { label: tr("service-cleaning-which"),
                                Select { value: nth.to_string(), options: nths.clone(), onchange: move |v: String| s.write().when = CleaningWhen::Monthly { nth: v.parse().unwrap_or(1), weekday } }
                            }
                            Field { label: tr("service-cleaning-weekday"),
                                Select { value: weekday.to_string(), options: weekdays.clone(), onchange: move |v: String| s.write().when = CleaningWhen::Monthly { nth, weekday: v.parse().unwrap_or(0) } }
                            }
                        }
                    },
                }
                Grid { cols: 3,
                    Field { label: tr("common-from"), required: true,
                        TextInput { kind: InputKind::Date, value: cur.start.clone(), oninput: move |v| { s.write().start = v; error.set(None); } }
                    }
                    Field { label: tr("territories-tasks-until"), help: tr("territories-tasks-until-help"),
                        TextInput { kind: InputKind::Date, value: cur.until.clone().unwrap_or_default(), oninput: move |v: String| { s.write().until = Some(v); error.set(None); } }
                    }
                    Field { label: tr("common-time"), help: tr("service-cleaning-time-help"),
                        TextInput { kind: InputKind::Time, value: cur.time.clone().unwrap_or_default(), oninput: move |v: String| { s.write().time = Some(v); error.set(None); } }
                    }
                }
                Field { label: tr("service-cleaning-who"),
                    Segmented {
                        value: who_kind.to_string(),
                        options: vec![
                            Segment { value: "groups".into(), label: tr("service-cleaning-who-groups-short"), icon: Some(Icon::Users) },
                            Segment { value: "people".into(), label: tr("service-cleaning-who-people-short"), icon: Some(Icon::User) },
                            Segment { value: "everyone".into(), label: tr("service-cleaning-who-everyone-short"), icon: Some(Icon::Congregation) },
                        ],
                        onchange: move |v: String| {
                            s.write().who = match v.as_str() {
                                "people" => CleaningWho::People { people: Vec::new(), per_time: 2 },
                                "everyone" => CleaningWho::Everyone { per_time: 4 },
                                _ => CleaningWho::Groups { order: Vec::new(), each: 1 },
                            };
                        },
                    }
                }
                Field {
                    label: tr(if who_kind == "groups" { "service-cleaning-times-each" } else { "service-cleaning-per-time" }),
                    Select {
                        value: per_time.to_string(),
                        options: counts.clone(),
                        onchange: move |v: String| {
                            let n: u8 = v.parse().unwrap_or(1);
                            let mut w = s.write();
                            match &mut w.who {
                                CleaningWho::Groups { each, .. } => *each = n,
                                CleaningWho::People { per_time, .. } | CleaningWho::Everyone { per_time } => *per_time = n,
                            }
                        },
                    }
                }
                if who_kind == "groups" {
                    Text { tone: TextTone::Small, {tr("service-cleaning-groups-help")} }
                    PickList {
                        rows: group_rows,
                        selected: chosen_groups,
                        on_toggle: move |gid: String| {
                            if let Ok(g) = gid.parse::<u32>()
                                && let CleaningWho::Groups { order, .. } = &mut s.write().who
                            {
                                match order.iter().position(|x| *x == g) {
                                    Some(i) => {
                                        order.remove(i);
                                    }
                                    None => order.push(g),
                                }
                            }
                        },
                    }
                } else if who_kind == "people" {
                    TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("common-search-by-name"), oninput: move |v| query.set(v) }
                    PickList {
                        rows: people_rows,
                        selected: chosen_people,
                        on_toggle: move |pid: String| {
                            if let Ok(p) = pid.parse::<u32>()
                                && let CleaningWho::People { people, .. } = &mut s.write().who
                            {
                                match people.iter().position(|x| *x == p) {
                                    Some(i) => {
                                        people.remove(i);
                                    }
                                    None => people.push(p),
                                }
                            }
                        },
                    }
                } else {
                    Text { tone: TextTone::Small, {tr("service-cleaning-everyone-help")} }
                }
                Field { label: tr("common-notes"),
                    TextArea { value: cur.notes.clone().unwrap_or_default(), rows: 2, oninput: move |v: String| s.write().notes = Some(v) }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("service-cleaning-delete-title"),
            message: tr("service-cleaning-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_cleaning_schedule(i));
                }
                toaster.success(tr("service-cleaning-deleted"));
                onclose.call(());
            },
        }
    }
}

#[component]
fn StatisticsTab() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut period = use_signal(|| "6".to_string());
    let today = today_iso();
    let months: i32 = period().parse().unwrap_or(6);
    let from = crate::territories::add_months(&today, -months).unwrap_or_else(|| today.clone());
    let times: Vec<CleaningTime> = dir.cleaning_times(&from, &today);
    let done = times.iter().filter(|t| !t.cancelled).count();
    let cancelled = times.iter().filter(|t| t.cancelled).count();
    let per_person = dir.cleaning_per_person(&from, &today);
    let per_group = dir.cleaning_per_group(&from, &today);
    let top = per_person.first().map(|x| x.1).unwrap_or(1).max(1);
    let group_top = per_group.iter().map(|x| x.1).max().unwrap_or(1).max(1);
    let next: Vec<CleaningTime> = dir.cleaning_times(&today, &crate::events::add_days(&today, 30).unwrap_or_default());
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
            Card { StatTile { label: tr("service-cleaning-stat-times"), value: done.to_string(), icon: Icon::Cleaning, delta: tr!("service-cleaning-stat-cancelled", count = cancelled) } }
            Card { StatTile { label: tr("service-cleaning-stat-people"), value: per_person.len().to_string(), icon: Icon::Users, delta: tr("service-cleaning-stat-people-help") } }
            Card { StatTile { label: tr("service-cleaning-stat-next"), value: next.len().to_string(), icon: Icon::Calendar, delta: tr("service-cleaning-stat-next-help") } }
            Card { StatTile { label: tr("service-cleaning-schedules"), value: dir.cleaning.schedules.len().to_string(), icon: Icon::Report, delta: String::new() } }
        }
        Grid { cols: 2,
            Card { title: tr("service-cleaning-stat-per-group"), icon: Icon::Users,
                if per_group.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-cleaning-stat-no-groups")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for (g, n) in per_group.iter() {
                            ProgressRow { key: "{g}", label: group_name(&dir, *g), detail: n.to_string(), value: *n as f64, max: group_top as f64, tone: Tone::Neutral }
                        }
                    }
                }
            }
            Card { title: tr("meetings-stat-per-person"), icon: Icon::User,
                if per_person.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-cleaning-stat-nobody")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for (p, n) in per_person.iter().take(25) {
                            ProgressRow { key: "{p}", label: name(&dir, &prefs, *p), detail: n.to_string(), value: *n as f64, max: top as f64, tone: Tone::Neutral }
                        }
                    }
                }
            }
        }
    }
}
