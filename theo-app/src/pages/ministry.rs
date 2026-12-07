//! *My ministry* (`/app/me/ministry`, from the home page): log each day's time, credit hours and Bible studies on
//! a calendar, send the month as your field service report, and see the months before.
//! Rules: `docs/model/m10-field-service-reports.md`, "My ministry".

use crate::ministry::{hm, hm_long, this_month};
use crate::people::Directory;
use crate::reports::{month_label, reporting_month, shift, Kind, Report, Ym, YEARLY_GOAL};
use crate::state::use_app_state;
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

fn studies_text(n: u32) -> String {
    match n {
        0 => String::new(),
        n => tr!("reports-studies-count", count = n),
    }
}

/// "12 h, 2 Bible studies" or "Took part, 1 Bible study".
pub(super) fn report_text(r: &Report) -> String {
    let studies = tr!("reports-bible-studies-count", count = r.studies);
    match r.hours {
        Some(h) => match r.credit {
            Some(c) => tr!("reports-report-text-hours-credit", hours = h, credit = c, studies = studies),
            None => tr!("reports-report-text-hours", hours = h, studies = studies),
        },
        None if r.took_part => tr!("reports-report-text-took-part", studies = studies),
        None => tr("reports-did-not-take-part"),
    }
}

/// "0 h".
fn zero_hours() -> String {
    tr!("common-h-short", count = 0)
}

/// The goal of a month for the kind of report (0: no goal).
pub(super) fn month_goal(dir: &Directory, kind: Kind, ym: Ym) -> u32 {
    match kind {
        Kind::Pioneer => YEARLY_GOAL / 12,
        Kind::AuxiliaryMonth | Kind::ContinuousAuxiliary => dir.aux_goal(ym),
        Kind::Publisher => 0,
    }
}

fn days_in_month((y, m): Ym) -> u32 {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let a = crate::prefs::days_from_ymd((y, m, 1));
    let b = crate::prefs::days_from_ymd((ny, nm, 1));
    (b - a) as u32
}

/// `/app/me/ministry/today`: My ministry with today's log open.
#[component]
pub fn MyMinistryToday() -> Element {
    rsx! { MyMinistryPage { open: "today" } }
}

/// `/app/me/ministry/timer`: starts the ministry timer and opens the home page, where its
/// widget is (the shortcut of the installed app).
#[component]
pub fn MyMinistryTimer() -> Element {
    let state = use_app_state();
    use_hook(|| crate::timer::start(&state));
    rsx! { crate::Redirect { to: crate::Route::Dashboard {} } }
}

/// `/app/me/ministry/timer/<action>`: a button of the timer's notification while the app was
/// closed ("pause", "resume", "log" or "delete"); the service worker opens this page. Then the
/// home page.
#[component]
pub fn MyMinistryTimerAction(action: String) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    use_hook(move || match crate::timer::act(&mut state, &action) {
        Ok(Some(text)) => toaster.success(text),
        Ok(None) => {}
        Err(e) => toaster.error(e),
    });
    rsx! { crate::Redirect { to: crate::Route::Dashboard {} } }
}

/// `/app/me/ministry`. `open`: "today" opens today's log (a shortcut).
#[component]
pub fn MyMinistryPage(#[props(default)] open: String) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let mut month = use_signal(this_month);
    let mut editing = use_signal(|| if open == "today" { Some(crate::prefs::today().2) } else { None });
    let mut sending = use_signal(|| false);
    let mut goal_dialog = use_signal(|| false);
    // Opened from the home page (button and widget), like My assignments.
    let back = (tr("common-home"), EventHandler::new(move |_| { navigator.push(crate::Route::Dashboard {}); }));
    let Some(me) = state.me() else {
        return rsx! {
            Page { title: tr("common-my-ministry"), back,
                EmptyState { icon: Icon::User, title: tr("reports-not-linked-title"), description: tr("reports-not-linked-description") }
            }
        };
    };
    let dir = state.directory();
    let ym = month();
    let Some(kind) = dir.my_kind(me, ym) else {
        return rsx! {
            Page { title: tr("common-my-ministry"), back,
                EmptyState { icon: Icon::Footprints, title: tr("reports-only-publishers-title"), description: tr("reports-only-publishers-description") }
            }
        };
    };
    let log = dir.month_log(me, ym);
    let report = dir.report(me, ym).cloned();
    let changed = dir.log_changed_since_sent(me, ym);
    let (ty, tm, td) = crate::prefs::today();
    let current = ym == (ty, tm);
    let cells: Vec<DayCell> = dir
        .ministry_days(me, ym)
        .iter()
        .filter_map(|d| {
            let day = crate::people::parse_date(&d.date)?.2;
            let mut detail = studies_text(d.studies);
            if d.credit_minutes > 0 {
                if !detail.is_empty() {
                    detail.push_str(" · ");
                }
                detail.push_str(&tr!("reports-day-credit", time = hm(d.credit_minutes)));
            }
            let value = if d.minutes > 0 { hm(d.minutes) } else if d.studies > 0 || d.credit_minutes > 0 { "✓".to_string() } else { "•".to_string() };
            Some(DayCell { day, value, detail })
        })
        .collect();
    let goal = month_goal(&dir, kind, ym);
    let personal = dir.personal_goal(me);
    let done = log.hours() + log.credit_hours();
    let left = days_in_month(ym).saturating_sub(td);
    let goal_note = move |g: u32| {
        if done >= g {
            tr("reports-goal-reached")
        } else if current {
            tr!("reports-goal-to-go-days-left", hours = g - done, days = left)
        } else {
            tr!("reports-goal-short", hours = g - done)
        }
    };
    let history: Vec<Ym> = dir.my_ministry_months(me).into_iter().filter(|m| *m != ym).take(12).collect();
    let status: Element = match (&report, changed) {
        (Some(_), true) => rsx! {
            Alert { tone: Tone::Warning, title: tr("reports-changed-since-sent"), {tr!("reports-changed-since-sent-body", month = month_label(ym))} }
        },
        (Some(r), false) => rsx! {
            Alert { tone: Tone::Success, title: tr!("reports-month-sent", month = month_label(ym)), {tr!("reports-month-sent-body", report = report_text(r))} }
        },
        (None, _) if current => rsx! {
            Alert { tone: Tone::Info, title: tr!("reports-month-in-progress", month = month_label(ym)), {tr("reports-month-in-progress-body")} }
        },
        (None, _) => rsx! {
            Alert { tone: Tone::Warning, title: tr!("reports-month-not-sent", month = month_label(ym)), {tr("reports-month-not-sent-body")} }
        },
    };
    let entries: Vec<ListEntry> = history
        .iter()
        .map(|m| {
            let l = dir.month_log(me, *m);
            let r = dir.report(me, *m);
            let logged = if l.days > 0 { tr!("reports-logged", time = hm_long(l.minutes)) } else { tr("reports-nothing-logged") };
            ListEntry {
                icon: if r.is_some() { Icon::Check } else { Icon::Clock },
                title: month_label(*m),
                subtitle: match r {
                    Some(r) => tr!("reports-history-sent", logged = logged, report = report_text(r)),
                    None => tr!("reports-history-not-sent", logged = logged),
                },
                meta: if r.is_some() { tr("reports-sent") } else if *m <= reporting_month() { tr("reports-not-sent") } else { String::new() },
            }
        })
        .collect();
    let history_months = history.clone();

    rsx! {
        Page {
            title: tr("common-my-ministry"),
            subtitle: tr("reports-my-ministry-subtitle"),
            back,
            actions: rsx! {
                ActionButton { action: Action::Settings, variant: ButtonVariant::Secondary, label: if personal.is_some() { tr("reports-my-goal") } else { tr("reports-set-goal") }, onclick: move |_| goal_dialog.set(true) }
                ActionButton {
                    action: Action::Send,
                    label: if report.is_some() && !changed { tr("reports-send-again") } else { tr("reports-send-report") },
                    onclick: move |_| sending.set(true),
                }
            },
            StickyBar {
                MonthPicker { value: ym, min: shift(this_month(), -24), max: this_month(), today: this_month(), full_width: true, onchange: move |m| month.set(m) }
            }
            {status}
            Grid { cols: 4, gap: Gap::Sm, compact: true,
                Card { StatTile { label: tr("common-time"), value: if log.minutes > 0 { hm_long(log.minutes) } else { zero_hours() }, icon: Icon::Clock, delta: tr!("common-days-count", count = log.days) } }
                if kind.has_credit() {
                    Card { StatTile { label: tr("reports-credit"), value: if log.credit_minutes > 0 { hm_long(log.credit_minutes) } else { zero_hours() }, icon: Icon::Sparkles, delta: tr("reports-for-the-report") } }
                }
                Card { StatTile { label: tr("common-bible-studies"), value: log.week_studies.to_string(), icon: Icon::BookOpen, delta: tr("reports-most-in-one-week") } }
                if goal > 0 {
                    Card {
                        ProgressRow {
                            label: if kind == Kind::Pioneer { tr("reports-monthly-average") } else { tr("reports-pioneer-goal") },
                            detail: tr!("reports-hours-slash-goal", hours = done, goal = goal),
                            value: done as f64,
                            max: goal as f64,
                            note: goal_note(goal),
                            tone: if done >= goal { Tone::Success } else { Tone::Neutral },
                        }
                    }
                }
                if let Some(g) = personal {
                    Card {
                        ProgressRow {
                            label: tr("reports-my-goal"),
                            detail: tr!("reports-hours-slash-goal", hours = done, goal = g),
                            value: done as f64,
                            max: g.max(1) as f64,
                            note: goal_note(g),
                            tone: if done >= g { Tone::Success } else { Tone::Neutral },
                        }
                    }
                }
            }
            Card { title: tr("reports-days"), icon: Icon::Calendar,
                Text { tone: TextTone::Small, {tr("reports-days-help")} }
                DayGrid {
                    month: ym,
                    today: (ty, tm, td),
                    cells,
                    week_starts_sunday: prefs.week_start == crate::prefs::WeekStart::Sunday,
                    last_day: Some((ty, tm, td)),
                    on_day: move |d| editing.set(Some(d)),
                }
            }
            Card { title: tr("reports-earlier-months"), icon: Icon::History,
                if entries.is_empty() {
                    Text { tone: TextTone::Muted, {tr("reports-nothing-yet")} }
                } else {
                    ItemList {
                        items: entries,
                        on_select: move |i: usize| {
                            if let Some(m) = history_months.get(i) {
                                month.set(*m);
                            }
                        },
                    }
                }
            }
        }
        if let Some(day) = editing() {
            DayDialog { key: "{ym:?}-{day}", person: me, date: format!("{:04}-{:02}-{day:02}", ym.0, ym.1), credit: kind.has_credit(), onclose: move |_| editing.set(None) }
        }
        if sending() {
            SendDialog { person: me, month: ym, onclose: move |_| sending.set(false) }
        }
        if goal_dialog() {
            GoalDialog { person: me, onclose: move |_| goal_dialog.set(false) }
        }
    }
}

#[component]
fn DayDialog(person: u32, date: String, credit: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let prefs = state.preferences();
    let existing = state.directory().ministry_day(person, &date).cloned();
    let m0 = existing.as_ref().map(|d| d.minutes).unwrap_or(0);
    let c0 = existing.as_ref().map(|d| d.credit_minutes).unwrap_or(0);
    let mut hours = use_signal(|| (m0 / 60).to_string());
    let mut minutes = use_signal(|| (m0 % 60).to_string());
    let mut credit_h = use_signal(|| (c0 / 60).to_string());
    let mut credit_m = use_signal(|| (c0 % 60).to_string());
    let mut studies = use_signal(|| existing.as_ref().map(|d| d.studies).unwrap_or(0).to_string());
    let mut note = use_signal(|| existing.as_ref().and_then(|d| d.note.clone()).unwrap_or_default());
    let mut error = use_signal(|| None::<String>);
    let minute_options: Vec<SelectOption> = (0..60).step_by(5).map(|m| SelectOption::new(m.to_string(), tr!("common-min-short", count = format!("{m:02}")))).collect();
    let title = crate::people::parse_date(&date).map(|d| prefs.format_date(d)).unwrap_or_else(|| date.clone());
    let n = |s: String| s.trim().parse::<u32>().unwrap_or(0);
    let d1 = date.clone();
    let save = move |_| {
        let total = n(hours()) * 60 + n(minutes());
        let total_credit = n(credit_h()) * 60 + n(credit_m());
        match state.update_directory(|d| d.save_ministry_day(person, &d1, total, total_credit, n(studies()), &note())) {
            Ok(()) => {
                toaster.success(tr("reports-day-saved"));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    let d2 = date.clone();
    let clear = move |_| {
        let _ = state.update_directory(|d| d.save_ministry_day(person, &d2, 0, 0, 0, ""));
        toaster.success(tr("reports-day-cleared"));
        onclose.call(());
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr("reports-day-description"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(clear)),
                }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Grid { cols: 2,
                    Field { label: tr("common-hours"),
                        TextInput { kind: InputKind::Count, value: hours(), oninput: move |v| hours.set(v) }
                    }
                    Field { label: tr("common-minutes"),
                        Select { value: minutes(), options: minute_options.clone(), onchange: move |v| minutes.set(v) }
                    }
                }
                if credit {
                    Grid { cols: 2,
                        Field { label: tr("reports-credit-hours"), help: tr("reports-credit-hours-day-help"),
                            TextInput { kind: InputKind::Count, value: credit_h(), oninput: move |v| credit_h.set(v) }
                        }
                        Field { label: tr("reports-credit-minutes"),
                            Select { value: credit_m(), options: minute_options, onchange: move |v| credit_m.set(v) }
                        }
                    }
                }
                Field { label: tr("reports-studies-conducted"),
                    TextInput { kind: InputKind::Count, value: studies(), oninput: move |v| studies.set(v) }
                }
                Field { label: tr("common-note"), help: tr("reports-day-note-help"),
                    TextInput { value: note(), oninput: move |v| note.set(v) }
                }
            }
        }
    }
}

#[component]
fn SendDialog(person: u32, month: Ym, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let log = dir.month_log(person, month);
    let kind = dir.my_kind(person, month).unwrap_or(Kind::Publisher);
    let sent = dir.report(person, month).map(|r| r.studies);
    let mut studies = use_signal(|| sent.unwrap_or(log.week_studies).to_string());
    let mut error = use_signal(|| None::<String>);
    let (y, m, d) = crate::prefs::today();
    let early = month == (y, m) && d < days_in_month(month);
    let left_over = dir.leftover_minutes(person, month);
    let next = crate::reports::shift(month, 1);
    let took_part = log.minutes > 0 || log.credit_minutes > 0 || studies().trim().parse::<u32>().unwrap_or(0) > 0;
    let send = move |_| {
        let n = studies().trim().parse::<u32>().unwrap_or(0);
        match state.update_directory(|d| d.send_my_report(person, month, n)) {
            Ok(()) => {
                toaster.success(tr!("reports-report-sent", month = month_label(month)));
                onclose.call(());
            }
            Err(e) => error.set(Some(e)),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("reports-send-title", month = month_label(month)),
            description: tr("reports-send-description"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Send, label: tr("reports-send-report"), onclick: send }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if early {
                    Alert { tone: Tone::Info, {tr("reports-send-early")} }
                }
                StatList {
                    items: {
                        let mut items = Vec::new();
                        if kind.reports_hours() {
                            items.push(StatItem::new(tr("common-hours"), log.hours().to_string()));
                            if kind.has_credit() {
                                items.push(StatItem::new(tr("reports-credit-hours"), log.credit_hours().min(crate::reports::CREDIT_MAX).to_string()));
                            }
                        } else {
                            items.push(StatItem::new(tr("reports-took-part-in-ministry"), if took_part { tr("common-yes") } else { tr("common-no") }).with_tone(if took_part { Tone::Success } else { Tone::Warning }));
                        }
                        items.push(StatItem::new(tr("reports-days-logged"), log.days.to_string()));
                        items
                    },
                }
                if left_over > 0 {
                    Cluster { justify: Justify::Between,
                        Text { tone: TextTone::Small, {tr!("reports-leftover", minutes = left_over)} }
                        if !early {
                            ActionButton {
                                action: Action::Next,
                                variant: ButtonVariant::Ghost,
                                label: tr!("reports-carry-to", minutes = left_over, month = theo_ui::month_name(next.1)),
                                onclick: move |_| match state.update_directory(|d| d.carry_over(person, month)) {
                                    Ok((n, m)) => toaster.success(tr!("reports-carried", minutes = m, date = tr!("dates-day-month", day = 1, month = theo_ui::month_name(n.1)))),
                                    Err(e) => toaster.error(e),
                                },
                            }
                        }
                    }
                }
                Field { label: tr("reports-different-studies"), help: tr("reports-different-studies-help"),
                    TextInput { kind: InputKind::Count, value: studies(), oninput: move |v| studies.set(v) }
                }
            }
        }
    }
}

/// A personal goal of hours per month (also for publishers who are not pioneering).
#[component]
fn GoalDialog(person: u32, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let current = state.directory().personal_goal(person);
    let mut hours = use_signal(|| current.map(|h| h.to_string()).unwrap_or_default());
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("reports-my-goal"),
            description: tr("reports-my-goal-description"),
            actions: rsx! {
                if current.is_some() {
                    ActionButton {
                        action: Action::Remove,
                        onclick: move |_| {
                            state.update_directory(|d| d.set_personal_goal(person, None));
                            toaster.success(tr("reports-goal-removed"));
                            onclose.call(());
                        },
                    }
                }
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton {
                    action: Action::Save,
                    onclick: move |_| {
                        let h = hours().trim().parse::<u32>().ok();
                        state.update_directory(|d| d.set_personal_goal(person, h));
                        toaster.success(if h.unwrap_or(0) > 0 { tr("reports-goal-saved") } else { tr("reports-goal-removed") });
                        onclose.call(());
                    },
                }
            },
            Field { label: tr("reports-hours-per-month"), help: tr("reports-hours-per-month-help"),
                TextInput { kind: InputKind::Count, value: hours(), placeholder: "10", oninput: move |v| hours.set(v) }
            }
        }
    }
}

/// The ministry timer (the home widget *Ministry timer*): start, pause, add the counted time to
/// today's log, or reset. It keeps counting while the app is closed (`crate::timer`). `compact`:
/// the clock and icon buttons only (one widget cell).
#[component]
pub(super) fn TimerCard(person: u32, #[props(default)] compact: bool) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let mut now = use_signal(crate::platform::now_secs);
    let mut confirm_reset = use_signal(|| false);
    use_future(move || async move {
        loop {
            theo_ui::sleep(std::time::Duration::from_secs(1)).await;
            now.set(crate::platform::now_secs());
        }
    });
    // Read again on every change, also from the notification's buttons (`crate::timer::CHANGES`).
    let _ = crate::timer::CHANGES();
    let t = crate::timer::load(&state);
    let seconds = t.seconds(now());
    let status = if t.running() {
        tr("reports-timer-running")
    } else if t.auto_stopped {
        tr("reports-timer-auto-stopped")
    } else if seconds > 0 {
        tr("reports-timer-paused")
    } else {
        tr("reports-timer-help")
    };
    let start = move |_| {
        crate::timer::start(&state);
        now.set(crate::platform::now_secs());
    };
    let pause = move |_| crate::timer::pause(&state);
    let add = move |_| match crate::timer::add_to_today(&mut state, person) {
        Ok(minutes) => toaster.success(tr!("reports-timer-added", time = hm(minutes))),
        Err(e) => toaster.error(e),
    };
    let reset_dialog = rsx! {
        ConfirmDialog {
            open: confirm_reset(),
            title: tr("reports-timer-reset-title"),
            message: tr!("reports-timer-reset-message", time = crate::timer::clock(seconds)),
            confirm: Action::Delete,
            oncancel: move |_| confirm_reset.set(false),
            onconfirm: move |_| {
                crate::timer::reset(&state);
                confirm_reset.set(false);
            },
        }
    };
    // The home widget: the clock and icon buttons, so it fits one cell.
    if compact {
        return rsx! {
            Stack { gap: Gap::Xs,
                Cluster { justify: Justify::Between,
                    Heading { level: HeadingLevel::H2, "{crate::timer::clock(seconds)}" }
                    Cluster { gap: Gap::Xs,
                        if t.running() {
                            IconButton { icon: Icon::Pause, label: tr("reports-timer-pause"), onclick: pause }
                        } else {
                            IconButton { icon: Icon::Play, label: if seconds > 0 { tr("reports-timer-resume") } else { tr("reports-timer-start") }, active: true, onclick: start }
                        }
                        if seconds >= 60 {
                            IconButton { icon: Icon::Check, label: tr("reports-timer-add"), onclick: add }
                        }
                        if seconds > 0 {
                            IconButton { icon: Icon::Undo, label: tr("reports-timer-reset"), onclick: move |_| confirm_reset.set(true) }
                        }
                    }
                }
                Text { tone: TextTone::Small, "{status}" }
            }
            {reset_dialog}
        };
    }
    rsx! {
        Stack { gap: Gap::Sm,
            StatTile { label: tr("reports-timer-today"), value: crate::timer::clock(seconds), icon: Icon::Timer, delta: status }
            Cluster { gap: Gap::Sm,
                if t.running() {
                    Button {
                        icon: Icon::Pause,
                        variant: ButtonVariant::Secondary,
                        onclick: pause,
                        {tr("reports-timer-pause")}
                    }
                } else {
                    Button {
                        icon: Icon::Play,
                        variant: ButtonVariant::Primary,
                        onclick: start,
                        if seconds > 0 { {tr("reports-timer-resume")} } else { {tr("reports-timer-start")} }
                    }
                }
                if seconds >= 60 {
                    Button {
                        icon: Icon::Check,
                        variant: ButtonVariant::Secondary,
                        onclick: add,
                        {tr("reports-timer-add")}
                    }
                }
                if seconds > 0 {
                    Button { icon: Icon::Undo, variant: ButtonVariant::Ghost, onclick: move |_| confirm_reset.set(true), {tr("reports-timer-reset")} }
                }
            }
        }
        {reset_dialog}
    }
}
