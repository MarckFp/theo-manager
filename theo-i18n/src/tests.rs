use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// Tests that change the language take turns (it is global).
static LANGUAGE: Mutex<()> = Mutex::new(());

/// The messages of one `.ftl` source: id → the variables it uses. Terms (`-brand`) are kept
/// with their dash.
fn messages(source: &str) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in source.lines() {
        let starts_entry = line.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '-');
        if starts_entry && let Some((id, _)) = line.split_once('=') {
            current = Some(id.trim().to_string());
            out.entry(id.trim().to_string()).or_default();
        } else if line.starts_with('#') || line.trim().is_empty() {
            if !line.starts_with(' ') {
                current = None;
            }
            continue;
        }
        if let Some(id) = &current {
            let vars = out.entry(id.clone()).or_default();
            let mut rest = line;
            while let Some(i) = rest.find('$') {
                rest = &rest[i + 1..];
                let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
                if !name.is_empty() {
                    vars.insert(name);
                }
            }
        }
    }
    out
}

#[test]
fn every_file_is_valid_fluent() {
    for ((code, _), files) in LANGUAGES.iter().zip(SOURCES.iter()) {
        for (area, text) in AREAS.iter().zip(files.iter()) {
            if let Err((_, errors)) = FluentResource::try_new(text.to_string()) {
                panic!("{code}/{area}.ftl: {errors:?}");
            }
        }
    }
}

#[test]
fn every_language_has_every_text_with_the_same_variables() {
    for (a, area) in AREAS.iter().enumerate() {
        let english = messages(SOURCES[0][a]);
        for (l, (code, _)) in LANGUAGES.iter().enumerate().skip(1) {
            let other = messages(SOURCES[l][a]);
            let missing: Vec<&String> = english.keys().filter(|k| !other.contains_key(*k)).collect();
            let extra: Vec<&String> = other.keys().filter(|k| !english.contains_key(*k)).collect();
            assert!(missing.is_empty(), "{code}/{area}.ftl misses {missing:?}");
            assert!(extra.is_empty(), "{code}/{area}.ftl has ids English does not: {extra:?}");
            for (id, vars) in &english {
                let theirs = other.get(id).cloned().unwrap_or_default();
                assert_eq!(vars, &theirs, "{code}/{area}.ftl: {id} uses other variables");
            }
        }
    }
}

#[test]
fn ids_start_with_their_area_and_are_unique() {
    let mut seen: BTreeMap<String, &str> = BTreeMap::new();
    for (a, area) in AREAS.iter().enumerate() {
        for id in messages(SOURCES[0][a]).keys() {
            let ok = match *area {
                "dates" => id.starts_with("month-") || id.starts_with("weekday-") || id.starts_with("dates-"),
                "ui" => id.starts_with("ui-") || id.starts_with("action-"),
                other => id.starts_with(&format!("{other}-")) || id.starts_with('-'),
            };
            assert!(ok, "{area}.ftl: {id} should start with the area's name");
            if let Some(first) = seen.insert(id.clone(), area) {
                panic!("{id} is in {first}.ftl and {area}.ftl");
            }
        }
    }
}

/// Every id written in the code (`tr!("…"`, `tr("…"`, `tr_with("…"`) exists in English.
#[test]
fn every_id_in_the_code_exists() {
    let english: BTreeSet<String> = (0..AREAS.len()).flat_map(|a| messages(SOURCES[0][a]).into_keys()).collect();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
    let mut missing = Vec::new();
    for krate in ["theo-core", "theo-ui", "theo-app", "theo-db", "theo-crypto"] {
        let mut stack = vec![std::path::PathBuf::from(format!("{root}/{krate}/src"))];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for e in entries.flatten() {
                let path = e.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|x| x != "rs") {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else { continue };
                for marker in ["tr!(\"", "tr(\"", "tr_with(\""] {
                    let mut rest = text.as_str();
                    while let Some(i) = rest.find(marker) {
                        // `xtr(` is another function.
                        let before = rest[..i].chars().last();
                        rest = &rest[i + marker.len()..];
                        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                            continue;
                        }
                        let id: String = rest.chars().take_while(|c| *c != '"').collect();
                        if !english.contains(&id) {
                            missing.push(format!("{}: {id}", path.display()));
                        }
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "ids not in the English files:\n{}", missing.join("\n"));
}

#[test]
fn falls_back_to_english_then_to_the_id_and_chooses_plurals() {
    let _turn = LANGUAGE.lock().unwrap_or_else(|e| e.into_inner());
    set_language("es-MX");
    assert_eq!(language(), "es");
    assert_eq!(month_name(1), "enero");
    assert_eq!(weekday_from_english("Thursday"), "jueves");
    assert_eq!(tr("no-such-text"), "no-such-text");
    assert_eq!(tr!("common-people-count", count = 1), "1 persona");
    assert_eq!(tr!("common-people-count", count = 3), "3 personas");
    set_language("de");
    assert_eq!(weekday_name(0), "Montag");
    set_language("xx");
    assert_eq!(language(), "en");
    assert_eq!(tr!("common-people-count", count = 1), "1 person");
    assert_eq!(tr!("common-people-count", count = 2), "2 people");
    assert_eq!(supported("fr-CA"), Some("fr"));
    assert_eq!(supported("it"), None);
    set_language("en");
}

#[test]
fn capitalize_makes_the_first_letter_upper_case() {
    assert_eq!(capitalize("jeudi"), "Jeudi");
    assert_eq!(capitalize("élection"), "Élection");
    assert_eq!(capitalize("Monday"), "Monday");
    assert_eq!(capitalize(""), "");
}
