//! The alert that brings a publication (the workbook, the Watchtower study edition) to this
//! device: obtain it from the web (installed apps), download the official file or choose it.

use dioxus::prelude::*;
use theo_i18n::tr;
use theo_ui::*;

/// The three ways to get a publication. `links` are addresses of the jw.org links service (see
/// `workbook::links_url`): browsers may ask it, so even the web build can offer the official file.
/// Obtaining it directly is left out on the web (the file host sends no CORS headers, D-44).
#[component]
pub fn SourceNeeded(
    title: String,
    help: String,
    links: Vec<String>,
    lang: String,
    obtaining: bool,
    on_obtain: EventHandler<()>,
    on_file: EventHandler<(String, Vec<u8>)>,
    #[props(default)] onclose: Option<EventHandler<()>>,
) -> Element {
    let address = use_resource(use_reactive!(|links, lang| async move { crate::workbook::epub_address(&links, &lang).await }));
    let url = address().flatten();
    rsx! {
        Alert { tone: Tone::Info, title,
            Stack { gap: Gap::Sm,
                Text { {help} }
                Cluster { gap: Gap::Sm,
                    if !crate::platform::IS_WEB {
                        Button { variant: ButtonVariant::Primary, icon: Icon::Globe, loading: obtaining, disabled: obtaining, onclick: move |_| on_obtain.call(()), {tr("meetings-source-obtain")} }
                    }
                    if let Some(url) = url {
                        LinkButton { href: url, label: tr("meetings-source-download"), icon: Icon::Download }
                    }
                    FileButton { label: tr("meetings-source-upload"), icon: Icon::Upload, accept: ".epub", on_file: move |f| on_file.call(f) }
                    if let Some(close) = onclose {
                        Button { variant: ButtonVariant::Ghost, icon: Icon::Close, onclick: move |_| close.call(()), {tr("action-cancel")} }
                    }
                }
            }
        }
    }
}
