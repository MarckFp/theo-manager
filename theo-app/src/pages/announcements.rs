//! *Meetings › Announcements* (`/app/meetings/announcements`, D-98): the congregation's notice
//! board. Everyone reads it; the people with write permission add, change and delete
//! announcements, and see the ones not public yet. A file (a photo or a PDF) is stored encrypted
//! on its own and read only when it is shown.

use crate::announcements::{size_text, Announcement, AnnouncementDraft, FileRef, MAX_ANNOUNCEMENTS};
use crate::people;
use crate::prefs::Preferences;
use crate::state::use_app_state;
use dioxus::prelude::*;
use theo_i18n::tr;
use theo_ui::Action; // explicit: dioxus::prelude also exports an `Action`
use theo_ui::*;

/// The page's permission key.
pub(crate) const PAGE: &str = "meetings/announcements";
/// Photos bigger than this are made smaller before they are stored.
const SHRINK_ABOVE: usize = 700_000;
/// The longest side of a photo made smaller, in pixels.
const PHOTO_SIDE: u32 = 1600;

fn show(prefs: &Preferences, iso: &str) -> String {
    super::my_absences::show(prefs, iso)
}

/// "From 3 Mar 2026", "3 Mar 2026 – 10 Mar 2026".
pub(crate) fn period(prefs: &Preferences, a: &Announcement) -> String {
    match &a.to {
        Some(to) => format!("{} – {}", show(prefs, &a.from), show(prefs, to)),
        None => tr!("meetings-announcement-since", date = show(prefs, &a.from)),
    }
}

/// The icon of an announcement: its file's kind, else a megaphone.
pub(crate) fn icon_of(a: &Announcement) -> Icon {
    match &a.file {
        Some(f) if f.is_image() => Icon::Image,
        Some(f) if f.is_pdf() => Icon::FilePdf,
        _ => Icon::Megaphone,
    }
}

/// The kind of a chosen file, from its name (None: not allowed).
fn mime_of(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "jpg" | "jpeg" => Some("image/jpeg"),
        "png" => Some("image/png"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "pdf" => Some("application/pdf"),
        _ => None,
    }
}

/// `/app/meetings/announcements`
#[component]
pub fn AnnouncementsPage() -> Element {
    let state = use_app_state();
    let prefs = state.preferences();
    let editor = state.page_writable(PAGE);
    let mut editing = use_signal(|| None::<Option<u32>>);
    let dir = state.directory();
    let today = people::today_iso();
    let list: Vec<Announcement> = dir.visible_announcements(&today, editor).into_iter().cloned().collect();
    let congregation = state.active_congregation().map(|c| c.name).unwrap_or_default();
    let total = dir.announcements.len();
    rsx! {
        Page {
            title: tr("meetings-announcements"),
            subtitle: tr!("meetings-announcements-subtitle", congregation = congregation),
            actions: rsx! {
                if total < MAX_ANNOUNCEMENTS {
                    ActionButton { action: Action::Add, label: tr("meetings-announcement-add"), onclick: move |_| editing.set(Some(None)) }
                }
            },
            if editor && total > 0 {
                Text { tone: TextTone::Small, {tr!("meetings-announcements-count", count = total, max = MAX_ANNOUNCEMENTS)} }
            }
            if list.is_empty() {
                EmptyState {
                    icon: Icon::Megaphone,
                    title: tr("meetings-announcements-none"),
                    description: tr("meetings-announcements-none-help"),
                    action: rsx! { ActionButton { action: Action::Add, label: tr("meetings-announcement-add"), onclick: move |_| editing.set(Some(None)) } },
                }
            } else {
                Grid { cols: 2,
                    for a in list.iter() {
                        {
                            let id = a.id;
                            let released = a.released(&today);
                            rsx! {
                                Card {
                                    key: "{id}",
                                    title: a.title.clone(),
                                    icon: Icon::Megaphone,
                                    actions: rsx! {
                                        ActionButton { action: Action::Edit, compact: true, onclick: move |_| editing.set(Some(Some(id))) }
                                    },
                                    Stack { gap: Gap::Sm,
                                        Cluster { gap: Gap::Xs,
                                            Badge { icon: Icon::Calendar, {period(&prefs, a)} }
                                            if !released {
                                                Badge { tone: Tone::Warning, icon: Icon::Hide, {tr("meetings-announcement-not-public")} }
                                            }
                                        }
                                        if let Some(d) = a.description.clone() {
                                            Text { {d} }
                                        }
                                        if let Some(f) = a.file.clone() {
                                            AnnouncementFile { key: "{f.id}", file: f }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(id) = editing() {
            AnnouncementDialog { key: "{id:?}", id, onclose: move |_| editing.set(None) }
        }
    }
}

/// Pictures of files already made (a photo, or a PDF's first page), by file id: a card shown
/// again does not read and draw its file again.
static PREVIEWS: GlobalSignal<std::collections::BTreeMap<String, String>> = Signal::global(std::collections::BTreeMap::new);

/// What a card shows of its file.
#[derive(Clone, PartialEq)]
enum Preview {
    /// The photo, or the PDF's first page (a picture URL).
    Picture(String),
    /// A PDF that cannot be drawn: only its name.
    NoPicture,
    /// The file is no longer stored.
    Gone,
}

/// A preview picture of `bytes` (a `data:` URL): the photo itself, or a PDF's first page.
fn preview_of(mime: &str, bytes: Vec<u8>) -> Option<String> {
    if mime.starts_with("image/") {
        Some(crate::platform::data_url(mime, &bytes))
    } else {
        crate::pdf::preview(bytes).map(|png| crate::platform::data_url("image/png", &png))
    }
}

/// An announcement's file: the photo, or the first page of a PDF, with the file's name below.
/// Either opens the viewer, with a button to download it.
#[component]
fn AnnouncementFile(file: FileRef) -> Element {
    let state = use_app_state();
    let mut viewing = use_signal(|| false);
    let (id, mime) = (file.id.clone(), file.mime.clone());
    let image = file.is_image();
    let preview = use_resource(move || {
        let (id, mime) = (id.clone(), mime.clone());
        async move {
            if let Some(p) = PREVIEWS.peek().get(&id) {
                return Ok(Preview::Picture(p.clone()));
            }
            let Some(bytes) = state.get_file(&id).await? else { return Ok(Preview::Gone) };
            // Let the page show the placeholder before drawing a PDF.
            theo_ui::sleep(std::time::Duration::from_millis(16)).await;
            Ok::<_, String>(match preview_of(&mime, bytes) {
                Some(p) => {
                    PREVIEWS.write().insert(id, p.clone());
                    Preview::Picture(p)
                }
                None => Preview::NoPicture,
            })
        }
    });
    let icon = if image { Icon::Image } else { Icon::FilePdf };
    rsx! {
        Stack { gap: Gap::Xs,
            match &*preview.read() {
                None => rsx! { Skeleton { lines: 3 } },
                Some(Ok(Preview::Picture(src))) => rsx! { Photo { src: src.clone(), alt: file.name.clone(), compact: !image, page: !image, onclick: move |_| viewing.set(true) } },
                Some(Ok(Preview::NoPicture)) => rsx! {},
                Some(Ok(Preview::Gone)) => rsx! { Alert { tone: Tone::Warning, {tr("meetings-announcement-file-gone")} } },
                Some(Err(e)) => rsx! { Alert { tone: Tone::Error, {e.clone()} } },
            }
            FileLink { name: file.name.clone(), detail: size_text(file.size), icon, onclick: move |_| viewing.set(true) }
        }
        if viewing() {
            FileViewer { file: file.clone(), onclose: move |_| viewing.set(false) }
        }
    }
}

/// How far the viewer is.
#[derive(Clone, PartialEq)]
enum Viewing {
    Reading,
    /// Shown (a PDF may still be drawing its pages).
    Shown,
    /// A PDF that cannot be drawn (damaged, or locked with a password): Download still works.
    Unreadable,
    Gone,
    Failed(String),
}

/// A file over the whole screen: a photo (a tap zooms it), or a PDF's pages drawn one by one
/// (the same on every device, D-101). Download saves the file.
#[component]
fn FileViewer(file: FileRef, onclose: EventHandler<()>) -> Element {
    let state = use_app_state();
    let toaster = use_toaster();
    let mut status = use_signal(|| Viewing::Reading);
    let mut bytes = use_signal(|| None::<Vec<u8>>);
    let mut pages = use_signal(Vec::<String>::new);
    let mut total = use_signal(|| 0usize);
    let (id, mime) = (file.id.clone(), file.mime.clone());
    let pdf = file.is_pdf();
    // Ends with the viewer: closing it stops drawing.
    use_future(move || {
        let (id, mime) = (id.clone(), mime.clone());
        async move {
            let b = match state.get_file(&id).await {
                Ok(Some(b)) => b,
                Ok(None) => return status.set(Viewing::Gone),
                Err(e) => return status.set(Viewing::Failed(e)),
            };
            bytes.set(Some(b.clone()));
            if !pdf {
                pages.set(vec![crate::platform::data_url(&mime, &b)]);
                total.set(1);
                return status.set(Viewing::Shown);
            }
            let Some(doc) = crate::pdf::open(b) else { return status.set(Viewing::Unreadable) };
            let n = crate::pdf::pages_to_draw(&doc);
            total.set(n);
            status.set(Viewing::Shown);
            for i in 0..n {
                // Let the page show what is drawn so far.
                theo_ui::sleep(std::time::Duration::from_millis(16)).await;
                match crate::pdf::draw_page(&doc, i, crate::pdf::PAGE_WIDTH) {
                    Some(png) => pages.write().push(crate::platform::data_url("image/png", &png)),
                    None => total.set(total().saturating_sub(1)),
                }
            }
            if pages.peek().is_empty() {
                status.set(Viewing::Unreadable);
            }
        }
    });
    let f = file.clone();
    let download = move |_| {
        if let Some(b) = &*bytes.peek() {
            match crate::platform::save_file(&f.name, &f.mime, b) {
                Ok(m) => toaster.success(m),
                Err(e) => toaster.error(e),
            }
        }
    };
    let ready = bytes.read().is_some();
    // Share (the system's share sheet) where the device has one.
    let shareable = use_resource(crate::platform::can_share_files);
    let can_share = shareable.read().unwrap_or(false);
    let f = file.clone();
    let share = move |_| {
        if let Some(b) = &*bytes.peek() {
            crate::platform::share_file(&f.name, &f.mime, b);
        }
    };
    let detail = if pdf && total() > 0 { format!("{} · {}", size_text(file.size), tr!("meetings-announcement-pages", count = total())) } else { size_text(file.size) };
    rsx! {
        Viewer {
            title: file.name.clone(),
            detail,
            onclose: move |_| onclose.call(()),
            actions: rsx! {
                if can_share {
                    Button { icon: Icon::Share, variant: ButtonVariant::Ghost, size: ButtonSize::Sm, compact: true, disabled: !ready, onclick: share, {tr("meetings-announcement-share")} }
                }
                Button { icon: Icon::Download, variant: ButtonVariant::Primary, size: ButtonSize::Sm, compact: true, disabled: !ready, onclick: download, {tr("meetings-announcement-download")} }
            },
            match status() {
                Viewing::Reading => rsx! { ViewerMessage { Spinner {} } },
                Viewing::Shown if pdf => rsx! { PageStack { pages: pages(), total: total(), alt: file.name.clone() } },
                Viewing::Shown => rsx! {
                    if let Some(src) = pages().first() {
                        ZoomImage { src: src.clone(), alt: file.name.clone() }
                    }
                },
                Viewing::Unreadable => rsx! { ViewerMessage { Alert { tone: Tone::Info, {tr("meetings-announcement-no-pdf-viewer")} } } },
                Viewing::Gone => rsx! { ViewerMessage { Alert { tone: Tone::Warning, {tr("meetings-announcement-file-gone")} } } },
                Viewing::Failed(e) => rsx! { ViewerMessage { Alert { tone: Tone::Error, {e} } } },
            }
        }
    }
}

/// Adds or changes an announcement, with its file.
#[component]
fn AnnouncementDialog(id: Option<u32>, onclose: EventHandler<()>) -> Element {
    let mut state = use_app_state();
    let toaster = use_toaster();
    let dir = state.directory();
    let existing = id.and_then(|i| dir.announcement(i).cloned());
    let today = people::today_iso();
    let start = existing.as_ref().map(AnnouncementDraft::from_announcement).unwrap_or_else(|| AnnouncementDraft::new(&today));
    let old_file = start.file.clone();
    let mut title = use_signal(|| start.title.clone());
    let mut description = use_signal(|| start.description.clone());
    let mut from = use_signal(|| start.from.clone());
    let mut to = use_signal(|| start.to.clone());
    // The stored file kept, or a new one chosen (name, kind, bytes), not stored yet.
    let mut kept = use_signal(|| start.file.clone());
    let mut chosen = use_signal(|| None::<(String, String, Vec<u8>)>);
    // The chosen file's preview picture (a photo, or a PDF's first page), made once.
    let mut chosen_preview = use_signal(|| None::<String>);
    let mut file_error = use_signal(|| None::<String>);
    let mut reading = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut errors = use_signal(Vec::<(&'static str, String)>::new);
    let mut confirm = use_signal(|| false);
    let err = move |f: &str| errors.read().iter().find(|(k, _)| *k == f).map(|(_, m)| m.clone());
    let on_file = move |(name, bytes): (String, Vec<u8>)| {
        file_error.set(None);
        let Some(mime) = mime_of(&name) else {
            file_error.set(Some(tr("meetings-announcement-file-kind")));
            return;
        };
        reading.set(true);
        spawn(async move {
            let picked = if mime.starts_with("image/") && bytes.len() > SHRINK_ABOVE {
                crate::platform::shrink_photo(&bytes, PHOTO_SIDE).await.map(|small| {
                    let stem = name.rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or_else(|| name.clone());
                    (format!("{stem}.jpg"), "image/jpeg".to_string(), small)
                })
            } else {
                Some((name, mime.to_string(), bytes))
            };
            match picked {
                None => file_error.set(Some(tr("meetings-announcement-file-unreadable"))),
                Some((_, _, b)) if b.len() > theo_core::store::MAX_FILE => file_error.set(Some(tr("meetings-announcement-file-too-big"))),
                Some(p) => {
                    kept.set(None);
                    theo_ui::sleep(std::time::Duration::from_millis(16)).await;
                    chosen_preview.set(preview_of(&p.1, p.2.clone()));
                    chosen.set(Some(p));
                }
            }
            reading.set(false);
        });
    };
    let old = old_file.clone();
    let save = move |_| {
        if busy() || reading() {
            return;
        }
        busy.set(true);
        let old = old.clone();
        spawn(async move {
            let mut draft = AnnouncementDraft { title: title(), description: description(), from: from(), to: to(), file: kept() };
            let mut stored = None;
            let new_file = chosen.peek().clone();
            if let Some((name, mime, bytes)) = new_file {
                let size = bytes.len() as u64;
                match state.put_file(bytes).await {
                    Ok(fid) => {
                        if let Some(p) = chosen_preview.peek().clone() {
                            PREVIEWS.write().insert(fid.clone(), p);
                        }
                        draft.file = Some(FileRef { id: fid.clone(), name, mime, size });
                        stored = Some(fid);
                    }
                    Err(e) => {
                        file_error.set(Some(e));
                        busy.set(false);
                        return;
                    }
                }
            }
            match state.update_directory(|d| d.save_announcement(id, &draft)) {
                Ok(_) => {
                    // The file it had before, replaced or removed.
                    if let Some(o) = old.filter(|o| draft.file.as_ref().is_none_or(|f| f.id != o.id)) {
                        state.delete_file(o.id);
                    }
                    toaster.success(tr("meetings-announcement-saved"));
                    onclose.call(());
                }
                Err(e) => {
                    if let Some(fid) = stored {
                        state.delete_file(fid);
                    }
                    errors.set(e);
                }
            }
            busy.set(false);
        });
    };
    let preview = chosen.read().as_ref().map(|(name, mime, bytes)| (name.clone(), mime.starts_with("image/"), bytes.len() as u64));
    let has_file = kept.read().is_some() || chosen.read().is_some();
    rsx! {
        Dialog {
            open: true,
            onclose: move |_| onclose.call(()),
            title: if existing.is_some() { tr("meetings-announcement") } else { tr("meetings-announcement-add") },
            actions: rsx! {
                EditActions {
                    on_save: save,
                    on_cancel: move |_| onclose.call(()),
                    on_delete: existing.is_some().then_some(EventHandler::new(move |_| confirm.set(true))),
                    save_label: busy().then(|| tr("meetings-announcement-saving")),
                }
            },
            Stack {
                Field { label: tr("meetings-announcement-title"), required: true, error: err("title"),
                    TextInput { value: title(), oninput: move |v| title.set(v) }
                }
                Field { label: tr("meetings-announcement-description"),
                    TextArea { value: description(), rows: 4, oninput: move |v| description.set(v) }
                }
                Grid { cols: 2,
                    Field { label: tr("meetings-announcement-from"), required: true, help: tr("meetings-announcement-from-help"), error: err("from"),
                        TextInput { kind: InputKind::Date, value: from(), oninput: move |v| from.set(v) }
                    }
                    Field { label: tr("meetings-announcement-to"), help: tr("meetings-announcement-to-help"), error: err("to"),
                        TextInput { kind: InputKind::Date, value: to(), oninput: move |v| to.set(v) }
                    }
                }
                Stack { gap: Gap::Sm,
                    Text { tone: TextTone::Strong, {tr("meetings-announcement-file")} }
                    Text { tone: TextTone::Small, {tr!("meetings-announcement-file-help", size = size_text(theo_core::store::MAX_FILE as u64))} }
                    if let Some(f) = kept() {
                        AnnouncementFile { key: "{f.id}", file: f }
                    }
                    if let Some((name, image, size)) = preview {
                        if let Some(src) = chosen_preview() {
                            Photo { src, alt: name.clone(), compact: true, page: !image }
                        }
                        FileLink { name: name.clone(), detail: size_text(size), icon: if image { Icon::Image } else { Icon::FilePdf } }
                    }
                    if reading() {
                        Spinner { small: true }
                    }
                    if let Some(e) = file_error() {
                        Alert { tone: Tone::Error, {e} }
                    }
                    if let Some(e) = err("file") {
                        Alert { tone: Tone::Error, {e} }
                    }
                    Cluster { gap: Gap::Sm,
                        FileButton {
                            label: if has_file { tr("meetings-announcement-replace") } else { tr("meetings-announcement-attach") },
                            icon: Icon::Paperclip,
                            accept: "image/jpeg,image/png,image/webp,image/gif,application/pdf,.jpg,.jpeg,.png,.webp,.gif,.pdf",
                            on_file,
                        }
                        if has_file {
                            Button { icon: Icon::Trash, variant: ButtonVariant::Ghost, onclick: move |_| { kept.set(None); chosen.set(None); }, {tr("meetings-announcement-remove-file")} }
                        }
                    }
                }
            }
        }
        ConfirmDialog {
            open: confirm(),
            title: tr("meetings-announcement-delete-title"),
            message: tr("meetings-announcement-delete-message"),
            confirm: Action::Delete,
            oncancel: move |_| confirm.set(false),
            onconfirm: move |_| {
                if let Some(i) = id
                    && let Some(f) = state.update_directory(|d| d.delete_announcement(i))
                {
                    state.delete_file(f.id);
                }
                toaster.success(tr("meetings-announcement-deleted"));
                onclose.call(());
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::mime_of;

    #[test]
    fn only_photos_and_pdfs_are_offered() {
        assert_eq!(mime_of("Map.PDF"), Some("application/pdf"));
        assert_eq!(mime_of("hall.jpeg"), Some("image/jpeg"));
        assert_eq!(mime_of("run.exe"), None);
        assert_eq!(mime_of("noext"), None);
    }
}
