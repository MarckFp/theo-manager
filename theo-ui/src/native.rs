//! Behaviour that makes the app feel like an app of the device, the same on Android, iOS,
//! Windows and macOS (in the browser, installed, or in the desktop and phone builds):
//!
//! - [`BackCloses`]: the back button or gesture (Android's back, a mouse's back button, the
//!   browser's back, Safari's swipe) closes the open sheet, dialog, menu or viewer first, instead
//!   of leaving the page under it.
//! - [`haptic`]: a short tick of the device, where it has one (Android phones; elsewhere nothing).
//! - [`ThemeColor`]: the status bar and the title bar of the installed app take the colour of the
//!   theme in use.

use dioxus::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// Each open layer gets a number; a later layer (a confirmation over a dialog) a higher one.
static NEXT_LAYER: AtomicU32 = AtomicU32::new(1);

/// Put inside a layer that is shown (a dialog, a sheet, a menu, a viewer): while it is mounted,
/// *back* calls `onclose` instead of going to the page before.
///
/// How: opening adds a step to the browser's history (same address, marked with the layer's
/// number). *Back* removes that step, and the layer closes. Closing it any other way (Close,
/// Escape, a tap outside) removes the step again, so *back* afterwards still goes to the page
/// before. A layer that closes because the app went to another page leaves its step alone.
#[component]
pub fn BackCloses(onclose: EventHandler<()>) -> Element {
    let layer = use_hook(|| NEXT_LAYER.fetch_add(1, Ordering::Relaxed));
    use_future(move || async move {
        let mut watch = document::eval(&format!(
            r#"
            const layer = {layer};
            window.__theoLayers = window.__theoLayers || {{}};
            let added = false;
            const on = () => {{
                if (!added) return;
                const now = (history.state && history.state.theoLayer) || 0;
                if (now < layer) {{
                    window.removeEventListener("popstate", on);
                    delete window.__theoLayers[layer];
                    dioxus.send(true);
                }}
            }};
            window.__theoLayers[layer] = on;
            window.addEventListener("popstate", on);
            // Not when the layer closed meanwhile.
            const add = () => {{
                if (window.__theoLayers[layer] !== on) return;
                history.pushState(Object.assign({{}}, history.state, {{ theoLayer: layer }}), "");
                added = true;
            }};
            // A layer that just closed is still taking its step away (history.back() is not
            // done at once): add this one after, or that *back* would close this one too.
            if (window.__theoGoingBack) {{
                const after = () => {{ window.removeEventListener("popstate", after); setTimeout(add, 0); }};
                window.addEventListener("popstate", after);
            }} else {{
                add();
            }}
            await new Promise(() => {{}});
            "#
        ));
        if watch.recv::<bool>().await.is_ok() {
            onclose.call(());
        }
    });
    use_drop(move || {
        // Closed by the app (not by *back*): take the history step away again, but only when it
        // is still the current one (going to another page made a newer step).
        let _ = document::eval(&format!(
            r#"
            const layer = {layer};
            const on = window.__theoLayers && window.__theoLayers[layer];
            if (on) {{
                window.removeEventListener("popstate", on);
                delete window.__theoLayers[layer];
                if (history.state && history.state.theoLayer === layer) {{
                    window.__theoGoingBack = true;
                    const done = () => {{ window.__theoGoingBack = false; window.removeEventListener("popstate", done); }};
                    window.addEventListener("popstate", done);
                    history.back();
                }}
            }}
            "#
        ));
    });
    rsx! {}
}

/// A short tick of the device (picking up a widget, a sheet that will close). Phones that have
/// it (Android); nothing on the others.
pub fn haptic() {
    let _ = document::eval("if (navigator.vibrate) { try { navigator.vibrate(8); } catch (e) {} }");
}

/// Gives the status bar (phones) and the title bar (installed app on a computer) the background
/// colour of the theme in use, also when it is not the system's light or dark. `theme` is only
/// there to run again when it changes.
#[component]
pub fn ThemeColor(theme: String) -> Element {
    use_effect(use_reactive!(|theme| {
        let _ = &theme;
        let _ = document::eval(
            r#"
            requestAnimationFrame(() => {
                const root = document.querySelector("[data-theme-root]");
                if (!root) return;
                const colour = getComputedStyle(root).backgroundColor;
                document.querySelectorAll('meta[name="theme-color"]').forEach(m => m.remove());
                const meta = document.createElement("meta");
                meta.name = "theme-color";
                meta.content = colour;
                document.head.appendChild(meta);
            });
            "#,
        );
    }));
    rsx! {}
}
