//! Photos (an announcement's picture, for example).

use dioxus::prelude::*;

/// A photo, as wide as its column and never taller than the screen can show comfortably.
/// `src` is a URL (a `data:` URL for a file the app decrypted).
#[component]
pub fn Photo(
    src: String,
    /// What the photo shows (for screen readers).
    alt: String,
    /// Smaller: in a card or a list.
    #[props(default)]
    compact: bool,
) -> Element {
    let height = if compact { "max-h-48" } else { "max-h-[70vh]" };
    rsx! {
        img { class: "w-full {height} rounded-box border border-base-300 bg-base-200 object-contain", src, alt, loading: "lazy" }
    }
}
