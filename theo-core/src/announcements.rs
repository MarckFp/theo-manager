//! Announcements (D-98): the congregation's notice board. Each one has a title, an optional
//! description, a first day (from then on everyone sees it), an optional last day (after it the
//! announcement is deleted, with its file) and an optional file: a photo or a PDF. The file is
//! stored encrypted on its own ([`crate::store::Store::put_file`]) and read only when it is shown.
//!
//! Only the people who may change the announcements see them before their first day.

use crate::people::Directory;
use theo_i18n::tr;

/// The most announcements a congregation keeps (the server's limit, schema version 6).
pub const MAX_ANNOUNCEMENTS: usize = 30;

/// The kinds of file an announcement may hold: photos and PDFs.
pub const FILE_TYPES: &[&str] = &["image/jpeg", "image/png", "image/webp", "image/gif", "application/pdf"];

/// A stored file: its id in the `files` collection and what it is.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FileRef {
    pub id: String,
    pub name: String,
    pub mime: String,
    /// Bytes.
    pub size: u64,
}

impl FileRef {
    pub fn is_image(&self) -> bool {
        self.mime.starts_with("image/")
    }

    pub fn is_pdf(&self) -> bool {
        self.mime == "application/pdf"
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Announcement {
    pub id: u32,
    pub title: String,
    pub description: Option<String>,
    /// `YYYY-MM-DD`: public from this day.
    pub from: String,
    /// `YYYY-MM-DD`: shown up to this day, deleted after it. None: until someone deletes it.
    pub to: Option<String>,
    pub file: Option<FileRef>,
}

impl Announcement {
    /// Public already (`today` is `YYYY-MM-DD`)?
    pub fn released(&self, today: &str) -> bool {
        self.from.as_str() <= today
    }

    /// Over (after its last day)?
    pub fn ended(&self, today: &str) -> bool {
        self.to.as_deref().is_some_and(|t| t < today)
    }
}

/// The announcement form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnnouncementDraft {
    pub title: String,
    pub description: String,
    pub from: String,
    /// Empty: no last day.
    pub to: String,
    pub file: Option<FileRef>,
}

impl AnnouncementDraft {
    pub fn new(today: &str) -> Self {
        AnnouncementDraft { from: today.into(), ..Default::default() }
    }

    pub fn from_announcement(a: &Announcement) -> Self {
        AnnouncementDraft {
            title: a.title.clone(),
            description: a.description.clone().unwrap_or_default(),
            from: a.from.clone(),
            to: a.to.clone().unwrap_or_default(),
            file: a.file.clone(),
        }
    }
}

fn is_day(s: &str) -> bool {
    s.len() == 10 && crate::people::parse_date(s).is_some_and(|(_, m, d)| (1..=12).contains(&m) && (1..=31).contains(&d))
}

impl Directory {
    pub fn announcement(&self, id: u32) -> Option<&Announcement> {
        self.announcements.iter().find(|a| a.id == id)
    }

    /// The announcements to show on `today`, newest first: the public ones, and for those who may
    /// change them (`editor`) also the ones not public yet. Ended ones never.
    pub fn visible_announcements(&self, today: &str, editor: bool) -> Vec<&Announcement> {
        let mut v: Vec<&Announcement> = self.announcements.iter().filter(|a| !a.ended(today) && (editor || a.released(today))).collect();
        v.sort_by(|a, b| (&b.from, b.id).cmp(&(&a.from, a.id)));
        v
    }

    /// Adds (`id` None) or changes an announcement. A new one is refused when the congregation
    /// has [`MAX_ANNOUNCEMENTS`] already.
    pub fn save_announcement(&mut self, id: Option<u32>, d: &AnnouncementDraft) -> Result<u32, Vec<(&'static str, String)>> {
        let mut e = Vec::new();
        if id.is_none() && self.announcements.len() >= MAX_ANNOUNCEMENTS {
            e.push(("title", tr!("meetings-announcement-limit-reached", count = MAX_ANNOUNCEMENTS)));
        }
        if d.title.trim().is_empty() {
            e.push(("title", tr("people-error-title")));
        }
        if !is_day(&d.from) {
            e.push(("from", tr("people-error-first-day")));
        }
        if !d.to.is_empty() {
            if !is_day(&d.to) {
                e.push(("to", tr("people-error-last-day")));
            } else if is_day(&d.from) && d.to < d.from {
                e.push(("to", tr("people-error-last-before-first")));
            }
        }
        if d.file.as_ref().is_some_and(|f| !FILE_TYPES.contains(&f.mime.as_str())) {
            e.push(("file", tr("meetings-announcement-file-kind")));
        }
        if !e.is_empty() {
            return Err(e);
        }
        let new_id = id.unwrap_or_else(|| self.announcements.iter().map(|x| x.id).max().unwrap_or(0) + 1);
        let a = Announcement {
            id: new_id,
            title: d.title.trim().into(),
            description: Some(d.description.trim().to_string()).filter(|s| !s.is_empty()),
            from: d.from.clone(),
            to: Some(d.to.clone()).filter(|s| !s.is_empty()),
            file: d.file.clone(),
        };
        match self.announcements.iter_mut().find(|x| x.id == new_id) {
            Some(slot) => *slot = a,
            None => self.announcements.push(a),
        }
        Ok(new_id)
    }

    /// Deletes an announcement. Returns its file, to delete it too.
    pub fn delete_announcement(&mut self, id: u32) -> Option<FileRef> {
        let file = self.announcement(id).and_then(|a| a.file.clone());
        self.announcements.retain(|a| a.id != id);
        file
    }

    /// Deletes the announcements over on `today`. Returns their files, to delete them too.
    pub fn drop_ended_announcements(&mut self, today: &str) -> Vec<FileRef> {
        let files = self.announcements.iter().filter(|a| a.ended(today)).filter_map(|a| a.file.clone()).collect();
        self.announcements.retain(|a| !a.ended(today));
        files
    }
}

/// A file size in words: "850 KB", "1.2 MB".
pub fn size_text(bytes: u64) -> String {
    if bytes < 1_000_000 {
        format!("{} KB", bytes.div_ceil(1000).max(1))
    } else {
        format!("{:.1} MB", bytes as f64 / 1_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(title: &str, from: &str, to: &str) -> AnnouncementDraft {
        AnnouncementDraft { title: title.into(), description: String::new(), from: from.into(), to: to.into(), file: None }
    }

    #[test]
    fn announcements_show_from_their_first_day_and_go_after_their_last() {
        let mut d = Directory::default();
        let now = d.save_announcement(None, &draft("Cleaning day", "2026-03-01", "2026-03-10")).unwrap_or(0);
        let later = d.save_announcement(None, &draft("Assembly", "2026-03-20", "")).unwrap_or(0);
        let ids = |v: Vec<&Announcement>| v.iter().map(|a| a.id).collect::<Vec<_>>();
        // Everyone sees the public one; editors see the coming one too, newest first.
        assert_eq!(ids(d.visible_announcements("2026-03-05", false)), vec![now]);
        assert_eq!(ids(d.visible_announcements("2026-03-05", true)), vec![later, now]);
        // After its last day it is gone for everyone, and deleted with its file.
        assert_eq!(ids(d.visible_announcements("2026-03-11", true)), vec![later]);
        if let Some(a) = d.announcements.iter_mut().find(|a| a.id == now) {
            a.file = Some(FileRef { id: "ab".into(), name: "map.pdf".into(), mime: "application/pdf".into(), size: 1200 });
        }
        let gone = d.drop_ended_announcements("2026-03-11");
        assert_eq!(gone.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), vec!["ab"]);
        assert_eq!(d.announcements.len(), 1);
    }

    #[test]
    fn a_bad_announcement_is_refused() {
        let mut d = Directory::default();
        assert!(d.save_announcement(None, &draft(" ", "2026-03-01", "")).is_err());
        assert!(d.save_announcement(None, &draft("A", "2026-13-01", "")).is_err());
        assert!(d.save_announcement(None, &draft("A", "2026-03-05", "2026-03-01")).is_err());
        let mut exe = draft("A", "2026-03-01", "");
        exe.file = Some(FileRef { id: "x".into(), name: "run.exe".into(), mime: "application/x-msdownload".into(), size: 1 });
        assert!(d.save_announcement(None, &exe).is_err());
        for n in 0..MAX_ANNOUNCEMENTS {
            assert!(d.save_announcement(None, &draft(&format!("N{n}"), "2026-03-01", "")).is_ok());
        }
        assert!(d.save_announcement(None, &draft("One more", "2026-03-01", "")).is_err());
        // Changing one is still fine.
        assert!(d.save_announcement(Some(1), &draft("Changed", "2026-03-01", "")).is_ok());
        assert_eq!(size_text(850_000), "850 KB");
        assert_eq!(size_text(1_260_000), "1.3 MB");
    }
}
