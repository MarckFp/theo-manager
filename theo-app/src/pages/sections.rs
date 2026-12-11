use crate::platform::biometric_label;
use crate::prefs::{self, Choice, DateFormat, NameOrder, Overrides, Preferences, TimeFormat, WeekStart};
use crate::state::{use_app_state, StorageMode};
use crate::{nav, route_for, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`

/// `/app/:section`: the section's pages as large tiles (the phone entry point for sub-menus).
#[component]
pub fn SectionHub(section: String) -> Element {
    let navigator = navigator();
    let state = use_app_state();
    let Some(s) = nav::visible_section(&state, &section) else {
        return rsx! { NotFound { segments: vec!["app".to_string(), section] } };
    };
    rsx! {
        Page { title: s.label.clone(), subtitle: s.description.clone(),
            NavHub { section: s, on_navigate: move |id: String| { navigator.push(route_for(&id)); } }
        }
    }
}

/// `/app/:section/:page`. Pages are built in phase 3; until then they show a placeholder.
#[component]
pub fn SectionPage(section: String, page: String) -> Element {
    let Some(p) = nav::page_of(&section, &page) else {
        return rsx! { NotFound { segments: vec!["app".to_string(), section, page] } };
    };
    let coming = tr!("settings-coming-title", page = p.label.as_str());
    rsx! {
        Page { title: p.label.clone(), subtitle: p.description.clone(),
            Grid { cols: 3,
                for i in 0..3 {
                    Card { key: "{i}", Skeleton { lines: 3 } }
                }
            }
            EmptyState {
                icon: p.icon,
                title: coming,
                description: tr("settings-coming-description"),
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Preferences (R-062): one select per setting. In the profile, the first option inherits the
// congregation default; in congregation settings, the defaults themselves are edited.
// ---------------------------------------------------------------------------------------------

fn choice_options<T: Choice>(inherit: Option<T>) -> Vec<SelectOption> {
    let mut out = Vec::new();
    if let Some(d) = inherit {
        out.push(SelectOption::new("", tr!("settings-congregation-default", value = d.label())));
    }
    out.extend(T::all().iter().map(|c| SelectOption::new(c.value(), c.label())));
    out
}

fn language_options(inherit: Option<&str>) -> Vec<SelectOption> {
    let mut out = Vec::new();
    if let Some(code) = inherit {
        // Language names stay in their own language.
        out.push(SelectOption::new("", tr!("settings-congregation-default", value = prefs::language_label(code))));
    }
    out.extend(prefs::LANGUAGES.iter().map(|(c, l)| SelectOption::new(*c, *l)));
    out
}

/// A one-line example of the effective preferences.
fn preview(p: &Preferences) -> String {
    tr!(
        "settings-preview",
        date = p.format_date(prefs::today()),
        time = p.format_time(19, 30),
        name = p.format_name(&tr("settings-sample-first-name"), &tr("settings-sample-last-name")),
        weekday = p.week_start.label()
    )
}

/// The five preference fields. `on_change(key, value)`; an empty value means "inherit".
#[component]
fn PreferenceFields(
    values: Overrides,
    /// When set, every field offers "Congregation default (…)" as its first option.
    #[props(default)]
    inherit_from: Option<Preferences>,
    on_change: EventHandler<(String, String)>,
) -> Element {
    let opt = |v: Option<&'static str>| v.unwrap_or("").to_string();
    rsx! {
        Grid { cols: 2,
            Field { label: tr("settings-language"), help: tr("settings-language-help"),
                Select {
                    value: values.language.clone().unwrap_or_default(),
                    options: language_options(inherit_from.as_ref().map(|p| p.language.as_str())),
                    onchange: move |v| on_change.call(("language".into(), v)),
                }
            }
            Field { label: tr("settings-date-format"),
                Select {
                    value: opt(values.date.map(Choice::value)),
                    options: choice_options::<DateFormat>(inherit_from.as_ref().map(|p| p.date)),
                    onchange: move |v| on_change.call(("date".into(), v)),
                }
            }
            Field { label: tr("settings-time-format"),
                Select {
                    value: opt(values.time.map(Choice::value)),
                    options: choice_options::<TimeFormat>(inherit_from.as_ref().map(|p| p.time)),
                    onchange: move |v| on_change.call(("time".into(), v)),
                }
            }
            Field { label: tr("settings-week-start"),
                Select {
                    value: opt(values.week_start.map(Choice::value)),
                    options: choice_options::<WeekStart>(inherit_from.as_ref().map(|p| p.week_start)),
                    onchange: move |v| on_change.call(("week_start".into(), v)),
                }
            }
            Field { label: tr("settings-name-format"),
                Select {
                    value: opt(values.name_order.map(Choice::value)),
                    options: choice_options::<NameOrder>(inherit_from.as_ref().map(|p| p.name_order)),
                    onchange: move |v| on_change.call(("name_order".into(), v)),
                }
            }
        }
    }
}

/// Applies a (key, value) change to overrides. Empty value = inherit.
fn apply_override(o: &mut Overrides, key: &str, v: &str) {
    match key {
        "language" => o.language = (!v.is_empty()).then(|| v.to_string()),
        "date" => o.date = DateFormat::parse(v),
        "time" => o.time = TimeFormat::parse(v),
        "week_start" => o.week_start = WeekStart::parse(v),
        "name_order" => o.name_order = NameOrder::parse(v),
        _ => {}
    }
}

/// Applies a (key, value) change to congregation defaults.
fn apply_default(p: &mut Preferences, key: &str, v: &str) {
    match key {
        "language" if !v.is_empty() => p.language = v.to_string(),
        "date" => p.date = DateFormat::parse(v).unwrap_or(p.date),
        "time" => p.time = TimeFormat::parse(v).unwrap_or(p.time),
        "week_start" => p.week_start = WeekStart::parse(v).unwrap_or(p.week_start),
        "name_order" => p.name_order = NameOrder::parse(v).unwrap_or(p.name_order),
        _ => {}
    }
}

/// Defaults as "all set" overrides, so the same fields can edit them.
fn as_values(p: &Preferences) -> Overrides {
    Overrides {
        date: Some(p.date),
        time: Some(p.time),
        week_start: Some(p.week_start),
        language: Some(p.language.clone()),
        name_order: Some(p.name_order),
    }
}

/// `/app/settings`: details, meeting times, display defaults, backup and the activity log of the
/// open congregation. Opened with the cog in the congregation switcher.
#[component]
pub fn SettingsPage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    // Which dialog is open: the details, or the meeting times.
    let mut editing = use_signal(|| None::<EditPart>);
    let Some(c) = state.active_congregation() else { return rsx! {} };
    let p = state.preferences();
    // Administrators, and whoever may write Congregation settings.
    let can_edit = state.can_write("settings");
    let (mode_title, mode_sub) = match &c.mode {
        StorageMode::Local => (tr("settings-mode-local"), tr("settings-mode-local-help")),
        StorageMode::Cloud { .. } => (tr("settings-mode-cloud"), tr("account-on-server")),
    };
    let subtitle = tr!("settings-subtitle", congregation = c.name.as_str());
    let example = tr!("settings-example", example = preview(&c.defaults));
    rsx! {
        Page { title: tr("common-settings"), subtitle,
            Grid { cols: 2,
                Card { title: tr("common-details"), icon: Icon::Congregation,
                    actions: if can_edit { Some(rsx! { ActionButton { action: Action::Edit, variant: ButtonVariant::Ghost, onclick: move |_| editing.set(Some(EditPart::Details)) } }) } else { None },
                    ItemList {
                        items: vec![
                            ListEntry { icon: Icon::Congregation, title: c.name.clone(), subtitle: if c.number.is_empty() { tr("settings-no-number") } else { tr!("settings-number", number = c.number.as_str()) }, meta: c.language.to_uppercase() },
                            ListEntry { icon: Icon::Clock, title: crate::time_zones::label(&c.time_zone), subtitle: tr("settings-time-zone"), meta: String::new() },
                            ListEntry { icon: c.mode.icon(), title: mode_title, subtitle: mode_sub, meta: String::new() },
                        ],
                    }
                }
                Card { title: tr("common-meetings"), icon: Icon::Meetings,
                    actions: if can_edit { Some(rsx! { ActionButton { action: Action::Edit, variant: ButtonVariant::Ghost, onclick: move |_| editing.set(Some(EditPart::Meetings)) } }) } else { None },
                    ItemList {
                        items: vec![
                            ListEntry { icon: Icon::BookOpen, title: tr("common-midweek-meeting"), subtitle: theo_i18n::capitalize(&theo_i18n::weekday_from_english(&c.midweek.day)), meta: p.format_hhmm(&c.midweek.time) },
                            ListEntry { icon: Icon::Talk, title: tr("common-weekend-meeting"), subtitle: theo_i18n::capitalize(&theo_i18n::weekday_from_english(&c.weekend.day)), meta: p.format_hhmm(&c.weekend.time) },
                        ],
                    }
                }
            }
            Card { title: tr("settings-display-defaults"), icon: Icon::Language,
                Stack {
                    Text { tone: TextTone::Muted, {tr("settings-display-defaults-help")} }
                    PreferenceFields {
                        values: as_values(&c.defaults),
                        on_change: move |(k, v): (String, String)| {
                            state.update_congregation_defaults(|d| apply_default(d, &k, &v));
                            toaster.success(tr("settings-defaults-saved"));
                        },
                    }
                    Switch {
                        checked: c.defaults.report_alias,
                        label: tr("settings-report-alias"),
                        description: tr("settings-report-alias-help"),
                        onchange: move |v: bool| {
                            state.update_congregation_defaults(|d| d.report_alias = v);
                            toaster.success(tr("settings-defaults-saved"));
                        },
                    }
                    Text { tone: TextTone::Small, "{example}" }
                }
            }
            if state.can_manage_data() {
                DataCard {}
            }
            if state.can_manage_congregation() {
                CongregationSecurityCard {}
            }
            if let Some(part) = editing() {
                EditDetailsDialog { part, onclose: move |_| editing.set(None) }
            }
            if state.manages_cloud() {
                ServerLogCard {}
            }
            {
                let log = state.directory().log;
                let permissions = permission_log_prefix();
                rsx! {
                    Card { title: tr("settings-activity-log"), icon: Icon::History,
                        if log.is_empty() {
                            Text { tone: TextTone::Muted, {tr("settings-activity-log-empty")} }
                        } else {
                            ItemList {
                                items: log.iter().rev().map(|e| ListEntry {
                                    icon: if e.text.starts_with("Permissions") || (!permissions.is_empty() && e.text.starts_with(&permissions)) { Icon::Permission } else { Icon::History },
                                    title: e.text.clone(),
                                    subtitle: format!("{} · {} UTC", e.actor, e.at),
                                    meta: String::new(),
                                }).collect(),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The words before the name in a permission change of the activity log ("Permissions of "), in
/// the language in use, to give those lines their icon.
fn permission_log_prefix() -> String {
    const MARK: &str = "\u{1}";
    let line = tr!("settings-log-permissions", name = MARK, changes = "");
    line.split(MARK).next().unwrap_or_default().to_string()
}

/// One line of the server's audit log in words: (icon, text).
fn describe_audit(e: &theo_db::surreal::AuditEntry) -> (Icon, String) {
    let target = e.target.clone().unwrap_or_default();
    let target = target.as_str();
    // One message per kind of change: created, changed (anything else) or deleted.
    let pick = |created: &'static str, changed: &'static str, deleted: &'static str| match e.action.as_str() {
        "create" => created,
        "delete" => deleted,
        _ => changed,
    };
    match e.what.as_str() {
        "record" => {
            let collection = theo_core::collections::label(target.split(':').next().unwrap_or_default());
            let id = pick("settings-audit-record-created", "settings-audit-record-changed", "settings-audit-record-deleted");
            (Icon::Edit, tr!(id, collection = collection))
        }
        "member" => {
            let id = pick("settings-audit-member-created", "settings-audit-member-changed", "settings-audit-member-deleted");
            (Icon::User, tr!(id, user = target))
        }
        "invite" if e.action == "use" => (Icon::Invitation, tr!("settings-audit-invite-used", invite = target)),
        "invite" => {
            let id = pick("settings-audit-invite-created", "settings-audit-invite-changed", "settings-audit-invite-deleted");
            (Icon::Invitation, tr!(id, invite = target))
        }
        "password" => (Icon::Key, tr(pick("settings-audit-password-created", "settings-audit-password-changed", "settings-audit-password-deleted"))),
        "key" => {
            let id = pick("settings-audit-key-created", "settings-audit-key-changed", "settings-audit-key-deleted");
            (Icon::Key, tr!(id, key = target))
        }
        "grant" => {
            let id = pick("settings-audit-grant-created", "settings-audit-grant-changed", "settings-audit-grant-deleted");
            (Icon::Permission, tr!(id, target = target))
        }
        other => (Icon::History, tr!("settings-audit-other", action = e.action.as_str(), what = other)),
    }
}

/// The server's audit log of a Cloud congregation (R-227): who changed what, and when. Written by
/// the server itself, so nobody can change it; it holds no content, only metadata.
#[component]
fn ServerLogCard() -> Element {
    let state = use_app_state();
    let mut shown = use_signal(|| PAGE);
    let log = use_resource(move || async move { state.audit_log(0, shown()).await });
    rsx! {
        Card { title: tr("settings-server-log"), icon: Icon::Server,
            Text { tone: TextTone::Muted, {tr("settings-server-log-help")} }
            match &*log.read() {
                None => rsx! { Text { tone: TextTone::Muted, {tr("common-loading")} } },
                Some(Err(e)) => rsx! { Alert { tone: Tone::Error, {tr!("settings-server-log-error", error = e.to_string())} } },
                Some(Ok(entries)) if entries.is_empty() => rsx! { Text { tone: TextTone::Muted, {tr("settings-server-log-empty")} } },
                Some(Ok(entries)) => rsx! {
                    Text { tone: TextTone::Small, {tr("settings-server-log-retention")} }
                    ItemList {
                        items: entries.iter().map(|e| {
                            let (icon, title) = describe_audit(e);
                            let at = e.at.trim_start_matches("d'").trim_end_matches('\'').replace('T', " ");
                            ListEntry {
                                icon,
                                title,
                                subtitle: format!("@{} · {} UTC", e.actor.clone().unwrap_or_else(|| tr("settings-server-actor")), at.get(..16).unwrap_or(&at)),
                                meta: String::new(),
                            }
                        }).collect(),
                    }
                    if entries.len() as u32 >= shown() {
                        Cluster { gap: Gap::Sm,
                            ActionButton { action: Action::View, variant: ButtonVariant::Ghost, label: tr("settings-show-more"), onclick: move |_| shown += PAGE }
                        }
                    }
                },
            }
        }
    }
}

/// Lines of the server log per page.
const PAGE: u32 = 50;

/// The part of the congregation's details a dialog edits (one per card).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditPart {
    /// Name, number, language and time zone.
    Details,
    /// Days and times of the meetings.
    Meetings,
}

/// The congregation's details (name, number, language, time zone) or its meeting times. Saved
/// like all its data (encrypted); a Cloud congregation's name is also renamed for this account.
#[component]
fn EditDetailsDialog(part: EditPart, onclose: EventHandler<()>) -> Element {
    let meetings = part == EditPart::Meetings;
    let mut state = use_app_state();
    let toaster = use_toaster();
    let c = state.active_congregation();
    let start = c.clone();
    let mut name = use_signal(|| start.as_ref().map(|c| c.name.clone()).unwrap_or_default());
    let mut number = use_signal(|| start.as_ref().map(|c| c.number.clone()).unwrap_or_default());
    let mut language = use_signal(|| start.as_ref().map(|c| c.language.clone()).unwrap_or_else(|| "en".into()));
    let mut tz = use_signal(|| start.as_ref().map(|c| c.time_zone.clone()).unwrap_or_else(|| "UTC".into()));
    let mut mid_day = use_signal(|| start.as_ref().map(|c| c.midweek.day.clone()).unwrap_or_else(|| "Thursday".into()));
    let mut mid_time = use_signal(|| start.as_ref().map(|c| c.midweek.time.clone()).unwrap_or_else(|| "19:00".into()));
    let mut wk_day = use_signal(|| start.as_ref().map(|c| c.weekend.day.clone()).unwrap_or_else(|| "Sunday".into()));
    let mut wk_time = use_signal(|| start.as_ref().map(|c| c.weekend.time.clone()).unwrap_or_else(|| "10:00".into()));
    let mut submitted = use_signal(|| false);
    let s = submitted();
    let name_err = (s && !meetings && name().trim().is_empty()).then(|| tr("settings-name-required"));
    let time_ok = |t: &str| t.len() == 5 && t.as_bytes()[2] == b':' && t[..2].parse::<u8>().is_ok_and(|h| h < 24) && t[3..].parse::<u8>().is_ok_and(|m| m < 60);
    let mid_err = (s && meetings && !time_ok(&mid_time())).then(|| tr!("settings-time-invalid", example = "19:00"));
    let wk_err = (s && meetings && !time_ok(&wk_time())).then(|| tr!("settings-time-invalid", example = "10:00"));
    // A time zone not in the list (set elsewhere) is kept as a choice.
    let mut zones = super::wizard::time_zones();
    if !zones.iter().any(|o| o.value == tz()) {
        zones.insert(0, SelectOption::new(tz(), crate::time_zones::label(&tz())));
    }
    let save = move |_| {
        submitted.set(true);
        let ok = if meetings { time_ok(&mid_time()) && time_ok(&wk_time()) } else { !name().trim().is_empty() };
        if !ok {
            return;
        }
        if meetings {
            // Cleaning "after the meetings" follows the new days.
            let days = (crate::midweek::weekday_offset(&mid_day()) as u8, crate::midweek::weekday_offset(&wk_day()) as u8);
            state.update_directory(|d| d.cleaning.meeting_days = Some(days));
        }
        state.update_details(|c| {
            if meetings {
                c.midweek = crate::state::MeetingSlot { day: mid_day(), time: mid_time() };
                c.weekend = crate::state::MeetingSlot { day: wk_day(), time: wk_time() };
            } else {
                c.name = name().trim().to_string();
                c.number = number().trim().to_string();
                c.language = language();
                c.time_zone = tz();
            }
        });
        toaster.success(tr(if meetings { "settings-meeting-times-saved" } else { "settings-details-saved" }));
        onclose.call(());
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr(if meetings { "settings-meeting-times" } else { "settings-congregation-details" }),
            description: tr("settings-details-dialog-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, onclick: save }
            },
            if meetings {
                Grid { cols: 2,
                    Field { label: tr("common-midweek-meeting"), required: true,
                        Select { value: mid_day(), options: super::wizard::weekdays(), onchange: move |v| mid_day.set(v) }
                    }
                    Field { label: tr("common-time"), required: true, error: mid_err.clone(),
                        TextInput { value: mid_time(), oninput: move |v| mid_time.set(v), kind: InputKind::Time, icon: Icon::Clock, invalid: mid_err.is_some() }
                    }
                    Field { label: tr("common-weekend-meeting"), required: true,
                        Select { value: wk_day(), options: super::wizard::weekend_days(), onchange: move |v| wk_day.set(v) }
                    }
                    Field { label: tr("common-time"), required: true, error: wk_err.clone(),
                        TextInput { value: wk_time(), oninput: move |v| wk_time.set(v), kind: InputKind::Time, icon: Icon::Clock, invalid: wk_err.is_some() }
                    }
                }
            } else {
                Stack {
                Field { label: tr("settings-congregation-name"), required: true, error: name_err.clone(),
                    TextInput { value: name(), oninput: move |v| name.set(v), invalid: name_err.is_some() }
                }
                Field { label: tr("settings-congregation-number"), help: tr("settings-congregation-number-help"),
                    TextInput { value: number(), oninput: move |v| number.set(v), kind: InputKind::Digits }
                }
                Grid { cols: 2,
                    Field { label: tr("settings-meeting-language"), required: true, help: tr("settings-meeting-language-help"),
                        Select { value: language(), options: super::wizard::languages(), onchange: move |v| language.set(v) }
                    }
                    Field { label: tr("settings-time-zone"), required: true,
                        Select { value: tz(), options: zones, onchange: move |v| tz.set(v) }
                    }
                }
                }
            }
        }
    }
}

/// Export, import, and where the congregation lives (D-51). For those who may manage its data:
/// the user of a Local congregation, the owner and full-access members of a Cloud one.
#[component]
fn DataCard() -> Element {
    let state = use_app_state();
    let toaster = use_toaster();
    let mut exporting = use_signal(|| false);
    let mut importing = use_signal(|| false);
    let mut moving = use_signal(|| false);
    // Only the owner moves a Cloud congregation to a device (it ends everyone else's access).
    let owner = use_resource(move || async move { state.owns_cloud_congregation().await });
    let Some(c) = state.active_congregation() else { return rsx! {} };
    let cloud = matches!(c.mode, StorageMode::Cloud { .. });
    let can_move = c.stored && if cloud { owner().unwrap_or(false) } else { crate::cloud::available() };
    let help = tr!("settings-data-help", congregation = c.name.as_str());
    rsx! {
        Card { title: tr("settings-data-title"), icon: Icon::Download,
            Text { tone: TextTone::Muted, "{help}" }
            Cluster { gap: Gap::Sm,
                ActionButton { action: Action::CreateBackup, label: tr("settings-export"), variant: ButtonVariant::Secondary, onclick: move |_| exporting.set(true) }
                ActionButton { action: Action::RestoreBackup, label: tr("settings-import"), variant: ButtonVariant::Ghost, onclick: move |_| importing.set(true) }
            }
            if c.stored {
                Divider {}
                Text { tone: TextTone::Muted,
                    {tr(if cloud { "settings-stored-cloud" } else { "settings-stored-device" })}
                }
                if can_move {
                    Cluster { gap: Gap::Sm,
                        ActionButton {
                            action: if cloud { Action::MoveToDevice } else { Action::MoveToCloud },
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| moving.set(true),
                        }
                    }
                } else if cloud {
                    Text { tone: TextTone::Small, {tr("settings-move-owner-only")} }
                }
            }
        }
        if exporting() {
            ExportDialog { onclose: move |_| exporting.set(false) }
        }
        if importing() {
            RestoreBackupDialog {
                onclose: move |_| importing.set(false),
                ondone: move |people: usize| {
                    importing.set(false);
                    toaster.success(tr!("settings-imported", count = people));
                },
            }
        }
        if moving() {
            MoveDialog { to_cloud: !cloud, onclose: move |_| moving.set(false) }
        }
    }
}

/// The congregation password, and deleting the congregation (administrators with its root key).
#[component]
fn CongregationSecurityCard() -> Element {
    let mut changing = use_signal(|| false);
    let mut deleting = use_signal(|| false);
    let state = use_app_state();
    let cloud = state.active_congregation().is_some_and(|c| matches!(c.mode, StorageMode::Cloud { .. }));
    rsx! {
        Card { title: tr("settings-congregation-security"), icon: Icon::Shield,
            Text { tone: TextTone::Muted, {tr(if cloud { "settings-congregation-security-help-cloud" } else { "settings-congregation-security-help" })} }
            Cluster { gap: Gap::Sm,
                ActionButton { action: Action::Edit, variant: ButtonVariant::Secondary, label: tr("settings-change-password"), onclick: move |_| changing.set(true) }
                ActionButton { action: Action::Delete, variant: ButtonVariant::Ghost, label: tr("settings-delete-congregation"), onclick: move |_| deleting.set(true) }
            }
        }
        if changing() {
            ChangePasswordDialog { onclose: move |_| changing.set(false) }
        }
        if deleting() {
            DeleteCongregationDialog { onclose: move |_| deleting.set(false) }
        }
    }
}

#[component]
fn ChangePasswordDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let mut current = use_signal(String::new);
    let mut new = use_signal(String::new);
    let mut repeat = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let name = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let score = crate::password::strength(&new(), &[name.as_str()]);
    let save = move |_| {
        if score < 3 {
            error.set(Some(tr("account-password-too-weak")));
            return;
        }
        if repeat() != new() {
            error.set(Some(tr("account-passwords-differ")));
            return;
        }
        busy.set(true);
        spawn(async move {
            // Let the spinner appear before the (deliberately slow) key derivation.
            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
            let r = state.change_congregation_password(&current(), &new()).await;
            busy.set(false);
            match r {
                Ok(()) => {
                    toaster.success(tr("settings-password-changed"));
                    onclose.call(());
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("settings-change-password"),
            description: tr("settings-change-password-help"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Save, loading: busy(), disabled: busy(), onclick: save }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr("settings-current-password"), required: true,
                    PasswordInput { value: current(), oninput: move |v| { current.set(v); error.set(None); }, autocomplete: "current-password" }
                }
                Field { label: tr("settings-new-password"), required: true, help: tr("settings-new-password-help"),
                    PasswordInput { value: new(), oninput: move |v| { new.set(v); error.set(None); }, autocomplete: "new-password", strength: Some(score) }
                }
                Field { label: tr("account-repeat-password"), required: true,
                    PasswordInput { value: repeat(), oninput: move |v| { repeat.set(v); error.set(None); }, autocomplete: "new-password" }
                }
            }
        }
    }
}

#[component]
fn DeleteCongregationDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let nav = navigator();
    let mut typed = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let c = state.active_congregation();
    let name = c.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    let cloud = c.as_ref().is_some_and(|c| matches!(c.mode, StorageMode::Cloud { .. }));
    let matches = typed().trim() == name.trim() && !password().is_empty();
    let delete = move |_| {
        if !matches {
            return;
        }
        busy.set(true);
        spawn(async move {
            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
            let r = state.delete_congregation(&password()).await;
            busy.set(false);
            match r {
                Ok(()) => {
                    toaster.success(tr("settings-congregation-deleted"));
                    nav.replace(crate::Route::Unlock {});
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr!("settings-delete-congregation-title", congregation = name.clone()),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::Delete, loading: busy(), disabled: !matches || busy(), onclick: delete }
            },
            Stack {
                Alert { tone: Tone::Error, {tr(if cloud { "settings-delete-congregation-cloud" } else { "settings-delete-congregation-local" })} }
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Field { label: tr!("settings-delete-type-name", congregation = name.clone()), required: true,
                    TextInput { value: typed(), oninput: move |v| { typed.set(v); error.set(None); } }
                }
                Field { label: tr("settings-current-password"), required: true,
                    PasswordInput { value: password(), oninput: move |v| { password.set(v); error.set(None); }, autocomplete: "current-password" }
                }
            }
        }
    }
}

/// Exports the open congregation: always encrypted, with a generated passphrase (default) or a
/// strong password of your own. Not the congregation password: the file may be handed on.
#[component]
fn ExportDialog(onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let mut own = use_signal(|| "generated".to_string());
    let mut generated = use_signal(crate::password::generate);
    let mut saved = use_signal(|| false);
    let mut custom = use_signal(String::new);
    let mut custom2 = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let name = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mine = own() == "own";
    let score = crate::password::strength(&custom(), &[name.as_str()]);
    let ready = if mine { score >= 3 && custom2() == custom() } else { saved() && !generated().is_empty() };
    let export = move |_| {
        if !ready {
            error.set(Some(tr(if mine { "settings-export-strong-password" } else { "settings-export-confirm-written" })));
            return;
        }
        let password = if mine { custom() } else { generated() };
        busy.set(true);
        spawn(async move {
            // Let the spinner appear before the (deliberately slow) key derivation.
            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
            let Some(backup) = state.backup() else {
                busy.set(false);
                return;
            };
            match crate::backup::seal(&backup, &password, theo_crypto::KdfParams::DEFAULT) {
                Ok(bytes) => {
                    let file = format!("{}-{}.{}", crate::people::fold(&backup.details.name).replace(' ', "-"), &backup.created[..10], crate::backup::EXTENSION);
                    match crate::platform::save_file(&file, "application/octet-stream", &bytes) {
                        Ok(msg) => {
                            state.log(&tr("settings-log-exported"));
                            state.note_backup();
                            toaster.success(msg);
                            onclose.call(());
                        }
                        Err(msg) => error.set(Some(msg)),
                    }
                }
                Err(msg) => error.set(Some(msg)),
            }
            busy.set(false);
        });
    };
    let choices = vec![
        Segment { value: "generated".into(), label: tr("settings-password-generated"), icon: Some(Icon::Magic) },
        Segment { value: "own".into(), label: tr("settings-password-own"), icon: Some(Icon::Key) },
    ];
    let title = tr!("settings-export-title", congregation = name.as_str());
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr("settings-export-description"),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::CreateBackup, label: tr("settings-export"), loading: busy(), onclick: export }
            },
            Stack {
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                Segmented { value: own(), options: choices, onchange: move |v| { own.set(v); error.set(None); } }
                if mine {
                    Field { label: tr("settings-file-password"), required: true,
                        PasswordInput { value: custom(), oninput: move |v| { custom.set(v); error.set(None); }, autocomplete: "new-password", strength: Some(score) }
                    }
                    Field { label: tr("settings-repeat-the-password"), required: true,
                        PasswordInput { value: custom2(), oninput: move |v| { custom2.set(v); error.set(None); }, autocomplete: "new-password" }
                    }
                } else {
                    Field { label: tr("settings-file-password"),
                        Code { "{generated}" }
                    }
                    Cluster { gap: Gap::Sm,
                        super::CopyButton { text: generated() }
                        ActionButton { action: Action::Regenerate, variant: ButtonVariant::Secondary, onclick: move |_| { generated.set(crate::password::generate()); saved.set(false); } }
                    }
                    Switch { checked: saved(), onchange: move |v| { saved.set(v); error.set(None); }, label: tr("settings-password-written"), description: tr("settings-password-written-help") }
                }
                Text { tone: TextTone::Small, {tr("settings-export-password-note")} }
            }
        }
    }
}

/// Moves the open congregation between this device and the Cloud (D-51): explains what happens,
/// asks for the account to move it to, and for a Cloud congregation that everybody else loses
/// access.
#[component]
fn MoveDialog(to_cloud: bool, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let mut mode = use_signal(|| "existing".to_string());
    let mut display = use_signal(String::new);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut agreed = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let name = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let new = mode() == "new";
    let score = crate::password::strength(&password(), &[username().trim(), display().trim()]);
    // To this device: no account, only the agreement that everybody else loses access.
    let ready = if to_cloud {
        username().trim().len() >= 3 && !password().is_empty() && (!new || (!display().trim().is_empty() && score >= 3 && confirm() == password()))
    } else {
        agreed()
    };
    let start = move |_| {
        if !ready {
            error.set(Some(if !to_cloud { tr("settings-understand-loss") } else { tr(if new { "settings-move-fill-new" } else { "settings-move-fill-existing" }) }));
            return;
        }
        busy.set(true);
        error.set(None);
        spawn(async move {
            // Let the spinner appear before the (deliberately slow) key derivation.
            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
            let new_name = new.then(|| display.read().trim().to_string());
            let result = if to_cloud {
                state.move_to_cloud(&username(), &password(), new_name.as_deref()).await
            } else {
                state.move_to_device().await
            };
            busy.set(false);
            match result {
                Ok(()) => {
                    toaster.success(tr(if to_cloud { "settings-moved-to-cloud" } else { "settings-moved-to-device" }));
                    onclose.call(());
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };
    let accounts = vec![
        Segment { value: "existing".into(), label: tr(if to_cloud { "settings-account-cloud-existing" } else { "settings-account-device-existing" }), icon: Some(Icon::User) },
        Segment { value: "new".into(), label: tr("settings-account-new"), icon: Some(Icon::SignUp) },
    ];
    let title = tr!(if to_cloud { "settings-move-to-cloud-title" } else { "settings-move-to-device-title" }, congregation = name.as_str());
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title,
            description: tr(if to_cloud { "settings-move-to-cloud-description" } else { "settings-move-to-device-description" }),
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton {
                    action: if to_cloud { Action::MoveToCloud } else { Action::MoveToDevice },
                    label: tr("settings-move"),
                    variant: if to_cloud { ButtonVariant::Primary } else { ButtonVariant::Destructive },
                    loading: busy(),
                    onclick: start,
                }
            },
            Stack {
                if to_cloud {
                    Alert { tone: Tone::Info, title: tr("settings-what-happens"),
                        {tr("settings-move-to-cloud-steps")}
                    }
                } else {
                    Alert { tone: Tone::Error, title: tr("settings-everybody-loses-access"),
                        {tr("settings-move-to-device-warning")}
                    }
                }
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if to_cloud {
                Segmented { value: mode(), options: accounts, onchange: move |v| { mode.set(v); error.set(None); } }
                if new {
                    Field { label: tr("settings-your-name"), required: true,
                        TextInput { value: display(), oninput: move |v| display.set(v), autocomplete: "name" }
                    }
                }
                Field { label: tr("settings-username"), required: true, help: if to_cloud && new { tr("settings-username-help") } else { String::new() },
                    TextInput { value: username(), oninput: move |v| { username.set(v); error.set(None); }, autocomplete: "username", icon: Icon::User }
                }
                Field { label: tr(if to_cloud { "settings-cloud-password" } else { "settings-password" }), required: true,
                    PasswordInput {
                        value: password(),
                        oninput: move |v| { password.set(v); error.set(None); },
                        autocomplete: if new { "new-password" } else { "current-password" },
                        strength: if new { Some(score) } else { None },
                    }
                }
                if new {
                    Field { label: tr("settings-repeat-password"), required: true,
                        PasswordInput { value: confirm(), oninput: move |v| confirm.set(v), autocomplete: "new-password" }
                    }
                }
                }
                if !to_cloud {
                    Switch { checked: agreed(), onchange: move |v| agreed.set(v), label: tr("settings-understand-loss"), description: tr("settings-understand-loss-help") }
                }
            }
        }
    }
}

#[component]
fn RestoreBackupDialog(onclose: EventHandler<()>, ondone: EventHandler<usize>) -> Element {
    let mut state = use_app_state();
    let name = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut file = use_signal(|| None::<(String, Vec<u8>)>);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let restore = move |_| {
        let Some((_, bytes)) = file() else {
            error.set(Some(tr("settings-choose-backup")));
            return;
        };
        busy.set(true);
        spawn(async move {
            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
            match crate::backup::open(&bytes, &password()) {
                Ok(backup) => {
                    let people = backup.directory.people.len();
                    state.restore(backup);
                    ondone.call(people);
                }
                Err(msg) => error.set(Some(msg)),
            }
            busy.set(false);
        });
    };
    let chosen = file().map(|(n, b)| tr!("settings-file-size", name = n, size = b.len().div_ceil(1024))).unwrap_or_else(|| tr("settings-no-file"));
    let description = tr!("settings-import-description", extension = format!(".{}", crate::backup::EXTENSION));
    let warning = tr!("settings-import-warning-title", congregation = name.as_str());
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: tr("settings-import"),
            description,
            actions: rsx! {
                ActionButton { action: Action::Cancel, onclick: move |_| onclose.call(()) }
                ActionButton { action: Action::RestoreBackup, variant: ButtonVariant::Destructive, label: tr("settings-import-replace"), loading: busy(), onclick: restore }
            },
            Stack {
                Alert { tone: Tone::Warning, title: warning,
                    {tr("settings-import-warning")}
                }
                Field { label: tr("settings-export-file"), required: true,
                    Cluster { gap: Gap::Sm,
                        FileButton { label: tr("settings-choose-file"), icon: Icon::Upload, accept: ".{crate::backup::EXTENSION}", on_file: move |f| { file.set(Some(f)); error.set(None); } }
                        Text { tone: TextTone::Small, "{chosen}" }
                    }
                }
                Field { label: tr("settings-file-password"), required: true, error: error(),
                    PasswordInput { value: password(), autocomplete: "current-password", invalid: error().is_some(), oninput: move |v| { password.set(v); error.set(None); } }
                }
            }
        }
    }
}

/// *Reminders*: when to be reminded of my assignments, on this device (`crate::reminders`).
#[component]
fn RemindersCard() -> Element {
    let state = use_app_state();
    let mut chosen = use_signal(|| crate::reminders::chosen(&state));
    rsx! {
        Card { title: tr("settings-reminders"), icon: Icon::Bell,
            Stack { gap: Gap::Sm,
                Text { tone: TextTone::Muted, {tr("settings-reminders-help")} }
                for r in crate::reminders::Reminder::ALL {
                    Checkbox {
                        key: "{r.value()}",
                        checked: chosen().contains(&r),
                        label: r.label(),
                        onchange: move |on: bool| {
                            let mut list = chosen();
                            list.retain(|x| *x != r);
                            if on {
                                list.push(r);
                            }
                            // In the usual order, whatever the order of the clicks.
                            list.sort_by_key(|x| crate::reminders::Reminder::ALL.iter().position(|y| y == x));
                            crate::reminders::set_chosen(&state, &list);
                            chosen.set(list);
                        },
                    }
                }
                Text { tone: TextTone::Small, {tr("settings-reminders-where")} }
            }
        }
    }
}

/// `/app/me`: the user's profile and settings.
#[component]
pub fn Me() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let toaster = use_toaster();
    let account = state.account();
    let congregation = state.active_congregation();
    let name = account.as_ref().map(|a| a.display_name.clone()).unwrap_or_default();
    let username = account.as_ref().map(|a| a.username.clone()).unwrap_or_default();
    let overrides = account.as_ref().map(|a| a.overrides.clone()).unwrap_or_default();
    let defaults = congregation.as_ref().map(|c| c.defaults.clone()).unwrap_or_default();
    let effective = state.preferences();
    let example = tr!("settings-example", example = preview(&effective));

    rsx! {
        Page { title: name.clone(), subtitle: if state.on_device() { tr("account-location-device") } else { format!("@{username}") },
            actions: rsx! {
                ActionButton { action: Action::Lock, onclick: move |_| { state.lock(); navigator.replace(Route::Unlock {}); } }
                ActionButton { action: Action::SignOut, onclick: move |_| { state.sign_out(); navigator.replace(Route::Landing {}); } }
            },
            Card { title: tr("settings-preferences"), icon: Icon::Language,
                Stack {
                    Text { tone: TextTone::Muted, {tr("settings-preferences-help")} }
                    PreferenceFields {
                        values: overrides,
                        inherit_from: defaults,
                        on_change: move |(k, v): (String, String)| state.update_overrides(|o| apply_override(o, &k, &v)),
                    }
                    Text { tone: TextTone::Small, "{example}" }
                }
            }
            Grid { cols: 2,
                Card { title: tr("settings-appearance"), icon: Icon::Light,
                    if let Some(sync) = state.layout_sync() {
                        Switch {
                            checked: sync,
                            label: tr("settings-same-layout"),
                            description: tr("settings-same-layout-help"),
                            onchange: move |on| state.set_layout_sync(on),
                        }
                    }
                    Field { label: tr("settings-theme"),
                        Segmented {
                            value: (state.theme)().as_str(),
                            options: vec![
                                Segment { value: "light".into(), label: tr("settings-theme-light"), icon: Some(Icon::Light) },
                                Segment { value: "dark".into(), label: tr("settings-theme-dark"), icon: Some(Icon::Dark) },
                                Segment { value: "system".into(), label: tr("settings-theme-system"), icon: Some(Icon::System) },
                            ],
                            onchange: move |v: String| state.set_look(Theme::parse(&v), &(state.light_theme)(), &(state.dark_theme)()),
                        }
                    }
                    {
                        let theme_options = |ours: &str, list: &[&str]| -> Vec<SelectOption> {
                            std::iter::once(ours).chain(list.iter().copied()).map(|t| SelectOption::new(t, theo_ui::theme_label(t))).collect()
                        };
                        rsx! {
                            Grid { cols: 2,
                                Field { label: tr("settings-light-theme"),
                                    Cluster { gap: Gap::Sm,
                                        Grow {
                                            Select {
                                                value: (state.light_theme)(),
                                                options: theme_options(theo_ui::THEO_LIGHT, &theo_ui::LIGHT_THEMES),
                                                onchange: move |v: String| state.set_look((state.theme)(), &v, &(state.dark_theme)()),
                                            }
                                        }
                                        ThemeSwatch { theme: (state.light_theme)() }
                                    }
                                }
                                Field { label: tr("settings-dark-theme"),
                                    Cluster { gap: Gap::Sm,
                                        Grow {
                                            Select {
                                                value: (state.dark_theme)(),
                                                options: theme_options(theo_ui::THEO_DARK, &theo_ui::DARK_THEMES),
                                                onchange: move |v: String| state.set_look((state.theme)(), &(state.light_theme)(), &v),
                                            }
                                        }
                                        ThemeSwatch { theme: (state.dark_theme)() }
                                    }
                                }
                            }
                        }
                    }
                }
                RemindersCard {}
                Card { title: tr("settings-security"), icon: Icon::Shield,
                    Stack {
                        if let (Some(label), Some(c)) = (biometric_label().filter(|_| congregation.as_ref().is_some_and(|c| state.passkey_available(&c.id))), congregation.clone()) {
                            Switch {
                                checked: state.has_passkey(&c.id),
                                onchange: move |v| {
                                    let id = c.id.clone();
                                    if v {
                                        // The browser asks for the fingerprint, face or PIN and makes a passkey.
                                        spawn(async move {
                                            match state.enable_passkey(&id).await {
                                                Ok(()) => toaster.success(tr("settings-passkey-on")),
                                                Err(e) => toaster.error(tr!("settings-passkey-failed", error = e.to_string())),
                                            }
                                        });
                                    } else {
                                        state.disable_passkey(&id);
                                        toaster.success(tr("settings-passkey-off"));
                                    }
                                },
                                label: tr!("settings-unlock-with", congregation = c.name.as_str(), method = label),
                                description: tr("settings-unlock-with-help"),
                            }
                        } else if congregation.as_ref().is_some_and(|c| matches!(c.mode, StorageMode::Cloud { .. })) {
                            Text { tone: TextTone::Muted, {tr("settings-cloud-no-passkey")} }
                        } else {
                            Text { tone: TextTone::Muted, {tr("settings-passkey-unavailable")} }
                        }
                        StayUnlockedField {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    let navigator = navigator();
    let path = segments.join("/");
    rsx! {
        AuthLayout { title: tr("settings-not-found-title"), subtitle: tr!("settings-not-found-subtitle", path = path),
            EmptyState {
                icon: Icon::Map,
                title: tr("settings-not-found-empty"),
                action: rsx! { ActionButton { action: Action::Back, label: tr("settings-go-home"), onclick: move |_| { navigator.replace(Route::Landing {}); } } },
            }
        }
    }
}

/// *Stay unlocked* (this device): how long the congregation stays open after the app is closed or
/// reloaded, or lock at once.
#[component]
fn StayUnlockedField() -> Element {
    let state = use_app_state();
    let toaster = use_toaster();
    let mut minutes = use_signal(crate::state::stay_unlocked_minutes);
    let options: Vec<SelectOption> = crate::state::STAY_UNLOCKED.iter().map(|m| SelectOption::new(m.to_string(), stay_unlocked_label(*m))).collect();
    rsx! {
        Field {
            label: tr("settings-stay-unlocked"),
            help: tr("settings-stay-unlocked-help"),
            Select {
                value: minutes().to_string(),
                options,
                onchange: move |v: String| {
                    let m = v.parse().unwrap_or(0);
                    minutes.set(m);
                    state.set_stay_unlocked(m);
                    toaster.success(tr(if m == 0 { "settings-stay-locks" } else { "settings-stay-saved" }));
                },
            }
        }
    }
}

/// A *Stay unlocked* choice in words: lock at once, minutes or hours.
fn stay_unlocked_label(minutes: u32) -> String {
    match minutes {
        0 => tr("settings-stay-lock-on-close"),
        m if m % 60 == 0 => tr!("common-hours-count", count = m / 60),
        m => tr!("common-minutes-count", count = m),
    }
}
