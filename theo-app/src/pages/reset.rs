//! Set a new password with a password link (D-93). A manager made the link for a member who
//! forgot their password; the account keeps its username and its congregation.
//!
//! On the web the link opens this page, and its fragment (`#t=...&u=...`) is read once and
//! removed from the address bar. The installed apps have no web address: the link is pasted here.

use crate::state::use_app_state;
use crate::Route;
use dioxus::prelude::*;
use theo_core::invites::ResetLink;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

/// `/reset`
#[component]
pub fn ResetPassword() -> Element {
    let mut state = use_app_state();
    let nav = navigator();
    let toaster = use_toaster();
    let mut text = use_signal(|| crate::platform::take_location_fragment().unwrap_or_default());
    let mut name = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut submitted = use_signal(|| false);
    let mut busy = use_signal(|| false);

    let link = ResetLink::parse(&text());
    let username = link.as_ref().map(|l| l.username.clone()).unwrap_or_default();
    let score = crate::password::strength(&password(), &[username.as_str(), name().trim()]);
    let s = submitted();
    let link_err = (s && link.is_none()).then(|| tr("account-reset-paste"));
    let pass_err = (s && score < 3).then(|| tr("account-password-too-weak"));
    let confirm_err = (s && confirm() != password()).then(|| tr("account-passwords-differ"));
    let invalid = link_err.is_some() || pass_err.is_some() || confirm_err.is_some();

    rsx! {
        AuthLayout {
            title: tr("account-reset-title"),
            subtitle: tr("account-reset-subtitle"),
            top: if crate::platform::IS_WEB {
                Some(rsx! { TextLink { icon: Icon::Home, onclick: move |_| { nav.push(Route::Landing {}); }, {tr("common-home")} } })
            } else {
                None
            },
            footer: rsx! {
                Cluster { justify: Justify::Center, gap: Gap::Xs,
                    TextLink { onclick: move |_| { nav.push(Route::Login {}); }, {tr("account-log-in")} }
                }
            },
            Form {
                onsubmit: move |_| {
                    submitted.set(true);
                    let Some(link) = ResetLink::parse(&text()) else { return };
                    if crate::password::strength(&password(), &[link.username.as_str(), name().trim()]) < 3 || confirm() != password() {
                        return;
                    }
                    busy.set(true);
                    error.set(None);
                    spawn(async move {
                        // Let the spinner appear before the (deliberately slow) key derivation.
                        theo_ui::sleep(std::time::Duration::from_millis(60)).await;
                        let result = state.reset_cloud_password(&link, &name(), &password()).await;
                        busy.set(false);
                        match result {
                            Ok(()) => {
                                toaster.success(tr("account-reset-done"));
                                nav.replace(Route::Unlock {});
                            }
                            Err(e) => error.set(Some(e.to_string())),
                        }
                    });
                },
                full_width_actions: true,
                actions: rsx! { ActionButton { action: Action::Save, label: tr("account-reset-submit"), kind: ButtonKind::Submit, full_width: true, loading: busy(), disabled: invalid && submitted() } },
                if let Some(e) = error() {
                    Alert { tone: Tone::Error, "{e}" }
                }
                if !crate::cloud::available() {
                    Alert { tone: Tone::Warning, {tr("account-join-no-cloud")} }
                }
                Field { label: tr("account-reset-link"), required: true, error: link_err.clone(), help: tr("account-reset-link-help"),
                    TextInput { value: text(), oninput: move |v| { text.set(v); error.set(None); }, icon: Icon::Key, placeholder: "https://…/reset#t=…", invalid: link_err.is_some() }
                }
                if link.is_some() {
                    Alert { tone: Tone::Info, {tr!("account-reset-for", username = username.as_str())} }
                    Field { label: tr("account-your-name"), help: tr("account-reset-name-help"),
                        TextInput { value: name(), oninput: move |v| name.set(v), autocomplete: "name" }
                    }
                    Field { label: tr("account-new-password"), required: true, error: pass_err.clone(),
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
