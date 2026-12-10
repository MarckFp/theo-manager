use crate::state::{use_app_state, CongregationDraft, MeetingSlot, StorageMode};
use crate::{Redirect, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

/// The number of steps of the wizard (see [`steps`]).
const STEPS: usize = 6;
/// The steps a congregation from an export file skips (its details and meetings come from it).
const STORAGE_STEP: usize = 3;

/// The names of the steps, in the language in use.
fn steps() -> Vec<String> {
    vec![
        tr("account-step-start"),
        tr("common-congregation"),
        tr("common-meetings"),
        tr("account-step-storage"),
        tr("account-step-security"),
        tr("account-step-review"),
    ]
}

fn options(list: &[(&str, &str)]) -> Vec<SelectOption> {
    list.iter().map(|(v, l)| SelectOption::new(*v, *l)).collect()
}

pub(super) fn languages() -> Vec<SelectOption> {
    options(&[
        ("en", "English"),
        ("es", "Español"),
        ("fr", "Français"),
        ("de", "Deutsch"),
        ("it", "Italiano"),
        ("pt", "Português"),
        ("nl", "Nederlands"),
        ("da", "Dansk"),
        ("pl", "Polski"),
        ("ro", "Română"),
    ])
}

/// Every zone of the list, with the device's own first when the list does not have it.
pub(super) fn time_zones() -> Vec<SelectOption> {
    let mut v: Vec<SelectOption> = crate::time_zones::TIME_ZONES.iter().map(|z| SelectOption::new(*z, crate::time_zones::label(z))).collect();
    if let Some(own) = crate::time_zones::device_zone().filter(|z| !crate::time_zones::TIME_ZONES.contains(&z.as_str())) {
        v.insert(0, SelectOption::new(own.clone(), crate::time_zones::label(&own)));
    }
    v
}

/// Days stored in English (`"Thursday"`), shown in the language in use (with a capital letter:
/// "Jueves", not "jueves").
fn days(list: &[&str]) -> Vec<SelectOption> {
    list.iter().map(|d| SelectOption::new(*d, theo_i18n::capitalize(&theo_i18n::weekday_from_english(d)))).collect()
}

pub(super) fn weekdays() -> Vec<SelectOption> {
    days(&["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"])
}

pub(super) fn weekend_days() -> Vec<SelectOption> {
    days(&["Saturday", "Sunday"])
}

/// Create a congregation: from zero (the minimum data) or from an export file (its data), then
/// Local or Cloud, then the congregation password.
#[component]
pub fn NewCongregation() -> Element {
    let mut state = use_app_state();
    let nav = navigator();
    let toaster = use_toaster();

    let mut step = use_signal(|| 0usize);
    let mut tried = use_signal(|| false);
    // Step 0: from zero, or from an export file (opened with its password on "Next").
    let mut start = use_signal(|| "new".to_string());
    let mut file = use_signal(|| None::<(String, Vec<u8>)>);
    let mut file_password = use_signal(String::new);
    let mut file_error = use_signal(|| None::<String>);
    let mut opening = use_signal(|| false);
    let mut imported = use_signal(|| None::<crate::backup::Backup>);
    // Step 1
    let mut name = use_signal(String::new);
    let mut number = use_signal(String::new);
    // The device's language when the list has it (the meeting language, for the workbook).
    let mut language = use_signal(|| {
        let device = crate::prefs::device_language_code();
        if languages().iter().any(|o| o.value == device) { device } else { "en".to_string() }
    });
    let mut tz = use_signal(crate::time_zones::default_zone);
    // About you: the creator becomes a person of the congregation (All users), its administrator.
    let account_name = state.account().map(|a| a.display_name).unwrap_or_default();
    let mut my_first = use_signal(|| account_name.split_whitespace().next().unwrap_or("").to_string());
    let mut my_last = use_signal(|| account_name.split_whitespace().skip(1).collect::<Vec<_>>().join(" "));
    let mut my_gender = use_signal(String::new);
    // Step 2
    let mut mid_day = use_signal(|| "Thursday".to_string());
    let mut mid_time = use_signal(|| "19:00".to_string());
    let mut wk_day = use_signal(|| "Sunday".to_string());
    let mut wk_time = use_signal(|| "10:00".to_string());
    // Step 3
    let mut mode = use_signal(|| "local".to_string());
    // A Cloud congregation lives on the signed-in Cloud account's server: no address to type.
    let cloud_server = state.cloud_server();
    let has_cloud = cloud_server.is_some();
    // The Cloud choice exists only in builds with a Cloud service (`cloud.rs`).
    let cloud_build = crate::cloud::available();
    // Step 4
    let mut generated = use_signal(crate::password::generate);
    let mut own = use_signal(|| false);
    let mut custom = use_signal(String::new);
    let mut custom2 = use_signal(String::new);
    let mut saved = use_signal(|| false);
    let mut creating = use_signal(|| false);

    if state.session.read().is_none() {
        return rsx! { Redirect { to: Route::Login {} } };
    }

    let has_any = !state.my_congregations().is_empty();
    let score = crate::password::strength(&custom(), &[name().trim()]);
    let t = tried();
    let name_err = (t && step() == 1 && name().trim().is_empty()).then(|| tr("account-enter-congregation-name"));
    let first_err = (t && step() == 1 && my_first().trim().is_empty()).then(|| tr("account-enter-first-name"));
    let last_err = (t && step() == 1 && my_last().trim().is_empty()).then(|| tr("account-enter-last-name"));
    let gender_err = (t && step() == 1 && my_gender().is_empty()).then(|| tr("account-choose-one"));
    let custom_err = (t && step() == 4 && own() && !crate::password::meets_rules(&custom())).then(|| tr("account-password-rules-unmet"));
    let custom2_err = (t && step() == 4 && own() && custom2() != custom()).then(|| tr("account-passwords-differ"));
    let saved_err = (t && step() == 4 && !saved()).then(|| tr("account-confirm-saved"));

    let step_valid = move |s: usize| -> bool {
        match s {
            0 => start() == "new" || (file().is_some() && !file_password().is_empty()),
            1 => !name().trim().is_empty() && !my_first().trim().is_empty() && !my_last().trim().is_empty() && !my_gender().is_empty(),
            3 => mode() == "local" || has_cloud,
            4 => saved() && if own() { crate::password::meets_rules(&custom()) && custom2() == custom() } else { !generated().is_empty() },
            _ => true,
        }
    };

    let storage = if mode() == "cloud" { StorageMode::Cloud { server: cloud_server.clone().unwrap_or_default() } } else { StorageMode::Local };
    let create_server = cloud_server.clone().unwrap_or_default();
    let final_password = if own() { custom() } else { generated() };
    let is_last = step() + 1 == STEPS;
    let from_file = start() == "import";
    let file_missing = (t && step() == 0 && from_file && file().is_none()).then(|| tr("settings-choose-backup"));
    let chosen = file().map(|(n, b)| tr!("settings-file-size", name = n, size = b.len().div_ceil(1024))).unwrap_or_else(|| tr("settings-no-file"));

    rsx! {
        WizardLayout {
            title: tr("account-wizard-title"),
            subtitle: tr("account-wizard-subtitle"),
            steps: steps(),
            current: step(),
            top: rsx! {
                if has_any {
                    TextLink { icon: Icon::Close, onclick: move |_| { nav.go_back(); }, {tr("account-cancel")} }
                } else {
                    TextLink { icon: Icon::SignOut, onclick: move |_| { state.sign_out(); nav.replace(Route::Landing {}); }, {tr("account-sign-out")} }
                }
            },
            Form {
                onsubmit: move |_| {
                    tried.set(true);
                    if !step_valid(step()) {
                        // Cloud without a Cloud account: say why Next does nothing.
                        if step() == 3 && mode() == "cloud" {
                            toaster.error(tr("account-cloud-account-needed"));
                        }
                        return;
                    }
                    tried.set(false);
                    // From an export file: open it (its password is checked here), take its
                    // details and meetings, and go on with storage.
                    if step() == 0 && start() == "import" {
                        if imported().is_some() {
                            step.set(STORAGE_STEP);
                            return;
                        }
                        let Some((_, bytes)) = file() else { return };
                        opening.set(true);
                        spawn(async move {
                            // Let the spinner appear before the (deliberately slow) key derivation.
                            theo_ui::sleep(std::time::Duration::from_millis(60)).await;
                            match crate::backup::open(&bytes, &file_password()) {
                                Ok(b) => {
                                    name.set(b.details.name.clone());
                                    number.set(b.details.number.clone());
                                    language.set(b.details.language.clone());
                                    tz.set(b.details.time_zone.clone());
                                    mid_day.set(b.details.midweek.day.clone());
                                    mid_time.set(b.details.midweek.time.clone());
                                    wk_day.set(b.details.weekend.day.clone());
                                    wk_time.set(b.details.weekend.time.clone());
                                    imported.set(Some(b));
                                    step.set(STORAGE_STEP);
                                }
                                Err(e) => file_error.set(Some(e)),
                            }
                            opening.set(false);
                        });
                        return;
                    }
                    if step() == 0 {
                        imported.set(None);
                    }
                    if step() + 1 < STEPS {
                        step.set(step() + 1);
                        return;
                    }
                    let mode = if mode() == "cloud" { StorageMode::Cloud { server: create_server.clone() } } else { StorageMode::Local };
                    let password = if own() { custom() } else { generated() };
                    let draft = CongregationDraft {
                        name: name(),
                        number: number(),
                        language: language(),
                        time_zone: tz(),
                        midweek: MeetingSlot { day: mid_day(), time: mid_time() },
                        weekend: MeetingSlot { day: wk_day(), time: wk_time() },
                        mode,
                        password,
                        my_first_name: my_first(),
                        my_last_name: my_last(),
                        // From a file the people come from it (you are linked to its owner).
                        my_gender: if imported().is_some() && my_gender().is_empty() { "male".into() } else { my_gender() },
                    };
                    let from = imported();
                    creating.set(true);
                    spawn(async move {
                        // Let the spinner appear before the (deliberately slow) key derivation.
                        theo_ui::sleep(std::time::Duration::from_millis(60)).await;
                        let result = state.create_congregation(draft).await;
                        creating.set(false);
                        match result {
                            Ok(_) => {
                                match from {
                                    Some(b) => {
                                        let people = b.directory.people.len();
                                        state.restore(b);
                                        toaster.success(tr!("account-congregation-ready-imported", name = name().trim(), count = people));
                                    }
                                    None => toaster.success(tr!("account-congregation-ready", name = name().trim())),
                                }
                                nav.replace(Route::Dashboard {});
                            }
                            Err(e) => toaster.error(tr!("account-congregation-not-created", error = e)),
                        }
                    });
                },
                actions: rsx! {
                    if step() > 0 {
                        ActionButton {
                            action: Action::Back,
                            onclick: move |_| {
                                tried.set(false);
                                // From a file, storage comes right after the start.
                                step.set(if imported().is_some() && step() == STORAGE_STEP { 0 } else { step() - 1 });
                            },
                        }
                    }
                    ActionButton { action: if is_last { Action::Finish } else { Action::Next }, kind: ButtonKind::Submit, loading: creating() || opening() }
                },
                match step() {
                    0 => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-start-title")} }
                        ChoiceCards {
                            value: start(),
                            onchange: move |v| start.set(v),
                            choices: vec![
                                Choice { value: "new".into(), title: tr("account-start-new"), icon: Icon::Sparkles,
                                    description: tr("account-start-new-help") },
                                Choice { value: "import".into(), title: tr("account-start-import"), icon: Icon::Upload,
                                    description: tr("account-start-import-help") },
                            ],
                        }
                        if from_file {
                            Field { label: tr("settings-export-file"), required: true, error: file_missing.clone(),
                                Cluster { gap: Gap::Sm,
                                    FileButton {
                                        label: tr("settings-choose-file"),
                                        icon: Icon::Upload,
                                        accept: ".{crate::backup::EXTENSION}",
                                        on_file: move |f| { file.set(Some(f)); imported.set(None); file_error.set(None); },
                                    }
                                    Text { tone: TextTone::Small, "{chosen}" }
                                }
                            }
                            Field { label: tr("settings-file-password"), required: true, error: file_error(),
                                PasswordInput {
                                    value: file_password(),
                                    autocomplete: "current-password",
                                    invalid: file_error().is_some(),
                                    oninput: move |v| { file_password.set(v); imported.set(None); file_error.set(None); },
                                }
                            }
                        }
                    },
                    1 => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-about-congregation")} }
                        Field { label: tr("account-congregation-name"), required: true, error: name_err.clone(),
                            TextInput { value: name(), oninput: move |v| name.set(v), placeholder: tr("account-congregation-name-example"), invalid: name_err.is_some(), autofocus: true }
                        }
                        Field { label: tr("account-congregation-number"), help: tr("account-congregation-number-help"),
                            TextInput { value: number(), oninput: move |v| number.set(v), kind: InputKind::Digits }
                        }
                        Grid { cols: 2,
                            Field { label: tr("account-meeting-language"), required: true, help: tr("account-meeting-language-help"),
                                Select { value: language(), options: languages(), onchange: move |v| language.set(v) }
                            }
                            Field { label: tr("account-time-zone"), required: true,
                                Select { value: tz(), options: time_zones(), onchange: move |v| tz.set(v) }
                            }
                        }
                        Heading { level: HeadingLevel::H3, {tr("account-about-you")} }
                        Text { tone: TextTone::Muted, {tr("account-about-you-help")} }
                        Grid { cols: 2,
                            Field { label: tr("account-your-first-name"), required: true, error: first_err.clone(),
                                TextInput { value: my_first(), oninput: move |v| my_first.set(v), invalid: first_err.is_some() }
                            }
                            Field { label: tr("account-your-last-name"), required: true, error: last_err.clone(),
                                TextInput { value: my_last(), oninput: move |v| my_last.set(v), invalid: last_err.is_some() }
                            }
                        }
                        Field { label: tr("common-gender"), required: true, error: gender_err.clone(),
                            Select {
                                value: my_gender(),
                                invalid: gender_err.is_some(),
                                options: vec![SelectOption::new("", tr("account-choose")), SelectOption::new("male", tr("common-gender-male")), SelectOption::new("female", tr("common-gender-female"))],
                                onchange: move |v| my_gender.set(v),
                            }
                        }
                    },
                    2 => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-meeting-times")} }
                        Text { tone: TextTone::Muted, {tr("account-meeting-times-help")} }
                        Grid { cols: 2,
                            Field { label: tr("common-midweek-meeting"), required: true,
                                Select { value: mid_day(), options: weekdays(), onchange: move |v| mid_day.set(v) }
                            }
                            Field { label: tr("common-time"), required: true,
                                TextInput { value: mid_time(), oninput: move |v| mid_time.set(v), kind: InputKind::Time, icon: Icon::Clock }
                            }
                            Field { label: tr("common-weekend-meeting"), required: true,
                                Select { value: wk_day(), options: weekend_days(), onchange: move |v| wk_day.set(v) }
                            }
                            Field { label: tr("common-time"), required: true,
                                TextInput { value: wk_time(), oninput: move |v| wk_time.set(v), kind: InputKind::Time, icon: Icon::Clock }
                            }
                        }
                    },
                    3 => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-where-data")} }
                        ChoiceCards {
                            value: mode(),
                            onchange: move |v| mode.set(v),
                            choices: {
                                let mut c = vec![Choice { value: "local".into(), title: tr("account-local"), icon: Icon::Local,
                                    description: tr("account-local-choice-help") }];
                                if cloud_build {
                                    c.push(Choice { value: "cloud".into(), title: tr("account-cloud"), icon: Icon::Cloud,
                                        description: tr("account-cloud-choice-help") });
                                }
                                c
                            },
                        }
                        if mode() == "cloud" {
                            // The server's address is never shown (it is not for users to see).
                            if has_cloud {
                                Alert { tone: Tone::Info, title: tr("account-on-server"),
                                    {tr("account-on-server-help")}
                                }
                            } else {
                                Alert { tone: Tone::Warning, title: tr("account-cloud-account-needed"),
                                    Stack { gap: Gap::Sm,
                                        {tr("account-cloud-account-needed-help")}
                                        Cluster {
                                            ActionButton {
                                                action: Action::Add,
                                                variant: ButtonVariant::Secondary,
                                                label: tr("account-cloud-use-account"),
                                                onclick: move |_| {
                                                    state.sign_out();
                                                    nav.replace(Route::Signup {});
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                    4 => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-congregation-password")} }
                        Alert { tone: Tone::Warning, title: tr("account-no-recovery"),
                            {tr("account-no-recovery-help")}
                        }
                        if !own() {
                            Stack { gap: Gap::Sm,
                                Text { tone: TextTone::Strong, {tr("account-generated-password")} }
                                Code { "{generated}" }
                                Cluster {
                                    super::CopyButton { text: generated() }
                                    ActionButton { action: Action::Regenerate, onclick: move |_| generated.set(crate::password::generate()) }
                                }
                            }
                        }
                        Switch {
                            checked: own(),
                            onchange: move |v| own.set(v),
                            label: tr("account-own-password"),
                            description: tr("account-own-password-help"),
                        }
                        if own() {
                            Field { label: tr("account-password"), required: true, error: custom_err.clone(),
                                PasswordInput { value: custom(), oninput: move |v| custom.set(v), autocomplete: "new-password", strength: Some(score), invalid: custom_err.is_some() }
                                RuleChecklist { rules: crate::password::rules(&custom()) }
                            }
                            Field { label: tr("account-repeat-password"), required: true, error: custom2_err.clone(),
                                PasswordInput { value: custom2(), oninput: move |v| custom2.set(v), autocomplete: "new-password", invalid: custom2_err.is_some() }
                            }
                        }
                        Field { label: tr("account-confirmation"), error: saved_err.clone(),
                            Checkbox { checked: saved(), onchange: move |v| saved.set(v), label: tr("account-saved-password-check") }
                        }
                    },
                    _ => rsx! {
                        Heading { level: HeadingLevel::H3, {tr("account-check-and-create")} }
                        ItemList {
                            items: vec![
                                ListEntry { icon: Icon::Congregation, title: name().trim().to_string(), subtitle: if number().is_empty() { tr("account-no-number") } else { tr!("account-number", number = number()) }, meta: languages().into_iter().find(|o| o.value == language()).map(|o| o.label).unwrap_or_else(|| language().to_uppercase()) },
                                ListEntry { icon: Icon::Meetings, title: tr!("account-review-midweek", day = theo_i18n::weekday_from_english(&mid_day()), time = mid_time()), subtitle: tr!("account-review-weekend", day = theo_i18n::weekday_from_english(&wk_day()), time = wk_time()), meta: tz() },
                                ListEntry { icon: storage.icon(), title: storage.label(), subtitle: match &storage { StorageMode::Cloud { .. } => tr("account-on-server"), StorageMode::Local => tr("account-nothing-leaves-device") }, meta: String::new() },
                                ListEntry { icon: Icon::Key, title: tr("account-congregation-password"), subtitle: if own() { tr("account-own-password-short") } else { tr("account-generated-passphrase") }, meta: tr!("account-characters", count = final_password.chars().count()) },
                            ],
                        }
                        if let Some(b) = imported() {
                            Alert { tone: Tone::Info, title: tr!("account-review-imported", count = b.directory.people.len()),
                                {tr("account-review-imported-help")}
                            }
                        }
                    },
                }
            }
        }
    }
}
