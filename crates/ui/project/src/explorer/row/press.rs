//! The presses on a tree row: a left press opens the entry, a right press asks for its menu.

use super::super::{Explorer, ExplorerEvent};
use gpui::{App, Context, MouseDownEvent, Window};
use orin_project::Entry;

/// A press on an entry's row: a folder opens or closes, and a file is asked to open. The rest of
/// a double click does nothing, or a folder would close and open again.
pub(super) fn open_on_press(
    entry: &Entry,
    cx: &Context<Explorer>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let entry = entry.clone();
    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
        // As with any control, a press of the mouse leaves the keyboard where it is.
        window.prevent_default();
        if event.click_count > 1 {
            return;
        }
        view.cursor = Some(entry.relative_path.clone());
        view.open_entry(&entry, cx)
    })
}

/// A right press on an entry's row asks for its menu, hanging from the row.
pub(super) fn menu_on_press(
    entry: &Entry,
    anchor: String,
    cx: &Context<Explorer>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let path = entry.relative_path.clone();
    cx.listener(move |_, _: &MouseDownEvent, window, cx| {
        window.prevent_default();
        cx.stop_propagation();
        cx.emit(ExplorerEvent::Menu {
            path: path.clone(),
            anchor: anchor.clone(),
        });
    })
}
