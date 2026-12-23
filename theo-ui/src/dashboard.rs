//! Dashboard grid with widgets that users place and resize by dragging.
//!
//! Pointer events (not HTML drag-and-drop) are used, so it works with mouse, pen and touch.
//! Columns follow the grid's own width (container queries in `input.css`):
//! < 600 px → 1 column, < 1000 px → 2 columns, otherwise 4 columns. Rows are 10rem high.
//!
//! On 4 columns every widget has a place (column, row): it can be dropped on any cell, empty
//! ones too, so there can be gaps; widgets in the way move down. On fewer columns the widgets
//! follow each other in the same order (top to bottom, left to right), and dropping a widget on
//! another swaps their places.

use crate::icon::{Icon, IconSize, IconView};
use dioxus::prelude::*;
use theo_i18n::tr;
use std::collections::HashMap;
use std::rc::Rc;

/// Position and size of one widget. The order of the list is the order on screen.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetLayout {
    /// Identifier passed to `render`.
    pub id: String,
    /// Title in the widget header.
    pub title: String,
    /// Icon in the widget header.
    pub icon: Icon,
    /// Width in columns (1–4).
    pub cols: u8,
    /// Height in rows (1–3).
    pub rows: u8,
    /// Place on the 4-column grid: column (0–3) and row of the top left cell. `None`: the first
    /// free place (see [`arrange`]).
    pub pos: Option<(u8, u16)>,
}

impl WidgetLayout {
    /// Creates a widget layout (without a place: [`arrange`] gives it the first free one).
    pub fn new(id: impl Into<String>, title: impl Into<String>, icon: Icon, cols: u8, rows: u8) -> Self {
        Self { id: id.into(), title: title.into(), icon, cols: cols.clamp(1, 4), rows: rows.clamp(1, 3), pos: None }
    }

    /// The same widget at column `x`, row `y` of the 4-column grid.
    pub fn at(mut self, x: u8, y: u16) -> Self {
        self.pos = Some((x, y));
        self
    }
}

/// Columns of the wide grid, where places apply.
const GRID_COLS: u8 = 4;

fn overlaps(placed: &[WidgetLayout], x: u8, y: u16, w: &WidgetLayout) -> bool {
    placed.iter().any(|p| match p.pos {
        Some((px, py)) => x < px + p.cols && px < x + w.cols && y < py + u16::from(p.rows) && py < y + u16::from(w.rows),
        None => false,
    })
}

/// Gives every widget a place on the 4-column grid without overlaps: places are kept (`keep`, a
/// widget just moved or resized, first), a widget in the way moves down, widgets without a place
/// take the first free one. The result is in screen order (rows, then columns).
pub fn arrange(list: &[WidgetLayout], keep: Option<&str>) -> Vec<WidgetLayout> {
    let mut order: Vec<&WidgetLayout> = list.iter().collect();
    // Stable: widgets without a place keep their order.
    order.sort_by_key(|w| (keep != Some(w.id.as_str()), w.pos.is_none(), w.pos.map(|(x, y)| (y, x)).unwrap_or((0, 0))));
    let mut placed: Vec<WidgetLayout> = Vec::with_capacity(list.len());
    for w in order {
        let mut w = w.clone();
        w.cols = w.cols.clamp(1, GRID_COLS);
        w.rows = w.rows.clamp(1, 3);
        let spot = match w.pos {
            Some((x, y)) => {
                let x = x.min(GRID_COLS - w.cols);
                let mut y = y;
                while overlaps(&placed, x, y, &w) {
                    y += 1;
                }
                (x, y)
            }
            None => (0u16..)
                .flat_map(|y| (0..=GRID_COLS - w.cols).map(move |x| (x, y)))
                .find(|(x, y)| !overlaps(&placed, *x, *y, &w))
                .unwrap_or((0, 0)),
        };
        w.pos = Some(spot);
        placed.push(w);
    }
    placed.sort_by_key(|w| w.pos.map(|(x, y)| (y, x)));
    placed
}

const GAP_PX: f64 = 16.0;
const ROW_PX: f64 = 160.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    Move { from: usize, start: (f64, f64), cur: (f64, f64) },
    Resize { index: usize, start: (f64, f64), start_cols: u8, start_rows: u8, col_step: f64, max_cols: u8, axes: Axes },
}

/// What a resize handle changes: the corner both, the right edge the width, the bottom edge the
/// height.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Axes {
    Both,
    Width,
    Height,
}

impl Axes {
    fn width(self) -> bool {
        self != Axes::Height
    }
    fn height(self) -> bool {
        self != Axes::Width
    }
}

type Rect = (f64, f64, f64, f64);

/// The grid's cells while a widget is moved: their size with the gap, how many columns the grid
/// has now, and the moved widget's place when the move started. The target cell is that place
/// plus the distance moved in cells, so it does not depend on where the grid is on the page
/// (scrolling, headers above it) and is known from the first move.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cells {
    col_step: f64,
    row_step: f64,
    max_cols: u8,
    origin: (u8, u16),
}

/// Columns of a grid `width` pixels wide (as in input.css) and the width of a column with its gap.
fn columns(width: f64) -> (u8, f64) {
    let max_cols: u8 = if width < 600.0 { 1 } else if width < 1000.0 { 2 } else { 4 };
    let mc = f64::from(max_cols);
    (max_cols, (width - GAP_PX * (mc - 1.0)) / mc + GAP_PX)
}

/// Gesture state machine shared by all handles. Everything inside is `Copy`.
#[derive(Clone, Copy)]
struct Ctl {
    gesture: Signal<Option<Gesture>>,
    preview: Signal<Option<Vec<WidgetLayout>>>,
    target: Signal<Option<usize>>,
    rects: Signal<Vec<(String, Rect)>>,
    /// The grid's cells (moving on 4 columns) and the cell the moved widget would take.
    cells: Signal<Option<Cells>>,
    drop_cell: Signal<Option<(u8, u16)>>,
    current: CopyValue<Vec<WidgetLayout>>,
    on_change: EventHandler<Vec<WidgetLayout>>,
}

impl Ctl {
    fn moved(mut self, p: (f64, f64)) {
        let g = *self.gesture.peek();
        match g {
            Some(Gesture::Move { from, start, .. }) => {
                self.gesture.set(Some(Gesture::Move { from, start, cur: p }));
                let widgets = self.current.read().clone();
                // Four columns: the widget's place moved by the distance dragged, empty cell or not.
                let cells = *self.cells.peek();
                if let (Some(c), Some(w)) = (cells.filter(|c| c.max_cols == GRID_COLS && c.col_step > 0.0), widgets.get(from)) {
                    let dx = ((p.0 - start.0) / c.col_step).round();
                    let dy = ((p.1 - start.1) / c.row_step).round();
                    let x = (f64::from(c.origin.0) + dx).clamp(0.0, f64::from(GRID_COLS - w.cols)) as u8;
                    let y = (f64::from(c.origin.1) + dy).max(0.0) as u16;
                    if *self.drop_cell.peek() != Some((x, y)) {
                        self.drop_cell.set(Some((x, y)));
                    }
                    return;
                }
                let hit = self
                    .rects
                    .peek()
                    .iter()
                    .find(|(_, r)| p.0 >= r.0 && p.0 <= r.0 + r.2 && p.1 >= r.1 && p.1 <= r.1 + r.3)
                    .and_then(|(id, _)| widgets.iter().position(|w| &w.id == id));
                self.target.set(hit);
            }
            Some(Gesture::Resize { index, start, start_cols, start_rows, col_step, max_cols, axes }) => {
                if col_step <= 0.0 && axes.width() {
                    return;
                }
                let mut next = self.current.read().clone();
                if let Some(w) = next.get_mut(index) {
                    if axes.width() {
                        let eff = start_cols.min(max_cols);
                        let c = (f64::from(eff) + ((p.0 - start.0) / col_step).round())
                            .clamp(1.0, f64::from(max_cols)) as u8;
                        w.cols = if c == eff { start_cols } else { c };
                    }
                    if axes.height() {
                        w.rows = (f64::from(start_rows) + ((p.1 - start.1) / (ROW_PX + GAP_PX)).round())
                            .clamp(1.0, 3.0) as u8;
                    }
                }
                if self.preview.peek().as_ref() != Some(&next) {
                    self.preview.set(Some(next));
                }
            }
            None => {}
        }
    }

    fn up(mut self) {
        let g = *self.gesture.peek();
        match g {
            Some(Gesture::Move { from, cur, .. }) => {
                let to = *self.target.peek();
                // Moves can come before the grid is measured: work the cell out at the end too.
                if self.drop_cell.peek().is_none() {
                    self.moved(cur);
                }
                let cell = *self.drop_cell.peek();
                let mut next = self.current.read().clone();
                if let Some(cell) = cell
                    && let Some(w) = next.get_mut(from)
                {
                    // Four columns: the widget takes that cell; widgets in the way move down.
                    if w.pos != Some(cell) {
                        w.pos = Some(cell);
                        let id = w.id.clone();
                        self.on_change.call(arrange(&next, Some(&id)));
                    }
                } else if let Some(to) = to
                    && to != from
                    && from < next.len()
                    && to < next.len()
                {
                    // Fewer columns: the two widgets swap places.
                    let (a, b) = (next[from].pos, next[to].pos);
                    next[from].pos = b;
                    next[to].pos = a;
                    let id = next[from].id.clone();
                    self.on_change.call(arrange(&next, Some(&id)));
                }
            }
            Some(Gesture::Resize { index, .. }) => {
                let next = self.preview.peek().clone();
                if let Some(next) = next {
                    let id = next.get(index).map(|w| w.id.clone());
                    self.on_change.call(arrange(&next, id.as_deref()));
                }
            }
            None => return,
        }
        self.gesture.set(None);
        self.preview.set(None);
        self.target.set(None);
        self.cells.set(None);
        self.drop_cell.set(None);
    }
}

/// A widget's contents, in a component of their own: moving a widget redraws the grid on every
/// pointer move, and unchanged contents (charts, lists…) are then skipped. The contents still
/// follow the data they read.
#[component]
fn WidgetBody(layout: WidgetLayout, render: Callback<WidgetLayout, Element>) -> Element {
    render.call(layout)
}

/// The dashboard grid. In `editing` mode each widget shows a drag handle (top left) and a
/// resize handle (bottom right). Changes are reported through `on_change`.
#[component]
pub fn Dashboard(
    widgets: Vec<WidgetLayout>,
    editing: bool,
    on_change: EventHandler<Vec<WidgetLayout>>,
    /// Renders the body of a widget from its layout (id and current size, also while resizing).
    render: Callback<WidgetLayout, Element>,
) -> Element {
    let mut gesture = use_signal(|| None::<Gesture>);
    let preview = use_signal(|| None::<Vec<WidgetLayout>>);
    let mut target = use_signal(|| None::<usize>);
    let mut rects = use_signal(Vec::<(String, Rect)>::new);
    let mut nodes = use_signal(HashMap::<String, Rc<MountedData>>::new);
    let mut grid = use_signal(|| None::<Rc<MountedData>>);
    let mut cells = use_signal(|| None::<Cells>);
    let mut drop_cell = use_signal(|| None::<(u8, u16)>);
    // The grid's width, kept up to date (resize observer), so a gesture knows the cells at once.
    let mut grid_width = use_signal(|| 0.0f64);

    // Latest widgets, with their places, readable from event handlers without re-rendering.
    // Gestures keep indexes into it, so it does not change while one runs.
    let current = use_hook(|| CopyValue::new(Vec::<WidgetLayout>::new()));
    let mut writer = current;
    let active = gesture();
    if active.is_none() {
        writer.set(arrange(&widgets, None));
    }

    let list = arrange(&preview().unwrap_or_else(|| current.peek().clone()), None);
    let ctl = Ctl { gesture, preview, target, rects, cells, drop_cell, current, on_change };
    let ghost = match (active, drop_cell()) {
        (Some(Gesture::Move { from, .. }), Some((x, y))) => current.peek().get(from).map(|w| (x, y, w.cols, w.rows)),
        _ => None,
    };
    let on_move = move |p: (f64, f64)| ctl.moved(p);
    // One column (phones): a widget's width cannot change, so no width handles.
    let wide = columns(grid_width()).0 > 1;
    let on_up = move || ctl.up();

    rsx! {
        div {
            class: "theo-dash-wrap",
            onmounted: move |e| grid.set(Some(e.data())),
            onresize: move |e: ResizeEvent| {
                if let Ok(size) = e.get_content_box_size()
                    && size.width > 0.0
                    && size.width != *grid_width.peek()
                {
                    grid_width.set(size.width);
                }
            },
            div { class: "theo-dash",
                // Where the moved widget will go (4 columns only).
                if let Some((x, y, w, h)) = ghost {
                    div {
                        class: "theo-dash-ghost pointer-events-none rounded-box border-2 border-dashed border-primary/60 bg-primary/5",
                        "data-placed": "true",
                        style: "--x: {x + 1}; --y: {y + 1}; --w: {w}; --h: {h};",
                    }
                }
                for (i, w) in list.iter().cloned().enumerate() {
                    {
                        let id_mount = w.id.clone();
                        let id_move = w.id.clone();
                        let resizing = matches!(active, Some(Gesture::Resize { index, .. }) if current.peek().get(index).is_some_and(|c| c.id == w.id));
                        let (motion, state_class) = match active {
                            Some(Gesture::Move { from, start, cur }) if from == i => (
                                format!("transform: translate({}px, {}px) scale(1.02); z-index: 30;", cur.0 - start.0, cur.1 - start.1),
                                "shadow-2xl shadow-base-content/20 opacity-90 cursor-grabbing",
                            ),
                            Some(Gesture::Move { .. }) if target() == Some(i) && drop_cell().is_none() => (String::new(), "ring-2 ring-primary ring-offset-2 ring-offset-base-200"),
                            _ if resizing => (String::new(), "ring-2 ring-primary/60"),
                            _ => (String::new(), "transition-[transform,box-shadow] duration-300"),
                        };
                        // The place on 4 columns (input.css reads these only there).
                        let (px, py) = w.pos.unwrap_or((0, 0));
                        let style = format!("--x: {}; --y: {}; --w: {}; --h: {}; {motion}", px + 1, py + 1, w.cols, w.rows);
                        let edit_class = if editing { "border-dashed border-primary/40" } else { "border-base-300" };
                        let move_label = theo_i18n::tr!("ui-widget-move", name = w.title.clone());
                        let remove_label = theo_i18n::tr!("ui-widget-remove", name = w.title.clone());
                        let resize_label = theo_i18n::tr!("ui-widget-resize", name = w.title.clone());
                        let width_label = theo_i18n::tr!("ui-widget-resize-width", name = w.title.clone());
                        let height_label = theo_i18n::tr!("ui-widget-resize-height", name = w.title.clone());
                        // Starts a resize from a handle (the corner, an edge or a grip).
                        let (cols, rows) = (w.cols, w.rows);
                        let mut start_resize = move |e: PointerEvent, axes: Axes| {
                            e.prevent_default();
                            let p = e.client_coordinates();
                            let width = *grid_width.peek();
                            let (max_cols, col_step) = if width > 0.0 { columns(width) } else { (4, 0.0) };
                            gesture.set(Some(Gesture::Resize { index: i, start: (p.x, p.y), start_cols: cols, start_rows: rows, col_step, max_cols, axes }));
                            if col_step > 0.0 {
                                return;
                            }
                            spawn(async move {
                                let node = grid.peek().clone();
                                if let Some(n) = node
                                    && let Ok(r) = n.get_client_rect().await
                                {
                                    let (max_cols, step) = columns(r.size.width);
                                    let g = *gesture.peek();
                                    if let Some(Gesture::Resize { index, start, start_cols, start_rows, axes, .. }) = g {
                                        gesture.set(Some(Gesture::Resize { index, start, start_cols, start_rows, col_step: step, max_cols, axes }));
                                    }
                                }
                            });
                        };
                        rsx! {
                            div {
                                key: "{w.id}",
                                class: "group relative flex min-w-0 flex-col overflow-hidden rounded-box border bg-base-100 shadow-xs {edit_class} {state_class}",
                                "data-span": "{w.cols}",
                                "data-rows": "{w.rows}",
                                "data-placed": "true",
                                style,
                                onmounted: move |e| {
                                    nodes.write().insert(id_mount.clone(), e.data());
                                },
                                div { class: "flex items-center gap-2 px-4 pt-3.5 pb-1",
                                    if editing {
                                        button {
                                            r#type: "button",
                                            class: "-ml-1.5 cursor-grab rounded-field p-1 text-base-content/50 hover:bg-base-200 hover:text-base-content active:cursor-grabbing",
                                            style: "touch-action: none;",
                                            "aria-label": "{move_label}",
                                            onpointerdown: move |e: PointerEvent| {
                                                e.prevent_default();
                                                let p = e.client_coordinates();
                                                gesture.set(Some(Gesture::Move { from: i, start: (p.x, p.y), cur: (p.x, p.y) }));
                                                // Picked up: a tick, where the device has one.
                                                crate::native::haptic();
                                                target.set(Some(i));
                                                drop_cell.set(None);
                                                let width = *grid_width.peek();
                                                if width > 0.0 {
                                                    let (max_cols, col_step) = columns(width);
                                                    cells.set(Some(Cells { col_step, row_step: ROW_PX + GAP_PX, max_cols, origin: (px, py) }));
                                                } else {
                                                    cells.set(None);
                                                }
                                                // Fewer columns: where the other widgets are, to swap with the one under the pointer.
                                                let moved_id = id_move.clone();
                                                spawn(async move {
                                                    let snapshot: Vec<(String, Rc<MountedData>)> = nodes.peek().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                                                    let mut out = Vec::new();
                                                    for (k, n) in snapshot {
                                                        if let Ok(r) = n.get_client_rect().await {
                                                            out.push((k, (r.origin.x, r.origin.y, r.size.width, r.size.height)));
                                                        }
                                                    }
                                                    // Not measured yet (no resize event so far): the grid now.
                                                    if cells.peek().is_none()
                                                        && out.iter().any(|(k, _)| *k == moved_id)
                                                        && let Some(n) = grid.peek().clone()
                                                        && let Ok(r) = n.get_client_rect().await
                                                    {
                                                        let (max_cols, col_step) = columns(r.size.width);
                                                        cells.set(Some(Cells { col_step, row_step: ROW_PX + GAP_PX, max_cols, origin: (px, py) }));
                                                    }
                                                    rects.set(out);
                                                });
                                            },
                                            onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                            onpointerup: move |_| on_up(),
                                            onpointercancel: move |_| on_up(),
                                            IconView { icon: Icon::Drag, size: IconSize::Sm }
                                        }
                                    }
                                    span { class: "text-base-content/50", IconView { icon: w.icon, size: IconSize::Sm } }
                                    h3 { class: "min-w-0 flex-1 truncate text-sm font-medium text-base-content/80", "{w.title}" }
                                    if editing {
                                        button {
                                            r#type: "button",
                                            class: "-mr-1.5 rounded-field p-1 text-base-content/50 hover:bg-error/10 hover:text-error",
                                            "aria-label": "{remove_label}",
                                            title: tr("action-remove"),
                                            onclick: {
                                                let id = w.id.clone();
                                                move |_| {
                                                    let rest: Vec<WidgetLayout> = current.peek().iter().filter(|x| x.id != id).cloned().collect();
                                                    on_change.call(rest);
                                                }
                                            },
                                            IconView { icon: Icon::Close, size: IconSize::Sm }
                                        }
                                    }
                                }
                                div { class: if editing { "min-h-0 flex-1 overflow-auto px-4 pb-8 pt-2 pr-8" } else { "min-h-0 flex-1 overflow-auto px-4 pb-3 pt-2" }, WidgetBody { layout: w.clone(), render } }
                                if editing {
                                    // With a mouse or pen, the right and bottom edges resize too. Not on
                                    // touch screens: a scroll starting near an edge would resize by mistake.
                                    if wide {
                                        div {
                                            class: "absolute inset-y-12 right-0 z-10 hidden w-2 cursor-ew-resize pointer-fine:block",
                                            style: "touch-action: none;",
                                            "aria-hidden": "true",
                                            onpointerdown: move |e: PointerEvent| start_resize(e, Axes::Width),
                                            onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                            onpointerup: move |_| on_up(),
                                            onpointercancel: move |_| on_up(),
                                        }
                                    }
                                    div {
                                        class: "absolute inset-x-12 bottom-0 z-10 hidden h-2 cursor-ns-resize pointer-fine:block",
                                        style: "touch-action: none;",
                                        "aria-hidden": "true",
                                        onpointerdown: move |e: PointerEvent| start_resize(e, Axes::Height),
                                        onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                        onpointerup: move |_| on_up(),
                                        onpointercancel: move |_| on_up(),
                                    }
                                    // Grips in the middle of the right and bottom edges: always shown on touch screens; with a
                                    // mouse only over the widget (less clutter), or with the keyboard.
                                    if wide {
                                        button {
                                            r#type: "button",
                                            class: "absolute right-0 top-1/2 z-20 flex h-12 w-5 -translate-y-1/2 cursor-ew-resize items-center justify-center text-base-content/30 transition-opacity hover:text-primary focus-visible:opacity-100 pointer-fine:opacity-0 pointer-fine:group-hover:opacity-100",
                                            style: "touch-action: none;",
                                            "aria-label": "{width_label}",
                                            title: "{width_label}",
                                            onpointerdown: move |e: PointerEvent| start_resize(e, Axes::Width),
                                            onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                            onpointerup: move |_| on_up(),
                                            onpointercancel: move |_| on_up(),
                                            span { class: "h-8 w-1 rounded-full bg-current" }
                                        }
                                    }
                                    button {
                                        r#type: "button",
                                        class: "absolute bottom-0 left-1/2 z-20 flex h-5 w-12 -translate-x-1/2 cursor-ns-resize items-center justify-center text-base-content/30 transition-opacity hover:text-primary focus-visible:opacity-100 pointer-fine:opacity-0 pointer-fine:group-hover:opacity-100",
                                        style: "touch-action: none;",
                                        "aria-label": "{height_label}",
                                        title: "{height_label}",
                                        onpointerdown: move |e: PointerEvent| start_resize(e, Axes::Height),
                                        onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                        onpointerup: move |_| on_up(),
                                        onpointercancel: move |_| on_up(),
                                        span { class: "h-1 w-8 rounded-full bg-current" }
                                    }
                                    // The corner: width and height.
                                    button {
                                        r#type: "button",
                                        class: "absolute bottom-1 right-1 z-20 cursor-nwse-resize rounded-field p-1 text-base-content/40 hover:bg-base-200 hover:text-primary",
                                        style: "touch-action: none;",
                                        "aria-label": "{resize_label}",
                                        title: "{resize_label}",
                                        onpointerdown: move |e: PointerEvent| start_resize(e, Axes::Both),
                                        onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                                        onpointerup: move |_| on_up(),
                                        onpointercancel: move |_| on_up(),
                                        IconView { icon: Icon::Resize, size: IconSize::Sm }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            // While dragging with a mouse, this layer receives the moves (touch keeps them on the handle).
            if active.is_some() {
                div {
                    class: "fixed inset-0 z-50 cursor-grabbing",
                    style: "touch-action: none;",
                    onpointermove: move |e: PointerEvent| { let p = e.client_coordinates(); on_move((p.x, p.y)) },
                    onpointerup: move |_| on_up(),
                    onpointercancel: move |_| on_up(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(id: &str, cols: u8, rows: u8) -> WidgetLayout {
        WidgetLayout::new(id, id, Icon::Dashboard, cols, rows)
    }

    #[test]
    fn widgets_without_a_place_fill_the_first_free_cells() {
        let out = arrange(&[w("a", 2, 1), w("b", 1, 2), w("c", 1, 1), w("d", 4, 1)], None);
        let at = |id: &str| out.iter().find(|x| x.id == id).and_then(|x| x.pos);
        assert_eq!(at("a"), Some((0, 0)));
        assert_eq!(at("b"), Some((2, 0)));
        assert_eq!(at("c"), Some((3, 0)));
        assert_eq!(at("d"), Some((0, 2)));
    }

    #[test]
    fn a_dropped_widget_keeps_its_cell_leaves_gaps_and_pushes_others_down() {
        let placed = arrange(&[w("a", 1, 1), w("b", 1, 1)], None);
        // "b" dropped far away: an empty row stays between them.
        let mut next = placed.clone();
        if let Some(b) = next.iter_mut().find(|x| x.id == "b") {
            b.pos = Some((3, 2));
        }
        let out = arrange(&next, Some("b"));
        assert_eq!(out.iter().find(|x| x.id == "b").and_then(|x| x.pos), Some((3, 2)));
        assert_eq!(out.iter().find(|x| x.id == "a").and_then(|x| x.pos), Some((0, 0)));
        // "b" dropped onto "a": "b" keeps the cell, "a" moves down.
        if let Some(b) = next.iter_mut().find(|x| x.id == "b") {
            b.pos = Some((0, 0));
        }
        let out = arrange(&next, Some("b"));
        assert_eq!(out.iter().find(|x| x.id == "b").and_then(|x| x.pos), Some((0, 0)));
        assert_eq!(out.iter().find(|x| x.id == "a").and_then(|x| x.pos), Some((0, 1)));
        // Screen order follows the places.
        assert_eq!(out.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["b", "a"]);
    }

    #[test]
    fn a_wide_widget_stays_inside_the_grid() {
        let out = arrange(&[w("a", 3, 1).at(3, 0)], None);
        assert_eq!(out[0].pos, Some((1, 0)));
    }
}
