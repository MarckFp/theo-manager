//! One HTTP POST, the same way on every platform: `fetch` in the browser, `ureq` on a background
//! thread on desktop and phone (so the app does not freeze while it waits).

use crate::DbError;

/// POSTs `body` to `url` with `headers`. Returns the status and the body text. Any status is
/// returned (the caller decides); only a failed connection is an error.
pub(crate) async fn post(url: &str, headers: &[(&str, String)], body: String) -> Result<(u16, String), DbError> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let fail = |_| DbError::Storage(theo_i18n::tr("account-net-unreachable"));
        // A browser hides why a request failed: no network, a wrong address, or a server that
        // does not allow this app's address (CORS) all look the same.
        let unreachable = |_| {
            let origin = web_sys::window().and_then(|w| w.location().origin().ok()).unwrap_or_default();
            DbError::Unreachable(theo_i18n::tr!("account-net-unreachable-cors", origin = origin))
        };
        let opts = web_sys::RequestInit::new();
        opts.set_method("POST");
        opts.set_body(&wasm_bindgen::JsValue::from_str(&body));
        let h = web_sys::Headers::new().map_err(fail)?;
        for (k, v) in headers {
            h.set(k, v).map_err(fail)?;
        }
        opts.set_headers(&h);
        let request = web_sys::Request::new_with_str_and_init(url, &opts).map_err(fail)?;
        let window = web_sys::window().ok_or_else(|| DbError::Storage(theo_i18n::tr("account-net-no-window")))?;
        let resp = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request)).await.map_err(unreachable)?;
        let resp: web_sys::Response = resp.dyn_into().map_err(fail)?;
        let status = resp.status();
        let text = wasm_bindgen_futures::JsFuture::from(resp.text().map_err(fail)?).await.map_err(fail)?;
        Ok((status, text.as_string().unwrap_or_default()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let url = url.to_string();
        let headers: Vec<(String, String)> = headers.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        let (tx, rx) = futures_channel::oneshot::channel();
        std::thread::spawn(move || {
            let result = (|| -> Result<(u16, String), String> {
                let agent = agent(false);
                let mut req = agent.post(&url);
                for (k, v) in &headers {
                    req = req.header(k.as_str(), v.as_str());
                }
                let mut resp = req.send(body).map_err(|e| hide_address(&e.to_string(), &url))?;
                let status = resp.status().as_u16();
                let text = resp.body_mut().with_config().limit(256 * 1024 * 1024).read_to_string().map_err(|e| e.to_string())?;
                Ok((status, text))
            })();
            let _ = tx.send(result);
        });
        rx.await.map_err(|_| DbError::Storage(theo_i18n::tr("account-net-stopped")))?.map_err(|e| DbError::Unreachable(theo_i18n::tr!("account-net-unreachable-detail", error = e.to_string())))
    }
}

/// An error text without the server's address (the URL, or just its host): users never see it.
#[cfg(not(target_arch = "wasm32"))]
fn hide_address(text: &str, url: &str) -> String {
    let host = url.split("://").nth(1).unwrap_or(url).split(['/', ':']).next().unwrap_or_default();
    let text = text.replace(url, "server");
    if host.is_empty() { text } else { text.replace(host, "server") }
}

/// The HTTP client for desktop and phone: TLS through rustls on *ring*, with the Mozilla root
/// certificates built in. `status_as_error` turns a 4xx or 5xx answer into an error.
///
/// rustls 0.23.48 marks the *ring* provider deprecated because it has no post-quantum key
/// exchange. The alternative, aws-lc-rs, needs a C toolchain for every Android and iOS target.
/// Revisit when moving to rustls 0.24 or when the release builds can compile aws-lc-sys.
#[cfg(not(target_arch = "wasm32"))]
#[allow(deprecated)]
pub fn agent(status_as_error: bool) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::Rustls)
        .root_certs(ureq::tls::RootCerts::WebPki)
        .unversioned_rustls_crypto_provider(std::sync::Arc::new(rustls::crypto::ring::default_provider()))
        .build();
    ureq::Agent::config_builder().tls_config(tls).http_status_as_error(status_as_error).build().into()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::hide_address;

    #[test]
    fn error_texts_do_not_name_the_server() {
        let url = "https://db.example.org/signin";
        let shown = hide_address("io: failed to lookup address db.example.org: no such host (https://db.example.org/signin)", url);
        assert!(!shown.contains("example"), "{shown}");
        assert!(shown.contains("no such host"));
    }
}
