//! `/app/me/absences`: everyone adds and deletes their own absences (D-96), so planners do not
//! assign them while they are away. Absences the congregation added for them (or an event) show
//! too, read-only.

use crate::absences::{Absence, When};
use crate::people::{self, parse_date};
use crate::prefs::Preferences;
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

pub(super) fn show(prefs: &Preferences, iso: &str) -> String {
    parse_date(iso).map(|d| prefs.format_date(d)).unwrap_or_else(|| iso.to_string())
}

pub(super) fn when_tag(a: &Absence, today: &str) -> Tag {
    match a.when(today) {
        When::Now => Tag::new(tr("people-when-away-now"), Tone::Warning).with_icon(Icon::Absence),
        When::Upcoming => Tag::new(tr("people-when-upcoming"), Tone::Info).with_icon(Icon::Calendar),
        When::Past => Tag::new(tr("people-when-past"), Tone::Neutral),
    }
}

/// `/app/me/absences`
#[component]
pub fn MyAbsencesPage() -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let mut editing = use_signal(|| None::<Option<u32>>);
    let mut past = use_signal(|| false);
    let back = (tr("common-home"), EventHandler::new(move |_| { navigator.push(Route::Dashboard {}); }));
    let Some(me) = state.me() else {
        return rsx! {
            Page { title: tr("people-my-absences"), back,
                EmptyState { icon: Icon::Absence, title: tr("reports-not-linked-title"), description: tr("reports-not-linked-description") }
            }
        };
    };
    let dir = state.directory();
    let today = people::today_iso();
    let my_name = dir.person(me).map(|p| p.display_name(&prefs)).unwrap_or_default();
    let all = dir.my_absences(me);
    let n_past = all.iter().filter(|(_, a)| a.when(&today) == When::Past).count();
    let shown: Vec<(bool, Absence)> = all
        .into_iter()
        .filter(|(_, a)| (a.when(&today) == When::Past) == past())
        .map(|(own, a)| (own, a.clone()))
        .collect();
    rsx! {
        Page {
            title: tr("people-my-absences"),
            subtitle: tr("people-my-absences-subtitle"),
            back,
            actions: rsx! {
                ActionButton { action: Action::Add, label: tr("people-absence-add"), onclick: move |_| editing.set(Some(None)) }
            },
            if n_past > 0 {
                StickyBar {
                    Segmented {
                        value: (if past() { "past" } else { "upcoming" }).to_string(),
                        options: vec![
                            Segment { value: "upcoming".into(), label: tr("people-when-upcoming"), icon: Some(Icon::Calendar) },
                            Segment { value: "past".into(), label: tr!("reports-past-count", count = n_past), icon: Some(Icon::History) },
                        ],
                        onchange: move |v: String| past.set(v == "past"),
                    }
                }
            }
            if shown.is_empty() {
                EmptyState {
                    icon: Icon::Absence,
                    title: tr("people-my-absences-none"),
                    description: tr("people-my-absences-none-help"),
                    action: rsx! { ActionButton { action: Action::Add, label: tr("people-absence-add"), onclick: move |_| editing.set(Some(None)) } },
                }
            } else {
                Grid { cols: 3, gap: Gap::Sm,
                    for (own, a) in shown.iter() {
                        {
                            let (own, id) = (*own, a.id);
                            let mut tags = vec![when_tag(a, &today), Tag::new(tr!("common-days-count", count = days(a)), Tone::Neutral)];
                            if !own {
                                tags.push(Tag::new(tr("people-absence-by-congregation"), Tone::Neutral).with_icon(Icon::Congregation));
                            }
                            if a.witnessing_only {
                                tags.push(Tag::new(tr("people-absence-witnessing-tag"), Tone::Info).with_icon(Icon::PublicWitnessing));
                            }
                            rsx! {
                                RecordCard {
                                    key: "{own}-{id}",
                                    title: format!("{} – {}", show(&prefs, &a.from), show(&prefs, &a.to)),
                                    avatar: my_name.clone(),
                                    subtitle: a.notes.clone(),
                                    tags,
                                    onclick: move |_| if own { editing.set(Some(Some(id))) },
                                }
                            }
                        }
                    }
                }
                if shown.iter().any(|(own, _)| !own) {
                    Text { tone: TextTone::Small, {tr("people-my-absences-others-help")} }
                }
            }
        }
        if let Some(id) = editing() {
            OwnAbsenceDialog { key: "{id:?}", person: me, id, onclose: move |_| editing.set(None) }
        }
    }
}

fn days(a: &Absence) -> i64 {
    parse_date(&a.to).zip(parse_date(&a.from)).map(|(t, f)| crate::prefs::days_from_ymd(t) - crate::prefs::days_from_ymd(f) + 1).unwrap_or(1)
}

/// Adds or changes one of the person's own absences.
#[component]
fn OwnAbsenceDialog(person: u32, id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.own_absences.iter().find(|a| a.id == i && a.person == Some(person)).cloned());
    let today = people::today_iso();
    let mut from = use_signal(|| existing.as_ref().map(|a| a.from.clone()).unwrap_or_else(|| today.clone()));
    let mut to = use_signal(|| existing.as_ref().map(|a| a.to.clone()).unwrap_or_else(|| today.clone()));
    let mut notes = use_signal(|| existing.as_ref().and_then(|a| a.notes.clone()).unwrap_or_default());
    let mut witnessing_only = use_signal(|| existing.as_ref().is_some_and(|a| a.witnessing_only));
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm = use_signal(|| false);
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let save = move |_| {
        let (f, t, n, w) = (from(), to(), notes(), Some(witnessing_only()));
        match state.update_directory(|d| d.save_own_absence_kind(person, id, &f, &t, &n, w)) {
            Ok(_) => {
                toaster.success(tr!("people-absence-saved", count = 1));
                onclose.call(());
            }
            Err(e) => errors.set(e),
        }
    };
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("people-absence") } else { tr("people-absence-add") },
            description: tr("people-my-absence-dialog-help"),
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                }
            },
            Stack {
                Grid { cols: 2,
                    Field { label: tr("people-first-day"), required: true, error: err("from"),
                        TextInput { kind: InputKind::Date, value: from(), oninput: move |v| from.set(v) }
                    }
                    Field { label: tr("people-last-day"), required: true, error: err("to"),
                        TextInput { kind: InputKind::Date, value: to(), oninput: move |v| to.set(v) }
                    }
                }
                Field { label: tr("common-notes"), help: tr("people-absence-notes-help"),
                    TextArea { value: notes(), rows: 3, oninput: move |v| notes.set(v) }
                }
                Switch {
                    checked: witnessing_only(),
                    onchange: move |v| witnessing_only.set(v),
                    label: tr("people-absence-witnessing-only"),
                    description: tr("people-absence-witnessing-only-help"),
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("people-absence-delete-title"),
            message: tr("people-absence-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id {
                    state.update_directory(|d| d.delete_own_absence(person, i));
                }
                toaster.success(tr!("people-absences-deleted", count = 1));
                onclose.call(());
            },
        }
    }
}
