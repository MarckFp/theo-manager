//! *Meetings › Meeting attendance*: the months of a service year, one month's record (five
//! weeks × midweek and weekend meeting) and statistics. Rules: `docs/model/m11-meeting-attendance.md`.

use crate::attendance::{meeting_days, show_average, Meeting, MonthAttendance, Totals, MAX_ATTENDANCE, WEEKS};
use crate::export::{Format, Table};
use crate::people::Directory;
use crate::prefs;
use crate::reports::{month_label, service_year, service_year_label, short_month, Ym};
use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_i18n::tr;
use theo_ui::*;

fn this_month() -> Ym {
    let (y, m, _) = prefs::today();
    (y, m)
}

/// `2026-11` for a route.
fn month_param((y, m): Ym) -> String {
    format!("{y:04}-{m:02}")
}

fn parse_month(s: &str) -> Option<Ym> {
    let (y, m) = s.split_once('-')?;
    let (y, m) = (y.parse::<i32>().ok()?, m.parse::<u32>().ok()?);
    (1..=12).contains(&m).then_some((y, m))
}

/// The weekday of each meeting, from the congregation (`"Thursday"`, `"Sunday"`).
fn meeting_weekday(state: &crate::state::AppState, m: Meeting) -> String {
    state
        .active_congregation()
        .map(|c| match m {
            Meeting::Midweek => c.midweek.day,
            Meeting::Weekend => c.weekend.day,
        })
        .unwrap_or_default()
}

/// Signed difference for a stat tile, with its direction.
fn delta(now: Option<f64>, before: Option<f64>, against: &str) -> (Option<String>, Trend) {
    match (now, before) {
        (Some(a), Some(b)) => {
            let d = a.round() as i64 - b.round() as i64;
            let trend = match d.signum() {
                1 => Trend::Up,
                -1 => Trend::Down,
                _ => Trend::Flat,
            };
            (Some(theo_i18n::tr!("meetings-attendance-delta", diff = format!("{}{d}", if d > 0 { "+" } else { "" }), against = against)), trend)
        }
        _ => (None, Trend::Flat),
    }
}

/// The yearly record (like the paper summary): per month, meetings, total and average of each meeting.
fn year_rows(dir: &Directory, start: i32) -> (Vec<Vec<String>>, Vec<String>) {
    let now = this_month();
    let cells = |t: Totals| {
        if t.meetings == 0 {
            vec!["–".to_string(), "–".into(), "–".into()]
        } else {
            vec![t.meetings.to_string(), t.total.to_string(), show_average(t.average())]
        }
    };
    let rows = dir
        .attendance_year(start)
        .iter()
        .filter(|a| a.month <= now)
        .map(|a| {
            let mut row = vec![month_label(a.month)];
            row.extend(cells(a.stats(Meeting::Midweek)));
            row.extend(cells(a.stats(Meeting::Weekend)));
            row
        })
        .collect();
    let mut footer = vec![tr("common-service-year")];
    footer.extend(cells(dir.year_totals(start, Meeting::Midweek)));
    footer.extend(cells(dir.year_totals(start, Meeting::Weekend)));
    (rows, footer)
}

// ---------------------------------------------------------------------------------------------
// The page: months and statistics of a service year
// ---------------------------------------------------------------------------------------------

/// `/app/meetings/attendance`
#[component]
pub fn AttendancePage() -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let dir = state.directory();
    let tab = (state.attendance_tab)();
    let current = service_year(this_month());
    let first = dir.first_attendance_year(current);
    let year = (state.attendance_year)().unwrap_or(current).clamp(first, current);

    let on_export = {
        let (dir, congregation) = (dir.clone(), congregation.clone());
        move |id: String| {
            let Some(format) = Format::parse(&id) else { return };
            let (mut rows, footer) = year_rows(&dir, year);
            rows.push(footer);
            let columns = [
                "common-month",
                "meetings-attendance-col-midweek-meetings",
                "meetings-attendance-col-midweek-total",
                "meetings-attendance-col-midweek-average",
                "meetings-attendance-col-weekend-meetings",
                "meetings-attendance-col-weekend-total",
                "meetings-attendance-col-weekend-average",
            ];
            let table = Table {
                title: format!("{congregation} · {}", tr("meetings-attendance-title")),
                subtitle: theo_i18n::tr!("meetings-attendance-service-year", year = service_year_label(year)),
                columns: columns.iter().map(|c| tr(c)).collect(),
                widths: vec![2.0, 1.2, 1.2, 1.2, 1.2, 1.2, 1.2],
                rows,
            };
            super::users::save_export(&table, format, &congregation, &format!("attendance-{}", service_year_label(year).replace('/', "-")), toaster);
        }
    };

    let subtitle = theo_i18n::tr!("meetings-attendance-subtitle", congregation = congregation);
    rsx! {
        Page {
            title: tr("meetings-attendance-title"),
            subtitle,
            actions: rsx! {
                super::users::ExportMenu { csv_description: tr("meetings-attendance-csv-help"), onselect: on_export }
            },
            StickyBar {
                Segmented {
                    value: tab.clone(),
                    options: vec![
                        Segment { value: "months".into(), label: tr("meetings-attendance-months"), icon: Some(Icon::Calendar) },
                        Segment { value: "statistics".into(), label: tr("meetings-statistics"), icon: Some(Icon::Chart) },
                    ],
                    onchange: move |v: String| state.attendance_tab.set(v),
                }
                YearPicker {
                    value: year,
                    min: first,
                    max: current,
                    current,
                    label: theo_i18n::tr!("meetings-attendance-service-year", year = service_year_label(year)),
                    full_width: true,
                    onchange: move |y| state.attendance_year.set(Some(y)),
                }
            }
            if tab == "statistics" {
                StatisticsTab { year }
            } else {
                MonthsTab { year }
            }
        }
    }
}

#[component]
fn MonthsTab(year: i32) -> Element {
    let state = use_app_state();
    let navigator = navigator();
    let dir = state.directory();
    let now = this_month();
    // Newest first: the month to fill in is on top.
    let mut months: Vec<MonthAttendance> = dir.attendance_year(year).into_iter().filter(|a| a.month <= now).collect();
    months.reverse();
    rsx! {
        Grid { cols: 3, gap: Gap::Sm,
            for a in months {
                {
                    let ym = a.month;
                    let (mid, wk) = (a.stats(Meeting::Midweek), a.stats(Meeting::Weekend));
                    let held = mid.meetings + wk.meetings;
                    let subtitle = if held == 0 {
                        tr("meetings-attendance-nothing-entered")
                    } else {
                        theo_i18n::tr!("meetings-attendance-month-average", midweek = show_average(mid.average()), weekend = show_average(wk.average()))
                    };
                    let tags = if held == 0 && ym < now {
                        vec![Tag::new(tr("meetings-attendance-not-entered"), Tone::Warning).with_icon(Icon::Warning)]
                    } else if held == 0 {
                        vec![Tag::new(tr("common-this-month"), Tone::Info).with_icon(Icon::Calendar)]
                    } else {
                        vec![Tag::new(theo_i18n::tr!("meetings-meetings-count", count = held), Tone::Neutral).with_icon(Icon::Users)]
                    };
                    rsx! {
                        RecordCard {
                            key: "{ym.0}-{ym.1}",
                            title: month_label(ym),
                            avatar: theo_ui::month_name(ym.1).to_string(),
                            subtitle,
                            tags,
                            onclick: move |_| { navigator.push(Route::AttendanceMonth { month: month_param(ym) }); },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StatisticsTab(year: i32) -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let dir = state.directory();
    let mid = dir.year_totals(year, Meeting::Midweek);
    let wk = dir.year_totals(year, Meeting::Weekend);
    if mid.meetings + wk.meetings == 0 {
        return rsx! {
            EmptyState { icon: Icon::Chart, title: tr("meetings-attendance-empty-year"), description: tr("meetings-attendance-empty-year-help") }
        };
    }
    let before = service_year_label(year - 1);
    let (mid_d, mid_t) = delta(mid.average(), dir.year_totals(year - 1, Meeting::Midweek).average(), &before);
    let (wk_d, wk_t) = delta(wk.average(), dir.year_totals(year - 1, Meeting::Weekend).average(), &before);
    let peak = dir.peak(year);
    let peak_when = peak.map(|p| {
        let day = meeting_days(p.month, &meeting_weekday(&state, p.meeting)).get(p.week).copied();
        match day {
            Some(d) => format!("{} · {}", p.meeting.short(), prefs.format_date((p.month.0, p.month.1, d))),
            None => theo_i18n::tr!("meetings-attendance-peak-week", meeting = p.meeting.short(), month = month_label(p.month), week = p.week + 1),
        }
    });
    let publishers = dir.reporters().len();
    let share = wk.average().filter(|_| publishers > 0).map(|a| a / publishers as f64 * 100.0);

    // Per month (September to August) for the chart and the ranking.
    let months = dir.attendance_year(year);
    let labels: Vec<String> = months.iter().map(|a| short_month(a.month)).collect();
    let avg = |a: &MonthAttendance, m: Meeting| a.stats(m).average().map(f64::round);
    let series = vec![
        ChartSeries::new(Meeting::Midweek.short(), months.iter().map(|a| avg(a, Meeting::Midweek)).collect()),
        ChartSeries::new(Meeting::Weekend.short(), months.iter().map(|a| avg(a, Meeting::Weekend)).collect()),
    ];
    // Months ranked by the average of all their meetings.
    let mut ranked: Vec<(Ym, f64, String)> = months
        .iter()
        .filter_map(|a| {
            let both = a.stats(Meeting::Midweek) + a.stats(Meeting::Weekend);
            both.average().map(|v| {
                (a.month, v, theo_i18n::tr!("meetings-attendance-both-averages", midweek = show_average(a.stats(Meeting::Midweek).average()), weekend = show_average(a.stats(Meeting::Weekend).average())))
            })
        })
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let top = ranked.first().map(|r| r.1).unwrap_or(1.0);
    let gap = match (mid.average(), wk.average()) {
        (Some(m), Some(w)) if m > 0.0 => Some((w - m, (w - m) / m * 100.0)),
        _ => None,
    };
    let (rows, footer) = year_rows(&dir, year);

    rsx! {
        Grid { cols: 4, gap: Gap::Sm, compact: true,
            Card { StatTile { label: tr("meetings-attendance-midweek-average"), value: show_average(mid.average()), icon: Icon::BookOpen, delta: mid_d, trend: mid_t } }
            Card { StatTile { label: tr("meetings-attendance-weekend-average"), value: show_average(wk.average()), icon: Icon::Talk, delta: wk_d, trend: wk_t } }
            Card { StatTile { label: tr("meetings-attendance-highest"), value: peak.map(|p| p.count.to_string()).unwrap_or_else(|| "–".into()), icon: Icon::Sparkles, delta: peak_when } }
            Card {
                StatTile {
                    label: tr("meetings-attendance-vs-publishers"),
                    value: share.map(|s| format!("{s:.0}%")).unwrap_or_else(|| "–".into()),
                    icon: Icon::Users,
                    delta: theo_i18n::tr!("meetings-publishers-count", count = publishers),
                }
            }
        }
        Grid { cols: 2,
            Card { title: tr("meetings-attendance-per-month"), icon: Icon::Chart,
                LineChart { labels, series }
            }
            Card { title: tr("meetings-attendance-ranked"), icon: Icon::Calendar,
                Stack { gap: Gap::Sm,
                    Text { tone: TextTone::Small, {tr("meetings-attendance-ranked-help")} }
                    for (ym, v, detail) in ranked.iter() {
                        ProgressRow { key: "{ym.0}-{ym.1}", label: month_label(*ym), detail: format!("{}", v.round() as u32), value: *v, max: top, note: detail.clone() }
                    }
                }
            }
        }
        Card { title: tr("meetings-attendance-highlights"), icon: Icon::Sparkles,
            ItemList {
                items: {
                    let mut items = Vec::new();
                    if let (Some(best), Some(low)) = (ranked.first(), ranked.last()) {
                        items.push(ListEntry {
                            icon: Icon::ArrowRight,
                            title: theo_i18n::tr!("meetings-attendance-best-month", month = month_label(best.0)),
                            subtitle: theo_i18n::tr!("meetings-attendance-average-detail", average = best.1.round() as u32, detail = best.2.clone()),
                            meta: String::new(),
                        });
                        if ranked.len() > 1 {
                            items.push(ListEntry {
                                icon: Icon::ArrowRight,
                                title: theo_i18n::tr!("meetings-attendance-lowest-month", month = month_label(low.0)),
                                subtitle: theo_i18n::tr!("meetings-attendance-average-detail", average = low.1.round() as u32, detail = low.2.clone()),
                                meta: String::new(),
                            });
                        }
                    }
                    if let Some((d, pct)) = gap {
                        let id = if d >= 0.0 { "meetings-attendance-more-weekend" } else { "meetings-attendance-fewer-weekend" };
                        items.push(ListEntry {
                            icon: Icon::Users,
                            title: theo_i18n::tr!(id, count = d.abs().round() as u32),
                            subtitle: theo_i18n::tr!("meetings-attendance-gap-percent", percent = format!("{:+.0}%", pct)),
                            meta: String::new(),
                        });
                    }
                    items.push(ListEntry {
                        icon: Icon::Calendar,
                        title: theo_i18n::tr!("meetings-attendance-recorded", count = mid.meetings + wk.meetings),
                        subtitle: theo_i18n::tr!("meetings-attendance-recorded-detail", midweek = mid.meetings, weekend = wk.meetings, people = mid.total + wk.total),
                        meta: String::new(),
                    });
                    items
                },
            }
        }
        Card { title: tr("meetings-attendance-yearly-record"), icon: Icon::Report,
            DataTable {
                caption: theo_i18n::tr!("meetings-attendance-caption", year = service_year_label(year)),
                groups: vec![(String::new(), 1), (Meeting::Midweek.label(), 3), (Meeting::Weekend.label(), 3)],
                columns: ["common-month", "common-meetings", "common-total", "common-average", "common-meetings", "common-total", "common-average"].iter().map(|c| tr(c)).collect(),
                rows,
                footer,
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// One month
// ---------------------------------------------------------------------------------------------

/// `/app/meetings/attendance/<YYYY-MM>`
#[component]
pub fn AttendanceMonth(month: String) -> Element {
    let mut state = use_app_state();
    let navigator = navigator();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let dir = state.directory();
    let now = this_month();
    let back = (tr("meetings-attendance-title"), EventHandler::new(move |_| { navigator.push(Route::AttendancePage {}); }));
    let Some(ym) = parse_month(&month).filter(|m| *m <= now) else {
        return rsx! {
            Page { title: tr("meetings-attendance-month-not-found"), back,
                EmptyState { icon: Icon::Calendar, title: tr("meetings-attendance-no-record"), description: tr("meetings-attendance-no-record-help") }
            }
        };
    };
    // Coming back to the list shows this month's service year.
    use_effect(move || state.attendance_year.set(Some(service_year(ym))));

    let min = (dir.first_attendance_year(service_year(now)) - 1, 9);
    let a = dir.attendance(ym);
    let prev = dir.attendance(crate::reports::shift(ym, -1));
    let last_year = dir.attendance((ym.0 - 1, ym.1));
    let columns: Vec<GridColumn> = (1..=WEEKS).map(|w| GridColumn { label: theo_i18n::tr!("meetings-attendance-week-n", number = w), hint: None }).collect();
    let rows: Vec<GridRow> = Meeting::ALL
        .iter()
        .map(|m| {
            let t = a.stats(*m);
            let weekday = meeting_weekday(&state, *m);
            let short = theo_i18n::weekday_short(crate::midweek::weekday_offset(&weekday) as usize);
            let days = meeting_days(ym, &weekday);
            GridRow {
                label: m.label(),
                icon: match m {
                    Meeting::Midweek => Icon::BookOpen,
                    Meeting::Weekend => Icon::Talk,
                },
                values: a.row(*m).to_vec(),
                summary: vec![t.meetings.to_string(), t.total.to_string(), show_average(t.average())],
                placeholders: (0..WEEKS).map(|w| days.get(w).map(|d| format!("{short} {d}")).unwrap_or_default()).collect(),
            }
        })
        .collect();
    let prev_label = theo_ui::month_name(crate::reports::shift(ym, -1).1).to_string();
    let compare = |m: Meeting| {
        let now = a.stats(m).average();
        let (d1, t1) = delta(now, prev.stats(m).average(), &prev_label);
        let (d2, t2) = delta(now, last_year.stats(m).average(), &theo_i18n::tr!("dates-month-year", month = theo_i18n::month_short(ym.1), year = (ym.0 - 1).to_string()));
        // One colour for both changes: up or down only when they agree.
        let trend = match (d1.is_some(), d2.is_some()) {
            (true, true) if t1 != t2 => Trend::Flat,
            (true, _) => t1,
            _ => t2,
        };
        let text = [d1, d2].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        (show_average(now), (!text.is_empty()).then_some(text), trend)
    };
    let (mid_v, mid_d, mid_t) = compare(Meeting::Midweek);
    let (wk_v, wk_d, wk_t) = compare(Meeting::Weekend);

    let subtitle = format!("{congregation} · {}", tr("meetings-attendance-title"));
    rsx! {
        Page {
            title: month_label(ym),
            subtitle,
            back,
            StickyBar {
                MonthPicker { value: ym, min, max: now, today: now, full_width: true, onchange: move |v: Ym| { navigator.replace(Route::AttendanceMonth { month: month_param(v) }); } }
            }
            Card { title: tr("meetings-attendance-card"), icon: Icon::Users,
                Text { tone: TextTone::Muted,
                    {tr("meetings-attendance-help")}
                }
                NumberGrid {
                    columns,
                    summary_columns: vec![tr("common-meetings"), tr("common-total"), tr("common-average")],
                    rows,
                    max: MAX_ATTENDANCE,
                    onchange: move |(r, w, v): (usize, usize, Option<u32>)| {
                        if let Some(m) = Meeting::ALL.get(r) {
                            state.update_directory(|d| d.set_attendance(ym, *m, w, v));
                        }
                    },
                }
                Text { tone: TextTone::Small, {tr("meetings-attendance-autosave")} }
            }
            Grid { cols: 2, gap: Gap::Sm, compact: true,
                Card { StatTile { label: tr("meetings-attendance-midweek-average"), value: mid_v, icon: Icon::BookOpen, delta: mid_d, trend: mid_t } }
                Card { StatTile { label: tr("meetings-attendance-weekend-average"), value: wk_v,
 icon: Icon::Talk, delta: wk_d, trend: wk_t } }
            }
        }
    }
}
