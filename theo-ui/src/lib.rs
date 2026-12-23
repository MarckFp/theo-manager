//! # theo-ui
//!
//! The Theo Manager design system. It is the **only** place where markup and styles live
//! (REQUIREMENTS.md 8.2 and 8.4). Screens in `theo-app` compose these components and never
//! style anything themselves.
//!
//! Rules this crate follows:
//! - One component per UI pattern (8.4). Page templates, forms, menus and messages look the same
//!   everywhere.
//! - Closed components: no free `class` or `style` props (R-430). Variants are enums.
//! - One icon per concept ([`Icon`], R-428) and one action catalogue ([`Action`], R-422).
//! - Styles come from `assets/theo-ui.css`, built by `scripts/build-css.*` from `css/input.css`
//!   (Tailwind CSS v4 + daisyUI 5, no Node.js).

mod action;
mod button;
mod calendar;
mod card;
mod charts;
mod dashboard;
mod feedback;
mod filter;
mod form;
mod icon;
mod illustration;
mod landing;
mod layout;
mod map;
mod media;
mod menu;
mod native;
mod overlay;
mod page;
mod period;
mod rows;
mod shell;
mod table;
mod timeline;
mod typography;
mod version;

pub use action::{Action, ActionButton, EditActions, ReadOnly};
pub use calendar::{Calendar, CalendarEntry, Date, DayCell, DayGrid};
pub use button::{Button, ButtonKind, ButtonSize, ButtonVariant, IconButton};
pub use card::{Accent, AccentItem, AccentList, AssignmentRow, Avatar, BrandMark, Card, CheckList, ItemList, ListEntry, MeetingSection, RecordCard, SectionTone, SlotView, Tag};
pub use charts::{BarChart, ChartPoint, ChartSeries, LineChart, MonthMark, MonthStrip, ProgressRow, Sparkline, StatItem, StatList, StatTile, Trend};
pub use dashboard::{arrange, Dashboard, WidgetLayout};
pub use feedback::{use_toaster, Alert, Badge, EmptyState, Skeleton, Spinner, Toaster, Tone};
pub use filter::{Facet, FacetOption, FilterBar, FilterSelection};
pub use form::{
    Checkbox, ChipToggle, Choice, ChoiceCards, ColorPicker, Field, FileButton, Form, GridColumn, GridRow, InputKind, NumberGrid, PasswordInput, RuleChecklist, Select,
    SelectOption, Switch, TagSelect, TagToggle, TextArea, TextInput,
};
pub use icon::{Icon, IconSize, IconView};
pub use illustration::{Illustration, IllustrationKind};
pub use landing::{CompareCard, FeatureCard, Hero, PublicLayout, Section, StepCard};
pub use layout::{Align, Cluster, Container, Divider, Gap, Grid, Grow, Justify, Spacer, Split, Stack, StickyBar};
pub use native::{haptic, BackCloses};
pub use media::{FileLink, PageStack, Photo, Viewer, ViewerMessage, ZoomImage};
pub use map::{fit_camera, project, tile_grid, to_pixels, unproject, GeoPoint, MapCamera, MapShape, MapSize, MapTone, MapView, ShapeKind, TileSource};
pub use menu::{
    MenuButton, MenuItem, Placement, Popover, Segment, Segmented, SwitcherItem, WorkspaceSwitcher,
};
pub use overlay::{ConfirmDialog, Dialog};
pub use period::{month_name, MonthPicker, StepPicker, YearMonth, YearPicker};
pub use rows::{ChoiceList, PickList, Row, RowGroup, RowList};
pub use table::{DataTable, MatrixCell, MatrixTable};
pub use timeline::{Timeline, TimelineItem};
pub use page::{AuthLayout, ExternalLink, LinkButton, Page, TextLink, WizardLayout};
pub use shell::{AppShell, NavEntry, NavHub};
pub use typography::{Code, Heading, HeadingLevel, Text, TextTone};
pub use version::{app_version, set_app_version, VersionNote};

use dioxus::prelude::*;

/// Waits for `d` without blocking the UI, on every platform (web and native).
pub async fn sleep(d: std::time::Duration) {
    futures_timer::Delay::new(d).await;
}

/// The compiled design-system stylesheet.
pub const STYLESHEET: Asset = asset!("/assets/theo-ui.css");

/// Colour theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// Follow the operating system setting.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl Theme {
    /// Stable value for storage and segmented controls.
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    /// Parses [`Theme::as_str`].
    pub fn parse(s: &str) -> Self {
        match s {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::System,
        }
    }
}

/// Our own light theme (the default).
pub const THEO_LIGHT: &str = "theo-light";
/// Our own dark theme (the default).
pub const THEO_DARK: &str = "theo-dark";
/// daisyUI's light themes the user may choose (all are in the stylesheet).
pub const LIGHT_THEMES: [&str; 21] = ["acid", "autumn", "bumblebee", "caramellatte", "cmyk", "corporate", "cupcake", "cyberpunk", "emerald", "fantasy", "garden", "lemonade", "light", "lofi", "nord", "pastel", "retro", "silk", "valentine", "winter", "wireframe"];
/// daisyUI's dark themes the user may choose.
pub const DARK_THEMES: [&str; 14] = ["abyss", "aqua", "black", "business", "coffee", "dark", "dim", "dracula", "forest", "halloween", "luxury", "night", "sunset", "synthwave"];

/// A theme's name as shown: ours translated, daisyUI's by its own name ("Cupcake").
pub fn theme_label(name: &str) -> String {
    match name {
        THEO_LIGHT | THEO_DARK => theo_i18n::tr("ui-theme-theo"),
        other => {
            let mut c = other.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    }
}

/// A small preview of a theme: its background with its primary, secondary and accent colours, as
/// the theme draws them. For next to a theme choice.
#[component]
pub fn ThemeSwatch(theme: String) -> Element {
    let label = theo_i18n::tr!("ui-theme-preview", theme = theme_label(&theme));
    rsx! {
        div {
            "data-theme": "{theme}",
            class: "inline-flex h-10 shrink-0 items-center gap-1 rounded-field border border-base-300 bg-base-100 px-2",
            role: "img",
            "aria-label": "{label}",
            title: "{label}",
            span { class: "size-3 rounded-full bg-base-content" }
            span { class: "size-3 rounded-full bg-primary" }
            span { class: "size-3 rounded-full bg-secondary" }
            span { class: "size-3 rounded-full bg-accent" }
        }
    }
}

/// Root of every app that uses theo-ui: loads the stylesheet, applies the theme and hosts
/// the toasts. Use it once, around the router. `light` and `dark` are the themes used for each
/// mode (defaults: ours); in [`Theme::System`] the operating system's setting picks one, live.
#[component]
pub fn ThemeRoot(
    #[props(default)] theme: Theme,
    #[props(default = THEO_LIGHT.to_string())] light: String,
    #[props(default = THEO_DARK.to_string())] dark: String,
    children: Element,
) -> Element {
    feedback::provide_toaster();
    // Does the operating system prefer dark? Asked once, then followed when it changes.
    let mut os_dark = use_signal(|| false);
    use_future(move || async move {
        let mut watch = document::eval(
            "const m = window.matchMedia('(prefers-color-scheme: dark)'); dioxus.send(m.matches); m.addEventListener('change', e => dioxus.send(e.matches)); await new Promise(() => {});",
        );
        while let Ok(dark) = watch.recv::<bool>().await {
            os_dark.set(dark);
        }
    });
    let data_theme = match theme {
        Theme::System if os_dark() => dark,
        Theme::System => light,
        Theme::Light => light,
        Theme::Dark => dark,
    };
    let theme_now = data_theme.clone();
    rsx! {
        document::Stylesheet { href: STYLESHEET }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        document::Meta { name: "color-scheme", content: "light dark" }
        div { "data-theme": data_theme, "data-theme-root": "true", class: "min-h-dvh bg-base-100 font-sans text-base-content",
            native::ThemeColor { theme: theme_now }
            {children}
            feedback::ToastHost {}
        }
    }
}
