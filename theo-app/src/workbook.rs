//! The workbook reader lives in `theo-core` (parsing only, no network). This module adds the
//! download, which needs the platform's network access.

pub use theo_core::workbook::*;

/// Downloads and reads the workbook of `issue` in `lang`. Desktop and phone: directly, in the
/// background. Web: the links service allows browsers but the EPUB host (`cfp2.jw-cdn.org`)
/// sends no CORS headers, so the browser would always block the file, and there is no relay
/// server on purpose (D-44). The web build therefore only looks up the address and returns it in
/// the error, so the user downloads the file and picks it (R-035), without a request that is
/// bound to fail.
pub async fn download(issue: &str, lang: &str) -> Result<Workbook, DownloadError> {
    let fail = |message: String, epub_url: Option<String>| DownloadError { message, epub_url };
    let links = crate::platform::fetch_bytes(&links_url(issue, lang)).await.map_err(|e| fail(theo_i18n::tr!("meetings-workbook-error-unreachable", error = e.to_string()), None))?;
    let url = epub_url_from_links(&String::from_utf8_lossy(&links), lang).ok_or_else(|| fail(theo_i18n::tr("meetings-workbook-error-not-available"), None))?;
    if cfg!(target_arch = "wasm32") {
        return Err(fail(theo_i18n::tr("meetings-workbook-error-browser"), Some(url)));
    }
    let bytes = crate::platform::fetch_bytes(&url).await.map_err(|e| fail(theo_i18n::tr!("meetings-workbook-error-download", error = e.to_string()), Some(url.clone())))?;
    read_epub(&bytes, issue, lang).map_err(|e| fail(e, None))
}

/// Downloads and reads the Watchtower study edition of `issue` in `lang` (the weekend meeting's
/// study), like [`download`]: directly on desktop and phones; on the web only the address (the
/// user downloads the file and picks it).
pub async fn download_study(issue: &str, lang: &str) -> Result<theo_core::watchtower::StudyEdition, DownloadError> {
    use theo_core::watchtower::{epub_url_from_links, links_url, read_study_epub};
    let fail = |message: String, epub_url: Option<String>| DownloadError { message, epub_url };
    let links = crate::platform::fetch_bytes(&links_url(issue, lang)).await.map_err(|e| fail(theo_i18n::tr!("meetings-workbook-error-unreachable", error = e.to_string()), None))?;
    let url = epub_url_from_links(&String::from_utf8_lossy(&links), lang).ok_or_else(|| fail(theo_i18n::tr("meetings-weekend-study-not-available"), None))?;
    if cfg!(target_arch = "wasm32") {
        return Err(fail(theo_i18n::tr("meetings-weekend-study-error-browser"), Some(url)));
    }
    let bytes = crate::platform::fetch_bytes(&url).await.map_err(|e| fail(theo_i18n::tr!("meetings-workbook-error-download", error = e.to_string()), Some(url.clone())))?;
    read_study_epub(&bytes, issue, lang).map_err(|e| fail(e, None))
}

/// The address of the official EPUB, from the first of `links` (addresses of the jw.org links
/// service, see [`links_url`]) that has one. Browsers may ask the links service (it allows them),
/// so the web build can offer the file even though it cannot download it.
pub async fn epub_address(links: &[String], lang: &str) -> Option<String> {
    for l in links {
        if let Ok(bytes) = crate::platform::fetch_bytes(l).await
            && let Some(url) = epub_url_from_links(&String::from_utf8_lossy(&bytes), lang)
        {
            return Some(url);
        }
    }
    None
}
