use crate::state::use_app_state;
use crate::{next_after_sign_in, Redirect, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

fn location_segments() -> Vec<Segment> {
    vec![
        Segment { value: "device".into(), label: tr("account-location-device"), icon: Some(Icon::Local) },
        Segment { value: "cloud".into(), label: tr("account-cloud"), icon: Some(Icon::Cloud) },
    ]
}

/// Log in.
#[component]
pub fn Login() -> Element {
    let mut state = use_app_state();
    let nav = navigator();
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut location = use_signal(|| "device".to_string());
    let mut error = use_signal(|| None::<String>);
    let mut submitted = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut forgot = use_signal(|| false);
    // The Cloud choice exists only in builds with a Cloud service (`cloud.rs`).
    let cloud = crate::cloud::available();

    // An installed app opened with an invite link (the web opens /join directly).
    if crate::platform::has_location_fragment() {
        return rsx! { Redirect { to: Route::Join {} } };
    }
    if state.session.read().is_some() {
        return rsx! { Redirect { to: next_after_sign_in(&state) } };
    }

    let user_err = (submitted() && username().trim().is_empty()).then(|| tr("account-enter-username"));
    let pass_err = (submitted() && password().is_empty()).then(|| tr("account-enter-password"));
    // This device: no account, each congregation opens with its own password.
    let device = !cloud || location() == "device";
    let has_local = state.has_device_congregations();

    rsx! {
        AuthLayout {
            title: tr("account-login-title"),
            subtitle: tr("account-login-subtitle"),
            // "Home" only exists in the browser; installed apps have no landing page (R-063).
            top: if crate::platform::IS_WEB {
                Some(rsx! { TextLink { icon: Icon::Home, onclick: move |_| { nav.push(Route::Landing {}); }, {tr("common-home")} } })
            } else {
                None
            },
            footer: rsx! {
                Stack { gap: Gap::Sm, align: Align::Center,
                    Cluster { justify: Justify::Center, gap: Gap::Xs,
                        {tr("account-no-account-yet")}
                        TextLink { onclick: move |_| { nav.push(Route::Signup {}); }, {tr("account-sign-up")} }
                    }
                    Cluster { justify: Justify::Center, gap: Gap::Xs,
                        {tr("account-got-invite")}
                        TextLink { onclick: move |_| { nav.push(Route::Join {}); }, {tr("account-join-congregation")} }
                    }
                    ActionButton {
                        action: Action::TryDemo,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| {
                            state.start_demo();
                            nav.push(Route::Unlock {});
                        },
                    }
                }
            },
            Form {
                onsubmit: move |_| {
                    if device {
                        state.open_device();
                        nav.replace(if has_local { Route::Unlock {} } else { Route::NewCongregation {} });
                        return;
                    }
                    submitted.set(true);
                    if username().trim().is_empty() || password().is_empty() {
                        return;
                    }
                    busy.set(true);
                    spawn(async move {
                        // Let the spinner appear before the (deliberately slow) key derivation.
                        theo_ui::sleep(std::time::Duration::from_millis(60)).await;
                        let result = state.sign_in_cloud(&username(), &password()).await;
                        busy.set(false);
                        match result {
                            Ok(()) => { nav.replace(next_after_sign_in(&state)); }
                            Err(e) => error.set(Some(e.to_string())),
                        }
                    });
                },
                full_width_actions: true,
                actions: rsx! {
                    if device && has_local {
                        ActionButton { action: Action::Unlock, label: tr("account-open-on-device"), kind: ButtonKind::Submit, full_width: true }
                    } else if device {
                        ActionButton { action: Action::Add, label: tr("account-create-on-device"), kind: ButtonKind::Submit, full_width: true }
                    } else {
                        ActionButton { action: Action::SignIn, kind: ButtonKind::Submit, full_width: true, loading: busy() }
                    }
                },
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if cloud {
                    Segmented { value: location(), options: location_segments(), onchange: move |v| location.set(v) }
                }
                if device {
                    Text { tone: TextTone::Muted, {tr(if has_local { "account-device-login-help" } else { "account-device-none" })} }
                } else {
                    Field { label: tr("account-username"), required: true, error: user_err.clone(),
                        TextInput { value: username(), oninput: move |v| username.set(v), autocomplete: "username", icon: Icon::User, invalid: user_err.is_some(), autofocus: true }
                    }
                    Field { label: tr("account-password"), required: true, error: pass_err.clone(),
                        PasswordInput { value: password(), oninput: move |v| password.set(v), autocomplete: "current-password", invalid: pass_err.is_some() }
                    }
                    if forgot() {
                        Alert { tone: Tone::Info, title: tr("account-forgot-password"), {tr("account-forgot-password-help")} }
                    } else {
                        TextLink { onclick: move |_| forgot.set(true), {tr("account-forgot-password")} }
                    }
                }
            }
        }
    }
}

/// Sign up.
#[component]
pub fn Signup() -> Element {
    let mut state = use_app_state();
    let nav = navigator();
    let mut name = use_signal(String::new);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut location = use_signal(|| "device".to_string());
    let mut error = use_signal(|| None::<String>);
    let mut submitted = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let cloud = crate::cloud::available();

    if state.session.read().is_some() {
        return rsx! { Redirect { to: next_after_sign_in(&state) } };
    }

    let score = crate::password::strength(&password(), &[username().trim(), name().trim()]);
    // This device: no account to make; the wizard asks who you are in the congregation.
    let device = !cloud || location() == "device";
    let s = submitted();
    let name_err = (s && name().trim().is_empty()).then(|| tr("account-enter-name"));
    let user_err = (s && username().trim().len() < 3).then(|| tr("account-username-too-short"));
    let pass_err = (s && score < 3).then(|| tr("account-password-too-weak"));
    let confirm_err = (s && confirm() != password()).then(|| tr("account-passwords-differ"));

    rsx! {
        AuthLayout {
            title: tr("account-signup-title"),
            subtitle: tr("account-signup-subtitle"),
            // "Home" only exists in the browser; installed apps have no landing page (R-063).
            top: if crate::platform::IS_WEB {
                Some(rsx! { TextLink { icon: Icon::Home, onclick: move |_| { nav.push(Route::Landing {}); }, {tr("common-home")} } })
            } else {
                None
            },
            footer: rsx! {
                Cluster { justify: Justify::Center, gap: Gap::Xs,
                    {tr("account-have-account")}
                    TextLink { onclick: move |_| { nav.push(Route::Login {}); }, {tr("account-log-in")} }
                }
            },
            Form {
                onsubmit: move |_| {
                    if device {
                        state.open_device();
                        nav.replace(Route::NewCongregation {});
                        return;
                    }
                    submitted.set(true);
                    let invalid = name().trim().is_empty()
                        || username().trim().len() < 3
                        || crate::password::strength(&password(), &[username().trim(), name().trim()]) < 3
                        || confirm() != password();
                    if invalid {
                        return;
                    }
                    busy.set(true);
                    spawn(async move {
                        theo_ui::sleep(std::time::Duration::from_millis(60)).await;
                        let result = state.sign_up_cloud(&username(), &name(), &password()).await;
                        busy.set(false);
                        match result {
                            Ok(()) => { nav.replace(Route::NewCongregation {}); }
                            Err(e) => error.set(Some(e.to_string())),
                        }
                    });
                },
                full_width_actions: true,
                actions: rsx! {
                    if device {
                        ActionButton { action: Action::Add, label: tr("account-create-on-device"), kind: ButtonKind::Submit, full_width: true }
                    } else {
                        ActionButton { action: Action::SignUp, kind: ButtonKind::Submit, full_width: true, loading: busy() }
                    }
                },
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if cloud {
                    Field { label: tr("account-where-account"),
                        help: if location() == "cloud" { tr("account-where-account-cloud-help") } else { tr("account-where-account-device-help") },
                        Segmented { value: location(), options: location_segments(), onchange: move |v| location.set(v) }
                    }
                }
                if device {
                    Alert { tone: Tone::Info, title: tr("account-no-account-needed"), {tr("account-device-signup-help")} }
                } else {
                    Field { label: tr("account-your-name"), required: true, error: name_err.clone(),
                        TextInput { value: name(), oninput: move |v| name.set(v), autocomplete: "name", invalid: name_err.is_some(), autofocus: true }
                    }
                    Field { label: tr("account-username"), required: true, error: user_err.clone(), help: tr("account-username-help"),
                        TextInput { value: username(), oninput: move |v| username.set(v), autocomplete: "username", icon: Icon::User, invalid: user_err.is_some() }
                    }
                    Field { label: tr("account-password"), required: true, error: pass_err.clone(), help: tr("account-password-help"),
                        PasswordInput { value: password(), oninput: move |v| password.set(v), autocomplete: "new-password", strength: Some(score), invalid: pass_err.is_some() }
                    }
                    Field { label: tr("account-repeat-password"), required: true, error: confirm_err.clone(),
                        PasswordInput { value: confirm(), oninput: move |v| confirm.set(v), autocomplete: "new-password", invalid: confirm_err.is_some() }
                    }
                }
            }
        }
    }
}
