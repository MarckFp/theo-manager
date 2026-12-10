//! The app's version, set once at start and shown small on the public, auth and wizard pages and
//! in the account menu, so anyone can tell which build is running (for example after a web update).

use dioxus::prelude::*;
use std::sync::OnceLock;

static VERSION: OnceLock<String> = OnceLock::new();

/// Sets the version text (for example `0.2.0 (abc1234)`). Only the first call counts.
pub fn set_app_version(version: impl Into<String>) {
    let _ = VERSION.set(version.into());
}

/// The version text, if the app set one.
pub fn app_version() -> Option<&'static str> {
    VERSION.get().map(String::as_str)
}

/// "Version 0.2.0 (abc1234)" in small, quiet text. Nothing if no version was set.
#[component]
pub fn VersionNote() -> Element {
    match app_version() {
        Some(v) => rsx! {
            p { class: "select-all text-center text-xs text-base-content/40", {theo_i18n::tr!("ui-version", version = v)} }
        },
        None => rsx! {},
    }
}
