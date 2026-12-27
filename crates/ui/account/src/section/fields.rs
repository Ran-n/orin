/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:00.947691
+ Revised: 	2026/12/27 04:09:26.141245
*/

//! The card's text fields: the username, and the masked ones for passwords and the recovery code,
//! each with its label above it and what it still lacks below it.

use super::{OrinAccountSection, frame::field_label};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Controls},
    editor::{EditorAction, Reveal, TextEditor},
    texts::{profile, sign_in as texts},
    theme,
};
use gpui::{AnyElement, App, AppContext, Context, Div, Entity, div, prelude::*, px, rgb};

/// Every field the card has; each keeps what was typed while the card shows another state, so
/// leaving and coming back loses nothing but the secrets a finished request used.
pub struct Fields {
    pub username: Entity<TextEditor>,
    pub password: Entity<TextEditor>,
    pub code: Entity<TextEditor>,
    pub new_password: Entity<TextEditor>,
    pub current_password: Entity<TextEditor>,
    pub delete_password: Entity<TextEditor>,
    /// The display name, edited in place while signed in.
    pub display_name: Entity<TextEditor>,
}

impl Fields {
    pub fn new<T: 'static>(controls: &Controls, cx: &mut Context<T>) -> Self {
        Self {
            username: field("orin-account-username", Kind::Plain, controls, cx),
            password: field("orin-account-password", Kind::Masked, controls, cx),
            code: field("orin-account-code", Kind::Masked, controls, cx),
            new_password: field("orin-account-new-password", Kind::Masked, controls, cx),
            current_password: field("orin-account-current-password", Kind::Masked, controls, cx),
            delete_password: field("orin-account-delete-password", Kind::Masked, controls, cx),
            display_name: field("orin-account-display-name", Kind::Plain, controls, cx),
        }
    }

    /// Redraw the card as each field changes (its hint follows), and submit on Enter.
    pub fn connect(&self, cx: &mut Context<OrinAccountSection>) {
        for field in self.all() {
            cx.observe(field, |_, _, cx| cx.notify()).detach();
            cx.subscribe(field, |section, _, action: &EditorAction, cx| {
                if matches!(action, EditorAction::Submit) {
                    section.submit_from_field(cx);
                }
            })
            .detach();
        }
        cx.observe(&self.display_name, |_, _, cx| cx.notify())
            .detach();
        cx.subscribe(
            &self.display_name,
            |section, _, action: &EditorAction, cx| {
                if matches!(action, EditorAction::Submit) {
                    section.save_name(cx);
                }
            },
        )
        .detach();
    }

    /// Have the empty display name field ask for the name in the language in use, before each
    /// drawing: it may have changed since the last one.
    pub fn name_placeholder<T>(&self, cx: &mut Context<T>) {
        self.display_name
            .update(cx, |field, _| field.placeholder = profile::your_name());
    }

    fn all(&self) -> [&Entity<TextEditor>; 6] {
        [
            &self.username,
            &self.password,
            &self.code,
            &self.new_password,
            &self.current_password,
            &self.delete_password,
        ]
    }

    /// Empty every masked field: a request that used them is done.
    pub fn clear_secrets<T>(&self, cx: &mut Context<T>) {
        for field in self.all().into_iter().skip(1) {
            field.update(cx, |field, cx| field.clear(cx));
        }
    }
}

/// Whether a field shows its text.
#[derive(Clone, Copy)]
enum Kind {
    Plain,
    Masked,
}

fn field<T: 'static>(
    id: &str,
    kind: Kind,
    controls: &Controls,
    cx: &mut Context<T>,
) -> Entity<TextEditor> {
    cx.new(|cx| match kind {
        Kind::Plain => TextEditor::prompt(id, controls.clone(), cx),
        Kind::Masked => TextEditor::masked_prompt(id, controls.clone(), cx),
    })
}

/// The username field's text, as typed.
pub fn text(field: &Entity<TextEditor>, cx: &App) -> String {
    field.read(cx).buffer().text().trim().to_owned()
}

/// Put `text` in the field, the caret after it.
pub fn set_text<T>(field: &Entity<TextEditor>, text: &str, cx: &mut Context<T>) {
    field.update(cx, |field, cx| {
        let all = 0..field.buffer().text().len();
        field.replace(all, text, cx);
        let end = field.buffer().text().len();
        field.anchor = end;
        field.select(end..end, cx);
    });
}

/// A masked field's text.
pub fn secret(field: &Entity<TextEditor>, cx: &App) -> String {
    field.read(cx).masked_text().unwrap_or_default().to_owned()
}

/// A field as the card draws it: its label, its box (with the eye beside a masked one when
/// `eye` is given), and the hint under it when something is missing.
pub struct Labelled {
    pub label: &'static str,
    pub field: Entity<TextEditor>,
    pub eye: Option<AnyElement>,
    pub hint: Option<&'static str>,
}

impl Labelled {
    pub fn into_element(self) -> Div {
        let colors = theme::colors();
        let label = field_label(self.label);
        let hint = self.hint.map(|hint| {
            div()
                .text_size(theme::scaled(theme::SMALL_TEXT))
                .text_color(rgb(colors.muted))
                .child(hint)
        });
        theme::column()
            .w_full()
            .gap_1()
            .child(label)
            .child(
                theme::row()
                    .gap_2()
                    .child(field_box(self.field))
                    .children(self.eye),
            )
            .children(hint)
    }
}

/// The bordered box one line tall that holds a field.
pub fn field_box(field: Entity<TextEditor>) -> Div {
    let colors = theme::colors();
    let height = theme::metric(theme::CODE_LINE) + 2. * theme::metric(theme::CODE_PADDING);
    div()
        .flex_1()
        .min_w_0()
        .h(px(height))
        .overflow_hidden()
        .bg(rgb(colors.background))
        .border_1()
        .border_color(rgb(colors.border))
        .rounded_sm()
        .child(field)
}

/// The eye beside a masked field: shows its text, or hides it again.
pub fn eye<T: 'static>(
    id: &str,
    field: &Entity<TextEditor>,
    controls: &Controls,
    cx: &Context<T>,
) -> AnyElement {
    let shown = field.read(cx).revealed() == Reveal::Text;
    let (tooltip, glyph, next) = if shown {
        (texts::hide_password(), Icon::Hide, Reveal::Bullets)
    } else {
        (texts::show_password(), Icon::Preview, Reveal::Text)
    };
    let field = field.clone();
    ControlSpec::new(id, controls, cx)
        .tooltip(tooltip)
        .icon(glyph, move |_, _, cx| {
            field.update(cx, |field, cx| field.reveal(next, cx));
        })
}

impl OrinAccountSection {
    /// A masked field with its label, its eye and what it still lacks.
    pub(super) fn secret_field(
        &self,
        (label, hint): (&'static str, Option<&'static str>),
        field: &Entity<TextEditor>,
        cx: &Context<Self>,
    ) -> Div {
        let id = format!("{}-eye", field.read(cx).id);
        Labelled {
            label,
            field: field.clone(),
            eye: Some(eye(&id, field, &self.controls, cx)),
            hint,
        }
        .into_element()
    }
}
