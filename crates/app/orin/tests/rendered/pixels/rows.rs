// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.245093
//+ Revised: 	2026/11/18 20:07:44.422947
// -----------------------------------------------------------------------------

//! The colours of an explorer row's icon and label, read where each is drawn.

use super::*;

/// A Files row's horizontal layout at the default text size, in logical pixels; keep in step with
/// `crates/ui/project/src/explorer/row.rs` (`pl(8 + depth * INDENT)`, chevron slot, `gap_1`) and `ICON_SIZE`.
pub(super) const ROW_PADDING: f64 = 8.0;

pub(super) const ROW_INDENT: f64 = 12.0;

pub(super) const ROW_ICON: f64 = 14.0;

pub(super) const ROW_GAP: f64 = 4.0;

/// Assert the file-type glyph of Files row `control_id` (`file:…` or `folder:…`) is drawn in `rgb`.
pub fn assert_icon_color(
    image: &RgbImage,
    state: &Value,
    control_id: &str,
    rgb: [u8; 3],
) -> Result<()> {
    let start = row_indent(control_id) + ROW_ICON + ROW_GAP;
    let span = RowSpan {
        control_id,
        from: start,
        to: start + ROW_ICON,
        part: "icon",
    };
    assert_row_color(image, state, &span, rgb)
}

/// Assert the name of Files row `control_id` is drawn in `rgb`.
pub fn assert_label_color(
    image: &RgbImage,
    state: &Value,
    control_id: &str,
    rgb: [u8; 3],
) -> Result<()> {
    let span = RowSpan {
        control_id,
        from: row_indent(control_id) + 2.0 * (ROW_ICON + ROW_GAP),
        to: f64::MAX,
        part: "label",
    };
    assert_row_color(image, state, &span, rgb)
}

pub(super) fn row_indent(control_id: &str) -> f64 {
    let path = control_id.split_once(':').map_or("", |(_, path)| path);
    ROW_PADDING + path.matches('/').count() as f64 * ROW_INDENT
}

/// Where in a Files row a colour is looked for: from `from` to `to` logical pixels past the row's
/// left edge (clamped to its width), named `part` in the failure message.
pub(super) struct RowSpan<'a> {
    pub control_id: &'a str,
    pub from: f64,
    pub to: f64,
    pub part: &'a str,
}

pub(super) fn assert_row_color(
    image: &RgbImage,
    state: &Value,
    span: &RowSpan<'_>,
    rgb: [u8; 3],
) -> Result<()> {
    let RowSpan {
        control_id,
        from,
        to,
        part,
    } = *span;
    let control = state["controls"]
        .as_array()
        .context("state.controls must be an array")?
        .iter()
        .find(|control| control["id"] == control_id)
        .with_context(|| format!("missing control {control_id}"))?;
    let scale = image.width() as f64
        / state["window_width"]
            .as_f64()
            .unwrap_or(image.width() as f64);
    let value = |name: &str| control[name].as_f64().unwrap_or_default();
    let left = ((value("x") + from) * scale) as u32;
    let right = (((value("x") + to.min(value("width"))) * scale) as u32).min(image.width());
    let top = (value("y") * scale) as u32;
    let bottom = (((value("y") + value("height")) * scale) as u32).min(image.height());
    let matching = (top..bottom)
        .flat_map(|row| (left..right).map(move |column| (column, row)))
        .filter(|&(column, row)| near(image.get_pixel(column, row), rgb))
        .count();
    ensure!(
        matching >= 3,
        "{control_id} {part} has no #{:02x}{:02x}{:02x} pixels ({matching})",
        rgb[0],
        rgb[1],
        rgb[2]
    );
    Ok(())
}
