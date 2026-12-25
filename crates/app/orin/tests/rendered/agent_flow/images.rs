/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:28.152967
+ Revised: 	2026/12/24 15:27:15.966985
*/

//! Images in a message: two dropped on the message box show as thumbnails above the draft, go to
//! the agent with the text, and show in the sent message, where a click opens one; in the dark
//! and the light theme. The sent images wait in Orin's temporary folder, which a quit deletes,
//! and a start deletes the folder a crashed Orin left.

use super::{capture, has, prompt, session, start_the_agent};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::{Context, Result, ensure};
use image::{Rgb, RgbImage};
use std::{
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// The first bytes of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// What the fixture answers for the two images, which proves both arrived as image blocks.
const SEEN: &str = "Saw 2 images: image/png, image/png.";

pub fn images_go_with_a_message() -> Result<()> {
    for theme in ["dark", "light"] {
        let (mut app, temp) = start_after_a_crash()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        attach_two(&mut app, theme)?;
        send_and_open(&mut app, theme)?;
        let own = temp.join(format!("orin-{}", app.child_id()));
        ensure!(
            images_in(&own.join("images"))? == 2,
            "both sent images wait in {}",
            own.display()
        );
        app.shutdown()?;
        ensure!(!own.exists(), "the quit left {}", own.display());
    }
    Ok(())
}

/// Orin with the agent fixture and a temporary folder of its own, holding the image folder of an
/// Orin that ended without quitting, which the start must delete; and that temporary folder.
fn start_after_a_crash() -> Result<(AppDriver, PathBuf)> {
    let scratch = privacy::scratch()?;
    let temp = scratch.path().join("temp");
    let crashed = temp.join(format!("orin-{}", ended_process()?));
    let session = crashed.join("images").join("1");
    std::fs::create_dir_all(&session)?;
    std::fs::write(session.join("1.png"), PNG_SIGNATURE)?;
    let temp_text = temp.to_string_lossy().into_owned();
    let options = LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        env: vec![
            ("TMP".into(), temp_text.clone()),
            ("TEMP".into(), temp_text.clone()),
            ("TMPDIR".into(), temp_text),
        ],
        ..LaunchOptions::default()
    };
    let app = AppDriver::start_in(scratch, options)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    while crashed.exists() {
        ensure!(
            Instant::now() < deadline,
            "the start left {}",
            crashed.display()
        );
        thread::sleep(Duration::from_millis(50));
    }
    Ok((app, temp))
}

/// The id of a process that has ended.
fn ended_process() -> Result<u32> {
    let mut child = if cfg!(windows) {
        Command::new("cmd").args(["/C", "exit"]).spawn()?
    } else {
        Command::new("true").spawn()?
    };
    child.wait()?;
    Ok(child.id())
}

/// How many images the sessions' folders under `images` hold.
fn images_in(images: &Path) -> Result<usize> {
    let mut count = 0;
    for session in
        std::fs::read_dir(images).with_context(|| format!("read {}", images.display()))?
    {
        count += std::fs::read_dir(session?.path())?.count();
    }
    Ok(count)
}

/// A picture of three bands, so a thumbnail that drew nothing or the wrong part shows.
fn picture(app: &AppDriver, name: &str, colours: [[u8; 3]; 3]) -> Result<PathBuf> {
    let image = RgbImage::from_fn(240, 150, |x, _| Rgb(colours[(x / 80) as usize]));
    // Beside the project, not in it, so the file tree on screen doesn't change.
    let path = app.fixture_file(&format!("../{name}"));
    image
        .save(&path)
        .with_context(|| format!("write {}", path.display()))?;
    Ok(path)
}

fn attach_two(app: &mut AppDriver, theme: &str) -> Result<()> {
    let first = picture(
        app,
        "first.png",
        [[200, 60, 40], [240, 200, 60], [60, 120, 200]],
    )?;
    let second = picture(
        app,
        "second.png",
        [[40, 160, 90], [250, 250, 250], [30, 30, 30]],
    )?;
    app.attach(&[first, second])?;
    let state = app.wait_for("two thumbnails above the draft", |state| {
        has(state, "attached-remove-0") && has(state, "attached-remove-1")
    })?;
    ensure!(
        has(&state, "agent-attach"),
        "the fixture reads images: the paperclip shows"
    );
    capture(app, &state, &format!("agent-images-draft-{theme}-1280"))
}

fn send_and_open(app: &mut AppDriver, theme: &str) -> Result<()> {
    prompt(app, "What is on these?")?;
    let state = app.wait_for("the agent saw both images", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains(SEEN)
        }) && has(state, "image-0-1")
    })?;
    ensure!(
        !has(&state, "attached-remove-0"),
        "the draft's images left with the message"
    );
    let agent = session(&state).context("missing ACP session")?;
    ensure!(
        agent["messages"][0]["attachments"][1]["name"] == "second.png",
        "the sent message keeps its images: {}",
        agent["messages"][0]
    );
    app.click("image-0-0")?;
    let state = app.wait_for("the first image opened", |state| {
        control_width(state, "image-0-0").is_some_and(|width| width > 200.0)
    })?;
    capture(app, &state, &format!("agent-images-sent-{theme}-1280"))
}

fn control_width(state: &serde_json::Value, id: &str) -> Option<f64> {
    state["controls"]
        .as_array()?
        .iter()
        .find(|control| control["id"] == id)?["width"]
        .as_f64()
}
