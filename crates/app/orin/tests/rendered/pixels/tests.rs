/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:50.314113
+ Revised: 	2026/12/02 16:35:22.841049
*/

//! Checks that the pixel assertions fail for the screens they exist to catch.

use super::*;
#[test]
fn native_capture_validation_rejects_black_screens() {
    assert!(assert_real_pixels(&RgbImage::from_pixel(100, 100, Rgb([0, 0, 0]))).is_err());
}

#[test]
fn bounds_validation_rejects_clipped_controls() {
    let image = RgbImage::new(100, 100);
    let state =
        serde_json::json!({"controls":[{"id":"button","x":90,"y":0,"width":20,"height":20}]});
    assert!(assert_visible_controls(&image, &state).is_err());
}

#[test]
fn regression_a_control_the_app_says_is_cut_is_rejected() {
    // Its recorded area is what is left of it, always inside the window, so none was ever caught.
    let image = RgbImage::new(100, 100);
    let cut = |id: &str| serde_json::json!({"controls":[{"id":id,"x":96,"y":0,"width":4,"height":20,"clipped_x":true}]});
    assert!(assert_visible_controls(&image, &cut("agent-send")).is_err());
    // A long model's chip shrinks to "…" and keeps its arrow; it is never cut.
    assert!(assert_visible_controls(&image, &cut("agent-option-chip-model")).is_err());
    for id in ["editor-tab:src/main.rs", "close-mission-tab-1"] {
        assert_visible_controls(&image, &cut(id)).unwrap_or_else(|error| panic!("{error:#}"));
    }
}

#[test]
fn bounds_validation_accounts_for_display_scale() {
    let image = RgbImage::new(200, 200);
    let state = serde_json::json!({"window_width":100,"controls":[{"id":"button","x":50,"y":10,"width":50,"height":20}]});
    assert_visible_controls(&image, &state).unwrap_or_else(|error| panic!("{error:#}"));
}

#[test]
fn bounds_validation_rejects_controls_painted_over_each_other() {
    let image = RgbImage::new(100, 100);
    let state = serde_json::json!({"controls":[{"id":"button-a","x":0,"y":0,"width":50,"height":20},{"id":"button-b","x":25,"y":0,"width":50,"height":20}]});
    assert!(assert_visible_controls(&image, &state).is_err());
}

#[test]
fn icon_colour_is_read_from_the_icon_box_not_the_label() {
    let state =
        serde_json::json!({"controls":[{"id":"folder:src","x":0,"y":0,"width":100,"height":22}]});
    let mut image = RgbImage::new(100, 22);
    // A green label alone doesn't count as a green icon.
    for x in 56..66 {
        image.put_pixel(x, 10, Rgb([0, 200, 0]));
    }
    assert!(assert_icon_color(&image, &state, "folder:src", [0, 200, 0]).is_err());
    assert_label_color(&image, &state, "folder:src", [0, 200, 0])
        .unwrap_or_else(|error| panic!("{error:#}"));
    // Icon box at depth 0: 8 + 14 + 4 = 26 to 40.
    for x in 30..34 {
        image.put_pixel(x, 10, Rgb([0, 200, 0]));
    }
    assert_icon_color(&image, &state, "folder:src", [0, 200, 0])
        .unwrap_or_else(|error| panic!("{error:#}"));
    // One level deeper the box moves right by the indent.
    let deeper = serde_json::json!({"controls":[{"id":"file:src/main.rs","x":0,"y":0,"width":100,"height":22}]});
    assert!(assert_icon_color(&image, &deeper, "file:src/main.rs", [0, 200, 0]).is_err());
}

#[test]
fn disabled_button_validation_requires_the_actual_dimmed_palette() {
    let mut image = RgbImage::from_pixel(100, 100, Rgb(DISABLED_BG));
    let state = serde_json::json!({"controls":[{"id":"start-codex","x":0,"y":0,"width":100,"height":100,"enabled":false}]});
    assert!(assert_disabled_agents(&image, &state).is_err());
    for x in 20..40 {
        image.put_pixel(x, 50, Rgb(DISABLED_TEXT));
    }
    assert_disabled_agents(&image, &state).unwrap_or_else(|error| panic!("{error:#}"));
}

#[test]
fn regression_the_bare_panel_is_not_mistaken_for_a_disabled_fill() {
    // Dimmed text on the panel or window colour, with no disabled fill, must not pass.
    let state = serde_json::json!({"controls":[{"id":"start-codex","x":0,"y":0,"width":100,"height":100,"enabled":false}]});
    for ground in [PANEL, BACKGROUND] {
        let mut image = RgbImage::from_pixel(100, 100, Rgb(ground));
        for x in 20..40 {
            image.put_pixel(x, 50, Rgb(DISABLED_TEXT));
        }
        assert!(
            assert_disabled_agents(&image, &state).is_err(),
            "{ground:?}"
        );
    }
}

#[test]
fn recent_rows_are_numbered_and_their_buttons_are_not_rows() {
    assert!(controls::is_recent_row("recent-0"));
    assert!(controls::is_recent_row("recent-12"));
    assert!(!controls::is_recent_row("recent-"));
    assert!(!controls::is_recent_row("recent-remove-0"));
}

#[test]
fn menus_float_over_the_workspace_and_the_find_bar_does_not() {
    assert!(controls::is_menu("project-menu"));
    assert!(!controls::is_menu("find-bar"));
    assert!(controls::is_container("find-bar"));
    assert!(controls::is_menu("agent-option-menu-model"));
    assert!(!controls::is_menu("project-menu-open"));
    // Regression: the files row menu was missing, so its box overlapped its own entry.
    assert!(controls::is_menu("file-menu"));
    assert!(!controls::is_menu("file-mention"));
}

#[test]
fn containers_hold_other_controls_but_region_menus_are_leaves() {
    assert!(controls::is_container("region-review"));
    assert!(controls::is_container("file:src/main.rs"));
    assert!(controls::is_container("orin-account-card"));
    assert!(!controls::is_container("orin-account-sign-in"));
    assert!(controls::is_container("recent-1"));
    assert!(!controls::is_container("region-menu-review"));
    assert!(!controls::is_container("open-settings"));
}

#[test]
fn controls_inside_a_menu_are_not_its_chips_or_the_menu_itself() {
    assert!(controls::in_menu("account-menu-manage"));
    assert!(!controls::in_menu("find-next"));
    assert!(controls::in_menu("agent-option-model-fixture-deep"));
    assert!(controls::in_menu("agent-model-group-codex"));
    assert!(controls::in_menu("agent-model-codex-gpt-fixture-mini"));
    assert!(!controls::in_menu("tab-menu"));
    assert!(!controls::in_menu("agent-option-chip-model"));
    assert!(controls::in_menu("file-mention"));
    assert!(!controls::in_menu("file-menu"));
}

#[test]
fn areas_touching_within_two_pixels_do_not_overlap() {
    assert!(!controls::overlaps(
        (0.0, 0.0, 10.0, 10.0),
        (8.0, 0.0, 10.0, 10.0)
    ));
    assert!(controls::overlaps(
        (0.0, 0.0, 10.0, 10.0),
        (5.0, 5.0, 10.0, 10.0)
    ));
}

#[test]
fn unit_a_sparse_window_needs_fewer_drawn_pixels_but_never_none() {
    let mut image = RgbImage::new(100, 100);
    assert!(assert_drawn_rows(&image, SPARSE_ROWS).is_err(), "blank");
    for y in 40..46 {
        for x in 0..100 {
            image.put_pixel(x, y, image::Rgb([200, 200, 200]));
        }
    }
    assert!(
        assert_real_pixels(&image).is_err(),
        "too little for a full window"
    );
    assert_drawn_rows(&image, SPARSE_ROWS).unwrap_or_else(|error| panic!("{error:#}"));
}
