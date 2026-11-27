// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 08:39:25.884327
//+ Revised: 	2026/11/26 15:30:44.802435
// -----------------------------------------------------------------------------

//! The Markdown preview in the Code column, live from the editor's text; a link to a project
//! file opens it here, a web link in the browser. The blocks are drawn by `orin-ui-shared`, as a
//! virtual list so only the blocks on screen are laid out.

use crate::{
    code_view::CodeView,
    controls::{Availability, measured},
    markdown_view::{LINK_OUTSIDE_PROJECT, LINK_UNOPENABLE, LinkOpener, Links},
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Window, div, prelude::*, rgb};
use orin_markdown::{self as markdown, LinkTarget};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

const PREVIEW_ID: &str = "markdown-preview";

impl CodeView {
    /// The rendered form of `source`, the Markdown file at `file` (project-relative).
    pub fn markdown_preview(&self, file: &Path, source: &str, cx: &Context<Self>) -> AnyElement {
        let blocks = self.markdown_cache.blocks(source);
        let file_path = file.to_path_buf();
        let (file, view) = (file.to_path_buf(), cx.weak_entity());
        let open: LinkOpener = Rc::new(move |destination, window, cx| {
            let target = markdown::link_target(&file, destination);
            let followed = view.update(cx, |view, cx| view.follow_link(target, window, cx));
            if let Err(error) = followed {
                tracing::warn!(target: "orin::markdown", %error, "link opened after the code view closed");
            }
        });
        let links = Links {
            open,
            controls: self.controls.clone(),
        };
        div()
            .relative()
            .size_full()
            .bg(rgb(theme::colors().background))
            .child(self.preview_list.element(&file_path, blocks, links))
            .child(measured(PREVIEW_ID, Availability::Enabled, &self.controls))
            .into_any_element()
    }
}

impl CodeView {
    /// Follow a link of the preview to `target`: a web link opens in the browser, a project file
    /// here, and any other but an anchor says why it can't be opened.
    pub(crate) fn follow_link(
        &mut self,
        target: LinkTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            LinkTarget::External(url) => cx.open_url(&url),
            LinkTarget::File(path) => self.open_linked(path, window, cx),
            LinkTarget::Outside => self.fail(LINK_OUTSIDE_PROJECT, cx),
            LinkTarget::Unopenable => self.fail(LINK_UNOPENABLE, cx),
            LinkTarget::None => {
                tracing::debug!(target: "orin::markdown", "an anchor link has nothing to open");
            }
        }
    }

    /// Show `path`; the view gets the keyboard if the link that goes away had it.
    fn open_linked(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if self.focus().contains_focused(window, cx) {
            self.take_keyboard(window);
        }
        self.select_file(path, cx);
    }
}
