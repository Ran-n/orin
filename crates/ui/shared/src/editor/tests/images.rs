// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 03:04:37.602947
//+ Revised: 	2026/11/29 03:04:37.676899
// -----------------------------------------------------------------------------

//! A pasted image goes to the owner of a prompt that takes images, never into the text.

use super::*;
use gpui::{ClipboardItem, Image, ImageFormat};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";

fn paste_image(cx: &mut VisualTestContext) {
    let image = Image::from_bytes(ImageFormat::Png, PNG.to_vec());
    cx.update(|_, cx| cx.write_to_clipboard(ClipboardItem::new_image(&image)));
    cx.simulate_keystrokes("ctrl-v");
}

/// Every image the editor offered its owner.
fn offered(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Rc<RefCell<Vec<Image>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    cx.update(|_, cx| {
        cx.subscribe(editor, move |_, action: &EditorAction, _| {
            if let EditorAction::PastedImage(image) = action {
                sink.borrow_mut().push(image.clone());
            }
        })
        .detach();
    });
    seen
}

#[gpui::test]
fn component_an_image_pasted_where_images_are_taken_is_offered_not_typed(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, _, _| view.takes_images = true);
    let seen = offered(&editor, cx);
    paste_image(cx);
    cx.run_until_parked();
    let images = seen.borrow();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].bytes(), PNG);
    assert_eq!(
        update(&editor, cx, |view, _, _| view.buffer().text().to_owned()),
        ""
    );
}

#[gpui::test]
fn component_a_field_that_takes_no_images_ignores_one(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    let seen = offered(&editor, cx);
    paste_image(cx);
    cx.run_until_parked();
    assert!(seen.borrow().is_empty());
    assert_eq!(
        update(&editor, cx, |view, _, _| view.buffer().text().to_owned()),
        ""
    );
}
