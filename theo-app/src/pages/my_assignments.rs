//! `/app/me/assignments`: everything assigned to me, as a timeline (from the home widget).
//! Rules: `docs/model/m15-field-service-meetings.md`, "Notices and My assignments".

use crate::assignments::AssignmentStyle as _;
use crate::assignments::{Assignment, NoticeKind};
use crate::people::parse_date;
use crate::reports::month_label;
use crate::service_meetings::{weekday_of, WEEKDAYS};
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

fn notice_tag(k: NoticeKind) -> Tag {
    let tag = Tag::new(k.label(), match k {
        NoticeKind::New => Tone::Info,
        NoticeKind::Changed => Tone::Warning,
        NoticeKind::Cancelled => Tone::Error,
    });
    tag.with_icon(match k {
        NoticeKind::New => Icon::Sparkles,
        NoticeKind::Changed => Icon::Edit,
        NoticeKind::Cancelled => Icon::Close,
    })
}

/// `/app/me/assignments`
#[component]
pub fn MyAssignmentsPage() -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let prefs = state.preferences();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let mut tab = use_signal(|| "upcoming".to_string());
    let back = (tr("common-home"), EventHandler::new(move |_| { navigator.push(Route::Dashboard {}); }));
    let Some(me) = state.me() else {
        return rsx! {
            Page { title: tr("common-my-assignments"), back,
                EmptyState { icon: Icon::Assignment, title: tr("reports-not-linked-title"), description: tr("reports-not-linked-description") }
            }
        };
    };
    let dir = state.directory();
    let today = crate::people::today_iso();
    let notices = dir.my_notices(me);
    let all = dir.all_my_assignments(me);
    let (upcoming, mut past): (Vec<Assignment>, Vec<Assignment>) = all.into_iter().partition(|a| a.date.as_str() >= today.as_str());
    past.reverse();
    let (n_up, n_past) = (upcoming.len(), past.len());
    let showing_past = tab() == "past";
    let list = if showing_past { past } else { upcoming };
    let when = |a: &Assignment| {
        let time = a.time.as_ref().map(|t| prefs.format_hhmm(t));
        [time, Some(a.detail.clone())].into_iter().flatten().collect::<Vec<_>>().join(" · ")
    };
    let items: Vec<TimelineItem> = list
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let (y, m, d) = parse_date(&a.date).unwrap_or((0, 0, 0));
            // `weekday_of` counts from Sunday (as `WEEKDAYS`); the short names count from Monday.
            let weekday = weekday_of(&a.date).filter(|w| (*w as usize) < WEEKDAYS.len()).map(|w| theo_i18n::weekday_short((w as usize + 6) % 7)).unwrap_or_default();
            TimelineItem {
                id: format!("{}-{}", a.record, a.date),
                group: month_label((y, m)),
                day: d.to_string(),
                weekday,
                title: a.kind.label(),
                subtitle: when(a),
                icon: a.kind.icon(),
                accent: Some(a.kind.accent()),
                tag: notices.iter().find(|n| n.what == a.kind && n.record == a.record && n.kind != NoticeKind::Cancelled).map(|n| notice_tag(n.kind)),
                muted: showing_past,
                highlight: !showing_past && i == 0,
            }
        })
        .collect();
    // Cancelled assignments are no longer in the list: their notices say so.
    let cancelled: Vec<ListEntry> = notices
        .iter()
        .filter(|n| n.kind == NoticeKind::Cancelled)
        .map(|n| {
            let day = parse_date(&n.date).map(|d| prefs.format_date(d)).unwrap_or_else(|| n.date.clone());
            ListEntry {
                icon: Icon::Close,
                title: n.what.label(),
                subtitle: format!("{day}{} · {}", n.time.as_ref().map(|t| format!(" · {}", prefs.format_hhmm(t))).unwrap_or_default(), n.detail),
                meta: NoticeKind::Cancelled.label(),
            }
        })
        .collect();
    let has_notices = !notices.is_empty();

    rsx! {
        Page {
            title: tr("common-my-assignments"),
            subtitle: tr!("reports-my-assignments-subtitle", congregation = congregation.clone()),
            back,
            StickyBar {
                Segmented {
                    value: tab(),
                    options: vec![
                        Segment { value: "upcoming".into(), label: tr!("reports-coming-up-count", count = n_up), icon: Some(Icon::Calendar) },
                        Segment { value: "past".into(), label: tr!("reports-past-count", count = n_past), icon: Some(Icon::History) },
                    ],
                    onchange: move |v: String| tab.set(v),
                }
            }
            if has_notices {
                Alert { tone: Tone::Info, title: tr("reports-changes-for-you-title"),
                    Stack { gap: Gap::Sm,
                        Text { {tr("reports-changes-marked")} }
                        if !cancelled.is_empty() {
                            ItemList { items: cancelled }
                        }
                        Cluster {
                            ActionButton { action: Action::Done, variant: ButtonVariant::Secondary, label: tr("reports-got-it"), onclick: move |_| state.mark_notices_seen(me) }
                        }
                    }
                }
            }
            if items.is_empty() {
                EmptyState {
                    icon: Icon::Assignment,
                    title: if showing_past { tr("reports-no-past-assignments") } else { tr("reports-nothing-coming-up") },
                    description: tr("reports-assignments-appear"),
                }
            } else {
                Timeline { items }
            }
        }
    }
}
