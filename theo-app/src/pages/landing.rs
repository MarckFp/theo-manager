use crate::state::use_app_state;
use crate::{Redirect, Route};
use dioxus::prelude::*;
use theo_ui::*;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_i18n::tr;

/// Public landing page, web only (R-063). Signed-in users go straight to `/app`;
/// installed apps (desktop, mobile, and the web app installed as a PWA) open on the log-in screen.
#[component]
pub fn Landing() -> Element {
    let mut state = use_app_state();
    let nav = navigator();
    if state.session.read().is_some() {
        return rsx! { Redirect { to: Route::Dashboard {} } };
    }
    if !crate::platform::IS_WEB || crate::platform::is_installed_web_app() {
        return rsx! { Redirect { to: Route::Login {} } };
    }

    rsx! {
        PublicLayout {
            brand: tr("common-app-name"),
            footer: tr("account-landing-footer"),
            actions: rsx! {
                ActionButton { action: Action::SignIn, variant: ButtonVariant::Ghost, onclick: move |_| { nav.push(Route::Login {}); } }
                ActionButton { action: Action::SignUp, onclick: move |_| { nav.push(Route::Signup {}); } }
            },
            Hero {
                eyebrow: tr("account-landing-hero-eyebrow"),
                title: tr("account-landing-hero-title"),
                subtitle: tr("account-landing-hero-subtitle"),
                note: tr("account-landing-hero-note"),
                actions: rsx! {
                    ActionButton { action: Action::SignUp, label: tr("account-landing-get-started"), onclick: move |_| { nav.push(Route::Signup {}); } }
                    ActionButton {
                        action: Action::TryDemo,
                        onclick: move |_| {
                            state.start_demo();
                            nav.push(Route::Unlock {});
                        },
                    }
                },
                visual: rsx! { Illustration { kind: IllustrationKind::Devices } },
            }

            Section {
                eyebrow: tr("account-landing-how-eyebrow"),
                title: tr("account-landing-how-title"),
                subtitle: tr("account-landing-how-subtitle"),
                Grid { cols: 3,
                    StepCard { number: 1, icon: Icon::SignUp, title: tr("account-signup-title"), text: tr("account-landing-step1") }
                    StepCard { number: 2, icon: Icon::Congregation, title: tr("account-landing-step2-title"), text: tr("account-landing-step2") }
                    StepCard { number: 3, icon: Icon::Assignment, title: tr("account-landing-step3-title"), text: tr("account-landing-step3") }
                }
            }

            Section {
                muted: true,
                eyebrow: tr("account-landing-features-eyebrow"),
                title: tr("account-landing-features-title"),
                Grid { cols: 3,
                    FeatureCard { icon: Icon::Meetings, title: tr("account-landing-feature-meetings"), text: tr("account-landing-feature-meetings-text") }
                    FeatureCard { icon: Icon::Audio, title: tr("account-landing-feature-duties"), text: tr("account-landing-feature-duties-text") }
                    FeatureCard { icon: Icon::Map, title: tr("common-territories"), text: tr("account-landing-feature-territories-text") }
                    FeatureCard { icon: Icon::PublicTalk, title: tr("account-nav-public-talks"), text: tr("account-landing-feature-talks-text") }
                    FeatureCard { icon: Icon::Footprints, title: tr("account-landing-feature-service"), text: tr("account-landing-feature-service-text") }
                    FeatureCard { icon: Icon::Mobile, title: tr("account-landing-feature-devices"), text: tr("account-landing-feature-devices-text") }
                }
            }

            Section {
                eyebrow: tr("account-landing-privacy-eyebrow"),
                title: tr("account-landing-privacy-title"),
                subtitle: tr("account-landing-privacy-subtitle"),
                Grid { cols: 2,
                    Illustration { kind: IllustrationKind::Encryption }
                    CheckList {
                        items: vec![
                            tr("account-landing-privacy-1"),
                            tr("account-landing-privacy-2"),
                            tr("account-landing-privacy-3"),
                            tr("account-landing-privacy-4"),
                            tr("account-landing-privacy-5"),
                        ],
                    }
                }
            }

            Section {
                muted: true,
                eyebrow: tr("account-landing-choice-eyebrow"),
                title: tr("account-landing-choice-title"),
                Grid { cols: 2,
                    CompareCard {
                        icon: Icon::Local,
                        title: tr("account-local"),
                        tagline: tr("account-landing-local-tagline"),
                        points: vec![
                            tr("account-landing-local-1"),
                            tr("account-nothing-leaves-device"),
                            tr("account-landing-local-3"),
                        ],
                    }
                    CompareCard {
                        icon: Icon::Cloud,
                        title: tr("account-cloud"),
                        tagline: tr("account-landing-cloud-tagline"),
                        highlighted: true,
                        points: vec![
                            tr("account-landing-cloud-1"),
                            tr("account-landing-cloud-2"),
                            tr("account-landing-cloud-3"),
                        ],
                    }
                }
            }

            Section {
                eyebrow: tr("account-landing-glance-eyebrow"),
                title: tr("account-landing-glance-title"),
                subtitle: tr("account-landing-glance-subtitle"),
                Grid { cols: 3,
                    Card { title: tr("account-nav-attendance"), icon: Icon::Chart,
                        BarChart { data: crate::mock::attendance(), highlight_last: true }
                    }
                    Card { title: tr("account-landing-active-publishers"), icon: Icon::Users,
                        StatTile { label: tr("common-this-month"), value: "84", icon: Icon::Users, delta: "+3", trend: Trend::Up }
                        Sparkline { values: crate::mock::publishers_trend() }
                    }
                    Card { title: tr("common-my-assignments"), icon: Icon::Assignment,
                        ItemList { items: crate::mock::my_assignments() }
                    }
                }
            }
        }
    }
}
