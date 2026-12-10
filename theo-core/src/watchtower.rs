//! The Watchtower study edition (the weekend meeting's study, M-04): reads the EPUB of an issue
//! and gives, for each study article, its week, its number in the issue, its title and its two
//! songs (the weekend meeting's middle and closing songs). Parsing only, no network: the app
//! downloads the file from jw.org's public download links, as for the workbook (`workbook.rs`).
//! Only references and song numbers go into the congregation's data; the article text stays in the
//! device's copy (R-033).
//!
//! What it relies on, the same in every language: a study article's header has the week
//! (`contextTtl`, read for its numbers only) and links to its songs (`pubRefs` paragraphs whose
//! link points into the `…-extracted.xhtml` notes, with the song number in bold); the first song is
//! the opening song of the study, the last one its closing song. Pages without a week (history,
//! experiences, contents) are not study articles.

use crate::people::Directory;

/// One study article of an issue.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StudyArticle {
    /// Monday of the week it is studied, `YYYY-MM-DD`.
    pub monday: String,
    /// Its number among the study articles of the issue (1, 2…).
    pub article: u8,
    /// Its title (shown on the device; not stored in the congregation's data).
    pub title: String,
    /// The opening and closing songs of the study.
    pub songs: [Option<u16>; 2],
}

/// The study articles of one issue.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StudyEdition {
    /// `YYYYMM`.
    pub issue: String,
    /// jw.org language code (for example "E").
    pub lang: String,
    pub articles: Vec<StudyArticle>,
}

impl StudyEdition {
    pub fn week(&self, monday: &str) -> Option<&StudyArticle> {
        self.articles.iter().find(|a| a.monday == monday)
    }

    pub fn key(&self) -> String {
        format!("w{}-{}", self.issue, self.lang)
    }
}

/// The issues that may hold the study of the week of `monday`: articles are studied about two
/// months after the issue's month, so the issue two months before, then three (a week at the
/// start of a month may belong to the issue before).
pub fn study_issues_for(monday: &str) -> Vec<String> {
    let Some((y, m, _)) = crate::people::parse_date(monday) else { return Vec::new() };
    let back = |n: i32| {
        let idx = y * 12 + m as i32 - 1 - n;
        format!("{:04}{:02}", idx.div_euclid(12), idx.rem_euclid(12) + 1)
    };
    vec![back(2), back(3)]
}

/// The public jw.org address that tells where the EPUB of a study edition is (JSON).
pub fn links_url(issue: &str, lang: &str) -> String {
    format!("https://b.jw-cdn.org/apis/pub-media/GETPUBMEDIALINKS?output=json&pub=w&issue={issue}&fileformat=EPUB&langwritten={lang}&alllangs=0")
}

/// The issue and language of a study edition file name (`w_E_202610.epub`), if it is one.
pub fn issue_from_file_name(name: &str) -> Option<(String, String)> {
    let stem = name.rsplit(['/', '\\']).next()?.trim_end_matches(".epub");
    let mut parts = stem.split('_');
    if parts.next()? != "w" {
        return None;
    }
    let lang = parts.next()?.to_string();
    let issue = parts.next()?.to_string();
    (issue.len() == 6 && issue.chars().all(|c| c.is_ascii_digit())).then_some((issue, lang))
}

/// The EPUB address in the answer of [`links_url`].
pub fn epub_url_from_links(json: &str, lang: &str) -> Option<String> {
    crate::workbook::epub_url_from_links(json, lang)
}

/// Text without tags, entities decoded for the few the titles use.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out.replace("&amp;", "&").replace("&nbsp;", " ").replace("&#160;", " ").replace("&quot;", "\"").replace("&#39;", "'").replace('\u{200b}', "");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The numbers in a text (for example "DECEMBER 7-13, 2026" gives 7, 13, 2026).
fn numbers(text: &str) -> Vec<u32> {
    text.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).collect()
}

/// The inner HTML of the first element with `class` containing `marker`, from its opening tag to
/// the close of that tag name.
fn element_with_class<'a>(html: &'a str, tag: &str, marker: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(i) = html[from..].find(&format!("<{tag} ")) {
        let start = from + i;
        let open_end = start + html[start..].find('>')?;
        if html[start..open_end].contains(marker) {
            let end = open_end + html[open_end..].find(&format!("</{tag}>"))?;
            return Some(&html[open_end + 1..end]);
        }
        from = open_end;
    }
    None
}

/// The highest song number there is (with room for new songs).
const MAX_SONG: u32 = 300;

/// The song numbers of a page, in order: in the song paragraphs (`pubRefs`), the bold number of
/// the link to the page's notes. Other links (references to articles, years) are not songs.
fn songs(html: &str) -> Vec<u16> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = html[from..].find("<p ") {
        let start = from + i;
        let Some(open_end) = html[start..].find('>').map(|e| start + e) else { break };
        let Some(close) = html[open_end..].find("</p>").map(|e| open_end + e) else { break };
        let para = &html[open_end..close];
        if html[start..open_end].contains("pubRefs")
            && let Some(link) = para.find("extracted.xhtml#pcitation")
            && let Some(end) = para[link..].find("</a>")
        {
            let inner = para[link..link + end].split_once('>').map(|x| x.1).unwrap_or("");
            if let Some(n) = numbers(&plain(inner)).first().copied().filter(|n| (1..=MAX_SONG).contains(n)).and_then(|n| u16::try_from(n).ok()) {
                out.push(n);
            }
        }
        from = close;
    }
    out
}

/// Reads the study articles of a Watchtower study edition EPUB (`issue` `YYYYMM`, `lang` the
/// jw.org language code).
pub fn read_study_epub(bytes: &[u8], issue: &str, lang: &str) -> Result<StudyEdition, String> {
    let files = crate::workbook::unzip_pages(bytes)?;
    let (y, m) = (issue.get(..4).and_then(|x| x.parse::<i32>().ok()), issue.get(4..6).and_then(|x| x.parse::<u32>().ok()));
    let (Some(y), Some(m)) = (y, m) else { return Err(theo_i18n::tr("meetings-workbook-error-invalid")) };
    // The pages in reading order: the page numbers in their names (…601, …602).
    let mut pages: Vec<(String, String)> = files
        .into_iter()
        .filter(|(n, _)| n.ends_with(".xhtml") && !n.ends_with("-extracted.xhtml") && !n.contains("toc") && !n.contains("pagenav"))
        .map(|(n, b)| (n, String::from_utf8_lossy(&b).to_string()))
        .collect();
    pages.sort_by(|a, b| a.0.cmp(&b.0));
    let mut articles = Vec::new();
    let mut next_monday: Option<i64> = None;
    for (_, html) in pages {
        let Some(week) = element_with_class(&html, "p", "contextTtl") else { continue };
        let nums = numbers(&plain(week));
        let (Some(day), Some(year)) = (nums.first().copied(), nums.iter().copied().find(|n| *n > 1900)) else { continue };
        let song_list = songs(&html);
        if song_list.is_empty() {
            continue;
        }
        // The Monday with that day: the week after the previous article, or the first such
        // Monday from about two months after the issue.
        let monday = match next_monday {
            Some(z) => z,
            None => {
                let base = y * 12 + m as i32 - 1;
                let candidates = (1..=4).filter_map(|k| {
                    let idx = base + k;
                    let (yy, mm) = (idx.div_euclid(12), idx.rem_euclid(12) as u32 + 1);
                    if i64::from(yy) != i64::from(year) && i64::from(yy) != i64::from(year) - 1 {
                        return None;
                    }
                    let z = crate::prefs::days_from_ymd((yy, mm, day));
                    ((z + 3).rem_euclid(7) == 0).then_some(z)
                });
                let Some(z) = candidates.min_by_key(|z| (*z - crate::prefs::days_from_ymd((y, m, 1)) - 61).abs()) else { continue };
                z
            }
        };
        next_monday = Some(monday + 7);
        let (yy, mm, dd) = crate::prefs::ymd_from_days(monday);
        let title = element_with_class(&html, "h1", "").map(plain).unwrap_or_default();
        articles.push(StudyArticle {
            monday: format!("{yy:04}-{mm:02}-{dd:02}"),
            article: articles.len() as u8 + 1,
            title,
            songs: [song_list.first().copied(), song_list.last().copied().filter(|_| song_list.len() > 1)],
        });
    }
    if articles.is_empty() {
        return Err(theo_i18n::tr("meetings-weekend-study-not-found"));
    }
    Ok(StudyEdition { issue: issue.into(), lang: lang.into(), articles })
}

impl Directory {
    /// Puts a study edition into the weekend plans of its weeks: the middle and closing songs and
    /// the article, where they are still empty (what a planner set stays). Weeks without a plan
    /// get one when `create` (planners). The opening song stays for the planners. Returns the
    /// weeks changed.
    pub fn import_study_edition(&mut self, edition: &StudyEdition, weekday: i64, create: bool) -> usize {
        let mut changed = 0;
        for a in &edition.articles {
            if self.weekend_week(&a.monday).is_none() {
                if !create {
                    continue;
                }
                self.add_weekend_week(&a.monday, weekday);
            }
            let Some(w) = self.weekend_weeks.iter_mut().find(|w| w.monday == a.monday) else { continue };
            let before = (w.songs, w.watchtower.clone());
            if w.songs[1].is_none() {
                w.songs[1] = a.songs[0];
            }
            if w.songs[2].is_none() {
                w.songs[2] = a.songs[1];
            }
            if w.watchtower.is_none() {
                w.watchtower = Some(crate::weekend::WatchtowerRef { issue: edition.issue.clone(), article: a.article });
            }
            if (w.songs, w.watchtower.clone()) != before {
                changed += 1;
            }
        }
        changed
    }

    /// Refreshes one week from a study edition (*Refresh*): its middle and closing songs and its
    /// article follow the edition; the opening song and the assignments stay. A week without a
    /// plan gets one. False when the edition does not have the week.
    pub fn refresh_study_week(&mut self, edition: &StudyEdition, monday: &str, weekday: i64) -> bool {
        let Some(a) = edition.articles.iter().find(|a| a.monday == monday) else { return false };
        if self.weekend_week(monday).is_none() {
            self.add_weekend_week(monday, weekday);
        }
        let Some(w) = self.weekend_weeks.iter_mut().find(|w| w.monday == monday) else { return false };
        w.songs[1] = a.songs[0];
        w.songs[2] = a.songs[1];
        w.watchtower = Some(crate::weekend::WatchtowerRef { issue: edition.issue.clone(), article: a.article });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An invented study edition with the structure of the real one (no jw.org text).
    fn sample_epub() -> Vec<u8> {
        let page = |week: &str, open: u16, close: u16, title: &str| {
            format!(
                r#"<html><body><header><div><p class="contextTtl du-color--white" id="p1"><strong>{week}</strong></p></div>
                <div><p class="pubRefs"><a href="x-extracted.xhtml#pcitation1"><strong>SONG {open}</strong></a> Song name</p></div>
                <h1 class="title" id="p3"><strong>{title}</strong></h1></header><div class="bodyTxt"><p>Text.</p></div>
                <div><p class="pubRefs"><a href="x-extracted.xhtml#pcitation4"><strong>SONG {close}</strong></a> Other</p></div></body></html>"#
            )
        };
        let files = vec![
            ("OEBPS/2026600.xhtml".to_string(), "<html><body><header><h1>History</h1></header></body></html>".to_string()),
            ("OEBPS/2026601.xhtml".to_string(), page("DECEMBER 7-13, 2026", 46, 139, "First article")),
            ("OEBPS/2026602.xhtml".to_string(), page("DECEMBER 14-20, 2026", 143, 154, "Second article")),
            ("OEBPS/2026605.xhtml".to_string(), page("DECEMBER 28, 2026–JANUARY 3, 2027", 162, 94, "Fourth article")),
            ("OEBPS/2026604.xhtml".to_string(), page("DECEMBER 21-27, 2026", 135, 161, "Third article")),
        ];
        crate::workbook::zip_for_tests(&files)
    }

    #[test]
    fn study_articles_give_weeks_and_songs() {
        let e = read_study_epub(&sample_epub(), "202610", "E").unwrap_or_else(|_| StudyEdition { issue: String::new(), lang: String::new(), articles: Vec::new() });
        let weeks: Vec<(&str, u8, [Option<u16>; 2])> = e.articles.iter().map(|a| (a.monday.as_str(), a.article, a.songs)).collect();
        assert_eq!(
            weeks,
            [
                ("2026-12-07", 1, [Some(46), Some(139)]),
                ("2026-12-14", 2, [Some(143), Some(154)]),
                ("2026-12-21", 3, [Some(135), Some(161)]),
                ("2026-12-28", 4, [Some(162), Some(94)]),
            ]
        );
        assert_eq!(e.week("2026-12-14").map(|a| a.title.as_str()), Some("Second article"));
        assert_eq!(study_issues_for("2026-12-14"), ["202610", "202609"]);
        assert!(read_study_epub(b"not a zip", "202610", "E").is_err());
        assert_eq!(issue_from_file_name("C:/x/w_S_202610.epub"), Some(("202610".into(), "S".into())));
        assert_eq!(issue_from_file_name("mwb_S_202610.epub"), None);
    }

    /// Reads real study editions in `target/wt` (downloaded by hand, never committed): `w_E_202610.epub`.
    #[test]
    #[ignore]
    fn reads_a_downloaded_study_edition() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/wt");
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let Some((issue, lang)) = issue_from_file_name(&name) else { continue };
            let Ok(bytes) = std::fs::read(e.path()) else { continue };
            let ed = read_study_epub(&bytes, &issue, &lang).unwrap_or_else(|e| panic!("{e}"));
            for a in &ed.articles {
                println!("{name}: {} article {} songs {:?} {}", a.monday, a.article, a.songs, a.title);
            }
            assert!(ed.articles.len() >= 4);
        }
    }

    #[test]
    fn the_weekend_gets_songs_and_article_where_empty() {
        let mut d = crate::demo::demo_directory(20);
        d.weekend_weeks.clear();
        let e = read_study_epub(&sample_epub(), "202610", "E").unwrap_or_else(|_| StudyEdition { issue: String::new(), lang: String::new(), articles: Vec::new() });
        // A planner already chose the closing song of the second week.
        d.add_weekend_week("2026-12-14", 6);
        d.set_weekend_header("2026-12-14", [Some(3), None, Some(77)], None, "");
        assert_eq!(d.import_study_edition(&e, 6, true), 4);
        let w = d.weekend_week("2026-12-14").cloned().unwrap_or_default();
        assert_eq!(w.songs, [Some(3), Some(143), Some(77)], "the opening song and the planner's song stay");
        assert_eq!(w.watchtower.map(|r| (r.issue, r.article)), Some(("202610".into(), 2)));
        assert_eq!(d.weekend_week("2026-12-07").map(|w| w.songs), Some([None, Some(46), Some(139)]));
        // Again: nothing changes.
        assert_eq!(d.import_study_edition(&e, 6, true), 0);
    }

    #[test]
    fn refreshing_a_week_changes_only_that_week() {
        let mut d = crate::demo::demo_directory(20);
        d.weekend_weeks.clear();
        let e = read_study_epub(&sample_epub(), "202610", "E").unwrap_or_else(|_| StudyEdition { issue: String::new(), lang: String::new(), articles: Vec::new() });
        d.add_weekend_week("2026-12-14", 6);
        d.set_weekend_header("2026-12-14", [Some(3), None, Some(77)], None, "");
        assert!(d.refresh_study_week(&e, "2026-12-14", 6));
        let w = d.weekend_week("2026-12-14").cloned().unwrap_or_default();
        assert_eq!(w.songs, [Some(3), Some(143), Some(154)], "the opening song stays, the others follow the edition");
        assert!(w.watchtower.is_some());
        assert!(d.weekend_week("2026-12-07").is_none(), "other weeks are left alone");
        assert!(!d.refresh_study_week(&e, "2030-01-07", 6));
    }
}
