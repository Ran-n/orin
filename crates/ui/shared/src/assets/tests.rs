/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:40.151990
+ Revised: 	2026/12/27 03:52:11.076198
*/

//! The embedded artwork: every icon and image Orin draws is there and reads as what it is. How
//! they look on screen belongs to the rendered tests.

use super::{
    mascot::{resampled, source},
    *,
};
use crate::theme::Shade;
use gpui::ImageSource;
use image::imageops::FilterType;
use std::sync::Arc;

#[test]
fn every_icon_is_served_as_svg_by_its_path() {
    for icon in Icon::ALL {
        let bytes = Assets.load(icon.path()).unwrap().expect("icon bytes");
        assert!(String::from_utf8_lossy(&bytes).contains("<svg"), "{icon:?}");
    }
    let pictures = branding::FILES.len() + flags::FILES.len();
    assert_eq!(Assets.list("").unwrap().len(), Icon::ALL.len() + pictures);
    assert!(Assets.load("orin-mascot.png").unwrap().is_none());
}

#[test]
fn every_flag_is_a_drawing_three_wide_by_two_high() {
    for (path, _) in flags::FILES {
        let bytes = Assets.load(path).unwrap().expect("flag bytes");
        let svg = String::from_utf8_lossy(&bytes);
        let (_, view) = svg.split_once("viewBox=\"").expect("a view box");
        let numbers = view.split(['"', ' ']).take(4);
        let numbers: Vec<f32> = numbers.map(|number| number.parse().unwrap()).collect();
        assert_eq!(numbers[2] * 2., numbers[3] * 3., "{path}");
    }
}

/// The logo's shapes: everything outside its `<style>` and comments.
fn logo_shapes(svg: &str) -> String {
    let without_style = match (svg.find("<style>"), svg.find("</style>")) {
        (Some(start), Some(end)) => format!("{}{}", &svg[..start], &svg[end..]),
        _ => svg.to_owned(),
    };
    let mut shapes = String::new();
    let mut rest = without_style.as_str();
    while let Some(start) = rest.find("<!--") {
        shapes.push_str(&rest[..start]);
        rest = rest[start..]
            .find("-->")
            .map_or("", |end| &rest[start + end + 3..]);
    }
    shapes.push_str(rest);
    shapes.split_whitespace().collect()
}

fn logo(shade: Shade) -> String {
    let bytes = Assets
        .load(breren_logo(shade))
        .unwrap()
        .expect("logo bytes");
    String::from_utf8(bytes.into_owned()).unwrap()
}

#[test]
fn breren_logo_is_the_original_in_each_background_colours() {
    let (light, dark) = (logo(Shade::Light), logo(Shade::Dark));
    assert_eq!(logo_shapes(&light), logo_shapes(&dark));
    assert_eq!(
        light.matches("<path").count() + light.matches("<circle").count(),
        9
    );
    for colour in ["#33302e", "#4a4542", "#635d59", "#6b4423"] {
        assert!(light.contains(colour), "{colour}");
        assert!(!dark.contains(colour), "{colour}");
    }
    for colour in ["#b0a696", "#a39d95", "#928878", "#c9944f"] {
        assert!(dark.contains(colour), "{colour}");
    }
    assert!(!dark.contains("@media"));
}

#[test]
fn embedded_mascot_decodes_at_full_resolution_without_its_margin() {
    let source = source();
    let (width, height) = source.dimensions();
    assert_eq!(width, height);
    assert!((1000..1254).contains(&width), "{width}");
    // The acorn is taller than wide: it touches the top and bottom rows, not the side columns.
    let visible = |x: u32, y: u32| source.get_pixel(x, y)[3] > 16;
    assert!((0..width).any(|x| visible(x, 0)));
    assert!((0..width).any(|x| visible(x, height - 1)));
    assert!((0..height).all(|y| !visible(0, y) && !visible(width - 1, y)));
}

#[test]
fn mascot_is_resampled_to_the_exact_size_and_swapped_to_bgra() {
    let converted = resampled(36);
    assert_eq!(converted.dimensions(), (36, 36));
    let reference = image::imageops::resize(source().as_ref(), 36, 36, FilterType::Lanczos3);
    for (bgra, rgba) in converted.pixels().zip(reference.pixels()) {
        assert_eq!([bgra[2], bgra[1], bgra[0], bgra[3]], rgba.0);
    }
}

#[test]
fn regression_downscaled_mascot_is_filtered_not_point_sampled() {
    let lanczos = image::imageops::resize(source().as_ref(), 36, 36, FilterType::Lanczos3);
    let nearest = image::imageops::resize(source().as_ref(), 36, 36, FilterType::Nearest);
    let difference: u64 = lanczos
        .pixels()
        .zip(nearest.pixels())
        .map(|(a, b)| {
            a.0.iter()
                .zip(b.0)
                .map(|(x, y)| u64::from(x.abs_diff(y)))
                .sum::<u64>()
        })
        .sum();
    assert!(difference > 10_000, "{difference}");
}

#[test]
fn mascot_sizes_are_cached_and_bounded() {
    let ImageSource::Render(first) = mascot(40) else {
        panic!("render image expected")
    };
    let ImageSource::Render(second) = mascot(40) else {
        panic!("render image expected")
    };
    assert!(Arc::ptr_eq(&first, &second));
    assert!(matches!(mascot(0), ImageSource::Render(_)));
}
