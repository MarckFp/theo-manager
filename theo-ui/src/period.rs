//! Choosing a month: previous and next buttons, and a popover to jump to any month and year.

use crate::icon::{Icon, IconSize, IconView};
use crate::menu::{Placement, Popover};
use dioxus::prelude::*;
use theo_i18n::tr;


/// A month of a year, `(year, 1..=12)`.
pub type YearMonth = (i32, u32);

fn shift((y, m): YearMonth, by: i32) -> YearMonth {
    let idx = y * 12 + m as i32 - 1 + by;
    (idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1)
}

/// The month's name (1..=12) in the language in use.
pub fn month_name(m: u32) -> String {
    theo_i18n::month_name(m)
}

/// `‹  October 2026 ▾  ›`. The label opens a year switcher and a grid of months.
/// Months outside `min..=max` cannot be chosen.
#[component]
pub fn MonthPicker(
    value: YearMonth,
    min: YearMonth,
    max: YearMonth,
    /// The current month: a "Today" button goes back to it when another month is shown.
    today: YearMonth,
    onchange: EventHandler<YearMonth>,
    /// Use the whole width: arrows at the edges, the month in the middle (easier to tap).
    #[props(default)]
    full_width: bool,
) -> Element {
    let mut open = use_signal(|| false);
    let mut year = use_signal(|| value.0);
    let prev = shift(value, -1);
    let next = shift(value, 1);
    let can_prev = prev >= min;
    let can_next = next <= max;
    let shown_year = year();
    let title = theo_i18n::tr!("dates-month-year", month = month_name(value.1), year = value.0.to_string());
    let trigger = rsx! {
        button {
            r#type: "button",
            class: "flex h-10 min-w-44 items-center justify-center gap-1.5 rounded-field px-3 text-base font-semibold transition-colors hover:bg-base-200",
            "aria-haspopup": "dialog",
            "aria-expanded": if open() { "true" } else { "false" },
            onclick: move |_| {
                year.set(value.0);
                open.set(!open());
            },
            IconView { icon: Icon::Calendar, size: IconSize::Sm }
            "{title}"
            IconView { icon: Icon::ChevronDown, size: IconSize::Xs }
        }
    };
    rsx! {
        div { class: if full_width { "flex w-full items-center justify-between gap-1 rounded-box border border-base-300 bg-base-100 p-1" } else { "inline-flex items-center gap-1 rounded-box border border-base-300 bg-base-100 p-1" },
            button {
                r#type: "button",
                class: if full_width { "btn btn-ghost btn-square" } else { "btn btn-ghost btn-square btn-sm" },
                "aria-label": tr("ui-previous-month"),
                disabled: !can_prev,
                onclick: move |_| onchange.call(prev),
                IconView { icon: Icon::ArrowLeft, size: IconSize::Sm }
            }
            Popover {
                open: open(),
                onclose: move |_| open.set(false),
                placement: Placement::Start,
                trigger,
                div { class: "flex items-center justify-between px-1 pb-2",
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-square btn-sm",
                        "aria-label": tr("ui-previous-year"),
                        disabled: shown_year <= min.0,
                        onclick: move |_| year.set(shown_year - 1),
                        IconView { icon: Icon::ArrowLeft, size: IconSize::Sm }
                    }
                    span { class: "text-sm font-semibold tabular-nums", "{shown_year}" }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-square btn-sm",
                        "aria-label": tr("ui-next-year"),
                        disabled: shown_year >= max.0,
                        onclick: move |_| year.set(shown_year + 1),
                        IconView { icon: Icon::ArrowRight, size: IconSize::Sm }
                    }
                }
                div { class: "grid grid-cols-3 gap-1",
                    for m in 1..=12u32 {
                        {
                            let ym = (shown_year, m);
                            let selected = ym == value;
                            let enabled = ym >= min && ym <= max;
                            rsx! {
                                button {
                                    key: "{m}",
                                    r#type: "button",
                                    disabled: !enabled,
                                    class: if selected { "rounded-field bg-primary px-2 py-2 text-sm font-semibold text-primary-content" } else if enabled { "rounded-field px-2 py-2 text-sm transition-colors hover:bg-base-200" } else { "rounded-field px-2 py-2 text-sm text-base-content/30" },
                                    "aria-current": if selected { "date" } else { "false" },
                                    onclick: move |_| {
                                        open.set(false);
                                        onchange.call(ym);
                                    },
                                    "{theo_i18n::month_short(m)}"
                                }
                            }
                        }
                    }
                }
            }
            if value != today && today >= min && today <= max {
                button {
                    r#type: "button",
                    class: if full_width { "btn btn-ghost btn-sm" } else { "btn btn-ghost btn-xs" },
                    onclick: move |_| onchange.call(today),
                    {tr("common-today")}
                }
            }
            button {
                r#type: "button",
                class: if full_width { "btn btn-ghost btn-square" } else { "btn btn-ghost btn-square btn-sm" },
                "aria-label": tr("ui-next-month"),
                disabled: !can_next,
                onclick: move |_| onchange.call(next),
                IconView { icon: Icon::ArrowRight, size: IconSize::Sm }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_crosses_years() {
        assert_eq!(shift((2026, 1), -1), (2025, 12));
        assert_eq!(shift((2025, 12), 1), (2026, 1));
        assert_eq!(shift((2026, 9), -12), (2025, 9));
    }
}

/// `‹  Service year 2026/2027  ›`: steps through years between `min` and `max`. The caller gives
/// the label (for example a service year, which spans two calendar years).
#[component]
pub fn YearPicker(
    value: i32,
    min: i32,
    max: i32,
    /// The current year: a "Today" button goes back to it when another year is shown.
    current: i32,
    label: String,
    onchange: EventHandler<i32>,
    /// Use the whole width: arrows at the edges, the year in the middle.
    #[props(default)]
    full_width: bool,
) -> Element {
    let btn = if full_width { "btn btn-ghost btn-square" } else { "btn btn-ghost btn-square btn-sm" };
    rsx! {
        div { class: if full_width { "flex w-full items-center justify-between gap-1 rounded-box border border-base-300 bg-base-100 p-1" } else { "inline-flex items-center gap-1 rounded-box border border-base-300 bg-base-100 p-1" },
            button { r#type: "button", class: btn, "aria-label": tr("ui-previous-year"), disabled: value <= min, onclick: move |_| onchange.call(value - 1),
                IconView { icon: Icon::ArrowLeft, size: IconSize::Sm }
            }
            span { class: "inline-flex h-10 min-w-44 items-center justify-center gap-1.5 px-3 text-base font-semibold", "aria-live": "polite",
                IconView { icon: Icon::Calendar, size: IconSize::Sm }
                "{label}"
            }
            if value != current && current >= min && current <= max {
                button { r#type: "button", class: "btn btn-ghost btn-sm", onclick: move |_| onchange.call(current), {tr("common-today")} }
            }
            button { r#type: "button", class: btn, "aria-label": tr("ui-next-year"), disabled: value >= max, onclick: move |_| onchange.call(value + 1),
                IconView { icon: Icon::ArrowRight, size: IconSize::Sm }
            }
        }
    }
}

/// `‹  Thursday 26 November 2026  ›`: steps through items one by one (for example the weeks of a
/// meeting), with a "Today" button when another one is shown.
#[component]
pub fn StepPicker(
    /// What is shown.
    label: String,
    on_prev: EventHandler<()>,
    on_next: EventHandler<()>,
    /// Shows "Today" (back to the current one).
    #[props(default)]
    on_today: Option<EventHandler<()>>,
    /// What the arrows say to screen readers (default: "Previous week" and "Next week").
    #[props(default)]
    prev_label: Option<String>,
    #[props(default)] next_label: Option<String>,
) -> Element {
    let prev_label = prev_label.unwrap_or_else(|| tr("ui-previous-week"));
    let next_label = next_label.unwrap_or_else(|| tr("ui-next-week"));
    rsx! {
        div { class: "flex w-full items-center justify-between gap-1 rounded-box border border-base-300 bg-base-100 p-1",
            button { r#type: "button", class: "btn btn-ghost btn-square", "aria-label": "{prev_label}", onclick: move |_| on_prev.call(()),
                IconView { icon: Icon::ArrowLeft, size: IconSize::Sm }
            }
            span { class: "flex min-w-0 items-center gap-1.5 truncate px-2 text-base font-semibold",
                IconView { icon: Icon::Calendar, size: IconSize::Sm }
                "{label}"
            }
            if let Some(t) = on_today {
                button { r#type: "button", class: "btn btn-ghost btn-sm", onclick: move |_| t.call(()), {tr("common-today")} }
            }
            button { r#type: "button", class: "btn btn-ghost btn-square", "aria-label": "{next_label}", onclick: move |_| on_next.call(()),
                IconView { icon: Icon::ArrowRight, size: IconSize::Sm }
            }
        }
    }
}
