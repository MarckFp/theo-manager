//! Every text of the app in every UI language (R-610, D-53), with [Fluent](https://projectfluent.org):
//! messages with variables, plurals and the grammar of each language.
//!
//! - The texts live in `locales/<language>/<area>.ftl`. `common.ftl` holds the shared vocabulary
//!   (publisher types, appointments, yes and no, …), `dates.ftl` the months and weekdays,
//!   `ui.ftl` the design system, and one file per area of the app the rest. Ids start with the
//!   file's name (`users-…`), except the shared ones (`common-…`, `month-…`, `weekday-…`,
//!   `action-…`, `ui-…`).
//! - The app sets the language ([`set_language`]) from the user's choice, else the
//!   congregation's, else the device's. Every crate then asks [`tr`] (or [`tr!`]) for its texts.
//! - A text missing in a language falls back to English, then to its id: never a crash. The
//!   tests check that every language has every text and that every id used in the code exists.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// The UI languages: code and name (in that language). English is the source and the fallback.
pub const LANGUAGES: [(&str, &str); 4] = [("en", "English"), ("es", "Español"), ("fr", "Français"), ("de", "Deutsch")];

/// The areas: one `.ftl` file each, in every language.
pub const AREAS: [&str; 11] = ["common", "dates", "ui", "account", "settings", "users", "people", "meetings", "reports", "service", "territories"];

/// The texts of one language, area by area (same order as [`AREAS`]).
macro_rules! files {
    ($lang:literal) => {
        [
            include_str!(concat!("../locales/", $lang, "/common.ftl")),
            include_str!(concat!("../locales/", $lang, "/dates.ftl")),
            include_str!(concat!("../locales/", $lang, "/ui.ftl")),
            include_str!(concat!("../locales/", $lang, "/account.ftl")),
            include_str!(concat!("../locales/", $lang, "/settings.ftl")),
            include_str!(concat!("../locales/", $lang, "/users.ftl")),
            include_str!(concat!("../locales/", $lang, "/people.ftl")),
            include_str!(concat!("../locales/", $lang, "/meetings.ftl")),
            include_str!(concat!("../locales/", $lang, "/reports.ftl")),
            include_str!(concat!("../locales/", $lang, "/service.ftl")),
            include_str!(concat!("../locales/", $lang, "/territories.ftl")),
        ]
    };
}

/// The `.ftl` sources of every language, in [`LANGUAGES`] order.
pub const SOURCES: [[&str; AREAS.len()]; LANGUAGES.len()] = [files!("en"), files!("es"), files!("fr"), files!("de")];

/// The language in use: an index into [`LANGUAGES`].
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// One bundle per language, made the first time a text is asked for.
static BUNDLES: OnceLock<Vec<FluentBundle<FluentResource>>> = OnceLock::new();

fn bundles() -> &'static [FluentBundle<FluentResource>] {
    BUNDLES.get_or_init(|| {
        LANGUAGES
            .iter()
            .zip(SOURCES.iter())
            .map(|((code, _), files)| {
                let id = code.parse().unwrap_or_default();
                let mut bundle = FluentBundle::new_concurrent(vec![id]);
                // No invisible direction marks around variables: every UI language is left to right.
                bundle.set_use_isolating(false);
                for text in files {
                    // A broken entry only loses itself (the tests make sure there is none).
                    let resource = FluentResource::try_new(text.to_string()).unwrap_or_else(|(partial, _)| partial);
                    bundle.add_resource_overriding(resource);
                }
                bundle
            })
            .collect()
    })
}

/// Uses `code` (`"es"`, `"es-MX"`, `"de_DE"`…) for every text from now on. A language the app
/// does not offer means English.
pub fn set_language(code: &str) {
    CURRENT.store(index_of(code).unwrap_or(0), Ordering::Relaxed);
}

/// The code of the language in use (`"en"`, `"es"`, `"fr"` or `"de"`).
pub fn language() -> &'static str {
    LANGUAGES.get(CURRENT.load(Ordering::Relaxed)).map(|(c, _)| *c).unwrap_or("en")
}

/// The offered language for a locale (`"fr-CA"` → `"fr"`), if any.
pub fn supported(locale: &str) -> Option<&'static str> {
    index_of(locale).and_then(|i| LANGUAGES.get(i)).map(|(c, _)| *c)
}

fn index_of(locale: &str) -> Option<usize> {
    let primary = locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    LANGUAGES.iter().position(|(c, _)| *c == primary)
}

/// A value for a text's variable: words or a number (numbers also choose the plural form).
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Text(String),
    Number(f64),
}

impl From<&str> for Arg {
    fn from(s: &str) -> Self {
        Arg::Text(s.to_string())
    }
}
impl From<String> for Arg {
    fn from(s: String) -> Self {
        Arg::Text(s)
    }
}
impl From<&String> for Arg {
    fn from(s: &String) -> Self {
        Arg::Text(s.clone())
    }
}
macro_rules! number_arg {
    ($($t:ty),*) => {
        $(impl From<$t> for Arg {
            fn from(n: $t) -> Self {
                Arg::Number(n as f64)
            }
        })*
    };
}
number_arg!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64);

/// The text `id` in the language in use.
pub fn tr(id: &str) -> String {
    tr_with(id, &[])
}

/// The text `id` with its variables (`{ $name }` in the `.ftl` file).
pub fn tr_with(id: &str, args: &[(&str, Arg)]) -> String {
    let fluent_args = (!args.is_empty()).then(|| {
        let mut a = FluentArgs::new();
        for (name, value) in args {
            match value {
                Arg::Text(s) => a.set(*name, FluentValue::from(s.clone())),
                Arg::Number(n) => a.set(*name, FluentValue::from(*n)),
            }
        }
        a
    });
    let all = bundles();
    let current = CURRENT.load(Ordering::Relaxed);
    // The language in use, then English, then the id itself.
    for bundle in all.get(current).into_iter().chain(all.first()) {
        if let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) {
            let mut errors = Vec::new();
            return bundle.format_pattern(pattern, fluent_args.as_ref(), &mut errors).into_owned();
        }
    }
    id.to_string()
}

/// The text `id` (no variables) in every language, in [`LANGUAGES`] order: to recognise a
/// built-in text stored in whatever language was in use then.
pub fn tr_all(id: &str) -> Vec<String> {
    bundles()
        .iter()
        .filter_map(|bundle| {
            let pattern = bundle.get_message(id)?.value()?;
            let mut errors = Vec::new();
            Some(bundle.format_pattern(pattern, None, &mut errors).into_owned())
        })
        .collect()
}

/// `text` with a capital first letter, for a word standing alone (a list entry, an option):
/// weekdays and months are lowercase in Spanish and French, as they are inside a sentence.
pub fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A text by id, with variables: `tr!("users-count", shown = 3, total = 10)`.
#[macro_export]
macro_rules! tr {
    ($id:expr) => {
        $crate::tr($id)
    };
    ($id:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::tr_with($id, &[$((stringify!($name), $crate::Arg::from($value))),+])
    };
}

// ---------------------------------------------------------------------------------------------
// Months and weekdays
// ---------------------------------------------------------------------------------------------

const WEEKDAY_IDS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// The name of month `m` (1 = January) in the language in use.
pub fn month_name(m: u32) -> String {
    tr(&format!("month-{}", m.clamp(1, 12)))
}

/// The short name of month `m` (1 = January): "Jan", "ene.", "janv.", "Jan."…
pub fn month_short(m: u32) -> String {
    tr(&format!("month-short-{}", m.clamp(1, 12)))
}

/// A weekday by number, 0 = Monday … 6 = Sunday.
pub fn weekday_name(monday_based: usize) -> String {
    tr(&format!("weekday-{}", WEEKDAY_IDS[monday_based % 7]))
}

/// The short name of a weekday, 0 = Monday … 6 = Sunday ("Mon", "lun.", "Mo."…).
pub fn weekday_short(monday_based: usize) -> String {
    tr(&format!("weekday-short-{}", WEEKDAY_IDS[monday_based % 7]))
}

/// A weekday stored in English ("Thursday", the stored value of meeting days) in the language
/// in use. Anything else is returned as it is.
pub fn weekday_from_english(name: &str) -> String {
    match WEEKDAY_IDS.iter().position(|d| d.eq_ignore_ascii_case(name.trim())) {
        Some(i) => weekday_name(i),
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tests;
