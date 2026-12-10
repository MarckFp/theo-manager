//! The action catalogue (R-422): one label, one icon and one style per action, everywhere.

use crate::button::{Button, ButtonKind, ButtonVariant};
use crate::icon::Icon;
use dioxus::prelude::*;
use theo_i18n::tr;

/// Every user action the app offers. Screens use these, never their own button texts.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Save,
    Cancel,
    Back,
    Next,
    Finish,
    Edit,
    Delete,
    Add,
    Customize,
    Done,
    ResetLayout,
    SignIn,
    SignUp,
    SignOut,
    Lock,
    Unlock,
    UnlockBiometric,
    CreateCongregation,
    TryDemo,
    Regenerate,
    Export,
    Invite,
    Filters,
    ClearFilters,
    Remove,
    MakeFamilyHead,
    CopyLink,
    Copy,
    MoveAway,
    MoveBack,
    View,
    AddMembers,
    Settings,
    CreateBackup,
    RestoreBackup,
    MoveToCloud,
    MoveToDevice,
    ManageLabels,
    Apply,
    Undo,
    Send,
    ViewAs,
    StopViewAs,
}

/// Marks what is below as read-only (a page the user may see but not change): every
/// [`ActionButton`] whose action changes data ([`Action::changes_data`]) is left out. Provide it
/// once, high up, with a signal the app updates (for example per page).
#[derive(Clone, Copy)]
pub struct ReadOnly(pub Signal<bool>);

impl Action {
    /// Does this action change data (and so needs write permission)?
    pub fn changes_data(self) -> bool {
        matches!(
            self,
            Action::Save
                | Action::Edit
                | Action::Delete
                | Action::Add
                | Action::Regenerate
                | Action::Invite
                | Action::Remove
                | Action::MakeFamilyHead
                | Action::MoveAway
                | Action::MoveBack
                | Action::AddMembers
                | Action::ManageLabels
                | Action::Apply
                | Action::Undo
                | Action::Send
                | Action::Settings
                | Action::CopyLink
        )
    }

    /// The label, in the language in use (R-610 / R-429).
    pub fn label(self) -> String {
        match self {
            Action::Save => tr("action-save"),
            Action::Cancel => tr("action-cancel"),
            Action::Back => tr("action-back"),
            Action::Next => tr("action-next"),
            Action::Finish => tr("action-finish"),
            Action::Edit => tr("action-edit"),
            Action::Delete => tr("action-delete"),
            Action::Add => tr("action-add"),
            Action::Customize => tr("action-customize"),
            Action::Done => tr("action-done"),
            Action::ResetLayout => tr("action-reset-layout"),
            Action::SignIn => tr("action-sign-in"),
            Action::SignUp => tr("action-sign-up"),
            Action::SignOut => tr("action-sign-out"),
            Action::Lock => tr("action-lock"),
            Action::Unlock => tr("action-unlock"),
            Action::UnlockBiometric => tr("action-unlock-biometric"),
            Action::CreateCongregation => tr("action-create-congregation"),
            Action::TryDemo => tr("action-try-demo"),
            Action::Regenerate => tr("action-regenerate"),
            Action::Export => tr("action-export"),
            Action::Invite => tr("action-invite"),
            Action::Filters => tr("action-filters"),
            Action::ClearFilters => tr("action-clear-filters"),
            Action::Remove => tr("action-remove"),
            Action::MakeFamilyHead => tr("action-make-family-head"),
            Action::CopyLink => tr("action-copy-link"),
            Action::Copy => tr("action-copy"),
            Action::MoveAway => tr("action-move-away"),
            Action::MoveBack => tr("action-move-back"),
            Action::View => tr("action-view"),
            Action::ViewAs => tr("action-view-as"),
            Action::StopViewAs => tr("action-stop-view-as"),
            Action::AddMembers => tr("action-add-members"),
            Action::Settings => tr("action-settings"),
            Action::CreateBackup => tr("action-create-backup"),
            Action::RestoreBackup => tr("action-restore-backup"),
            Action::MoveToCloud => tr("action-move-to-cloud"),
            Action::MoveToDevice => tr("action-move-to-device"),
            Action::ManageLabels => tr("action-manage-labels"),
            Action::Apply => tr("action-apply"),
            Action::Undo => tr("action-undo"),
            Action::Send => tr("action-send"),
        }
    }

    /// The icon of the action, if it has one.
    pub fn icon(self) -> Option<Icon> {
        match self {
            Action::Save => Some(Icon::Save),
            Action::Done => Some(Icon::Check),
            Action::Settings => Some(Icon::Settings),
            Action::CreateBackup => Some(Icon::Download),
            Action::RestoreBackup => Some(Icon::Upload),
            Action::MoveToCloud => Some(Icon::Cloud),
            Action::MoveToDevice => Some(Icon::Local),
            Action::ManageLabels => Some(Icon::Tag),
            Action::Apply => Some(Icon::Check),
            Action::Undo => Some(Icon::MoveBack),
            Action::Send => Some(Icon::Send),
            Action::Next => Some(Icon::ArrowRight),
            Action::Finish => Some(Icon::Check),
            Action::Edit => Some(Icon::Edit),
            Action::Delete => Some(Icon::Trash),
            Action::Export => Some(Icon::Download),
            Action::Invite => Some(Icon::Invitation),
            Action::Filters => Some(Icon::Filter),
            Action::ClearFilters | Action::Remove => Some(Icon::Close),
            Action::MakeFamilyHead => Some(Icon::FamilyHead),
            Action::CopyLink => Some(Icon::Copy),
            Action::Copy => Some(Icon::Copy),
            Action::MoveAway => Some(Icon::MovedAway),
            Action::MoveBack => Some(Icon::MoveBack),
            Action::View => Some(Icon::ArrowRight),
            Action::ViewAs => Some(Icon::Show),
            Action::StopViewAs => Some(Icon::Hide),
            Action::AddMembers => Some(Icon::SignUp),
            Action::Add | Action::CreateCongregation => Some(Icon::Plus),
            Action::Customize => Some(Icon::Settings),
            Action::ResetLayout | Action::Regenerate => Some(Icon::Refresh),
            Action::SignIn => Some(Icon::SignIn),
            Action::SignUp => Some(Icon::SignUp),
            Action::SignOut => Some(Icon::SignOut),
            Action::Lock => Some(Icon::Lock),
            Action::Unlock => Some(Icon::Unlock),
            Action::UnlockBiometric => Some(Icon::Fingerprint),
            Action::TryDemo => Some(Icon::Sparkles),
            Action::Cancel | Action::Back => None,
        }
    }

    /// The default button style of the action (R-423).
    pub fn variant(self) -> ButtonVariant {
        match self {
            Action::Save
            | Action::Next
            | Action::Finish
            | Action::SignIn
            | Action::SignUp
            | Action::Unlock
            | Action::CreateCongregation
            | Action::Add
            | Action::AddMembers
            | Action::Done => ButtonVariant::Primary,
            // Sign out ends the session, so it uses the same red style as other leaving actions.
            Action::Delete | Action::SignOut => ButtonVariant::Destructive,
            Action::Cancel
            | Action::Back
            | Action::ResetLayout
            | Action::Regenerate
            | Action::ClearFilters
            | Action::Remove
            | Action::Undo => {
                ButtonVariant::Ghost
            }
            _ => ButtonVariant::Secondary,
        }
    }
}

/// The buttons of a dialog that edits one thing: Delete and Save side by side (Delete only when
/// it exists), Cancel below over the full width. Put it in the `actions` of a `Dialog`.
#[component]
pub fn EditActions(
    on_save: EventHandler<()>,
    on_cancel: EventHandler<()>,
    #[props(default)] on_delete: Option<EventHandler<()>>,
    #[props(default)] save_label: Option<String>,
) -> Element {
    let save_span = if on_delete.is_some() { "" } else { "col-span-2" };
    rsx! {
        div { class: "grid w-full! grid-cols-2 gap-2 [&_button]:w-full",
            if let Some(d) = on_delete {
                ActionButton { action: Action::Delete, onclick: move |_| d.call(()) }
            }
            div { class: save_span,
                ActionButton { action: Action::Save, label: save_label, onclick: move |_| on_save.call(()) }
            }
            div { class: "col-span-2",
                ActionButton { action: Action::Cancel, onclick: move |_| on_cancel.call(()) }
            }
        }
    }
}

/// A button for a catalogue [`Action`]. Use `variant` only to demote a primary action
/// when a screen already has one (R-423: at most one primary per screen).
#[component]
pub fn ActionButton(
    action: Action,
    #[props(default)] variant: Option<ButtonVariant>,
    #[props(default)] kind: ButtonKind,
    #[props(default)] loading: bool,
    #[props(default)] disabled: bool,
    #[props(default)] full_width: bool,
    #[props(default)] label: Option<String>,
    /// On small screens, show only the icon (see [`Button`]).
    #[props(default)]
    compact: bool,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    // On a read-only page, actions that change data are not offered at all.
    if action.changes_data() && try_consume_context::<ReadOnly>().is_some_and(|r| (r.0)()) {
        return rsx! {};
    }
    rsx! {
        Button {
            variant: variant.unwrap_or(action.variant()),
            kind,
            icon: action.icon(),
            loading,
            disabled,
            full_width,
            compact,
            onclick: move |e| {
                if let Some(h) = &onclick {
                    h.call(e)
                }
            },
            {label.unwrap_or_else(|| action.label())}
        }
    }
}
