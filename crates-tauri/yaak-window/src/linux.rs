use gtk::prelude::*;
use tauri::{Runtime, WebviewWindow};

/// Give a window that draws its own titlebar the frame GTK draws on Wayland: the shadow,
/// and the resize handles that live in it.
///
/// `decorations(false)` makes tao install an empty titlebar widget and then mark the window
/// undecorated. The empty titlebar alone is enough to hide the native one, but the
/// undecorated flag also drops the shadow, and Wayland compositors such as Mutter don't add
/// one of their own. Turning the flag back on keeps the titlebar empty and restores the frame.
///
/// On X11 tao installs no such widget, so the same call would bring back a full titlebar.
pub(crate) fn enable_client_side_frame<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let win = window.clone();
    window.run_on_main_thread(move || {
        let Ok(gtk_window) = win.gtk_window() else {
            return;
        };
        if gtk_window.display().backend().is_wayland() && gtk_window.titlebar().is_some() {
            gtk_window.set_decorated(true);
        }
    })
}
