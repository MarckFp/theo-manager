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
    #[props(default)] onclick: Option<EventHandler<()>>,
) -> Element {
    let height = if compact { "max-h-48" } else { "max-h-[70vh]" };
    let img = rsx! {
        img { class: "w-full {height} rounded-box border border-base-300 bg-base-200 object-contain", src, alt: "{alt}", loading: "lazy" }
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

/// A PDF shown in the page by the browser's own viewer. `src` is a `blob:` URL.
#[component]
pub fn PdfView(src: String, title: String) -> Element {
    rsx! {
        iframe { class: "h-[70dvh] w-full rounded-box border border-base-300 bg-base-200", src, title: "{title}" }
    }
}
