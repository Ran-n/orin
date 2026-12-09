// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:33.897456
//+ Revised: 	2026/11/30 03:59:33.897456
// -----------------------------------------------------------------------------

//! A picture dragged with the real mouse from outside Orin and dropped on the account's avatar is
//! taken as chosen: Windows' own drag and drop reaches the avatar, which a driver command can't
//! prove.

use super::{RealInput, center};
use crate::rendered::{fixture::LaunchOptions, state::WIDE};
use anyhow::{Context, Result};
use image::{Rgb, RgbImage};
use orin_account::testing::FakeService;

const USERNAME: &str = "orin_dropper";
const PASSWORD: &str = "correct horse battery";

pub fn a_picture_dropped_on_the_avatar_is_taken() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let service = FakeService::start();
    service.add_account(USERNAME, PASSWORD);
    let mut app = input.start(LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    app.orin_account()
        .type_into("orin-account-username", USERNAME)?;
    app.orin_account()
        .type_into("orin-account-password", PASSWORD)?;
    app.orin_account().press("sign-in")?;
    app.orin_account()
        .wait_until("signed_in", "choose-picture")?;
    let file = app.fixture_file("../dropped.png");
    RgbImage::from_pixel(400, 300, Rgb([30, 150, 90]))
        .save(&file)
        .with_context(|| format!("write {}", file.display()))?;
    let avatar = center(&mut app, "orin-account-avatar")?;
    let from = (avatar.0 - 60, avatar.1 + 60);
    input.drop_file(&file, (from, avatar))?;
    app.wait_for("the dropped picture saved", |state| {
        state["orin_account"]["picture_revision"] == 1 && state["orin_account"]["face"] == "picture"
    })?;
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[PASSWORD, USERNAME])
}
