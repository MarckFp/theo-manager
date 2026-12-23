//! Dialogs. One component for every overlay: a bottom sheet on phones, a centred dialog on
//! larger screens (R-426).

use crate::action::{Action, ActionButton};
use crate::button::ButtonVariant;
use crate::icon::{Icon, IconSize, IconView};
use dioxus::prelude::*;
use theo_i18n::tr;

/// A dialog. `actions` go in the standard place: the bottom, full width on phones.
#[component]
pub fn Dialog(
    open: bool,
    onclose: EventHandler<()>,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] actions: Option<Element>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    rsx! { Sheet { onclose, title, description, actions, {children} } }
}

/// How far (px) a sheet is pulled down before letting go closes it.
const PULL_TO_CLOSE: f64 = 90.0;

/// An open [`Dialog`]. Its own component, for the state of a pull: on phones a sheet that only
/// shows something closes when pulled down by its handle or title, like the system's sheets.
#[component]
fn Sheet(onclose: EventHandler<()>, title: String, description: Option<String>, actions: Option<Element>, children: Element) -> Element {
    let has_actions = actions.is_some();
    // Where the finger went down, and how far it has pulled the sheet now.
    let mut pull_from = use_signal(|| None::<f64>);
    let mut pulled = use_signal(|| 0.0_f64);
    // Once pulled, the opening animation is left out: an animation would hold the sheet in place
    // (it wins over the pull) and, added again, would play again.
    let mut moved = use_signal(|| false);
    let sheet_class = if moved() {
        "relative flex max-h-[88dvh] w-full flex-col rounded-t-box border border-base-300 bg-base-100 shadow-2xl sm:max-w-lg sm:rounded-box pb-[env(safe-area-inset-bottom)]"
    } else {
        "relative flex max-h-[88dvh] w-full flex-col rounded-t-box border border-base-300 bg-base-100 shadow-2xl animate-sheet-in sm:max-w-lg sm:rounded-box sm:animate-dialog-in pb-[env(safe-area-inset-bottom)]"
    };
    let sheet_style = match (pull_from(), pulled()) {
        (Some(_), y) => format!("transform: translateY({y}px); transition: none;"),
        (None, y) if y > 0.0 => format!("transform: translateY({y}px); transition: transform 200ms ease-out;"),
        _ if moved() => "transform: none; transition: transform 200ms ease-out;".to_string(),
        _ => String::new(),
    };
    let mut reached = use_signal(|| false);
    rsx! {
        div {
            class: "fixed inset-0 z-[55] flex items-end justify-center overscroll-contain sm:items-center sm:p-6",
            // While a dialog or sheet is open the page behind it does not scroll (theo-ui.css).
            "data-scroll-lock": "true",
            onkeydown: move |e| {
                if e.key().to_string() == "Escape" {
                    onclose.call(())
                }
            },
            // A tap outside closes a dialog that only shows something. One with actions (a form)
            // stays open: a stray tap would throw away what was typed. Close, Cancel and Escape
            // still close it.
            div {
                class: "absolute inset-0 bg-black/50 animate-fade-in",
                onclick: move |_| {
                    if !has_actions {
                        onclose.call(())
                    }
                },
            }
            // *Back* (button, gesture) closes it, like Close.
            crate::native::BackCloses { onclose }
            div {
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "{title}",
                class: sheet_class,
                style: sheet_style,
                // The handle and the title: pulled down with a finger, a sheet without a form
                // follows and, past PULL_TO_CLOSE, closes (a form springs back: what was typed
                // stays, as with a tap outside).
                div {
                    class: "flex shrink-0 touch-none flex-col",
                    onpointerdown: move |e: PointerEvent| {
                        if e.data().pointer_type() == "touch" {
                            pull_from.set(Some(e.data().client_coordinates().y));
                            reached.set(false);
                        }
                    },
                    onpointermove: move |e: PointerEvent| {
                        if let Some(from) = pull_from() {
                            let y = (e.data().client_coordinates().y - from).max(0.0);
                            // A form only gives a little: it does not close this way.
                            let y = if has_actions { y.min(PULL_TO_CLOSE) / 3.0 } else { y };
                            if y > 4.0 {
                                moved.set(true);
                            }
                            if !has_actions && y >= PULL_TO_CLOSE && !reached() {
                                reached.set(true);
                                crate::native::haptic();
                            }
                            pulled.set(y);
                        }
                    },
                    onpointerup: move |_| {
                        let close = pull_from().is_some() && !has_actions && pulled() >= PULL_TO_CLOSE;
                        pull_from.set(None);
                        if close {
                            onclose.call(());
                        } else {
                            pulled.set(0.0);
                        }
                    },
                    onpointercancel: move |_| {
                        pull_from.set(None);
                        pulled.set(0.0);
                    },
                div { class: "mx-auto mt-2 h-1.5 w-10 shrink-0 rounded-full bg-base-300 sm:hidden", "aria-hidden": "true" }
                div { class: "flex items-start gap-3 px-5 pb-2 pt-3 sm:pt-5",
                    div { class: "flex min-w-0 flex-1 flex-col gap-1",
                        h2 { class: "text-lg font-semibold tracking-tight", "{title}" }
                        if let Some(d) = description {
                            p { class: "text-sm text-base-content/60", "{d}" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-sm btn-square -mr-2",
                        "aria-label": tr("ui-close"),
                        onclick: move |_| onclose.call(()),
                        IconView { icon: Icon::Close, size: IconSize::Sm }
                    }
                }
                }
                // `overscroll-contain`: reaching the end of the sheet does not scroll the page behind.
                div { class: "min-h-0 flex-1 overflow-y-auto overscroll-contain px-5 py-3", {children} }
                if let Some(a) = actions {
                    div { class: "flex flex-col-reverse gap-2 border-t border-base-300 px-5 py-4 sm:flex-row sm:justify-end [&>*]:w-full sm:[&>*]:w-auto",
                        {a}
                    }
                }
            }
        }
    }
}

/// Asks before an action that is hard to undo. `consequences` lists what else changes.
#[component]
pub fn ConfirmDialog(
    open: bool,
    title: String,
    message: String,
    confirm: Action,
    #[props(default)] confirm_label: Option<String>,
    #[props(default)] consequences: Vec<String>,
    onconfirm: EventHandler<()>,
    oncancel: EventHandler<()>,
) -> Element {
    rsx! {
        Dialog {
            open,
            onclose: move |_| oncancel.call(()),
            title,
            actions: rsx! {
                ActionButton { action: Action::Cancel, variant: ButtonVariant::Ghost, onclick: move |_| oncancel.call(()) }
                ActionButton { action: confirm, label: confirm_label, onclick: move |_| onconfirm.call(()) }
            },
            div { class: "flex flex-col gap-3 text-sm",
                p { class: "text-base-content/80", "{message}" }
                if !consequences.is_empty() {
                    ul { class: "flex flex-col gap-1.5 rounded-field bg-base-200 p-3",
                        for (i, c) in consequences.iter().enumerate() {
                            li { key: "{i}", class: "flex items-start gap-2",
                                span { class: "mt-0.5 text-warning", IconView { icon: Icon::Warning, size: IconSize::Xs } }
                                span { "{c}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
