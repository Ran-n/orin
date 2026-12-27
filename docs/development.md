<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:34.092613
+ Revised: 	2026/12/27 05:52:14.699018
-->


# Development Guide

[README](../README.md) · [Vision](vision.md) · [User guide](user-guide.md) · **Development guide** · [Design decisions](design-decisions.md)

How to build, test, and release Orin, and the standards every change follows. To report a bug or send a change, start with [CONTRIBUTING](../CONTRIBUTING.md).

[Current state](#current-state) · [Layout](#repository-layout) · [Prerequisites](#prerequisites) · [Build and run](#build-and-run) · [Tests](#tests) · [Backlog](#backlog) · [Get the repository](#get-the-repository) · [Documentation](#working-on-documentation) · [Standards](#engineering-standards) · [Changelog](#changelog) · [Releases](#releases)

## Current State

Orin is in early development: a working **Rust + GPUI** desktop application
([ADR-001](design-decisions.md#adr-001-rust--gpui-desktop-application)) that talks to agents over ACP
([ADR-004](design-decisions.md#adr-004-agent-integration-model)).
It is verified on Windows. CI builds and tests Windows, Linux, and macOS, and the rendered UI tests run
on all three, each against its own images, but Linux and macOS have not yet been checked on real machines.

## Repository Layout

A Cargo workspace grouped by layer under `crates/`, one crate per concern, each with its own `src/` and `tests/` folder.
The layer folders (`app`, `model`, `ui`, `platform`, `tools`) are a deliberate departure from Cargo's "flat directory"
advice, so a reviewer sees each crate's layer from its path; the build enforces the dependency direction between them
([ADR-010](design-decisions.md#adr-010-the-crates-grouped-by-layer)).

```text
orin/
├── crates/
│   ├── app/
│   │   └── orin/           The app: entry point (logging, then options, then the window), command-line options and logging
│   │       ├── build.rs    Embeds the mascot as the Windows executable icon (title bar, taskbar, Alt+Tab)
│   │       └── tests/      Entry point and icon tests, and the rendered UI tests (native driver, screen capture, reviewed baselines)
│   ├── model/              Data and rules; never GPUI, never a `ui/` crate
│   │   ├── account/        The optional Orin account: the service's client, field rules, errors and their sentences, the worker that keeps the token in the credential store, and the sign-in's state machine; its `test-support` feature has `testing::FakeService`, the stand-in service the tests share; `tests/golden/` holds the service's contract files
│   │   ├── agents/         ACP sessions (protocol, transport, permissions, engine), session options, adapter discovery (PATH, then npx), agent sign-in status, and the offline ACP fixture agent (`agent-fixture` feature)
│   │   ├── editor/         Text buffers, undo history, and save checkpoints
│   │   ├── i18n/           The languages: the one in use, the `texts!` macro every shown text is written with, the words several crates share, and the check of a text's placeholders
│   │   ├── markdown/       Markdown parsing into the blocks the preview and agent replies draw
│   │   ├── project/        Project root confinement, file reading and saving, Git diffs and status, and file watching
│   │   ├── settings/       Versioned workspace settings (schema 3: region layout, page, recent folders, agent choices, update choices, scroll places, the window's place and its display's scale), migrations, atomic saves
│   │   ├── syntax/         Syntax highlighting tokens, and warming a language's grammar before its first use
│   │   ├── terminal/       The developer's shell in a PTY, with a VT screen model and terminal key encoding
│   │   └── update/         Self-updating: release target and asset names, GitHub/GitLab release check, verified download, install and restart; its `test-support` feature has the local release server the tests share
│   ├── platform/
│   │   ├── credentials/    Secrets in the system's credential store (`keyring`'s native backends), and an in-memory store for tests and the UI test driver
│   │   ├── http/           The HTTP client the updater and the account share: timeouts, the HTTPS rule, the proxy check and the failure sentences
│   │   └── process/        Child-process launch and process-tree cleanup per platform, waiting for another process to end, the signals that tell Orin to end (Linux and macOS), the bounded worker pool for disk and process work, retries for Windows file-sharing conflicts, and the signal that wakes the window; its `test-support` feature has a worker pool too busy to take more, for the UI tests of a refusal, and `testing::logged`, which captures what a test logged
│   ├── tools/
│   │   └── release/        Release tools: `orin-sign`, which signs release assets, and `orin-asset-name`, used by the release workflow
│   └── ui/                 GPUI components; each depends on the model and platform crates and the shared base, never on another part
│       ├── account/        The Orin account in the window: its entity, the `orin-account` thread its requests run on, and its card in Settings › Accounts
│       ├── shared/         The interface base every component shares: theme, controls, icons, file icons, motion, the settings store (`Shared`), the project model, the text editor widget, Markdown and diff drawing, project error wording, background messages, the window's actions, and the keymap (every bindable action, its default and current keys, and how a key is shown)
│       ├── workspace/      The window: the shell that builds the components, places them in each layout, and draws the title bar, menus, banners, status bar and Welcome page
│       ├── agents/         The agents in the window: the agent list and sessions, each conversation (timeline, tool runs, composer), permission and plan panels, Mission control's tiles, Settings › Accounts
│       ├── editor/         The open file in the window: the code view (file, diffs, Markdown preview) and its layout
│       ├── project/        The Files tree and the Changes tab
│       ├── settings/       The Settings page: navigation, Appearance, Layout, Keyboard and About (Accounts and Updates are given to it)
│       ├── terminal/       The terminal panel, its drawn grid and the keys typed into it
│       └── update/         The update banner, checks, download and install, and Settings › Updates
├── assets/
│   ├── branding/orin-mascot.png  Logo and mascot, embedded and resampled for each display scale
│   ├── branding/breren-logo.svg  Breren's logo, shown in the README footer
│   ├── flags/              The languages' flags, shown where one is chosen
│   └── icons/              Lucide interface icons (ISC) and Lobe Icons agent logos (MIT); both licenses in LICENSE
├── docs/                   Vision, user guide, this guide, and design decisions
├── packaging/              Installers and their tests, per platform
├── tools/                  Checks and release scripts, with their tests
├── .github/workflows/      CI for Windows, Linux, and macOS, and the tag-triggered release build
├── Cargo.toml, Cargo.lock  Workspace manifest (`members = ["crates/*/*"]`, shared version, dependencies, lints) and pinned dependencies
├── rust-toolchain.toml     Pinned Rust toolchain
├── CHANGELOG.md            Pending and released changes
├── CONTRIBUTING.md         How to report, propose, and submit changes
├── CONTRIBUTORS            Ownership and revenue-share record
├── LICENSE                 PayBack License (PBL) v2.0
└── README.md               Project introduction
```

Packages are named after their folder: `orin` for the app, `orin-<name>` for the model, platform and tools crates
(`orin-agents`, `orin-process`, `orin-release`), and `orin-ui-<name>` for the components under `crates/ui/`
(`orin-ui-shared` is the base, `orin-ui-workspace` the shell). Only `crates/ui/` and `crates/app/orin` depend on GPUI, `orin` only with its default `desktop` feature: every
other crate is tested without a window, and `cargo test-headless` (an alias in `.cargo/config.toml`) builds them alone. Run cargo from the repository root and pass `--workspace`
to test or lint every crate, or `-p <crate>` (for example `-p orin-agents`) for one.

### Desktop components

The window is a shell (`crates/ui/workspace`, `orin-ui-workspace`) around components, each in its own crate under `crates/ui/` and built on the
shared base in `crates/ui/shared` (`orin-ui-shared`), which components use and never the other way round. `orin` only parses the
command line, starts logging and hands `orin_ui_workspace::run` a `LaunchOptions`. Each component is a GPUI entity of its own: it holds its
state, renders itself, handles its own input, and is tested on its own (`tests.rs` beside it).

| Component | Folder | Owns |
|---|---|---|
| `Shared` | `crates/ui/shared/src/shared/` | The settings, the error banner, the closing flag and the worker pool; every component gets it when built and uses it through `SharedAccess` |
| `ProjectModel` | `crates/ui/shared/src/project_model/` | The open folder, its tree, Git status, watcher and generation; draws nothing, and several components observe it |
| `Explorer` | `crates/ui/project/src/explorer/` | The project tree, over the model |
| `CodeView` | `crates/ui/editor/src/code_view/`, drawn by `code_layout/` | The open file: its editor, Markdown preview or diff (the blocks and the diff list are drawn by `orin-ui-shared`'s `markdown_view` and `diff_view`) |
| `AgentList` | `crates/ui/agents/src/agent_list/` | The agent sessions, the agents on offer and their sign-ins, drawn as the agents region's rows; each conversation is an `AgentView` (`agent_view/`) |
| `ConversationPane` | `agent_list/conversation/` | The selected session's conversation across the region (a virtual list over `agent_layout/rows.rs`, so only the rows on screen are laid out), its pickers (inside the message box), or the agent launchers |
| `TerminalPanel` | `crates/ui/terminal/src/terminal_panel/` | The shell, in whatever box its parent gives it |
| `SettingsPage` | `crates/ui/settings/src/settings_page/` | The Settings page and its font picker; Accounts (`AccountsSection`, from the agents) and Updates are views the shell gives it |
| `UpdateBar`, `UpdatesSection` | `crates/ui/update/src/update_actions/` | Update checks, the download, the banner and Settings › Updates |

`Workspace` (`crates/ui/workspace/src/workspace/`) is the shell. It builds the components (`workspace/assembly/`), saves the settings, delivers the
background events to the component they answer, and opens and closes folders, which touches several components at once. Its
other files place components and draw the window around them: `layout/` (title bar, banners, status bar, and what each
region's header and body show), `regions/` (where the regions go: a `LayoutStrategy` per layout, plus the shared resizing,
moving, hiding and terminal dock), `menus/`, `welcome/`, `event_handling/` and `shutdown.rs`. The UI test driver
(`driver/`) only reads the components.

Components never import each other, only `orin-ui-shared`, the model crates and their own crate; the compiler enforces it,
since no component lists another. A component asks the shell for something by
emitting an event: `AgentList` asks it to open a file or a menu (`orin_ui_shared::shell_data::Menu`), the Explorer asks it to
open a file (`ExplorerEvent::Open`, which the shell sends to the active editor group). The shell tells a component what
it needs to know through setters: the folder agents and shells start in (`set_folder` with a `ShellFolder`), the agent
the Changes tab follows (`ChangesView::set_agent`). Anything two groups both draw, such as Markdown blocks, diffs and
the project model, lives in `orin-ui-shared`. `crates/app/orin/tests/component_boundaries.rs` fails if a component's manifest names another component or the shell,
or interface code comes back into `orin`. Each crate names the base (and the shell its components) from its own root,
through the re-exports in its `lib.rs`.

Long lists draw only the rows on screen: the editor shapes only its visible lines, and a diff is split into lines once when
it arrives and drawn as a virtual list (`crates/ui/shared/src/diff_view/list.rs`), so a diff of 100 000 lines scrolls like a short one.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) through `rustup`. The first build installs the toolchain pinned in `rust-toolchain.toml` automatically.
- [Git](https://git-scm.com/), which is also used at runtime for diffs.
- **Windows:** the MSVC build tools (Visual Studio Build Tools with the C++ workload).
  If GPUI cannot find `fxc.exe`, set `GPUI_FXC_PATH` to the shader compiler in your installed
  Windows SDK's `bin/<sdk-version>/x64/` directory before building.
- **macOS:** the Xcode command-line tools.
- **Linux:** the native libraries CI installs, for example on Ubuntu:

  ```sh
  sudo apt-get install pkg-config clang cmake libasound2-dev libfontconfig-dev libfreetype-dev libwayland-dev     libx11-xcb-dev libxkbcommon-x11-dev libxcb-shape0-dev libxcb-xfixes0-dev libssl-dev libvulkan1
  ```

## Build and Run

```sh
cargo run -p orin                         # debug build
cargo run -p orin --release               # optimized build
cargo run -p orin -- --project PATH       # open a project folder
cargo run -p orin -- --settings FILE      # use a separate settings file, e.g. to keep your own untouched
```

Release builds use `[profile.release]` in the root `Cargo.toml`: fat LTO, one codegen unit, symbols stripped (unwinding
is kept so a panicked worker is reported). `cargo build --profile profiling --bin orin` builds the same optimised code
with line tables, for a profiler.

Set `ORIN_LOG` to change logging, for example `ORIN_LOG=orin=debug`. Logs are JSON lines, written to standard error
and to `orin.log` in the per-user data folder (`ORIN_LOG_DIR` overrides the folder; the rendered tests point it at
their scratch folder). A log that reaches 5 MiB is renamed `orin.log.1` while Orin runs, replacing the older one, so about 10 MiB is kept at most. A panic hook
(`crates/app/orin/src/logging/panic.rs`) logs every panic with its thread and place under `orin::panic` before the default
handling, with the backtrace when `RUST_BACKTRACE` is set, and every way out logs one `orin::exit` line with its
reason, so a run whose log has none ended unexpectedly. A log file that can't be opened is reported on standard error
and Orin runs without it; a full one that can't be renamed is added to, and an `ORIN_LOG` that can't be read is
reported and the default used. `--help` and `--version` are answered before the log is opened. On Windows, Orin uses the GUI subsystem so launching the executable does not open a console
window.
`.env.example` lists the optional environment variables (`crates/app/orin/tests/env_example.rs` compares it with the
`ORIN_*` variables the code reads); Orin does not load it automatically.
`PATH` locates Git, agent CLIs and adapters. The terminal uses `ComSpec` on Windows and `SHELL` on Unix,
with a system shell fallback. Those variables are managed by your operating system and shell. A test that sets
`ComSpec` itself writes it with back slashes only: `cmd` reads a `/` in it as a switch, so the `FOR /F` in npm's
`npx.cmd` fails with "The syntax of the command is incorrect." and no adapter fetched through npx starts.
Agent discovery also searches saved tool folders, standard user installations, and Windows' current user and machine
environment paths, so launching from Explorer does not depend on its older environment snapshot.
Settings › Accounts provides each missing agent's installation guide and **Add tool folder…**; these folders are saved as `tool_directories`
and passed to agent, account-check, and newly started terminal processes without changing the system environment.
`GEMINI_API_KEY` and `GOOGLE_API_KEY` are checked for presence to report Gemini sign-in; their values are not saved.

**The Orin account service.** Release builds ask `https://api.orin.breren.com` (production) over HTTPS only. Debug builds
ask the local development server `http://127.0.0.1:8090`, or the service `ORIN_ACCOUNT_SERVICE` names (plain HTTP
allowed); release builds ignore the variable, except under the UI test driver (`--test-driver`), so the budgets can
measure the release app signed in to a stand-in. To run against a local service, start it from the `orin-backend`
repository with `ORIN_BACKEND_DATABASE_URL` set (`cargo run --bin orin-backend`), then `cargo run -p orin`. A debug
build files its sign-in in the credential store under "Orin (development build)", apart from an installed Orin's
"Orin". The rendered tests point every run at a port nothing listens on, and the account flows at the stand-in
`orin_account::testing::FakeService` running in the test process. The UI test driver never uses the system's credential
store: it keeps the token in the file `ORIN_TEST_CREDENTIALS` names (the rendered tests set one in each scratch folder,
so a test can start Orin again still signed in), else in memory.

## Tests

| Command | What it runs |
| --- | --- |
| `cargo test-headless` | Everything that doesn't need a window (every crate but `orin-ui-shared` and the `crates/ui/` components, and `orin` without its window) |
| `cargo test --workspace --all-features` | The above plus desktop code and the offline ACP fixture agent (what CI runs) |
| `cargo coverage` | Domain gate: runs the suite with the offline ACP fixture and counts only the model, platform and tools crates (`crates/model`, `crates/platform`, `crates/tools`); the UI crates are left out of the run, the app runs without its window, and the report leaves both out. Missing-line report and a 96% line floor (Windows CI) |
| `cargo coverage-all` | Whole-app gate: every crate with `--all-features`, counting the app and UI crates, desktop code and the CLI entrypoint, with an 87% line floor (Windows CI) |
| `cargo test -p orin --all-features --test desktop -- --ignored --test-threads=1` | Rendered UI tests on Windows (see below) |
| `cargo test -p orin --all-features --test desktop resources -- --ignored --test-threads=1` with `ORIN_TEST_BINARY` set to the release app | Resource budgets on the release build: idle CPU and idle memory (signed out, and signed in to the Orin account against the stand-in), start-up, opening a Rust file, one streaming agent, resizing beside a long Markdown preview (see below) |
| `cargo test -p orin --all-features --test desktop desktop_real -- --ignored --test-threads=1` with `ORIN_REAL_INPUT=1` | The gestures only real input can prove, with **your** mouse and keyboard (see below) |
| `ORIN_LIVE_AGENT=claude cargo test -p orin-agents --all-features --test agents -- --ignored` | Handshake with a real installed adapter (`claude`, `codex`, or `gemini`); no prompt is sent |
| `ORIN_LIVE_AGENT=claude cargo test -p orin --all-features --test desktop live_claude_code -- --ignored --test-threads=1` | The agent chat against **your** Claude Code sign-in, with real prompts (a few cents): a dropped picture described, an `@` mention read, the adapter's commands listed and `/compact` run, usage reported, and the session closed and reopened with its messages. Node.js and `claude` must be on `PATH`; the test adds their folder to the app's isolated search path. Its replies can name you (the `/compact` summary names its transcript in your home folder), so this test skips the state's name check and its window refuses every capture. It deletes the transcript Claude Code keeps of its scratch folder under `~/.claude/projects` |
| `ORIN_LIVE_ACCOUNT=1 cargo test -p orin --all-features --test desktop live_orin_account -- --ignored` | One throw-away account on the live account service (debug build pointed at production): create, sign out and in, delete; nothing is left behind |

`bash packaging/ci.sh` runs the lint, both coverage gates (every test with them), the scripts' checks and `cargo audit`:
run it before every push to `main`. GitHub ("CI" in this guide) runs the same script on Windows, Linux and macOS, with
the installers' tests and the rendered UI tests on Linux and macOS (`bash packaging/ci.sh rendered`), for pull requests, and on Linux and macOS for releases, not on every push. A change that Linux or macOS could break is
checked there by hand before the release: `gh workflow run ci.yml --ref <branch>`.

CI also runs `cargo fmt --all -- --check` and clippy twice with `-D warnings`: with `--all-features`, and with the
default features (`cargo clippy --locked --workspace --all-targets -- -D warnings`), so code that only tests or
fixtures use can't sit dead in the shipped build. All must pass.

The `orin-agents` integration tests wait for events, never for a time: `support::wait` polls a session for up to
30 s and returns as soon as the state is there, and `support::ended` polls up to 15 s for a stopped adapter to be gone.
Windows ends a job's processes after `TerminateJobObject` returns. When normal-priority work fills every core, the killed
adapter can outlive `stop`'s five-second join limit, so `stop` leaves its exit watcher (`orin-acp-wait`) running. On 2026-12-02 that happened in 26–40 of 68 stops per run with two busy processes per core. With the
same load at idle priority it happened in none. The stop test therefore passes when one of three sessions stops inside the
join limit: a worker that ignores the stop holds every attempt, while starvation holds only some. The suite passes 10 runs
in a row with one busy process per core.

### Lints and file length

| Command | What it checks |
| --- | --- |
| `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` | Every crate, tests included, against the clean-code limits below (what CI runs) |
| `cargo clippy -p <package> --all-targets --all-features -- -D warnings` | One package: `orin`, `orin-ui-workspace`, `orin-ui-shared`, `orin-ui-agents`, `orin-ui-editor`, `orin-ui-project`, `orin-ui-settings`, `orin-ui-terminal`, `orin-ui-update`, `orin-ui-account`, `orin-account`, `orin-http`, `orin-credentials`, `orin-agents`, `orin-editor`, `orin-markdown`, `orin-project`, `orin-settings`, `orin-syntax`, `orin-terminal`, `orin-update`, `orin-process`, `orin-release` |
| `cargo test -p <package> --all-features` | One package's unit, integration, property and golden tests |
| `python tools/code_size_check.py` | Every `.rs`, `.py`, `.sh` and `.ps1` file under `crates/`, `packaging/` and `tools/`: over 200 lines is listed for review, over 500 fails (CI) |
| `python tools/module_docs_check.py` | Every `.rs` file under `crates/` has a `//!` module summary (CI) |
| `python -m unittest discover -s tools` | The own tests of the scripts in `tools/` (CI) |
| `ruff format --check tools` and `ruff check tools` | The scripts' format and lint (CI, with ruff 0.12.3) |
| `shellcheck -x -P SCRIPTDIR packaging/*.sh packaging/*/*.sh` | The packaging scripts (CI) |
| `bash packaging/linux/test-install-checks.sh` | What the Linux installer refuses, and what it leaves when it breaks off and when it is uninstalled, with stand-in programs, on any system with a shell (CI) |

The limits live in `clippy.toml` and the root `Cargo.toml`'s `[workspace.lints.clippy]`, which every crate takes with
`[lints] workspace = true`: functions at most 40 code lines (`too_many_lines`), at most 4 parameters
(`too_many_arguments`; gpui's `window` and `cx` count), no `bool` parameters (`fn_params_excessive_bools`), at most 3
bools in a struct (`struct_excessive_bools`), nesting at most 3 blocks inside a method (`excessive_nesting`, threshold 5
because Clippy also counts the `impl` and the body), and no `mod.rs` (`mod_module_files`). An exception is
`#[expect(clippy::<lint>, reason = "<why>")]` beside the code; `#[allow]` and a lint attribute without a reason are
refused (`allow_attributes`, `allow_attributes_without_reason`), and `#[expect]` warns once the exception is no longer
needed. A file over 500 lines passes the length check only with a `size-exception: <why>` comment in its first 20 lines.

Install the coverage tool with `cargo install cargo-llvm-cov --version 0.9.1 --locked`.
The domain gate counts services; the whole-app gate also counts the GPUI code, much of which needs the rendered suite below.
Stable Rust line coverage does not measure branch coverage. Keep each gate at or above its measured whole-number total.

Measured on 2026-11-27 on Windows (lines):

| Gate | Result | Floor |
| --- | --- | --- |
| `cargo coverage` | 96.12% (389 of 10,024 lines missed) | 96% |
| `cargo coverage-all` | 88.26% (4,311 of 36,714 lines missed) | 87% |
| The same with the rendered suite (the command below) | 95.82% (1,535 of 36,714 lines missed, counting the same files) | 95% |

Per crate under `cargo coverage` (lines, missed, cover): `model/agents` 2,126, 86, 95.95%; `model/editor` 769, 1, 99.87%;
`model/markdown` 435, 7, 98.39%; `model/project` 1,425, 73, 94.88%; `model/settings` 1,368, 21, 98.46%; `model/syntax` 180, 13,
92.78%; `model/terminal` 960, 35, 96.35%; `model/update` 1,466, 78, 94.68%; `platform/process` 909, 64, 92.96%;
`tools/release` 386, 11, 97.15%. Every counted crate is at or above 92%.
Use `cargo coverage --output-path target/coverage.txt` to retain its summary; missing lines are printed to the console.
After `cargo coverage-all`, run `cargo llvm-cov --locked --workspace --all-features --no-clean --ignore-filename-regex '(fixture|testing)(\.rs|[\\/])|orin-(acp-fixture|test-agent)\.rs' --failure-mode all --fail-under-lines 95 --test desktop -- --ignored --test-threads=1 --skip resources::`
to include native interactions in the same coverage data (the resource budgets are measured on the release build
instead). This needs an interactive Windows desktop and is separate from hosted CI.
Run coverage commands sequentially: they share an instrumented build directory and profiling files. The report reads every
test program in that directory (`target/llvm-cov-target`), so delete it after a dependency changes version: old programs left
there once made the domain gate read 71%.

`packaging/ci.sh` runs `cargo audit` against the lockfile. The pinned GPUI 0.2.2 tree currently brings maintenance notices
and `git2` soundness advisories through `gpui_util`; no advisory is suppressed. `git2` is only in test builds (GPUI's
`test-support`), never in the released app: `cargo tree -p orin -e normal --target all` doesn't list it. `gpui_util` needs
`git2` 0.20, so it can't be updated from here. These upstream constraints need rechecking when GPUI changes.
`cargo upgrade --dry-run --locked` checks direct dependency versions without editing them.

Git reads have a 15-second deadline and an 8 MiB limit per output stream; Git runs with `LC_ALL=C`, and bytes that
aren't UTF-8 in a diff or a file name are shown as U+FFFD rather than failing the read.
Quitting drops queued background jobs and stops agents, shells, downloads and running jobs together: the whole
quit takes at most 5 seconds, 1.4 s of them kept for saving the settings and starting a new version, and up to 30 more only while an update is
replacing Orin.
Syntax highlighting runs on its own thread (`orin_ui_shared::highlight`): editors and Markdown code blocks send it their
text, draw plain until the colours come back, and the window redraws when they do. Nothing is coloured while painting.
The driver's `colours_settled` says whether every colour asked for has been drawn; rendered captures wait for it.
No thread checks on a timer while Orin is idle. Each worker sleeps until it has work: the terminal's control
thread and the agent engine wait on their command channels, a thread per shell or adapter waits on the process and
reports its exit there, and the agent's input writer waits on its queue. A worker that publishes something the
window shows (terminal output, an agent event, a finished background job sent through `EventSender`, a change on
disk, a test-driver request) wakes the window with `orin_process::wake::signal()`; the window then runs its tick
once for any number of signals. The test driver's reader blocks on stdin too, so a driven idle window is measured
without it waking. Without news it looks again after 1 second, or after 80 ms while a save, settling
file changes or terminal input are due. An agent's response deadline is the engine's only timeout.
A malformed agent update is logged and skipped, as is an adapter's output line that is not a message. A call's diffs
are replaced by each update that brings diffs. Claude's adapter (`@agentclientprotocol/claude-agent-acp`, its
`dist/tool-calls/reporters/file-edit.js`) reports a Write with `oldText: null` and the whole new text, even over an
existing file, until its PostToolUse hook sends the real hunks; so an edit with empty old text that covers the whole
file reads as a creation only once the agent is no longer working, and an undo never removes a file Git tracks
(`orin_project::Project::git_tracks`). A conversation
has no length limit: its messages and tool calls are shared (`Arc`), so a snapshot copies pointers and a change copies
only the entry it changes. Images have no cap either: once sent, each is written to a private per-session folder under the
system's temporary folder (`crates/model/agents/src/image_store.rs`) and dropped from memory, so a conversation with 150 MB of
images holds files, not bytes. The folder is deleted when the session closes and on every quit path, and a launch sweeps the
folders a crash left behind (on the `orin-image-sweep` thread). A message (frame) may be up to 16 MiB, and a tool call keeps up to 16 KiB of its output. Account checks have a 20-second deadline
and a 1 MiB limit per stream. Both supervise and stop their child processes and descendants on completion or failure.
Undo history retains at most 10,000 records and 8 MiB of edit text (keeping the most recent edit).
Settings saves enforce the same 1 MiB serialized-file limit as loads, preserving the last readable file on refusal.
Only regular text files can be opened; Unix named pipes are rejected without waiting for a writer.

**Rendered UI tests** start the real application, drive it with posted window messages (never your mouse or keyboard;
shortcuts such as Ctrl+B go through the driver's `key` command, which hands the keystroke to Orin's own keymap),
capture it with `PrintWindow`, and compare each screen at 1280 and 1000 pixels wide with the baselines in
`crates/app/orin/tests/rendered/baselines/windows/`. They need an interactive Windows desktop session (Linux and macOS
are described below). On a mismatch, the captured and diff images are written to
`crates/app/orin/tests/rendered/artifacts/windows/`. After an intended visual change, re-record with `ORIN_UPDATE_BASELINES=1`,
then **review every changed image** before committing it: a recorded baseline is only as good as its review. An update run
compares each capture with its baseline first, with the same tolerance as a normal run, and writes only the images that would
fail (or have no baseline yet), printing `UPDATED <name>` for each: run it with `-- --nocapture` and look at the images those
lines name. A run after no visual change rewrites nothing. A change smaller than the tolerance (0.2 % of the pixels),
such as a renamed label or a shorter status line, passes and is never rewritten, so the old text stays in the baseline:
copy the `<name>-actual.png` of a compare run over the baseline by hand, after reviewing it. A test stops at its first
failing image, so repeat an update run until it prints no `UPDATED` line. The tests start Orin in a time zone where it is
ten in the morning, so the clock times in the images hardly differ. Captures that differ only in clock times,
dates or temporary folder names are left alone. Before a capture, wait for every part the picture shows, not just
the one the step changed: for Changes, its `diff_text` as well as its counts and marks (`accepted` in
`agent_flow/changes.rs`, `first_undone` in `agent_flow/one_change.rs`). Otherwise, under load, the picture can record
a diff that hasn't been read again yet, and a later run passes against that stale baseline. Some failures come from load, not from the change ("did not open a
native window"): run that test alone before looking further. ("timed out waiting on
app_will_quit" is logged by every quit of a build with gpui's `test-support` feature, the rendered tests' build: there
gpui's `block_with_timeout` answers "timed out" at once for a real window. Release builds don't log it, and it is not
what failed.) Starting a process can take seconds while other builds keep the machine busy, and a Git status read starts
three, so `wait_for` allows 30 s; only a failing test waits that long. A Git command that runs out of its 15 s is asked
once more (`ProjectModel::git_checked`, `ChangesView::diff_loaded` and `stats_loaded`); on 2026-12-24 one `git diff`
among many quick ones took 21 s, and its error stayed until the next change on disk. The window draws a frame for every
key, click and wheel message before it takes the next, so a long scroll posted at once holds up the driver's next
answer. That is why the dependencies are optimized in debug builds too (`Cargo.toml`, `[profile.dev.package."*"]`):
unoptimized, a frame took about 60 ms, and the window could go 15 s without an answer. The log names a background job
that waited or ran for 2 s or more, and one still running at the quit ("A background job was slow", "A background job is
still running as Orin quits"): look for those first when a test times out under load. Orin used to go on running for
10–33 s after it had quit, which failed "native app did not shut down cleanly". The NVIDIA Direct3D driver
(`nvwgf2umx.dll`) runs helper threads at priority 1, and ending a process has each thread run once, so any other work,
even at idle priority, kept them waiting. `main` now lifts its threads to normal priority just before it returns
(`orin_process::exit`).

The window stays hidden while they run, so you can keep working: in a `--test-driver` run Orin cloaks its own window with DWM
before it is first shown (`crates/ui/workspace/src/test_window.rs`). DWM still draws it, so captures and posted messages work, but it
never shows on the screen, in the taskbar or in Alt+Tab, and never takes the foreground. The baselines are at 100%: on a
scaled primary monitor the hidden window is moved to the widest one at 100% (`rendered/window/monitor.rs`), and with none the
captures differ in size and fail. A capture taken before a window's first frame is black, but the screen isn't: there Windows fades in
the finished window (filmed on 2026-12-24). Run them from a fast disk (`CARGO_TARGET_DIR` on an SSD): on 2026-11-24, with the target folder
on a hard disk that was never idle, about 54 quit runs had one process that stayed 10 s after it logged its exit, one quit of
8.9 s and one driver timeout, and 400 runs from an SSD under deliberate disk load had none. The cause was caught on 2026-12-24 by sampling the window's thread while tests failed, with 33 requests waiting on that hard disk at half a
second each: it stood still for seconds in Windows' own calls, opening the shader compiler's and DirectWrite's files or ending
the process (`NtTerminateProcess`) after Orin had logged its exit, never in Orin's code. The driver therefore
gives Orin 10 s to log its exit and Windows up to 60 s to end the process, an answer 45 s and a window 60 s; "no answer to … within 45s" or
"did not open a native window" in several tests at once still means a busy disk. To run a build made on such a disk, copy
`orin.exe` to an SSD and name it in `ORIN_TEST_BINARY`. Set `$env:ORIN_SHOW_TEST_WINDOW = "1"`
to watch a run.

**In Galician**, `language_flow` draws every page at 1000 px, where its longer words have the least room, in Orin Dark and
Orin Light, and checks that no control is cut. Only the dark ones are baselines (`galician-*`), since the words are the
same in both; the light ones are left in `artifacts/`. The other scenarios run in English, and the test driver always starts Orin in
English, whatever the system's language, unless the settings name another. A new page goes in this flow too.

**On Linux and macOS** the same tests run against each system's own images, in `baselines/linux/` and `baselines/macos/`.
What differs is behind one type, `AppWindow` (`rendered/window.rs`): `window/windows.rs`, or `window/driven.rs` over
`window/x11.rs` and `window/macos.rs`. Keys and typed text go through the driver there (`key` and `type`). A test names a
shortcut by its Windows and Linux keys, and `AppDriver::press` gives macOS its own.

- **Linux:** `bash packaging/linux/rendered-tests.sh [test name …]` starts a virtual display (Xvfb), so nothing shows and
  the pointer it moves is that display's own. It needs `xvfb` and `mesa-vulkan-drivers`: Mesa's software driver draws the
  images, so they don't depend on the graphics card. GPUI takes in X events while it waits for the server's answers and
  looks at them only when another comes, so the tests send its window an empty message before each look at the state.
- **macOS:** `cargo test --locked -p orin --all-features --test desktop -- --ignored --test-threads=1`. macOS can't cloak
  a window, so it opens past the screen's right edge but for 2 px, since GPUI stops drawing one that can't be seen at all,
  and answers as a window in use would (`crates/ui/workspace/src/test_window.rs`): seen, on the main screen and with the
  keyboard. Before a capture it comes to the front, because the system leaves a window that another covers with its old
  picture, and four more frames are drawn, so the capture shows none but the newest. Orin hands its own view the mouse
  events (`crates/ui/workspace/src/driver/pointer.rs`), so the real pointer stays where it is. The terminal that runs them
  must be allowed to record the screen (System Settings › Privacy & Security).

The images belong to GitHub's runners, whose fonts and drivers draw them, so another machine may differ from them. GitHub
runs both suites for every pull request and release. To record them again after an intended visual change, push a branch and
run `gh workflow run ci.yml --ref <branch> -f record=true`; the run's `rendered-Linux` and `rendered-macOS` artifacts then
hold the new images in `baselines/`, to **review** and commit. When a comparison fails, they hold `artifacts/` instead.
The update tests of an installed copy, the real-input tests and the resource budgets are for Windows only.

**Real-input tests** (`desktop_real_*`) are the exception: they show the window and take over the mouse and keyboard for about
a minute, so step away. They prove what a posted message can't, such as Windows' own move and resize loops. Without
`ORIN_REAL_INPUT=1` each one only says it was skipped, so the usual `--ignored` run never moves the mouse. Each puts
back the cursor, the clipboard and the foreground window. A shell started by an automation tool (an AI agent's shell,
for example) may sit in a job object that can't open the clipboard, so the clipboard tests fail there. Run them from
your own desktop session instead, or through a one-off interactive scheduled task: `schtasks /Create /SC ONCE /IT`
with a script that sets `ORIN_REAL_INPUT=1` and runs the command above, then `schtasks /Run`, and delete the task with
`schtasks /Delete` afterwards. When nobody can step away from the PC, run them on a hosted Windows runner:
`gh workflow run ci.yml --ref <branch> -f real_input=true`.

**Resource budgets** ([design decisions](design-decisions.md#implementation-status-of-open-areas), row 8) measure the release app's own process: CPU time and private bytes from Windows, with the
window cloaked as in every driven run. Idle CPU is compared with the empty GPUI window (`crates/ui/workspace/examples/empty_window.rs`),
measured the same way. Opening a Rust file times five fresh apps from the click on a 1,000-line file in Explorer to
the window answering with its last line, and takes the median. Resizing drags the divider between the review and the documents back and forth for 3 s over a
~2,400-line Markdown preview and over one that just fills the screen, three times each, and allows the long file 1.5× the short
one's CPU (both take about 1.2 s): a preview that laid out every block took 3.0 s, a full core. Each test prints one line per budget to stderr, `BUDGET <name> measured=<value> limit=<value>`, whether
it passes or not, and fails with `<name>: measured X, limit Y` when a value is over its limit. The limits and their sources are in
`crates/app/orin/tests/rendered/resources/budgets.rs`. A debug app skips each test with a `SKIPPED` line, since debug numbers mean nothing.

Run them on a quiet machine, one at a time, against the release build with the baseline built beside it:

```powershell
cargo build --locked --release --bin orin --features agent-fixture
cargo build --release -p orin-ui-workspace --example empty_window
$env:ORIN_TEST_BINARY = "target/release/orin.exe"
cargo test -p orin --all-features --test desktop resources -- --ignored --test-threads=1
```

The `agent-fixture` feature only lets the streaming test start the offline test agent; without it that test fails
at once, since no agent can be launched. Idle CPU takes about three minutes (three interleaved runs of Orin and of the baseline, 23 s each). The baseline is found
beside the test binary's target folder, so `CARGO_TARGET_DIR` works too. They are not in CI: hosted Windows runners are shared
virtual machines, so their CPU and memory readings are too noisy for a 0.5%-of-a-core budget. The budgets run before each release instead (Releases, step 2).

Captures are committed and shown in the README, and no text scanner reads pixels, so nothing personal may reach the screen.
The app under test runs in a scratch folder from `privacy::scratch()` (`crates/app/orin/tests/rendered/privacy.rs`), under the shared
`%PUBLIC%\orin-tests` folder: the system temporary folder is inside your profile, so its path names you. The driver also
refuses any state that contains your account name or profile folder as a path component, before a test can capture it.
Start every rendered test from `privacy::scratch()`, never from `tempfile::tempdir()`, and when you review a baseline
look for a user name, a path under your profile, an email, or an account name as well as for layout problems.

## Backlog

Planned work lives in [TODO.md](../TODO.md), one self-contained item per change, in priority order.
Its header explains how to add and implement items; screenshots for items are in `docs/todo/`.
Ideas not planned yet are parked in [BACKLOG.md](../BACKLOG.md) as light items (B1, B2, …) until they are promoted.

## Get the Repository

All mirrors use `main` as the default branch:

| Host | Repository | HTTPS clone URL | SSH clone URL |
| --- | --- | --- | --- |
| GitHub | [Ran-n/orin](https://github.com/Ran-n/orin) | `https://github.com/Ran-n/orin.git` | `git@github.com:Ran-n/orin.git` |
| GitLab | [Ran-n/orin](https://gitlab.com/Ran-n/orin) | `https://gitlab.com/Ran-n/orin.git` | `git@gitlab.com:Ran-n/orin.git` |

Fork on your chosen host before preparing a contribution.

**After moving or renaming the checkout's folder**, clean the packages whose tests name build paths with `env!`
(`CARGO_MANIFEST_DIR`, `CARGO_BIN_EXE_*`): Cargo doesn't rebuild them for a new folder, so their tests look for files
at the old one and fail with "The system cannot find the path specified":

```sh
cargo clean -p orin -p orin-account -p orin-agents -p orin-update -p orin-release -p orin-ui-settings
```

## Working on Documentation

1. Read the [vision](vision.md) and [design decisions](design-decisions.md) before proposing a change to intended behavior.
2. Mark planned capabilities as planned. Don't add screenshots, download links, or commands for things that don't exist.
3. Keep the README introductory and put detail in the guides.
4. Keep relative links and anchors working, and preview tables, collapsible sections, and images before submitting.

Markdown and Rust files start with a generated metadata header (Authors, Created, Revised). Since `metadata` 0.3.0
(2026-11-30) a Rust header is a `/* … */` block; older files still have the `// ---` form and change over when they are
next edited. Both are correct; don't convert files that you don't otherwise change.
Leave it in place and don't edit the timestamps by hand; the maintainer refreshes them when integrating your change.
Copy the [LICENSE](../LICENSE) unchanged and keep the exact [CONTRIBUTORS](../CONTRIBUTORS) format.

Before submitting, check for whitespace errors:

```sh
git diff --check
```

## Engineering Standards

Every change follows these standards.

**Code**

- Pin the Rust toolchain and GPUI version, and commit `Cargo.lock`.
- Code must pass `rustfmt` and Clippy with no warnings, which enforces the limits in [Lints and file length](#lints-and-file-length).
- Keep each file to one concern and about 200 lines, and each function to about 20. A module that outgrows this becomes a folder of smaller modules named for what they hold, as `crates/ui/settings`'s `settings_page/`, the agents crate's `engine/`, and the settings crate's `model/` are; unit tests that would push a file past it move to a sibling `tests.rs` (or a `tests/` folder, one file per subject). Integration tests follow the same rule inside each crate: `tests/<name>.rs` keeps the shared helpers and its tests sit in `tests/<name>/`, and each rendered scenario has its own module in `crates/app/orin/tests/rendered/`.
- Never block the UI thread on disk, process, or network work. Run independent work concurrently, with limits.
- Stop every thread, task, child process, and handle on every quit path.
- Use named, leveled logging set up before startup. Show errors to the user; never swallow them or log secrets.

**Interface**

- Remember every setting and UI state between runs.
- A new setting goes in exactly one of the lists in `crates/model/account/src/preferences/fields.rs`: synced with the Orin account (and read and applied in `preferences/document.rs`), or never synced. A unit test fails until it is listed ([ADR-014](design-decisions.md#adr-014-preferences-follow-the-account)).
- Edit in place where content has a natural in-place form. Unavailable actions are visibly disabled.
- Write every text shown on screen with `orin_i18n::texts!`, in the crate's `src/texts/`, in English and Galician together
  ([ADR-018](design-decisions.md#adr-018-english-and-galician-written-side-by-side)). Look it up when it is drawn, never in a
  `const` or a field: the language changes while Orin runs. Write whole sentences, with a form per number (`count: number`), and
  don't compare or search shown texts in code. Logs, `--help` and what an agent is sent stay in English.

**Tests**

Every change includes tests of every type that applies. `cargo coverage` and `cargo coverage-all` enforce the measured domain and whole-app line coverage floors on Windows.

| Type | Covers |
| --- | --- |
| Unit | Logic, boundaries, success and error paths |
| Integration | Real temporary files and real child processes |
| Property-based | Invariants of parsers, formatters, geometry, and serialization |
| Regression | A pinned case for each fixed bug, shown to fail before the fix |
| Contract and golden files | Agent and CLI contracts; saved formats stay readable by later versions |
| Rendered UI | Real application interactions with reviewed screenshot baselines, on every OS, at minimum width, in every theme and locale |
| Live integration | Real agent CLIs, in a separate opt-in group |
| Shutdown | Cleanup on every quit path |

UI automation must never take over the real mouse or keyboard.
Before a release, run every test group, including ignored, feature-gated, live, and per-platform ones, and report any host that wasn't verified.

## Changelog

Record changes under **Unreleased** in [CHANGELOG.md](../CHANGELOG.md), in the same commit as the change, using the
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) categories: Added, Changed, Deprecated, Removed, Fixed, Security.

## Releases

A release includes an installer for each platform and one portable binary per target, each with a BLAKE3 checksum and a signature. Orin's updater downloads the portable binary
([ADR-009](design-decisions.md#adr-009-self-updating-portable-binaries)):

| Runner | Target | Asset |
| --- | --- | --- |
| `windows-latest` | `windows-x86_64` installer | `orin-<version>-windows-x86_64-setup.exe` |
| `windows-latest` | `windows-x86_64` | `orin-<version>-windows-x86_64-portable.exe` |
| `ubuntu-24.04` | `linux-x86_64` installer | `orin-<version>-linux-x86_64-setup.sh` |
| `ubuntu-24.04` | `linux-x86_64` | `orin-<version>-linux-x86_64-portable` |
| `macos-latest` | `macos-aarch64` installer | `orin-<version>-macos-aarch64-setup.dmg` |
| `macos-latest` | `macos-aarch64` | `orin-<version>-macos-aarch64-portable` |

Each portable binary is also published under its older name, without `-portable` (`orin-<version>-<target>`, `.exe`
on Windows, from `legacy_asset_name` and `orin-asset-name --legacy`), so copies from before the rename still find
their update. Sign those files too. They stay for months, and are dropped only when the owner agrees.

Next to each asset is `<asset>.b3`, one `b3sum` line, and `<asset>.minisig`, its signature by the release key in
[minisign](https://jedisct1.github.io/minisign/)'s format
(see [ADR-009](design-decisions.md#adr-009-self-updating-portable-binaries)). The updater installs nothing without a
valid `.minisig`. Until the bridge ends (see below) there is also `<asset>.sig`, the older format Orin 0.3.0 reads.
The names come from `orin_update::target::asset_name`, `legacy_asset_name` and `installer_name`;
the workflow asks `cargo run --bin orin-asset-name -- <target>` (and `-- --legacy <target>`) instead of spelling them out.
The packaging scripts spell out the installer's name themselves: `crates/tools/release/tests/installer_names.rs` compares them,
and the Linux and macOS release jobs check the file's name against `-- --setup <target>`.
`crates/tools/release/tests/legacy_names.rs` checks that the names the binary prints are the ones an older copy looks for in a release.

To build the Windows installer locally, install [Inno Setup 6](https://jrsoftware.org/isinfo.php),
run `cargo build --locked --release --bin orin`, then `./packaging/windows/build-installer.ps1` in PowerShell.
The script reads the version from Cargo and writes the setup executable to `dist/`.
Setup installs to `%LOCALAPPDATA%\Programs\Orin`, with Start menu and optional desktop shortcuts and an uninstaller.
This writable per-user location also supports the existing in-app updater; after an update, the next start corrects the version in the
uninstall registration (`orin_update::registration`, tested in `crates/model/update/tests/update_registration.rs` against keys of its own). Settings are preserved on uninstall.
Run `./packaging/windows/test-installer.ps1 -Installer dist/orin-<version>-windows-x86_64-setup.exe`
to check installation, the installer's icon, both shortcuts, the installed version, the version Windows shows after an update (it makes the
registration stale, starts the installed Orin and waits for it to be corrected), reinstall, and uninstall. The test refuses
to run over an existing Orin installation or shortcuts and cleans up its temporary installation.
With Orin installed, build and test an installer with an identity of its own: build the binary with
`ORIN_INSTALLER_APP_ID=<new GUID>` (a compile-time variable, like `ORIN_RELEASE_TARGET`), and pass the same
`-AppId <new GUID> -AppName "Orin Installer Test"` to both scripts (and `-OutputDirectory` to the build, so the
real installer in `dist/` isn't overwritten). Never release a binary or installer built that way; rebuild
`target/release/orin.exe` without the variable afterwards.
The rendered test `update_of_an_installed_copy_corrects_the_version_windows_shows` covers the whole path after an
update: download, swap, restart, and the corrected registration, on a registry key of its own.
CI runs the installer tests of all three systems on the debug program, and the release jobs run them on the release one before uploading it.
To look for runs that end by themselves, `./packaging/windows/launch-soak.ps1 -Executable target/release/orin.exe -Project <folder>`
starts Orin 30 times (`-Runs`) for 20 s each (`-Seconds`) and keeps the logs of short, slow and failed runs in
`%LOCALAPPDATA%\orin-soak` (`-Out`). It shows the window, so run it when nobody is using the machine. It isn't in CI.

The Linux and macOS installers are built and tested the same way, from `packaging/linux/` and `packaging/macos/`: run
`bash packaging/linux/build-installer.sh --binary target/release/orin --output-directory dist` (it prints the installer's path),
then `bash packaging/linux/test-installer.sh --installer <path>`; the macOS scripts take the same options. The version comes from `[workspace.package]` in `Cargo.toml`. The Linux installer is a
self-extracting `sh` script: it installs `~/.local/bin/orin`, a `.desktop` entry and an icon under `~/.local/share`, and
`--uninstall` keeps the settings in `~/.config/orin` and the log in `~/.local/share/orin`. It installs only on x86_64, and only a program that
answers `--version` there, so a system that can't start it keeps the copy it has. The release is built on Ubuntu 24.04, so it needs **glibc 2.39**
or newer (Ubuntu 24.04, Debian 13, Fedora 40). The macOS installer is a `.dmg` (it needs `hdiutil`, so build it on macOS) holding
`Orin.app`, whose program is `Contents/MacOS/orin`; the user drags it into `~/Applications`. Both tests install into a scratch
home (or Applications folder) inside the build folder, refuse to run over a real installation, check the entry, icon and
`orin --version`, reinstall, and uninstall; the Linux test also checks that the settings and the log survive and nothing else is left.
The updater replaces the program in place in both, since it writes the new one beside the running file and renames it over that (the file itself, when Orin was started through a symlink); after an update, the
next start of a copy inside an `.app` sets the bundle's `Info.plist` version to its own (`orin_update::bundle`, tested in
`crates/model/update/src/bundle/tests.rs` on every system).

Release builds are compiled with `ORIN_RELEASE_TARGET=<target>`. Without it (`cargo run -p orin`, `cargo build`) the binary is a
build from source: it never checks for or installs updates. Debug builds also read `ORIN_RELEASE_TARGET`,
`ORIN_UPDATE_SOURCES=<github-url>|<gitlab-url>`, `ORIN_UPDATE_KEY=<public key>`, `ORIN_UPDATE_DIR` and `ORIN_UPDATE_REGISTRATION=<registry key>` at run time for
tests; release builds ignore them.

Orin trusts two release keys, `RELEASE_KEYS` in `crates/model/update/src/signature.rs`: the first signs every release, the second
is a backup. The README publishes both in minisign's form, and a test fails if they differ from the built-in ones. A secret key is one line of hex and belongs in a password manager, never in the repository or a plain
file: the signing key in the KeePass database used for releases, the backup somewhere separate (another database, or
offline), so one loss or theft never takes both. Shipped builds only install what one of these keys signed.

`orin-sign` (`cargo run --bin orin-sign --`) has six commands: `keygen <secret-file>` makes a
key and prints its public half (it never overwrites a file, and on Linux and macOS only you can read the new one), `public <secret-file>` prints it again (in hex, as
`RELEASE_KEYS` holds it, then as `minisign -P` takes it), `sign <secret-file> <asset>...` writes each
`<asset>.minisig` and `<asset>.sig`, `verify <asset>...` checks both against `RELEASE_KEYS`, and `keys` prints
`RELEASE_KEYS` in minisign's form.
`sign-other <secret-file> <file>...` signs files that aren't Orin's own, such as the account service's binaries: it
writes only `<file>.minisig`, whose trusted comment starts `orin-file-v1`, so `minisign -Vm <file> -p <key>` accepts it and
Orin's updater, which wants `orin-release-v2`, never does. It refuses Orin's own asset names and `.b3`, `.minisig` and `.sig` files.
`<secret-file>` may be `-`, which is how a release is signed, so the key never rests in a file. Run in a terminal,
`orin-sign` then asks for the key: copy the entry's password in KeePassXC, paste it at the prompt (it isn't shown) and
press Enter.

```sh
cargo run --bin orin-sign -- sign - <asset>...
```

With `-` and input that isn't a terminal, the key is read from standard input instead, for KeePassXC's command line
(`keepassxc-cli`, installed next to KeePassXC):

```sh
keepassxc-cli show -s -a Password <database.kdbx> "Orin release key" \
  | cargo run --bin orin-sign -- sign - <asset>...
```

To sign without a password manager open, keep the key encrypted to your GPG key instead (never as plain text) and
pipe it the same way:

```sh
gpg --batch -q -d <secret>.gpg | cargo run --bin orin-sign -- sign - <asset>...
```

Assets are signed as the checkout's version, so sign from the tag. Only the nine names a release of that version
carries are signed; a `.b3`, a signature or another version's file is refused.

A `.minisig` holds two signatures. The first is over the file's BLAKE2b-512 hash. The second is over the first
signature and the trusted comment `orin-release-v2 version:<version> file:<asset> blake3:<hash>`. Anyone can check
one with `minisign -Vm <asset> -P <key>`. The secret key stays Orin's own one line of hex, not a minisign key file,
so only `orin-sign` signs. A key's minisign ID is the first 8 bytes of the public key's BLAKE3 hash.

**The 0.3.0 bridge.** Orin 0.3.0 only reads `<asset>.sig`: a hex Ed25519 signature over a four-line statement
(`orin_update::signature::bridge`). Every release carries both files until **2027-05-16**, so those copies can still
update; after that, ask the owner before dropping it. Dropping it means removing `signature::bridge` with its test,
`target::bridge_signature_name`, the `.sig` half of `orin-sign sign` and `verify`, and the `.sig` files from the
steps below. While the bridge lasts, the first key in `RELEASE_KEYS` must not change: it is the only key 0.3.0
copies trust besides the backup.

If the signing key is lost or stolen: sign the next release with the backup key, and in that release replace
`RELEASE_KEYS` with the backup and a newly generated key. Everyone who installs it stops trusting the old key. Until
they do, a stolen key can still sign for them, so ship that release at once.

1. Promote **Unreleased** in the changelog to `## [X.Y.Z]` and set `version` in `Cargo.toml` to the same number.
2. Run the resource budgets on the release build, as under **Tests**, and read every `BUDGET` line against its limit.
   A budget over its limit stops the release: fix the cause, or change the limit with its rule in
   `crates/app/orin/tests/rendered/resources/budgets.rs` in the same commit.
3. Push the tag `vX.Y.Z`. [`release.yml`](../.github/workflows/release.yml) fails at once if the tag and `Cargo.toml`
   disagree, runs the checks on Linux and macOS (the PC ran them on Windows), then builds the three targets, each with its installer, and creates a **draft** GitHub release with the 18 files
   (nine assets, each with its `.b3`) and that version's changelog section. `tools/draft_release.py` makes it, and refuses a tag that
   already has a release: after a publish job that broke off, delete its draft, then re-run the job. A version with a `-` (`1.2.0-rc.1`) becomes a pre-release.
4. Download the draft's files and check every one with `b3sum --check <asset>.b3`, then check that each asset is the
   one the release workflow built from this tag, under the name it has now:
   `python tools/verify_attestations.py vX.Y.Z <asset>...` (it runs `gh`, which must be logged in). Sign nothing that
   fails either check.
5. From the tag's checkout, sign the nine assets (not the `.b3` files): each installer, and each portable binary under both
   its `-portable` name and its older name. Sign with the key pasted or piped (from KeePassXC or GPG) as
   shown above, check them with `orin-sign verify <asset>...`, and add the nine `.minisig` and nine `.sig` files to the draft
   (`gh release upload vX.Y.Z *.minisig *.sig`).
6. Attach the same 36 files (each asset with its `.b3`, `.minisig` and `.sig`) to the GitLab release (`glab release create vX.Y.Z <files>`).
   GitLab must have every asset, `.b3`, `.minisig` and `.sig`: the updater asks it on every check, alongside GitHub.
7. Publish the GitHub draft. Orin's update check only sees published, non-pre-release releases.
