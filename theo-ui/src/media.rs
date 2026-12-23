//! Photos and documents (an announcement's file, for example).

use crate::icon::{Icon, IconSize, IconView};
use dioxus::prelude::*;

/// A photo, as wide as its column and never taller than the screen can show comfortably.
/// `src` is a URL (a `data:` URL for a file the app decrypted). With `onclick` it is a button
/// (for example to open it bigger).
#[component]
pub fn Photo(
    src: String,
    /// What the photo shows (for screen readers).
    alt: String,
    /// Smaller: in a card or a list.
    #[props(default)]
    compact: bool,
    /// A document's first page (its preview): on white, cut at the bottom.
    #[props(default)]
    page: bool,
    #[props(default)] onclick: Option<EventHandler<()>>,
) -> Element {
    let height = if compact { "max-h-48" } else { "max-h-[70vh]" };
    let fit = if page { "bg-white object-cover object-top" } else { "bg-base-200 object-contain" };
    let img = rsx! {
        img { class: "w-full {height} rounded-box border border-base-300 {fit}", src, alt: "{alt}", loading: "lazy" }
    };
    match onclick {
        Some(h) => rsx! {
            button { r#type: "button", class: "block w-full cursor-zoom-in rounded-box", "aria-label": "{alt}", onclick: move |_| h.call(()), {img} }
        },
        None => img,
    }
}

/// A file: its icon, its name (shortened with "…" when it does not fit) and a detail (its
/// size). Fits its column on phones. With `onclick` it is a button (to open the file).
#[component]
pub fn FileLink(
    name: String,
    #[props(default)] detail: Option<String>,
    #[props(default = Icon::FilePdf)] icon: Icon,
    #[props(default)] loading: bool,
    #[props(default)] onclick: Option<EventHandler<()>>,
) -> Element {
    let inner = rsx! {
        if loading {
            span { class: "loading loading-spinner loading-xs shrink-0" }
        } else {
            span { class: "shrink-0 text-base-content/70", IconView { icon, size: IconSize::Sm } }
        }
        span { class: "min-w-0 flex-1 truncate text-left", "{name}" }
        if let Some(d) = detail {
            span { class: "shrink-0 text-xs text-base-content/60", "{d}" }
        }
    };
    match onclick {
        Some(h) => rsx! {
            button {
                r#type: "button",
                class: "btn btn-ghost btn-sm h-auto min-h-9 w-full max-w-full justify-start gap-2 border border-base-300 py-1.5 font-normal",
                title: "{name}",
                onclick: move |_| h.call(()),
                {inner}
            }
        },
        None => rsx! {
            div { class: "flex w-full max-w-full min-w-0 items-center gap-2 rounded-field border border-base-300 px-3 py-1.5 text-sm", title: "{name}", {inner} }
        },
    }
}

/// A photo or a document over the whole screen: a bar with Close, the title, a detail (the size)
/// and `actions` (Download), and the content below, which scrolls (and pans when zoomed). The
/// same on phones, tablets and computers; Escape closes it.
#[component]
pub fn Viewer(
    title: String,
    #[props(default)] detail: Option<String>,
    onclose: EventHandler<()>,
    #[props(default)] actions: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "fixed inset-0 z-[60] flex flex-col bg-neutral text-neutral-content animate-fade-in",
            role: "dialog",
            "aria-modal": "true",
            "aria-label": "{title}",
            "data-scroll-lock": "true",
            tabindex: "-1",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| {
                if e.key().to_string() == "Escape" {
                    onclose.call(())
                }
            },
            // *Back* (button, gesture) closes it, like Close.
            crate::native::BackCloses { onclose }
            div { class: "flex shrink-0 items-center gap-2 border-b border-white/10 px-2 pb-2 pt-[max(0.5rem,env(safe-area-inset-top))]",
                button {
                    r#type: "button",
                    class: "btn btn-ghost btn-sm btn-square text-neutral-content",
                    "aria-label": theo_i18n::tr("ui-close"),
                    onclick: move |_| onclose.call(()),
                    IconView { icon: Icon::Close, size: IconSize::Sm }
                }
                div { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-sm font-semibold", title: "{title}", "{title}" }
                    if let Some(d) = detail {
                        span { class: "truncate text-xs opacity-70", "{d}" }
                    }
                }
                if let Some(a) = actions {
                    div { class: "flex shrink-0 items-center gap-2", {a} }
                }
            }
            div { class: "min-h-0 flex-1 overflow-auto overscroll-contain pb-[env(safe-area-inset-bottom)]", {children} }
        }
    }
}

/// A photo in a [`Viewer`]: it fits the screen; a tap shows it at full size (move around by
/// scrolling), another tap fits it again.
#[component]
pub fn ZoomImage(src: String, alt: String) -> Element {
    let mut zoomed = use_signal(|| false);
    let (box_class, img_class) = if zoomed() {
        ("min-h-full min-w-full w-max p-2", "max-w-none cursor-zoom-out")
    } else {
        ("flex h-full w-full items-center justify-center p-2", "max-h-full max-w-full object-contain cursor-zoom-in")
    };
    rsx! {
        div { class: "{box_class}",
            img {
                class: "{img_class}",
                src,
                alt: "{alt}",
                "aria-label": if zoomed() { theo_i18n::tr("ui-viewer-zoom-out") } else { theo_i18n::tr("ui-viewer-zoom-in") },
                onclick: move |_| zoomed.toggle(),
            }
        }
    }
}

/// A document's pages in a [`Viewer`], one under the other (`pages`: picture URLs, drawn so far).
/// `total` pages in all: the ones still being drawn show a placeholder with their number. A tap
/// on a page makes them twice as wide (move around by scrolling), another tap fits them again.
#[component]
pub fn PageStack(pages: Vec<String>, total: usize, alt: String) -> Element {
    let mut zoomed = use_signal(|| false);
    // Zoomed pages start at the left edge: centred, their left part could not be scrolled to.
    let (align, width) = if zoomed() { ("items-start", "w-[200%] max-w-none cursor-zoom-out") } else { ("items-center", "w-full max-w-3xl cursor-zoom-in") };
    let waiting = total.saturating_sub(pages.len());
    rsx! {
        div { class: "flex flex-col {align} gap-3 p-3",
            for (i, src) in pages.into_iter().enumerate() {
                img {
                    key: "{i}",
                    class: "{width} rounded-sm bg-white shadow-lg",
                    src,
                    alt: theo_i18n::tr!("ui-viewer-page-of", name = alt.clone(), page = i + 1, total = total),
                    onclick: move |_| zoomed.toggle(),
                }
            }
            if waiting > 0 {
                div { class: "flex aspect-[3/4] w-full max-w-3xl flex-col items-center justify-center gap-2 rounded-sm bg-white/10",
                    span { class: "loading loading-spinner loading-md" }
                    span { class: "text-xs opacity-70", {theo_i18n::tr!("ui-viewer-drawing", done = total - waiting, total = total)} }
                }
            }
        }
    }
}

/// Something said in the middle of a [`Viewer`] (loading, or why there is nothing to show).
#[component]
pub fn ViewerMessage(children: Element) -> Element {
    rsx! {
        div { class: "flex h-full w-full items-center justify-center p-6 text-base-content", {children} }
    }
}
