// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 21:40:33.063760
//+ Revised: 	2026/11/27 02:04:48.461564
// -----------------------------------------------------------------------------

//! Settings › About: what Orin is, its version and build, who makes it, its license, its links,
//! and where this run's log file is.

use crate::shared::SharedAccess;
use crate::{
    assets::{Icon, breren_logo},
    controls::ControlSpec,
    folders::show_in_file_manager,
    settings_page::{SettingsPage, setting},
    theme,
    widgets::version_setting,
};
use gpui::{AnyElement, Context, Div, FontWeight, div, img, prelude::*, rgb};

const AUTHOR: &str = "Ran# · ran.hash@proton.me";
const COMPANY_SITE: &str = "https://breren.com";
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// The license's name and version, as the repository's `LICENSE` file states them.
pub(super) const LICENSE_NAME: &str = "PayBack License (PBL) v2.0";
/// The License setting's description: the license by name and version, and the libraries' own.
pub(super) fn license_description() -> String {
    format!(
        "Orin is released under the {LICENSE_NAME}. The open-source libraries it is built with \
         keep their own licenses; the lock file lists each one."
    )
}

/// Logo size in design pixels: the original's detail needs room (40–56 px), so no simplified mark.
const LOGO_SIZE: f32 = 48.0;

/// The links under About: id, label, and the page they open below the repository.
const LINKS: [(&str, &str, &str); 4] = [
    ("about-source", "Source code", ""),
    ("about-releases", "Releases", "/releases"),
    ("about-changelog", "Changelog", "/blob/main/CHANGELOG.md"),
    ("about-issues", "Report a problem", "/issues"),
];

/// A button that opens a page in the browser: its id, icon and label, and the page.
struct Link {
    id: &'static str,
    glyph: Icon,
    label: &'static str,
    url: String,
}

impl Link {
    /// A link with the guide icon, as most of About's links have.
    fn guide(id: &'static str, label: &'static str, url: impl Into<String>) -> Self {
        Self {
            id,
            glyph: Icon::Guide,
            label,
            url: url.into(),
        }
    }
}

impl SettingsPage {
    pub(super) fn about_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        vec![
            about_header(),
            version_setting(env!("CARGO_PKG_VERSION")),
            self.made_by(cx),
            self.license_setting(cx),
            setting(
                "Links",
                "Orin's source, its releases and changes, and where to report a problem.",
                self.about_links(cx),
            ),
            self.log_setting(cx),
        ]
    }

    /// The author, and Breren, the company that publishes Orin, with its logo.
    fn made_by(&self, cx: &Context<Self>) -> AnyElement {
        let names = theme::column()
            .gap_1()
            .child(div().text_color(rgb(theme::colors().text)).child(AUTHOR))
            .child(self.link(
                Link::guide("about-company", "Made by Breren", COMPANY_SITE),
                cx,
            ));
        let company = theme::row()
            .gap_3()
            .child(img(breren_logo(theme::active_shade())).size(theme::scaled(LOGO_SIZE)))
            .child(names);
        setting(
            "Made by",
            "The author, and the company that publishes Orin.",
            company.into_any_element(),
        )
    }

    fn license_setting(&self, cx: &Context<Self>) -> AnyElement {
        let license = Link {
            id: "about-license",
            glyph: Icon::License,
            label: LICENSE_NAME,
            url: format!("{REPOSITORY}/blob/main/LICENSE"),
        };
        let locked = format!("{REPOSITORY}/blob/main/Cargo.lock");
        let links = theme::row()
            .gap_2()
            .child(self.link(license, cx))
            .child(self.link(
                Link::guide("about-third-party", "Libraries used", locked),
                cx,
            ));
        setting("License", license_description(), links.into_any_element())
    }

    fn about_links(&self, cx: &Context<Self>) -> AnyElement {
        theme::row()
            .flex_wrap()
            .gap_2()
            .children(LINKS.map(|(id, label, page)| {
                self.link(Link::guide(id, label, format!("{REPOSITORY}{page}")), cx)
            }))
            .into_any_element()
    }

    /// Where this run writes its log, with a button that shows it in the file manager.
    fn log_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            "Log",
            "Orin keeps a log of what it does, never what you type or what agents say. Attach it \
             when you report a problem.",
            self.log_control(cx).into_any_element(),
        )
    }

    fn log_control(&self, cx: &Context<Self>) -> Div {
        let Some(path) = self.log_path.as_deref() else {
            return div().text_color(rgb(theme::colors().muted)).child(
                "This run has no log file, because Orin couldn't open one when it started.",
            );
        };
        let path = path.to_owned();
        theme::row().child(
            ControlSpec::new("about-open-log", &self.controls, cx)
                .enabled(!self.closing(cx))
                .single_press()
                .tooltip("Show orin.log in your file manager")
                .icon_text(Icon::OpenFolder, "Open log folder", move |_, _, cx| {
                    show_in_file_manager(&path, cx)
                }),
        )
    }

    fn link(&self, link: Link, cx: &Context<Self>) -> AnyElement {
        let Link {
            id,
            glyph,
            label,
            url,
        } = link;
        // A double click must not open two browser tabs.
        ControlSpec::new(id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .single_press()
            .tooltip(format!("Open {url} in your browser"))
            .icon_text(glyph, label, move |_, _, cx| cx.open_url(&url))
    }
}

fn about_header() -> AnyElement {
    let colors = theme::colors();
    theme::column()
        .gap_1()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(theme::scaled(theme::HEADING_TEXT))
                .text_color(rgb(colors.text))
                .child("Orin"),
        )
        .child(
            div()
                .text_color(rgb(colors.muted))
                .child(env!("CARGO_PKG_DESCRIPTION")),
        )
        .into_any_element()
}
