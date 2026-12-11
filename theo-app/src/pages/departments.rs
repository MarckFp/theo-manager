//! *Departments › Audio, video and stage*, *Attendants* and *Microphones*: the duties of both
//! meetings of each week, from the department's duty types (data: names, how many people, who,
//! at which meetings, optional). Candidates show who is away and who already has a part or duty
//! that week (also at the other meeting). Each department fills and sends its own duties.
//! Rules: `docs/model/m05-duties.md`.

use theo_core::duties::{Department, DutyType, DutyTypeDraft, Eligibility, Meeting};
use crate::midweek::{meeting_date, monday_of, weekday_offset};
use crate::people::{parse_date, today_iso, Directory, Person};
use crate::prefs::Preferences;
use theo_core::privileges::Privilege;
use crate::reports::{month_label, Ym};
use crate::service_meetings::SendStatus;
use crate::state::{use_app_state, AppState};
use dioxus::prelude::*;
use std::collections::BTreeSet;
use theo_core::scheduling::{Candidate, Fit};
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

fn page_id(d: Department) -> String {
    format!("departments/{}", d.key())
}

fn this_month() -> Ym {
    let (y, m, _) = crate::prefs::today();
    (y, m)
}

fn add_days(iso: &str, n: i64) -> String {
    crate::events::add_days(iso, n).unwrap_or_else(|| iso.to_string())
}

/// Days after Monday of a meeting, from the congregation's meeting days.
pub(super) fn meeting_weekday(state: &AppState, meeting: Meeting) -> i64 {
    match (state.active_congregation(), meeting) {
        (Some(c), Meeting::Midweek) => weekday_offset(&c.midweek.day),
        (Some(c), Meeting::Weekend) => weekday_offset(&c.weekend.day),
        (None, Meeting::Midweek) => 3,
        (None, Meeting::Weekend) => 6,
    }
}

/// This week until both meetings are over, then next week.
fn current_monday(state: &AppState) -> String {
    let today = today_iso();
    let m = monday_of(&today);
    let last = Meeting::BOTH.iter().map(|x| meeting_date(&m, meeting_weekday(state, *x))).max().unwrap_or_default();
    if last < today { add_days(&m, 7) } else { m }
}

pub(super) fn day_title(prefs: &Preferences, iso: &str) -> String {
    match parse_date(iso) {
        Some(d) => {
            let wd = (crate::prefs::days_from_ymd(d) + 3).rem_euclid(7) as usize;
            tr!("dates-weekday-date", weekday = theo_i18n::weekday_name(wd), date = prefs.format_date(d))
        }
        None => iso.to_string(),
    }
}

/// The Mondays of the weeks that start in a month.
fn mondays_in(ym: Ym) -> Vec<String> {
    let first = format!("{:04}-{:02}-01", ym.0, ym.1);
    let mut m = monday_of(&first);
    if m < first {
        m = add_days(&m, 7);
    }
    let mut out = Vec::new();
    while m.get(..7) == first.get(..7) {
        out.push(m.clone());
        m = add_days(&m, 7);
    }
    out
}

fn name(dir: &Directory, prefs: &Preferences, id: u32) -> String {
    dir.person(id).map(|p| p.display_name(prefs)).unwrap_or_else(|| tr("common-unknown"))
}

fn status_tag(s: SendStatus) -> Option<Tag> {
    match s {
        SendStatus::Sent => Some(Tag::new(tr("meetings-status-sent"), Tone::Success).with_icon(Icon::Check)),
        SendStatus::NotSent => Some(Tag::new(tr("meetings-status-not-sent"), Tone::Warning).with_icon(Icon::Clock)),
        SendStatus::Changed => Some(Tag::new(tr("meetings-status-changed"), Tone::Warning).with_icon(Icon::Edit)),
        SendStatus::Removed => None,
    }
}

/// Who has a place: planners see the plan, the others what was sent.
fn person_at(dir: &Directory, monday: &str, meeting: Meeting, department: Department, duty: u32, index: u8, planner: bool) -> Option<u32> {
    if planner {
        dir.duty_places_in(monday, meeting, department).into_iter().find(|(d, i, _)| *d == duty && *i == index).and_then(|(_, _, p)| p)
    } else {
        let key = format!("{duty}:{index}");
        dir.duty_meeting(monday, meeting).and_then(|m| m.sent_for(department)).and_then(|s| s.places.iter().find(|(k, _)| *k == key).map(|(_, p)| *p))
    }
}

fn department_icon(d: Department) -> Icon {
    match d {
        Department::AudioVideo => Icon::Video,
        Department::Attendants => Icon::Attendant,
        Department::Microphones => Icon::Audio,
        Department::Cleaning => Icon::Cleaning,
        Department::Maintenance => Icon::Maintenance,
    }
}

/// `/app/departments/audio-video`, `attendants` and `microphones`.
#[component]
pub fn DutiesPage(department: Department) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let page = page_id(department);
    if !state.can_read(&page) {
        return rsx! {
            Page { title: department.label(),
                EmptyState { icon: Icon::Lock, title: tr("meetings-no-access"), description: tr("meetings-no-access-help") }
            }
        };
    }
    let planner = state.can_write(&page);
    let prefs = state.preferences();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "week".to_string());
    let mut chosen_monday = use_signal(|| None::<String>);
    let mut chosen_month = use_signal(|| None::<Ym>);
    let mut confirm_send = use_signal(|| false);
    let mut types = use_signal(|| false);
    let mut exporting = use_signal(|| false);
    let monday = chosen_monday().unwrap_or_else(|| current_monday(&state));
    let month = chosen_month().unwrap_or_else(this_month);
    let t = tab();
    // The default duty types, the first time a planner opens a department.
    use_hook(move || {
        if planner && state.directory().duty_types.is_empty() {
            state.update_directory(|d| d.ensure_duty_types());
        }
    });
    let dir = state.directory();
    let scope: Vec<String> = if t == "month" { mondays_in(month) } else { vec![monday.clone()] };
    let unsent: usize = Meeting::BOTH.iter().map(|m| dir.unsent_duties(&scope, *m, department, meeting_weekday(&state, *m)).len()).sum();
    let scope_send = scope.clone();
    let scope_fill = scope.clone();
    let on_fill = move |id: String| {
        let weeks = scope_fill.clone();
        match id.as_str() {
            "fill" => {
                let (filled, left) = Meeting::BOTH.iter().fold((0, 0), |acc, m| {
                    let wd = meeting_weekday(&state, *m);
                    let r = state.update_directory(|d| d.autofill_duties(&weeks, *m, department, wd));
                    (acc.0 + r.0, acc.1 + r.1)
                });
                if left > 0 {
                    toaster.show(Tone::Warning, tr!("meetings-fill-partial", filled = filled, left = left));
                } else if filled == 0 {
                    toaster.success(tr("meetings-fill-nothing"));
                } else {
                    toaster.success(tr!("meetings-fill-done", filled = filled));
                }
            }
            "clear" => {
                for m in Meeting::BOTH {
                    state.update_directory(|d| d.clear_duties(&weeks, m, department));
                }
                toaster.success(tr("meetings-cleared"));
            }
            _ => {}
        }
    };
    let actions = rsx! {
        ActionButton { action: Action::Export, variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
        if planner {
            ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: tr("service-duty-types"), onclick: move |_| types.set(true) }
            MenuButton {
                label: tr("meetings-autofill"),
                icon: Icon::Magic,
                items: vec![
                    MenuItem::new("fill", tr(if t == "month" { "meetings-fill-month" } else { "meetings-fill-week" }), Icon::Magic).with_description(tr("service-duties-fill-help")),
                    MenuItem::new("clear", tr(if t == "month" { "meetings-clear-month" } else { "meetings-clear-week" }), Icon::Trash).with_description(tr("meetings-clear-help")),
                ],
                onselect: on_fill,
            }
            ActionButton {
                action: Action::Send,
                label: if unsent == 0 { tr("meetings-send") } else { tr!("meetings-send-count", count = unsent) },
                disabled: unsent == 0,
                onclick: move |_| confirm_send.set(true),
            }
        }
    };
    rsx! {
        Page {
            title: department.label(),
            subtitle: tr!("service-duties-subtitle", congregation = congregation),
            actions,
            StickyBar {
                Segmented {
                    value: t.clone(),
                    options: vec![
                        Segment { value: "week".into(), label: tr("common-week"), icon: Some(Icon::Calendar) },
                        Segment { value: "month".into(), label: tr("common-month"), icon: Some(Icon::Report) },
                        Segment { value: "statistics".into(), label: tr("meetings-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
                if t == "week" {
                    StepPicker {
                        label: tr!("service-week-of", date = day_title(&prefs, &monday)),
                        on_prev: { let m = monday.clone(); move |_| chosen_monday.set(Some(add_days(&m, -7))) },
                        on_next: { let m = monday.clone(); move |_| chosen_monday.set(Some(add_days(&m, 7))) },
                        on_today: (monday != current_monday(&state)).then_some(EventHandler::new(move |_| chosen_monday.set(None))),
                    }
                } else if t == "month" {
                    MonthPicker { value: month, min: crate::reports::shift(this_month(), -24), max: crate::reports::shift(this_month(), 6), today: this_month(), full_width: true, onchange: move |m| chosen_month.set(Some(m)) }
                }
            }
            if dir.duty_types_of(department).is_empty() {
                EmptyState { icon: department_icon(department), title: tr("service-no-duty-types"), description: tr("service-no-duty-types-help") }
            } else {
                match t.as_str() {
                    "statistics" => rsx! { StatisticsTab { department } },
                    "month" => rsx! { MonthTab { department, month, planner, on_open: move |m: String| { chosen_monday.set(Some(m)); tab.set("week".into()); } } },
                    _ => rsx! { WeekTab { department, monday: monday.clone(), planner } },
                }
            }
        }
        ConfirmDialog {
            open: confirm_send(),
            title: if t == "month" { tr!("meetings-send-month-title", month = month_label(month)) } else { tr("meetings-send-week-title") },
            message: tr!("service-duties-send-message", department = department.label()),
            confirm: Action::Send,
            oncancel: move |_| confirm_send.set(false),
            onconfirm: move |_| {
                let n: usize = Meeting::BOTH
                    .iter()
                    .map(|m| {
                        let wd = meeting_weekday(&state, *m);
                        state.update_directory(|d| d.send_duties(&scope_send, *m, department, wd))
                    })
                    .sum();
                confirm_send.set(false);
                toaster.success(tr!("service-duties-sent", count = n));
            },
        }
        if types() {
            DutyTypesDialog { department, onclose: move |_| types.set(false) }
        }
        if exporting() {
            MonthsExportDialog {
                title: tr!("service-export-title", what = department.label()),
                help: tr("service-export-duties-help"),
                first: if t == "month" { month } else { monday.get(..7).and_then(|m| Some((m.get(..4)?.parse().ok()?, m.get(5..7)?.parse().ok()?))).unwrap_or_else(this_month) },
                file: department.key().to_string(),
                make: Callback::new(move |months: Vec<Ym>| duties_table(&state, department, &months, planner)),
                onclose: move |_| exporting.set(false),
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Week
// ---------------------------------------------------------------------------------------------

#[component]
fn WeekTab(department: Department, monday: String, planner: bool) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut choosing = use_signal(|| None::<(Meeting, u32, u8)>);
    rsx! {
        for meeting in Meeting::BOTH {
            {
                let wd = meeting_weekday(&state, meeting);
                let date = meeting_date(&monday, wd);
                let types: Vec<DutyType> = dir.duty_types_of(department).into_iter().filter(|t| t.at(meeting)).cloned().collect();
                let none = dir.no_duty_meeting(&monday, meeting);
                let visible = planner || dir.duty_meeting(&monday, meeting).and_then(|m| m.sent_for(department)).is_some();
                let (filled, needed) = dir.duty_filled(&monday, meeting, department);
                let status = dir.duty_status(&monday, meeting, department, wd);
                let mut subtitle = day_title(&prefs, &date);
                if planner && !none {
                    subtitle = format!("{subtitle} · {}", tr!("meetings-places-filled", filled = filled, places = needed));
                }
                let monday2 = monday.clone();
                rsx! {
                    MeetingSection {
                        key: "{meeting:?}",
                        title: meeting.label(),
                        subtitle,
                        icon: if meeting == Meeting::Midweek { Icon::BookOpen } else { Icon::Talk },
                        tone: if meeting == Meeting::Midweek { SectionTone::Teal } else { SectionTone::Maroon },
                        actions: if planner && !none && !types.is_empty() {
                            status_tag(status).map(|t| rsx! { Badge { tone: t.tone, icon: t.icon.unwrap_or(Icon::Info), "{t.label}" } })
                        } else {
                            None
                        },
                        if none {
                            Text { tone: TextTone::Muted, {tr("meetings-no-meeting-week")} }
                        } else if types.is_empty() {
                            Text { tone: TextTone::Muted, {tr("service-no-duties-at-meeting")} }
                        } else if !visible {
                            Text { tone: TextTone::Muted, {tr("meetings-not-sent-yet-short")} }
                        } else {
                            for t in types.iter() {
                                {
                                    let duty = t.id;
                                    let slots: Vec<SlotView> = (0..t.slots)
                                        .map(|i| {
                                            let person = person_at(&dir, &monday, meeting, department, duty, i, planner);
                                            let away = person.is_some_and(|p| dir.is_away(p, &date));
                                            SlotView {
                                                label: if t.slots > 1 { tr!("service-place-number", number = i + 1) } else { t.name.clone() },
                                                person: person.map(|p| name(&dir, &prefs, p)),
                                                warning: (planner && away).then(|| tr("meetings-away-that-day")),
                                            }
                                        })
                                        .collect();
                                    let _ = &monday2;
                                    rsx! {
                                        AssignmentRow {
                                            key: "{duty}",
                                            number: "",
                                            icon: department_icon(department),
                                            title: t.name.clone(),
                                            detail: if t.optional { tr("service-duty-optional") } else { String::new() },
                                            slots,
                                            on_slot: if planner { Some(EventHandler::new(move |i: usize| choosing.set(Some((meeting, duty, i as u8))))) } else { None },
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some((meeting, duty, index)) = choosing() {
            ChooseDialog { department, monday: monday.clone(), meeting, duty, index, onclose: move |_| choosing.set(None) }
        }
    }
}

fn weeks_ago(from: &str, to: &str) -> String {
    let days = crate::territories::days_between(from, to).unwrap_or(0);
    match days / 7 {
        0 => tr("meetings-ago-this-week"),
        n if n < 9 => tr!("meetings-ago-weeks", count = n),
        n => tr!("meetings-ago-months", count = n * 7 / 30),
    }
}

/// Choose a person for a duty place: available first, then those with something else that week,
/// then those away; within each, the longest without this duty first.
#[component]
fn ChooseDialog(department: Department, monday: String, meeting: Meeting, duty: u32, index: u8, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let wd = meeting_weekday(&state, meeting);
    let mut query = use_signal(String::new);
    let candidates: Vec<Candidate> = dir.duty_candidates(&monday, meeting, duty, index, wd);
    let q = crate::people::fold(&query());
    let row = |c: &Candidate| {
        let this = match &c.last_this {
            Some(d) => tr!("service-last-this-duty", when = weeks_ago(d, &monday)),
            None => tr("service-never-this-duty"),
        };
        let mut r = Row::new(c.person.to_string(), name(&dir, &prefs, c.person)).with_subtitle(this);
        if c.fit == Fit::Away {
            r = r.with_tag(Tag::new(tr("meetings-away"), Tone::Error).with_icon(Icon::Absence));
        } else if !c.busy.is_empty() {
            r = r.with_tag(Tag::new(tr!("meetings-also", role = c.busy.join(", ")), Tone::Warning).with_icon(Icon::Warning));
        }
        r
    };
    let matches = |c: &&Candidate| q.is_empty() || crate::people::fold(&name(&dir, &prefs, c.person)).contains(&q);
    let groups = vec![
        RowGroup { title: tr("meetings-group-available"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Available && c.busy.is_empty()).map(row).collect() },
        RowGroup { title: tr("service-group-busy-week"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Available && !c.busy.is_empty()).map(row).collect() },
        RowGroup { title: tr("meetings-away-that-day"), rows: candidates.iter().filter(matches).filter(|c| c.fit == Fit::Away).map(row).collect() },
    ]
    .into_iter()
    .filter(|g| !g.rows.is_empty())
    .collect::<Vec<_>>();
    let current = person_at(&dir, &monday, meeting, department, duty, index, true).map(|p| p.to_string());
    let m = monday.clone();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: dir.duty_label(duty, index),
            description: tr!("service-choose-duty-help", meeting = meeting.label(), day = day_title(&prefs, &meeting_date(&monday, wd))),
            Stack {
                TextInput { kind: InputKind::Search, value: query(), placeholder: tr("common-search"), oninput: move |v| query.set(v) }
                if groups.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-choose-nobody")} }
                } else {
                    ChoiceList {
                        groups,
                        selected: current,
                        none_label: tr("common-nobody"),
                        on_choose: move |v: Option<String>| {
                            if let Err(e) = state.update_directory(|d| d.assign_duty(&m, meeting, duty, index, v.and_then(|x| x.parse().ok()))) {
                                toaster.error(e);
                            }
                            onclose.call(());
                        },
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Duty types
// ---------------------------------------------------------------------------------------------

fn who_text(dir: &Directory, prefs: &Preferences, t: &DutyType) -> String {
    match &t.eligible {
        Eligibility::Privilege(p) => tr!("service-duty-who-privilege", privilege = p.label()),
        Eligibility::People(list) => match list.len() {
            0 => tr("service-duty-who-nobody"),
            n if n <= 3 => list.iter().map(|p| name(dir, prefs, *p)).collect::<Vec<_>>().join(", "),
            n => tr!("common-people-count", count = n),
        },
    }
}

/// The department's duty types: order, edit, add.
#[component]
fn DutyTypesDialog(department: Department, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut editing = use_signal(|| None::<Option<u32>>);
    let types: Vec<DutyType> = dir.duty_types_of(department).into_iter().cloned().collect();
    let count = types.len();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("service-duty-types"),
            description: tr("service-duty-types-help"),
            actions: rsx! {
                ActionButton { action: Action::Add, variant: ButtonVariant::Secondary, label: tr("service-duty-add"), onclick: move |_| editing.set(Some(None)) }
                ActionButton { action: Action::Done, onclick: move |_| onclose.call(()) }
            },
            Stack { gap: Gap::Sm,
                for (i, t) in types.iter().enumerate() {
                    {
                        let id = t.id;
                        let meetings = match (t.midweek, t.weekend) {
                            (true, true) => tr("service-duty-both-meetings"),
                            (true, false) => Meeting::Midweek.label(),
                            _ => Meeting::Weekend.label(),
                        };
                        let mut detail = format!("{} · {} · {}", tr!("common-people-count", count = t.slots), who_text(&dir, &prefs, t), meetings);
                        if t.optional {
                            detail = format!("{detail} · {}", tr("service-duty-optional"));
                        }
                        rsx! {
                            AssignmentRow {
                                key: "{id}",
                                number: "",
                                icon: department_icon(department),
                                title: t.name.clone(),
                                detail,
                                slots: Vec::new(),
                                on_edit: Some(EventHandler::new(move |_| editing.set(Some(Some(id))))),
                                on_up: (i > 0).then(|| EventHandler::new(move |_| state.update_directory(|d| d.move_duty_type(id, -1)))),
                                on_down: (i + 1 < count).then(|| EventHandler::new(move |_| state.update_directory(|d| d.move_duty_type(id, 1)))),
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            DutyTypeDialog { key: "{id:?}", department, id, onclose: move |_| editing.set(None) }
        }
    }
}

#[component]
fn DutyTypeDialog(department: Department, id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.duty_type(i).cloned());
    let mut draft = use_signal(|| match &existing {
        Some(t) => DutyTypeDraft { department, name: t.name.clone(), slots: t.slots, eligible: t.eligible.clone(), midweek: t.midweek, weekend: t.weekend, optional: t.optional },
        None => DutyTypeDraft { department, name: String::new(), slots: 1, eligible: Eligibility::Privilege(Privilege::Attendant), midweek: true, weekend: true, optional: false },
    });
    let mut slots_text = use_signal(|| draft.peek().slots.to_string());
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| false);
    let mut query = use_signal(String::new);
    let d = draft();
    // Who: a privilege (any), or chosen people.
    let who_value = match &d.eligible {
        Eligibility::Privilege(p) => p.value().to_string(),
        Eligibility::People(_) => "people".to_string(),
    };
    let who_options: Vec<SelectOption> = Privilege::all().map(|p| SelectOption::new(p.value(), p.label())).chain(std::iter::once(SelectOption::new("people", tr("service-duty-who-people")))).collect();
    let chosen: BTreeSet<String> = match &d.eligible {
        Eligibility::People(list) => list.iter().map(|p| p.to_string()).collect(),
        _ => BTreeSet::new(),
    };
    let q = crate::people::fold(&query());
    let mut pool: Vec<&Person> = dir.people.iter().filter(|p| p.moved_away.is_none()).filter(|p| q.is_empty() || crate::people::fold(&p.display_name(&prefs)).contains(&q)).collect();
    pool.sort_by_cached_key(|p| (!chosen.contains(&p.id.to_string()), crate::people::fold(&p.display_name(&prefs))));
    let rows: Vec<Row> = pool.iter().map(|p| Row::new(p.id.to_string(), p.display_name(&prefs))).collect();
    let save = move |_| {
        let mut x = draft();
        x.slots = slots_text().trim().parse().unwrap_or(0);
        match state.update_directory(|dir| dir.save_duty_type(id, &x)) {
            Ok(_) => {
                toaster.success(tr("service-duty-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("service-duty-edit") } else { tr("service-duty-add") },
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
                Grid { cols: 2,
                    Field { label: tr("common-name"), required: true,
                        TextInput { value: d.name.clone(), oninput: move |v| { draft.write().name = v; error.set(None); } }
                    }
                    Field { label: tr("service-duty-people"), help: tr("service-duty-people-help"),
                        TextInput { kind: InputKind::Count, value: slots_text(), oninput: move |v| { slots_text.set(v); error.set(None); } }
                    }
                }
                Field { label: tr("service-duty-who"),
                    Select {
                        value: who_value.clone(),
                        options: who_options,
                        onchange: move |v: String| {
                            let e = if v == "people" { Eligibility::People(Vec::new()) } else { Eligibility::Privilege(Privilege::parse(&v).unwrap_or(Privilege::Attendant)) };
                            draft.write().eligible = e;
                        },
                    }
                }
                if who_value == "people" {
                    TextInput { kind: InputKind::Search, value: query(), icon: Icon::Search, placeholder: tr("common-search-by-name"), oninput: move |v| query.set(v) }
                    PickList {
                        rows,
                        selected: chosen,
                        on_toggle: move |pid: String| {
                            if let Ok(p) = pid.parse::<u32>()
                                && let Eligibility::People(list) = &mut draft.write().eligible
                            {
                                match list.iter().position(|x| *x == p) {
                                    Some(i) => {
                                        list.remove(i);
                                    }
                                    None => list.push(p),
                                }
                            }
                        },
                    }
                }
                Grid { cols: 2,
                    Switch { checked: d.midweek, label: Meeting::Midweek.label(), onchange: move |v| draft.write().midweek = v }
                    Switch { checked: d.weekend, label: Meeting::Weekend.label(), onchange: move |v| draft.write().weekend = v }
                }
                Switch { checked: d.optional, label: tr("service-duty-optional"), description: tr("service-duty-optional-help"), onchange: move |v| draft.write().optional = v }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("service-duty-delete-title"),
            message: tr("service-duty-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_duty_type(i));
                }
                toaster.success(tr("service-duty-deleted"));
                onclose.call(());
            },
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Month
// ---------------------------------------------------------------------------------------------

#[component]
fn MonthTab(department: Department, month: Ym, planner: bool, on_open: EventHandler<String>) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    rsx! {
        Grid { cols: 2,
            for m in mondays_in(month) {
                {
                    let open = { let m = m.clone(); move |_| on_open.call(m.clone()) };
                    let mut items: Vec<StatItem> = Vec::new();
                    let mut badge: Option<Tag> = None;
                    for meeting in Meeting::BOTH {
                        let wd = meeting_weekday(&state, meeting);
                        if dir.no_duty_meeting(&m, meeting) {
                            items.push(StatItem::new(meeting.label(), tr("meetings-no-meeting")));
                            continue;
                        }
                        if planner && badge.is_none() && dir.duty_status(&m, meeting, department, wd) != SendStatus::Sent {
                            badge = status_tag(dir.duty_status(&m, meeting, department, wd));
                        }
                        for t in dir.duty_types_of(department).into_iter().filter(|t| t.at(meeting)) {
                            let who: Vec<String> = (0..t.slots).filter_map(|i| person_at(&dir, &m, meeting, department, t.id, i, planner)).map(|p| name(&dir, &prefs, p)).collect();
                            let missing = who.is_empty() && !t.optional && planner;
                            items.push(
                                StatItem::new(format!("{} · {}", meeting.label(), t.name), if who.is_empty() { "–".into() } else { who.join(", ") })
                                    .with_tone(if missing { Tone::Warning } else { Tone::Neutral }),
                            );
                        }
                    }
                    rsx! {
                        Card { key: "{m}", title: tr!("service-week-of", date = day_title(&prefs, &m)), icon: Icon::Calendar,
                            if let Some(t) = badge {
                                Cluster { justify: Justify::End, Badge { tone: t.tone, icon: t.icon.unwrap_or(Icon::Info), "{t.label}" } }
                            }
                            StatList { items }
                            TextLink { icon: Icon::ArrowRight, onclick: open, {tr("meetings-open-week")} }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Statistics
// ---------------------------------------------------------------------------------------------

#[component]
fn StatisticsTab(department: Department) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mut period = use_signal(|| "6".to_string());
    let today = today_iso();
    let months: i32 = period().parse().unwrap_or(6);
    let from = crate::territories::add_months(&today, -months).unwrap_or_else(|| today.clone());
    let to = monday_of(&today);
    let per_person = dir.duties_per_person(department, &from, &to);
    let per_type = dir.duties_per_type(department, &from, &to);
    let (filled, needed) = per_type.iter().fold((0, 0), |a, (_, f, n)| (a.0 + f, a.1 + n));
    let with_duty = per_person.iter().filter(|x| x.1 > 0).count();
    let top = per_person.first().map(|x| x.1).unwrap_or(1).max(1);
    let last = dir.duties_last(department, &add_days(&to, 7));
    let mut longest: Vec<(u32, Option<String>)> = per_person.iter().map(|(p, _)| (*p, last.get(p).cloned())).collect();
    longest.sort_by(|a, b| a.1.cmp(&b.1));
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
            Card { StatTile { label: tr("meetings-stat-places-filled"), value: format!("{}%", (filled * 100).checked_div(needed).unwrap_or(0)), icon: Icon::Check, delta: tr!("common-of-total", shown = filled, total = needed) } }
            Card { StatTile { label: tr("service-stat-with-duty"), value: tr!("common-of-total", shown = with_duty, total = per_person.len()), icon: Icon::Users, delta: tr("service-stat-who-may") } }
            Card { StatTile { label: tr("service-stat-per-person"), value: if with_duty > 0 { format!("{:.1}", filled as f64 / with_duty as f64) } else { "–".into() }, icon: Icon::User, delta: tr("meetings-stat-on-average") } }
            Card { StatTile { label: tr("service-stat-never"), value: per_person.iter().filter(|x| x.1 == 0).count().to_string(), icon: Icon::Warning, delta: tr("service-stat-never-help") } }
        }
        Grid { cols: 2,
            Card { title: tr("meetings-stat-per-person"), icon: Icon::Users,
                if per_person.is_empty() {
                    Text { tone: TextTone::Muted, {tr("service-stat-nobody")} }
                } else {
                    Stack { gap: Gap::Sm,
                        for (p, n) in per_person.iter().take(30) {
                            ProgressRow {
                                key: "{p}",
                                label: name(&dir, &prefs, *p),
                                detail: tr!("service-duties-count", count = *n),
                                value: *n as f64,
                                max: top as f64,
                                tone: if *n == 0 { Tone::Warning } else { Tone::Neutral },
                            }
                        }
                    }
                }
            }
            Stack {
                Card { title: tr("service-stat-per-duty"), icon: Icon::Chart,
                    Stack { gap: Gap::Sm,
                        for (t, f, n) in per_type.iter() {
                            ProgressRow {
                                key: "{t}",
                                label: dir.duty_type(*t).map(|x| x.name.clone()).unwrap_or_default(),
                                detail: tr!("common-of-total", shown = *f, total = *n),
                                value: *f as f64,
                                max: (*n).max(1) as f64,
                                tone: if f < n { Tone::Warning } else { Tone::Success },
                            }
                        }
                    }
                }
                Card { title: tr("service-stat-longest"), icon: Icon::History,
                    ItemList {
                        compact: true,
                        items: longest
                            .iter()
                            .take(8)
                            .map(|(p, last)| ListEntry {
                                icon: if last.is_none() { Icon::Warning } else { Icon::User },
                                title: name(&dir, &prefs, *p),
                                subtitle: match last {
                                    Some(d) => tr!("service-last-duty", when = weeks_ago(d, &to)),
                                    None => tr("service-never-duty"),
                                },
                                meta: String::new(),
                            })
                            .collect::<Vec<_>>(),
                    }
                }
            }
        }
    }
}

#[component]
pub fn AudioVideoPage() -> Element {
    rsx! { DutiesPage { department: Department::AudioVideo } }
}

#[component]
pub fn AttendantsPage() -> Element {
    rsx! { DutiesPage { department: Department::Attendants } }
}

#[component]
pub fn MicrophonesPage() -> Element {
    rsx! { DutiesPage { department: Department::Microphones } }
}

/// The duties of this week for the home widget: one line per department and meeting with who
/// has them (what was sent; planners of the department see their plan).
pub(super) fn week_duties(state: &AppState) -> Vec<ListEntry> {
    let prefs = state.preferences();
    let dir = state.directory();
    let monday = current_monday(state);
    let mut out = Vec::new();
    for meeting in Meeting::BOTH {
        if dir.no_duty_meeting(&monday, meeting) {
            continue;
        }
        let wd = meeting_weekday(state, meeting);
        let day = theo_i18n::weekday_short(wd.rem_euclid(7) as usize);
        for department in Department::SCHEDULED {
            let page = page_id(department);
            if !state.can_read(&page) {
                continue;
            }
            let planner = state.can_write(&page);
            let names: Vec<String> = dir
                .duty_places_in(&monday, meeting, department)
                .into_iter()
                .filter_map(|(d, i, _)| person_at(&dir, &monday, meeting, department, d, i, planner))
                .map(|p| name(&dir, &prefs, p))
                .collect();
            if names.is_empty() {
                continue;
            }
            out.push(ListEntry { icon: department_icon(department), title: format!("{} · {}", department.label(), meeting.label()), subtitle: names.join(" · "), meta: day.clone() });
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

/// Exports months of a department: the first month and how many (or everything, without
/// `months`), then PDF, Word or CSV. `make` builds the table of the chosen months.
#[component]
pub(super) fn MonthsExportDialog(title: String, help: String, first: Ym, file: String, #[props(default = true)] months: bool, make: Callback<Vec<Ym>, crate::export::Table>, onclose: EventHandler<()>) -> Element {
    let state = use_app_state();
    let toaster = use_toaster();
    let mut from = use_signal(|| first);
    let mut count = use_signal(|| 1usize);
    let chosen: Vec<Ym> = (0..count()).map(|i| crate::reports::shift(from(), i as i32)).collect();
    let lines = make.call(chosen).rows.len();
    let file_name = if months { format!("{file}-{:04}-{:02}-{}m", from().0, from().1, count()) } else { file.clone() };
    let save = Callback::new(move |format: crate::export::Format| {
        let chosen: Vec<Ym> = (0..count()).map(|i| crate::reports::shift(from(), i as i32)).collect();
        let table = make.call(chosen);
        if table.rows.is_empty() {
            toaster.error(tr("service-export-empty"));
            return;
        }
        let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
        super::users::save_export(&table, format, &congregation, &file_name, toaster);
        onclose.call(());
    });
    let counts: Vec<SelectOption> = (1..=12).map(|n| SelectOption::new(n.to_string(), tr!("common-months-count", count = n))).collect();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: help,
            actions: rsx! { ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) } },
            Stack {
                if months {
                    Field { label: tr("common-from"),
                        MonthPicker { value: from(), min: crate::reports::shift(this_month(), -24), max: crate::reports::shift(this_month(), 12), today: this_month(), full_width: true, onchange: move |m| from.set(m) }
                    }
                    Field { label: tr("meetings-export-how-many"),
                        Select { value: count().to_string(), options: counts, onchange: move |v: String| count.set(v.parse().unwrap_or(1)) }
                    }
                }
                Text { tone: TextTone::Small, {tr!("service-export-lines", count = lines)} }
                Grid { cols: 3,
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FilePdf, onclick: move |_| save.call(crate::export::Format::Pdf), "PDF" }
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FileDocx, onclick: move |_| save.call(crate::export::Format::Docx), "Word" }
                    Button { variant: ButtonVariant::Secondary, icon: Icon::FileCsv, onclick: move |_| save.call(crate::export::Format::Csv), "CSV" }
                }
            }
        }
    }
}

/// "December 2026" or "December 2026 – February 2027".
pub(super) fn months_range(months: &[Ym]) -> String {
    match (months.first(), months.last()) {
        (Some(a), Some(b)) if a != b => format!("{} – {}", month_label(*a), month_label(*b)),
        (Some(a), _) => month_label(*a),
        _ => String::new(),
    }
}

/// A department's duties of whole months: one line per meeting, a column per duty type.
/// Readers get what was sent.
pub(super) fn duties_table(state: &AppState, department: Department, months: &[Ym], planner: bool) -> crate::export::Table {
    let prefs = state.report_preferences();
    let dir = state.directory();
    let types: Vec<DutyType> = dir.duty_types_of(department).into_iter().cloned().collect();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for monday in months.iter().flat_map(|m| mondays_in(*m)) {
        for meeting in Meeting::BOTH {
            let wd = meeting_weekday(state, meeting);
            let date = day_title(&prefs, &meeting_date(&monday, wd));
            if dir.no_duty_meeting(&monday, meeting) {
                let mut r = vec![date, meeting.label(), tr("meetings-no-meeting")];
                r.extend(types.iter().skip(1).map(|_| String::new()));
                rows.push(r);
                continue;
            }
            if !planner && dir.duty_meeting(&monday, meeting).and_then(|m| m.sent_for(department)).is_none() {
                continue;
            }
            let mut r = vec![date, meeting.label()];
            for t in &types {
                let cell = if t.at(meeting) {
                    (0..t.slots).filter_map(|i| person_at(&dir, &monday, meeting, department, t.id, i, planner)).map(|p| name(&dir, &prefs, p)).collect::<Vec<_>>().join(", ")
                } else {
                    "–".to_string()
                };
                r.push(cell);
            }
            rows.push(r);
        }
    }
    let mut columns = vec![tr("common-date"), tr("service-export-meeting")];
    columns.extend(types.iter().map(|t| t.name.clone()));
    let mut widths = vec![1.6, 1.4];
    widths.extend(types.iter().map(|_| 1.5));
    crate::export::Table {
        title: format!("{} · {}", state.active_congregation().map(|c| c.name).unwrap_or_default(), department.label()),
        subtitle: if planner { months_range(months) } else { tr!("meetings-export-as-sent", range = months_range(months)) },
        columns,
        widths,
        rows,
    }
}
