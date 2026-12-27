<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:34.382590
+ Revised: 	2026/12/27 05:07:09.444108
-->


# Design Decisions

[README](../README.md) · [Vision](vision.md) · [User guide](user-guide.md) · [Development guide](development.md) · **Design decisions**

Architecture decision records (ADRs) for Orin. **Accepted** decisions are binding.
**Proposed** decisions are open for discussion and need the project owner's approval before implementation depends on them.

| ADR | Decision | Status |
| --- | --- | --- |
| [001](#adr-001-rust--gpui-desktop-application) | Rust + GPUI desktop application | Accepted |
| [002](#adr-002-documentation-before-application-code) | Documentation before application code | Accepted |
| [003](#adr-003-one-selected-logo-and-mascot) | One selected logo and mascot | Accepted |
| [004](#adr-004-agent-integration-model) | Agent integration model | Accepted: structured protocols |
| [005](#adr-005-the-code-viewer-is-also-an-editor) | The Code Viewer is also an editor | Accepted |
| [006](#adr-006-four-side-by-side-columns) | Four side-by-side, movable columns in a compact, personal style | Superseded by ADR-011 |
| [007](#adr-007-settings-page-and-agent-accounts) | A Settings page, Gruvbox Dark by default, and agent sign-ins (an optional Orin account came with ADR-013) | Accepted |
| [008](#adr-008-vs-code-style-first-run-and-agents-ready-from-the-start) | VS Code-style first run and agents ready from the start | Accepted |
| [009](#adr-009-self-updating-portable-binaries) | Self-updating portable binaries | Accepted |
| [010](#adr-010-the-crates-grouped-by-layer) | The crates grouped by layer under `crates/` | Accepted: built |
| [011](#adr-011-three-selectable-layouts) | Three layouts chosen in Settings (Supervisor by default, Workbench, Mission control), with reorderable regions | Accepted: built |
| [012](#adr-012-the-conversation-works-like-the-claude-code-extension-for-vs-code) | The conversation works like the Claude Code extension for VS Code | Accepted: built |
| [013](#adr-013-an-optional-orin-account) | An optional Orin account, never required, its sign-in in the system's credential store | Accepted: built |
| [014](#adr-014-preferences-follow-the-account) | Preferences follow the account, merged per field | Accepted: built |
| [015](#adr-015-orin-is-the-agent-the-clis-are-engines) | Orin is the one agent; the CLIs are engines behind its model picker | Accepted: built |
| [016](#adr-016-chats-outside-a-project-get-their-own-window) | Chats outside a project, each in a window of its own | Accepted: built |
| [017](#adr-017-several-projects-open-one-shown) | Several projects open with their agents running, one shown at a time | Accepted: built |
| [018](#adr-018-english-and-galician-written-side-by-side) | English and Galician, written side by side in code | Accepted: built |

## ADR-001: Rust + GPUI Desktop Application

**Status:** Accepted · **Date:** 2026-11-11

### Context

Orin's [vision](vision.md) prioritizes agent supervision, speed, simplicity, and low resource use.
The owner requires a native Rust desktop application for Windows, Linux, and macOS.

### Decision

Use **Rust + GPUI** for the whole application, including its interface.
GPUI was chosen over Iced, egui/eframe, Floem, and Slint because it suits a custom development workspace
and is the UI foundation of the Zed editor. Web and mobile applications are out of scope.

### Consequences

- Application code is written in Rust only.
- The Rust toolchain and GPUI version are pinned when application work begins.
- CI builds and tests all three desktop platforms; behavior is verified on Windows so far (status table, row 7).
- Responsiveness and resource use are goals to measure, not claims; no numeric budgets were set then. They have since
  been measured and set: see row 8 of the status table.

### References

- [GPUI](https://gpui.rs/)
- [Upstream GPUI documentation](https://github.com/zed-industries/zed/blob/main/src/gpui/README.md)

## ADR-002: Documentation Before Application Code

**Status:** Accepted · **Date:** 2026-11-11

### Decision

Settle the product vision, technical direction, and contribution rules before writing application code.
The documentation describes only what exists; planned capabilities are always marked as planned.

### Consequences

- The repository publishes no build, run, or install commands, screenshots, or downloads until a real application exists.
  That condition has since been met: the README and the user guide now carry them.
- Documentation-only changes do not require a version bump or release.

## ADR-003: One Selected Logo and Mascot

**Status:** Accepted · **Date:** 2026-11-11

### Decision

Use [orin-mascot.png](../assets/branding/orin-mascot.png), a germinating acorn (landra), as Orin's logo and mascot.
It is the only branding asset and stays at this stable, unversioned path.

### Consequences

- The README and future application branding use this image unchanged.
- The application and the Windows executable icon trim the image's transparent margin when they load it,
  so the acorn fills the space it is given. The file itself is not edited.
- New designs or variants require the owner's approval and replace this one rather than sitting beside it.

## ADR-004: Agent Integration Model

**Status:** Accepted by the project owner · **Date:** 2026-11-11

### Context

How Orin communicates with coding agents determines almost everything else: what the Agent Workspace can show,
how changes reach the Code Viewer, and what the Terminal is for.
Supervising several agents requires structured information: status, pending questions, tool calls, and the files each agent changed.
The supported agents, Claude Code, Codex, and Gemini CLI, are interactive terminal programs,
and some also offer machine-readable modes or adapters for structured protocols.

### Options

| Option | How it works | Gains | Costs |
| --- | --- | --- | --- |
| **A. Terminal wrapping** | Run each vendor CLI in its own pseudo-terminal and display its screen | Works with every CLI today; the agent behaves exactly as when run by hand | Orin only sees text on a screen: status, questions, and changed files must be guessed from output, so most supervision features are weak or fragile |
| **B. Structured protocol** | Talk to agents through a protocol such as the [Agent Client Protocol](https://agentclientprotocol.com/) (ACP) or a vendor's machine-readable mode | Orin receives messages, tool calls, permission requests, and edits as data, which enables real supervision and per-agent diffs | Depends on each agent's protocol support or a maintained adapter; Orin must build its own conversation UI |
| **C. Hybrid** | Use a structured protocol where an agent supports one, with terminal wrapping as a fallback | Full supervision where available, while still supporting every installed CLI | Two integration paths to build, test, and keep consistent |

### Questions to Resolve

- Which protocol or protocols, and at which versions, for each supported agent
- How agent permission requests (file writes, commands) are presented and approved
- How sessions are started, resumed, cancelled, and cleaned up on every quit path
- Whether the Terminal pane is for the developer's own commands only, or also displays wrapped agents

### Decision

The owner selected **Option B: Structured protocol** on 2026-11-11.
Agent conversations, status, permission requests, tool calls, and change information are handled as structured data.
The Terminal pane runs the developer's own shell commands; it is not the agent conversation interface.

## ADR-005: The Code Viewer Is Also an Editor

**Status:** Accepted · **Date:** 2026-11-11

### Decision

The Code Viewer displays files, changes, and diffs, and also works as a code editor whenever the developer needs to change a file by hand.

### Consequences

- Manual editing is a supported workflow, not a fallback. Saving, undo, and conflict handling with agents editing the same file are part of its design.
- Editing supports agent-driven work: language tooling beyond what reviewing and small-to-moderate edits need is not a goal.

## ADR-006: Four Side-by-Side Columns

**Status:** Accepted · **Date:** 2026-11-11

### Context

The first interface showed either the agents or the code, chosen with tabs, with the terminal stacked underneath.
Supervising agents means watching a conversation while reading the files it changes, so switching views got in the way.

### Decision

Show **Files**, **Code**, **Agents**, and **Terminal** as four columns side by side, splitting the window by width.
On 2026-11-12 the owner set this as the default order, with the editor beside the files.
Agents absorbs the leftover width as the centre of the product; dividers resize the other columns, and any column can be
collapsed to a narrow rail. On 2026-11-12 the owner asked for the layout to be personal: dragging a column's title moves
it anywhere in the row, and a title-bar button resets the order, widths, and collapsed columns.
The visual style is a compact native IDE: a thin title bar, slim column headers, icon buttons with tooltips, and
one primary action per area. It comes in dark and light palettes, and one text size (10–20 px, default 13) scales text,
code, rows, controls, and spacing together. Order, widths, collapsed columns, theme, and text size are remembered between runs.

### Consequences

- Settings schema 2 stores the column layout and appearance; schema 1 files are upgraded on load and rewritten on the
  next save. The column order and appearance were added to schema 2 with defaults, so earlier schema 2 files still load.
- The active palette and text size are process-wide, like the system theme, and applied before every frame.
  Column widths are layout geometry and do not scale with the text size.
- The default window is 1440 × 860 and the minimum stays 1000 × 680, where every column fits at its minimum width.
- Rendered UI tests check that all expanded columns sit side by side in the saved order, and that moving, resizing,
  collapsing, theme, text size, and reset persist.
- File icons are monochrome Lucide glyphs per file category (README, licence, changelog, contributing, people, Git, lock,
  build, code, web, script, document, config, data, image, archive, secret), tinted with existing palette colours, so
  every theme stays coherent without new colours; name rules beat document extensions (`README.md`) but not code
  (`history.rs`). Brand logos and multi-colour icons were rejected because GPUI's `svg()` tints a single colour and
  Lucide ships no brand marks. Folders get a role glyph (source, tests, docs, Git/CI, assets, config, build output)
  that stays when opened; plain folders switch to the open-folder glyph. Build output is listed rather than hidden
  (only `.git` is hidden), and fades: by Git's ignore rules in a repository, by name outside one, as in VS Code.

## ADR-007: Settings Page and Agent Accounts

**Status:** Accepted · **Date:** 2026-11-12

### Context

The owner asked for a configuration area and an account button like VS Code's, with a font chooser and a theme chooser,
and for the Gruvbox Dark theme, at hard contrast, to be the default. Orin's vision ruled out an Orin account of its own; an optional one came later ([ADR-013](#adr-013-an-optional-orin-account)).

### Decision

- A **Settings** page (gear button, Ctrl+,) replaces the columns while open, like a settings tab, with four sections:
  **Appearance** (theme cards, interface font, code font, text size), **Accounts**, **Layout** (reset the columns), and
  **Updates** (added by [ADR-009](#adr-009-self-updating-portable-binaries)).
  Choices apply at once and are saved; there is no confirm step. The open section is remembered.
- Themes: **Gruvbox Dark Hard** (hard contrast, the default), Gruvbox Light, Orin Dark, and Orin Light. The dark
  default moved from medium to hard contrast (2026-11-29): the owner found medium too bright, and its panels in a
  soft-scale grey and its green accent not the standard Gruvbox look.
  Settings files saved with Orin's earlier dark or light theme keep it.
- Fonts come from the installed font list, plus "System default". GPUI 0.2.2 also lists its own fallback families
  whether or not they are installed, so those are offered only where they ship with the operating system.
- The account button opens an **Accounts** menu, like VS Code's (see [ADR-008](#adr-008-vs-code-style-first-run-and-agents-ready-from-the-start)).
  **Settings › Accounts** shows each agent's sign-in as its own CLI reports it
  (`claude auth status --json`, `codex login status`, and for Gemini CLI only whether its Google sign-in file or an API
  key exists). **Sign in** types that agent's login into the Terminal column using the full path of the CLI it checked,
  so the shell can't run a different copy. Orin never reads or stores the agents' credentials; the optional Orin account ([ADR-013](#adr-013-an-optional-orin-account)) is its own.

### Consequences

- The title bar held the project, the account and Settings buttons, and **Open**; text size, theme, and layout reset
  moved into Settings (their keyboard shortcuts remain). [ADR-008](#adr-008-vs-code-style-first-run-and-agents-ready-from-the-start)
  later moved the account and Settings buttons to the activity bar.
- Checking accounts starts the agents' CLIs, which may contact their vendors; Orin itself made no network requests until [ADR-009](#adr-009-self-updating-portable-binaries) added the update check.
- Rendered tests use a stand-in `codex` CLI on a restricted `PATH`, so they never reach a real agent or account.

## ADR-008: VS Code-Style First Run and Agents Ready from the Start

**Status:** Accepted · **Date:** 2026-11-12

### Context

The owner asked for a more modern look, for Claude Code and Codex to be usable as soon as the user is signed in, with
any model, for the shell to start by itself, for syntax highlighting and a Markdown preview like VS Code's, for a
VS Code-like account menu as a placeholder (no server for real sign-in), and for a Welcome page with recent projects.

### Decision

- **Agents:** an adapter on `PATH` is used as before; otherwise Orin runs it with `npx -y <package>` pinned to the
  adapter's current major version (`@agentclientprotocol/claude-agent-acp@0`, `@agentclientprotocol/codex-acp@2`,
  `@google/gemini-cli@0`; npm reads a bare major as `^major`, and `^` is an escape character for `cmd.exe`), so new
  models arrive without an Orin release and breaking releases don't. The first start may download, so it gets 300 s instead of 30 s.
- **Models:** the session's ACP `configOptions` of category `model`, `thought_level`, and `mode` are shown as pickers
  and changed with `session/set_config_option`; older adapters' `models` list uses `session/set_model`. A choice is
  remembered per agent only after the agent reports it (a refused one is reported and not kept), and new sessions of
  that agent are sent it once they are ready.
- **Terminal:** the default shell starts when a project opens, without taking keyboard focus.
- **Welcome:** shown on a start without a project and from the title bar's logo or command-center box: Open Folder
  (native folder picker), the ten most recent folders (absolute paths, removable), and Get started links.
- **Accounts menu:** a placeholder Orin profile ("Not signed in") with a disabled "Sign in to sync settings" marked
  *Coming later*, then each agent's sign-in and **Manage agent accounts…**. No Orin sign-in exists or is stored.
  The placeholder was replaced by the optional Orin account ([ADR-013](#adr-013-an-optional-orin-account)).
- **Syntax highlighting:** `syntect` with its bundled Sublime/TextMate grammars. Scopes are mapped to thirteen token
  kinds that each theme colours (Gruvbox colours for the Gruvbox themes, Dark+/Light+ colours for Orin's). Parsing is
  incremental per line and stops at the last visible line; lines over 20,000 bytes stay plain. Files, diffs and code
  blocks draw a line only that far and end it in "…", since shaping a minified file's one line held up every key; the
  editor still holds the rest, which can be reached, edited and found, but isn't shown. Highlighting runs on a
  highlight thread, never while painting (2026-11-18): a grammar compiles on its first use, which took 0.1–0.5 s and
  froze the window. Code draws plain, or in its previous colours clipped to each line, until the colours arrive.
  After the first frame the open file's grammar and Markdown's are compiled ahead of use.
- **Markdown preview:** follows VS Code's built-in preview stylesheet: 14 px text on a 22 px line, 26 px side padding,
  browser heading sizes with normal-weight h1–h3 and a rule under h1, collapsing block margins, 16 px code blocks
  highlighted by fence language, 5 px quote bars, row-ruled tables, and depth-dependent bullets.
- **Look:** VS Code's "Modern" layout, which the owner showed from their own setup: a title bar with a centred
  command-center box; an activity bar on the left with one icon per column (marking shown columns, toggling them) and
  the account and Settings buttons at the bottom; compact toolbars without redundant Code/Agents titles; an editor tab with an accent line and a close
  button; Git decorations in Files (VS Code's letters and colours, read with `git status --porcelain=v1 -z` and
  `--ignored=matching`, ignored paths greyed, and refreshed by the file watcher, which also sees Git's index and HEAD;
  Git runs with `--no-optional-locks`, so reading status never rewrites the index and never wakes the watcher by
  itself); file-type icons (see [ADR-006](#adr-006-four-side-by-side-columns)); and the branch and language mode in the
  status bar.

### Consequences

- Node.js becomes the one prerequisite for agents not installed by hand, and `npx` reaches the npm registry; Orin itself
  still sends nothing.
- The settings file (`workspace.json`) gains `page` (replacing `settings_page`, whose value is dropped once),
  `recent_projects`, and `agent_options`; the schema stayed at version 2 because the fields are additive with defaults.
  Later changes raised it to version 3.
- The offline ACP fixture now offers models, effort, and mode, and refuses one model, so these paths are tested end to end.

## ADR-009: Self-Updating Portable Binaries

**Status:** Accepted · **Date:** 2026-11-12

### Context

Updates were open in area 9. The owner wants Orin to update itself from inside the app, checking automatically with an
opt-out. At first it asked GitHub and only fell back to GitLab; since releases are signed it asks both, so that one
forge can't hide a release.

### Decision

- **Releases:** pushing a `vX.Y.Z` tag builds one portable binary per target (`windows-x86_64`, `linux-x86_64`,
  `macos-aarch64`) and attaches each with a BLAKE3 `.b3` file to a draft GitHub release. Each build job records a provenance attestation for its files. The maintainer checks that
  attestation, then signs every asset on their own machine with `orin-sign` and adds the `.minisig` files (and, during the 0.3.0 bridge, the older `.sig` files); the signing
  key lives in a password manager, is piped to `orin-sign`, and is never given to CI or a forge. The names come from
  `update::target::asset_name` (`orin-<version>-<target>-portable`, `.exe` on Windows; also published under the older
  `orin-<version>-<target>` name for copies from before it), printed for the workflow by
  `orin-asset-name`, so CI and the client can't drift apart. A tag that doesn't match `Cargo.toml`, or that the CI checks
  refuse, fails before building.
  Each system also has an installer with its own `.b3`: an Inno Setup one for Windows (`orin-<version>-windows-x86_64-setup.exe`), a
  self-extracting script for Linux (`…-setup.sh`) and a disk image for macOS (`…-setup.dmg`).
  The Windows one installs per user in `%LOCALAPPDATA%\Programs\Orin`, adds shortcuts and an uninstaller, and leaves settings on uninstall.
  The installed executable uses the same updater as the portable build; no elevation is needed for either installation or updates.
  An update swaps the binary only, so at each start Orin compares the installer's registration with itself and, when it runs from the
  registered folder, corrects the version Windows shows and drops the version an older installer put in the name (`update::registration`). The new version does this, not the
  updater, so it also holds after an update made by a version without the step; a portable copy elsewhere changes nothing.
- **Which build:** release builds are compiled with `ORIN_RELEASE_TARGET`. Any other build is from source and never
  checks or replaces itself, so `target/debug/orin` or a hand-made binary can't be overwritten.
- **Check:** `releases/latest` from GitHub and GitLab's `releases/permalink/latest`, asked at the same time. The newest
  release either reports is the one considered (GitHub's on a tie), leaving out pre-releases unless a pre-release is running, so one on GitLab doesn't
  hide a stable one on GitHub, and a source that fails (network, any non-200
  such as a rate limit, or unparsable JSON) is ignored while the other answers; 10 s to connect, 30 s in total, HTTPS only, and only
  `Accept` and `User-Agent: Orin/<version>` are sent. A release is offered when it is newer, has this target's binary,
  `.b3` and `.minisig`, and is not a pre-release (unless a pre-release is running; GitHub's `releases/latest` skips releases marked
  as pre-releases, so a pre-release build is mostly offered stable releases). The first automatic check runs 2 s after the
  window opens, however recent the last one was, then 1 h after each answer and 15 min after a failure or a release with no
  build for this system yet, the time the computer slept included; a failed automatic check only updates
  Settings › Updates, while **Check now** also shows the error. A settings file or account preferences written by a newer
  Orin bring a check at once, whatever the setting and with a skipped or hidden version offered too, and after 1, 2, 4… minutes (an
  hour at most) while no source answers, since only an update can read them. Checks run on their own thread and are abandoned at quit.
- **Signature:** a `.minisig` is a [minisign](https://jedisct1.github.io/minisign/) signature file. It holds an
  Ed25519 signature over the asset's BLAKE2b-512 hash, and a second one over that signature and the trusted comment
  `orin-release-v2 version:<version> file:<asset> blake3:<hash>`. Two public keys are compiled into Orin (`update::signature::RELEASE_KEYS`) and either one's signature is accepted:
  the first signs releases, the second is a backup kept apart, so a lost or stolen signing key can be replaced by a
  release the backup signs.
  Signing the version and name as well as the hash means a genuine older build, or another system's, can't be served
  as the offered one. The second signature and the comment are checked before the binary is fetched; the first
  signature is checked against the downloaded bytes.
- **Install:** **Update and restart** reads the `.b3`, refuses it unless the `.minisig` proves the release key signed that
  hash for this version and asset, streams the binary (at most 200 MiB, 60 s without data) into the cache's
  `updates/` folder while hashing it, compares the hash with the `.b3` and the bytes with the signature before anything is replaced, swaps it in with
  `self-replace` on Windows (which moves a running `.exe` aside) and a rename on Linux and macOS, then closes the way every quit does and starts the new
  binary with the same `--project` and `--settings` after the final settings save. The new binary is also told the old
  one's process (`--after`, hidden) and waits up to 6 s for it to end before it reads the settings, so it never starts
  from the ones before that save. A download stops after 30 minutes.
  When an agent is mid-turn the restart waits for **Restart now**. **Cancel** or quitting mid-download stops it and
  deletes the file; quitting waits for that within its 5 s limit. Once the replacing has begun quitting waits for it to end,
  up to 30 s past the limit, so that Orin doesn't exit halfway through replacing itself. When the system session ends it is
  waited for only within the 4 s Orin keeps of the 5 s Windows gives a program (and no longer than the settings save, which keeps its second even when copying unsaved text used the 4 s up), since the system ends a program that stops answering. **Cancel** and the install can't both win: once the replacing has begun, Cancel is dimmed. `self-replace` moves the
  running `.exe` away before it copies the new one in and doesn't undo that, so Orin first writes a synced copy of itself beside it and puts
  that back when the replacing fails and nothing is left. Leftovers (downloads, that copy, the files replacing works with) are deleted at a later start, once they are older than any download can run (40 minutes), so a
  second window never deletes the download another one is still making.
- **Hosts:** asset URLs are not pinned to forge hosts. Authenticity comes from the signature and integrity from the
  signed `.b3`, and the forges move downloads between hosts (`objects.githubusercontent.com`,
  `release-assets.githubusercontent.com`), so a host list would break updates without adding a check the signature lacks.

### How This Compares with Common Practice

There is no single industry standard for signing releases; each ecosystem has its own, often in layers. As of
2026-11, the comparison that led to the choices above:

| Layer | Common practice | Orin |
| --- | --- | --- |
| Operating-system code signing | The baseline for desktop apps: Authenticode on Windows (a certificate from a certificate authority), a Developer ID certificate plus notarisation on macOS. SmartScreen and Gatekeeper check it, so users see no warning; Electron's updater relies mostly on it. | Not in place (area 9). It costs a yearly Windows certificate and the $99/year Apple Developer Program; the owner chose to leave it for now. |
| Updater's own signature | Many updaters add an Ed25519 check with the public key built into the app: Sparkle (macOS) in its own format, Tauri's updater with minisign keys. | Same model: Ed25519, two built-in keys, minisign's file format. |
| Release files checked by hand | Traditionally GPG (`.asc` files, Linux package lists). The current trend is Sigstore, signing tied to the CI identity instead of a stored key: npm provenance, PyPI attestations, Kubernetes, GitHub artifact attestations. | GitHub build provenance attestation, checked with `gh attestation verify`; the `.minisig` files can be checked with `minisign -V` and the keys in the README. |
| Hardened update frameworks | TUF (The Update Framework) also guards against old metadata being replayed, frozen updates and key compromise through signed, expiring metadata and key roles. | Not used: too much machinery for a single maintainer. The signed version and asset name cover replaying an older build. |

**Signature format.** Orin 0.3.0 used a format of its own: a `.sig` of 128 hex digits over a four-line statement
(`orin-release-v1`, version, asset name, BLAKE3 hash). It was as strong, but nobody could check a `.sig` with a tool
they already had. On 2026-11-16 the owner chose minisign's format instead, a widely used one for Ed25519 release
signatures (Tauri's updater, Zig and others use it). What changed and what didn't:

- The keys are the same two Ed25519 keys. A minisign key ID is added, derived from the key (the first 8 bytes of
  its BLAKE3 hash), because minisign refuses a signature whose ID differs from the key's. The ID proves nothing;
  only the signatures do.
- The statement moved into minisign's trusted comment, which the second signature covers. So the updater can still
  refuse a release before downloading it.
- The first signature covers the file's own bytes, which the old format only reached through the signed BLAKE3
  hash. The updater checks both.
- The secret key stays one line of hex in a password manager, not a minisign key file, so only `orin-sign` signs.
- Orin reads and writes the format with a small module of its own (`update::signature::minisign`, over
  `ed25519-dalek`, `blake2` and `base64`), because the updater must check the comment before the download and no
  ready-made verifier does that. A test checks what it writes with an independent verifier, the `minisign-verify`
  crate.

**The 0.3.0 bridge.** Copies of 0.3.0 only know the old `.sig`. Every release carries both files, signed by the
same key, until 2027-05-16, so those copies can update; once updated they read `.minisig`. The app itself no longer
accepts the old format. A test runs 0.3.0's own check, copied from its tag, against what `orin-sign` writes. Neither
format's signature can stand in for the other's: a minisign file's first signature is over 64 bytes, shorter than
any statement, and its second is over a signature followed by a one-line comment starting `orin-release-v2`, while a
statement starts with `orin-release-v1` and a line break.

**Alternatives not taken:**

- **Keeping Orin's own format:** equally secure for updates, but it left checking by hand to `orin-sign` from a
  checkout.
- **Real minisign key files:** would let the `minisign` tool sign too, but its secret-key file is protected by its
  own password scheme and would have to rest in a file while signing. One line of hex piped from a password manager
  never does.
- **GPG:** widely known, but heavier, with more awkward key handling and a larger parser to build into Orin, for the
  same guarantee.
- **SSH signatures (`ssh-keygen -Y sign`):** also Ed25519, but would put the release key next to the git-forge keys,
  which it should stay apart from.
- **Sigstore keyless signing in the updater:** would trust CI's identity, which is exactly what the local signature
  guards against; the attestation already gives its benefit for checking by hand.

### Consequences

- Operating-system code signing and notarisation stay open in area 9; there is no rollback yet.
- Both release keys must be kept, in separate places: builds in the field only install what one of them signed.
  Losing one is recoverable through the other; losing both means a manual download for everyone.
- The attestation proves a file came from the release workflow at that tag, because `tools/verify_attestations.py`
  asks for that workflow, that tag and the file's own name; `gh attestation verify --repo` alone would accept any file
  the repository ever attested. It does not prove the workflow itself
  was honest: a compromised repository can still build a bad binary, which the maintainer would sign. Reproducible
  builds checked locally would close that and are not in place.
- The signature covers updates, not the first download from a release page; operating-system code signing would
  cover that and is not bought yet. Withholding a newer release now takes control of both forges, since both are asked.
- A release without its `.minisig` files is not offered to anyone running this version or later; one without its
  `.sig` files is not offered to 0.3.0 copies. Until the bridge ends, the signing key must not be replaced except
  through the backup key, which 0.3.0 also trusts.
- A forge that reports a fake higher version wins the newest-release comparison; its download then fails the
  signature check and Settings › Updates shows the error, rather than falling back to the other forge's release.
- GitLab must carry every asset, `.b3`, `.minisig` and `.sig` of a release, because the check asks it too; the `dbp` release flow
  attaches the GitHub assets to GitLab.
- Orin's network use grows from `npx` alone to include the update check at each start and each hour, which can be turned off.
- Debug builds accept `ORIN_RELEASE_TARGET`, `ORIN_UPDATE_SOURCES`, `ORIN_UPDATE_KEY`, `ORIN_UPDATE_DIR` and `ORIN_UPDATE_REGISTRATION` at run time, so rendered tests
  exercise the whole path against a local server; release builds ignore them.

## ADR-010: The Crates Grouped by Layer

**Status:** Accepted · **Date:** 2026-11-18 (replaces the 2026-11-16 decision for one flat folder of crates)

### Context

Orin was one crate. Its domain modules didn't depend on GPUI, but nothing enforced it, and `src/desktop/` grew into 43
entries around one `Workspace` type whose `impl` blocks were spread over 62 files. Every file was small, so no size
check flagged it. The first split put every crate side by side in one flat folder, with `<crate>_ui` names: Cargo
enforced the boundaries, but the layer of a crate could only be read from its name. On 2026-11-17 the owner approved
the Rust + gpui skeleton in `feedback_source_organization` (group folders by layer under `crates/`) and on 2026-11-18
chose it for Orin, so the flat layout is replaced rather than kept as an exception.

### Decision

- **Crates live under `crates/<layer>/<name>`**, each with Cargo's standard `src/` and `tests/`. The workspace's
  `members = ["crates/*/*"]` picks them up; no manifest needs custom paths.
- **The layers:**
  - `app/orin`: the app. Entry point, command-line options, logging, and the composition of the crates.
  - `model/`: the data and the rules, one crate per domain: `agents`, `editor`, `markdown`, `project`, `settings`,
    `syntax`, `terminal`, `update`. Packages are `orin-<domain>`. They never depend on GPUI or on a `ui/` crate.
  - `ui/`: GPUI components. `shared` (`orin-ui-shared`) is the interface base: theme, controls, icons, the settings
    store and the project model. `workspace` (`orin-ui-workspace`) is the shell that places the panels. Each part of the
    window is `ui/<name>` (`orin-ui-<name>`), named as the model crate it shows where one exists: `agents`, `editor`,
    `project`, `settings`, `terminal`, `update`.
  - `platform/`: operating-system access. `process` (`orin-process`) uses no Orin crate.
  - `tools/`: not part of the app. `release` (`orin-release`) holds `orin-sign` and `orin-asset-name`; it never depends
    on GPUI or on `ui/`.
- **Dependency direction**, enforced by the build and checked by folder in `crates/app/orin/tests/component_boundaries.rs`:
  `app/` uses everything; `ui/` uses `model/`, `platform/` and GPUI, and inside `ui/` a part uses only the base, never
  another part (only the shell knows them all); `model/` uses other `model/` crates and `platform/`; `platform/` uses no
  Orin crate; `tools/` uses `model/` and `platform/`. There are no cycles.
- **Group folders are a deliberate departure from Cargo's "flat directory" advice** (the Cargo reference puts
  workspace members in `crates/`, and matklad's "Large Rust Workspaces" recommends a flat layout so that a crate's
  path doesn't change when its role does). The owner's reason: the folder tells a reviewer where to look without making
  the tree deep. Moving a crate to another layer is therefore a visible path change, and the boundaries test checks
  its new position.
- **UI pattern:** each component is its own GPUI entity that observes the model it shows and handles its own input,
  GPUI's own pattern (MVVM-like), not a separate controller layer. What two components both draw (the text editor,
  Markdown and diffs, the project model) lives in `ui/shared`.
- **Shared test helpers** live in the crate they stand in for, behind a feature: the local release server is
  `orin_update::testing` (`test-support`), the offline ACP agent is `orin_agents::fixture` (`agent-fixture`), run by a
  thin binary in each package that needs it.

### Alternatives Not Taken

- **One flat folder of crates with `_ui` suffixes** (the 2026-11-16 decision): the same boundaries, but the layer of a
  crate is only in its name. Replaced.
- **Classic MVC folders** (`model/`, `view/`, `controller/`): every feature change touches all three, and GPUI views
  handle their own input, so the controller layer would only forward calls.
- **One crate with tidier folders:** the boundaries would again depend on discipline alone.

### Consequences

- Paths follow the layers, and package names follow the folders: `orin-ui` became `orin-ui-shared`, `orin-workspace`
  became `orin-ui-workspace`, `orin-<name>-ui` became `orin-ui-<name>`, and Rust paths follow (`orin_ui_shared::`,
  `orin_ui_agents::`). Cargo commands run from the repository root take `--workspace` (test, lint) or `-p <crate>`;
  `cargo run -p orin` starts the app. Every crate shares the workspace version, dependency versions and lints.
- The `desktop` feature only gates GPUI in `orin`; `cargo test-headless` builds no GPUI, so it leaves out the `ui/` crates
  (they always need it).
- **Done (2026-11-18):** every crate sits in its layer folder, `src/` holds no crate, and `component_boundaries.rs`
  checks the direction from the folders, each rule with a case that fails when it is broken. `orin` keeps only the
  entry point, the command line and logging.

## ADR-011: Three Selectable Layouts

**Status:** Accepted: built (Supervisor, Workbench and Mission control, 2026-11-17) · **Date:** 2026-11-16, revised 2026-11-17 · Supersedes
[ADR-006](#adr-006-four-side-by-side-columns) and the activity bar of
[ADR-008](#adr-008-vs-code-style-first-run-and-agents-ready-from-the-start)

### Context

ADR-006 gave Files, Code, Agents and Terminal equal standing as four movable columns, and ADR-008's activity bar
put one icon per column on the left edge that only hid or showed it, repeating each column's own collapse button.
The owner said the bar "makes no sense" and asked for the interface to be rethought from scratch. In use, the
conversation (the centre of the product per the [vision](vision.md)) got about 380 px at 1280 px, the Code column
stood empty most of the time, the Terminal column wrapped every line, and an agent waiting on the user was visible
only from its own tab. Three layouts were drawn up
([proposal](https://claude.ai/artifact/6BMDsZC9eFybyVkSPFuCcW)). The owner first chose one, then asked for all three,
chosen in Settings (2026-11-17).

### Decision

**Settings › Layout** offers three layouts as picture cards; the choice applies at once and is remembered. All three
are built from the same components (agent list, conversation, review with Changes and Files, documents, terminal),
placed by one `LayoutStrategy` per layout, so a layout adds a type rather than branches through the code. Each
layout keeps its own sizes, order and options. There is no activity bar that only toggles panels.

- **Supervisor** (the default): agents on the left, grouped by what they need from the user (Needs you, Working,
  Ready); the selected agent's conversation in the middle, taking the width the others leave; a review region with
  the agent's **Changes** and the **Files** tree, which can widen over the conversation. It is the default because
  it follows the vision most directly: supervising agents while reviewing their work. Opened files are a
  **documents** region of their own beside the listings, shown while one is open (2026-11-23). The owner didn't want to
  choose between the tree and a file (2026-11-17) and wanted the two in different windows (2026-11-19, 2026-11-23). Two
  earlier forms drew the tree inside the file's tab and the file inside the Files tab, so the two still took each
  other's place in one panel. Their divider moves width from one to the other; at 1000 px, where the agents, the
  conversation, a listing and a document don't all fit, the agents step aside, or the document when the agents were
  asked for last. The conversation is styled after
  the owner's VS Code with Claude Code (2026-11-17): a timeline of steps with status dots, the user's messages in
  full-width boxes with their time, the pickers and a red Stop inside the message box; tool calls fold into one
  line per run by default (owner, 2026-11-17). Each opened file is an editor tab, the same tabs as Workbench's
  editor, and diffs show old and new line numbers; the terminal starts as a 320 px column at the far right (the
  owner's "terminal on the far right"), a drawer being a choice in Settings › Layout.
- **Workbench**: the owner's everyday VS Code arrangement, the way they used to work in Vim: a file tree and the
  editor on the left, agent chats to the right, a plain terminal at the far right. The sidebar shows Explorer, Source
  Control or Agents, switched by Ctrl+Shift+E, G and A or the sidebar's … menu. It first had VS Code's left bar of
  view icons; the owner disliked it and it was removed (2026-11-17), so no layout has an icon bar. An editor that splits into two groups, an
  agent column with tool calls as IN / OUT blocks, and the terminal as a column at the right edge. Agents can be a
  column or editor tabs, and the terminal a column or a bottom panel. The proposal's separate Classic layout was
  merged into it (2026-11-17), since it differed only in those two options and in lacking split editors.
- **Mission control**: an **All agents** tab with a live tile per agent, questions answerable from the tile, and a
  tab per opened agent laid out like Supervisor. For running many agents at once. Ctrl+Shift+A shows All agents:
  the proposal's Ctrl+0 already resets the text size, as in browsers and VS Code, so the owner chose Ctrl+Shift+A
  (2026-11-17). All agents and an agent's tab each keep their own review (width, tab, wide), so Files opened beside
  the grid don't narrow every agent's tab.

**Every layout's regions can be reordered** (owner, 2026-11-17): drag a region's header, or Move left / Move right in
its menu, and the terminal docks at the bottom or as a column that reorders like the others. The roles stay fixed
(the conversation always takes the remaining width, and the shrink order at small sizes is defined per layout), so
reordering never makes a layout unusable.

The **title bar** is the same in all three: project and branch menu (recent folders, open, close), the
command-center box, the region toggles the layout has, Accounts and Settings.

### Alternatives Not Taken

- **One layout only (Supervisor):** the first decision, revised the next day because each layout serves a different
  way of working; the shared components keep the cost of three to the placement code and its tests.
- **Classic and Workbench as two layouts:** nearly the same arrangement twice; merged into Workbench's options.
- **Free-form docking (any panel into any edge, nested splits):** the most flexible, but far more code and tests than
  reordering a row of regions plus a terminal dock, which covers the arrangements the owner asked for.

### Consequences

- Settings schema 3 replaces `columns` with `layout` (`kind` plus one section per layout, each with its region
  order); schema 2 files are upgraded on load to Supervisor (widths reset, hidden state mapped).
- Every rendered baseline is re-recorded and reviewed, and each layout gets its own baselines at 1280 and 1000 px.
  The TODO items that build this run after `Workspace` is split into components, which every layout reuses, and
  before the components moved into their crates under `crates/ui/` ([ADR-010](#adr-010-the-crates-grouped-by-layer)).
- Shortcuts that name a region a layout doesn't have (for example Ctrl+B in Mission control) do nothing there, and
  their title-bar buttons are hidden.
- Real search in the command-center box is not part of this decision (BACKLOG.md B2). Several projects open at once came
  later ([ADR-017](#adr-017-several-projects-open-one-shown)); two folders in one file tree are BACKLOG.md B4. Accepting or rejecting a whole file's changes was built later (Changes' **Accept** and **Reject**), and
  then one change at a time (**Accept** and **Reject** under each change's diff in the conversation). A change is one
  edit call's diff, the agent's own unit; Orin doesn't split it into hunks, which match nothing the agent can be told
  about.

## ADR-012: The Conversation Works Like the Claude Code Extension for VS Code

**Status:** Accepted: built · **Date:** 2026-11-29

### Context

The owner uses the Claude Code extension for VS Code beside Orin and asked (2026-11-28) for Orin's conversation to
fold, look and behave the same: Orin grouped every run of tool calls into one summary line ("Read 3 files, ran 2
commands"), had no way to send a message while the agent worked, and took no images.

### Decision

The extension is the reference for the conversation, rebuilt in GPUI with Orin's theme and Lucide icons; none of
its code, styles or icons is copied (it is Anthropic's proprietary software).

- **One line per tool call**: the tool in bold, its target in the code font; commands and changes show their
  IN / OUT or diff at once, reads and searches stay folded; each IN and OUT is clipped to four lines (the
  extension's 60 px) until clicked. Two or more finished reads in a row share one line, "Read a.rs, b.rs", as the
  extension coalesces them. A user message past eight lines is cut with Show more.
- **A message queue**: a message sent while the agent works waits above the message box and goes out when the agent
  is ready, as the extension's do; Stop keeps the queue.
- **Images in messages**: pasted, dropped or picked PNG, JPEG, GIF and WebP, for agents whose ACP
  `promptCapabilities.image` is true, within Anthropic's API limits (5 MB each, 20 per message) and 20 MB in all.
  A conversation takes any number of them, as the extension's does: once sent, an image's bytes move to
  `<temp>/orin-<pid>/images/<session>/` (the user's own; 0700 on Linux and macOS) and are read back only while it is
  on screen, so memory stays flat however many are sent. The session's folder is deleted when it closes, the
  process's on every way out, and a start deletes the folders of Orin processes no longer running. A failed write
  keeps that image in memory rather than refusing it.
- **Slash commands from ACP `available_commands_update`**: the agent's list (each update replaces it, at most 200
  kept) fills a menu opened by `/` at the start of the draft or the `/` button; a picked command is sent as ordinary
  text, as ACP runs commands, and Enter picks rather than sends while the menu is open.
- **`@` mentions as ACP `resource_link` blocks**: the text keeps `@path`, and each path inside the project goes after
  it as a link (baseline content every agent accepts), not the file's text. The list is `git ls-files` (Git's ignore
  rules unless Settings › Agents says otherwise) or a walk outside Git, read off the UI thread and capped at 50,000
  files. The Agents choices follow the Orin account with the other preferences (ADR-014).
- **The open file and its selection go with each message**, as the extension's `attachOpenFile` and
  `attachSelection` (both on, Settings › Agents) send them: the file as a `resource_link`, and the selected lines as
  an embedded `resource` (`uri` ending `#L5-10`) when the agent's `promptCapabilities.embeddedContext` is true,
  otherwise quoted in a text block, which every agent accepts. A selection over 64 KiB goes as its line numbers only,
  so one Select All doesn't fill the message; embedded text sent to an agent that didn't offer it is refused, never
  dropped. A chip above the draft shows what goes; Alt+K and **Mention in agent message** write `@path#5-10` instead.

### Consequences

- The run summary ("Read 3 files, ran 2 commands") was removed from `orin-agents`; diffs are kept as structured
  `ToolDiff`s, and the conversation works out an inline line diff for each when drawing it.
- The rest of the extension's features are compared one by one and filed as their own `TODO.md` items.

## ADR-013: An Optional Orin Account

**Status:** Accepted: built · **Date:** 2026-11-29

### Context

Orin's vision ruled out an account of its own (ADR-007), and the Accounts menu showed a placeholder for one
(ADR-008). The owner chose on 2026-11-25 to offer an optional account, so preferences and a profile can follow the
user to another computer, and built its service (`orin-backend`, `https://api.orin.breren.com`).

### Decision

- **Optional, never required.** Orin works exactly as before without it: no sign-in wall, no first-run prompt, and
  no request to the service until the user signs in. After that, one request at start-up, after the first frame and
  off the window's thread.
- **Username and password, no email.** Registering gives a recovery code, shown once until "I saved it" and never
  written to disk; it is the only way back in, so losing both the password and the code loses the account.
- **The token in the system's credential store** (Windows Credential Manager, macOS Keychain, Linux Secret Service,
  through `keyring`'s native backends), never in `workspace.json`, which keeps only the username for the first
  frame. Without a store the sign-in lasts for the run, and the card says so.
- **Edited in place** in an "Orin account" card above the agents' cards in Settings › Accounts.
- **Crates:** `orin-http` (the HTTP client the updater and the account share), `orin-credentials` (the store),
  `orin-account` (client, rules, errors, the worker and the state machine), `orin-ui-account` (the entity and the
  card). Requests run on a dedicated `orin-account` thread; quitting cancels a running one and never waits for the
  network.
- **Release builds** use the production service over HTTPS only; debug builds use `http://127.0.0.1:8090` or
  `ORIN_ACCOUNT_SERVICE`.

### Consequences

- The connection passes through Cloudflare, which terminates TLS in front of the home server, so Cloudflare can read
  it on the way (the user guide says so).
- A profile picture and display name (TODO item 62) and preference sync (item 63) build on it.

## ADR-014: Preferences Follow the Account

**Status:** Accepted: built · **Date:** 2026-11-30

### Context

Preferences lived only in each computer's `workspace.json`, so every computer started from Orin's defaults. The
account (ADR-013) keeps one JSON document per account under a revision; saving over an old revision gets `412` with
the current one.

### Decision

- **Two lists, every setting in one.** Synced: theme, text size, the chosen layout, `markdown_preview`,
  `selected_provider`, `agent_options`, `updates.check_automatically`, Settings › Agents (`agent_chat`, merged and
  written per choice, so an older Orin's document without it keeps the computer's) and the changed shortcuts, kept per system
  (`keymaps.windows|linux|macos`). Never synced: projects, paths, recent and tool folders, open files, window place
  and size, region widths, searches, the skipped version, the two fonts (installed families differ), Settings › Agents ›
  Launch (`agent_launch`, kept apart from `agent_chat` because its values may be secrets) and the account's
  own bookkeeping. A unit test fails for a new setting until it is put in one list
  (`crates/model/account/src/preferences/fields.rs`).
- **Merge per field against the last synced document** (kept in the settings as `account.base`): a side that changed
  a field wins over one that didn't; when both did, this computer's, the one the user just touched. Objects merge per
  entry. The merge works on JSON values, so a field or value only a newer Orin knows is carried along untouched and
  not applied; a higher `schema` pauses the sync.
- **First sync:** an empty account takes this computer's preferences; otherwise the account's are applied and this
  computer's kept (`account.before_sync`) for "Keep this computer's instead".
- **When:** a change is sent 3 s after the last one, and at quit within the cleanup limit (a change not sent by then
  goes at the next start); the account's arrive at start-up, when the window comes back (at most every 5 minutes)
  and with a 412. Failures retry after 1, 5, then every 30 minutes, said in the card, never in the banner.
- **Applied as by hand:** through the settings, with the shortcuts rebound in one shared place; a layout change waits
  while a permission request or an unsaved edit is on screen.
- The switch is per computer and on by default; signing out keeps the preferences and forgets the merge base.

### Consequences

- What leaves the computer when signed in is listed in the README's privacy section.
- No history, no live push: two computers open at once see each other's changes when the window comes back.

## ADR-015: Orin Is the Agent; the CLIs Are Engines

**Status:** Accepted: built · **Date:** 2026-12-01

### Context

+ New agent listed Claude Code, Codex and Gemini CLI as three agents, and each session's model picker showed only
the models of the agent it was started with. The owner wants to treat Orin itself as the agent: start "Orin", pick
any model from Claude, ChatGPT (Codex) or Gemini, whichever accounts are signed in, and not think about which CLI
runs underneath.

### Decision

The owner chose on 2026-11-30 that Orin **replaces** the three entries. The CLIs become *engines* behind it, still
listed, installed and signed in to in Settings › Agents and Settings › Accounts.

- **One entry.** + New agent shows **Orin**, then **Set up agents…**; the empty conversation has one **Orin** button;
  Ctrl+N starts Orin directly (or opens the menu to say why it can't).
- **The engine of the last model.** A new session starts on `selected_provider`, which now means the engine of the
  last model chosen, with that engine's remembered model in `agent_options`; with nothing usable remembered, on the
  first installed, signed-in engine in `Provider::ALL` order. The settings keep their shape, so no migration is
  needed and synced preferences (ADR-014) keep working.
- **One grouped picker.** The model chip lists every engine under the name its models are known by (Claude,
  ChatGPT, Gemini), each model with its description, the current one ticked. An engine not installed or signed in
  shows its heading greyed, its status under it in the Settings › Accounts words ("Not signed in", "Not installed")
  and the tooltip saying what to do. Effort and mode stay the running engine's own.
- **A model cache.** Each engine's model option is kept in `model-cache.json` beside the settings file, written
  atomically each time a session or a probe reports a different list; a corrupt file is logged and replaced.
- **Probes at launch.** After the first frame, and again when sign-ins are found, Orin starts each signed-in engine
  that has no cached list in a throwaway folder of the system's temporary folder, reads the models from its
  `session/new` answer and ends it at once, all concurrently, each within 60 s and logged when it fails. Every quit
  path ends them with the agent sessions.
- **Another engine's model before the first message** starts the session again on that engine with that model, in
  the same place and with the text typed so far; the old session stays until the new one is ready, and is kept if
  it fails to start.
- **Another engine's model after it carries the conversation over** (chosen with the owner on 2026-11-30, rather
  than refusing). Orin starts that engine in the same folder, sets the model, then sends a *handoff*: a preface
  saying it continues another assistant's conversation, then the conversation as plain text (each user message,
  each reply's text, a line per tool call, image file paths), oldest first. The handoff's turn is context only:
  its reply, reasoning and tool calls stay out of the conversation, and a tool it asks permission for is refused.
  When the text passes 60 % of the new model's context window (from the engine's usage report, about four
  characters a token, or 100 000 characters when it hasn't reported one), the oldest entries are left out for one
  line saying how many; the latest user message is always kept. Only then does the new session take the old one's
  place in the same tab, with the review list and queue, and the old engine ends; until then the old session goes
  on, and a failure ends the new engine and shows the reason with Retry in the conversation. While a turn runs or a
  permission waits, those models are greyed ("Wait until the agent finishes"). A muted, centred line
  "Switched to GPT-5 · ChatGPT" with its time marks the switch; it is a message of the conversation (role
  `Switch`), so whatever keeps the conversation keeps it. The engine's own memory (such as a compacted context)
  doesn't move.
- **Names.** Sessions are "Orin 1", "Orin 2"…. Every session is Orin, so a row or a tile shows only the model
  ("Opus 4.5") beside its name or task, never "Orin · <model>". The title wins the space: in a narrow row the model
  shrinks first, down to a few letters, then the title; both end with "…" where they are cut, never mid-letter
  (`theme::ellipsized` sizes the box by an invisible copy and lays the shown text over it, since GPUI 0.2.2 measures a
  text before its width is known).

### Consequences

- Orin still only drives the signed-in CLIs, never a model API (vision: "Uses the CLIs you already have"). A probe
  is an ordinary session start: the engine may contact its own service, as it would for any session.
- A signed-in engine costs one short adapter start the first time Orin runs; later runs read the cache.
- Under the test driver, `ORIN_TEST_ENGINES` names the engines the fixture stands in for (Claude alone by default),
  so the grouped picker and the probes are tested without a real agent.

## ADR-016: Chats Outside a Project Get Their Own Window

**Status:** Accepted: built · **Date:** 2026-12-01

### Context

Every session belonged to the open project and ran in its folder, so asking Orin a question that had nothing to do
with the project meant opening one, and the agent could change its files. The owner wants plain chats beside the
project's work, like a new window in a browser.

### Decision

- **New chat** (Ctrl+Shift+N, Cmd+Shift+N on macOS; also in + New agent and the account menu; `--chat` on the command
  line) starts an Orin session that belongs to no project and opens it in a window of its own, with or without a
  project, from Welcome too. It needs an installed engine, room among the eight sessions, and no other session
  starting; the menu entries are greyed with the reason otherwise.
- **One list.** A chat is an ordinary session of the agent list, after all the project's sessions, so a project
  session's place and Ctrl+1 … Ctrl+9 are the same with chats open. The main window draws only the project's
  sessions (tabs, tiles, columns) and lists chats under **Chats** at the end of the agents region; clicking one brings
  its window to the front. Each session carries its place (`Workplace::Project` or `Workplace::Chat(folder)`), so
  opening, switching or closing a project neither stops chats nor holds on their turns.
- **A private scratch folder.** A chat's engine runs in `<data>/chats/orin-<pid>/<n>`, made (owner-only on Linux and
  macOS) just before it starts. The folder is named before the engine has a session id, and per process, so a start
  can delete what an Orin no longer running left without touching another running Orin's chats. Ending a chat
  deletes its folder; a quit deletes the process's whole folder after the engines have stopped, on every quit path.
- **Ask every time.** A chat starts in the engine's asking mode (`default`, `read-only` or `ask`) whatever mode was
  last chosen, and its window shows no mode chip; the model and effort chips stay.
- **The window.** Orin's logo and name, the chat's name (the first message's first 40 characters, else "Chat"), the
  window controls, then the conversation. Title "Orin — Chat", then "Orin — " and the name. 720 × 800 the first time,
  then the last chat window's size and place (`chat_window` in the settings, never synced). It follows the theme
  and text size. Menus opened in it (the model chip's) are kept by the main window's workspace but drawn in the
  window they were opened in, measured against that window's controls.
- **Closing.** Closing the window ends the chat; while a turn runs or a message waits unsent it first asks in a strip
  under the title bar (**Keep chatting**, **End chat**). Quitting, from any window, closes the chat windows without
  asking, through the main window's shutdown.

### Consequences

- Orin is still one process with one main window; a second `orin` started from the command line is a second Orin,
  with chats of its own, since Orin has no single-instance mechanism yet.
- Starts are still one at a time: a chat waits for a project session that is starting, and the other way round.
- Under the test driver, `ORIN_TEST_CHATS` names the folder chats work in, so tests never write to the user's data
  folder.

## ADR-017: Several Projects Open, One Shown

**Status:** Accepted: built · **Date:** 2026-12-23

### Context

Orin held one project. Opening another stopped the agents and the terminal of the one left, so someone directing agents
in nine projects still needed nine terminal windows, which is what Orin is meant to replace.

### Decision

- **One window, one project shown, the others running.** Showing another project sets the one left aside: its agents and
  its shell go on, and come back as they were. The owner chose that both go on, not the agents alone.
- **The list sits at the top of the agents region**, a row per project with what its agents do, where the user already
  looks to supervise. Workbench's agents column and Mission control, which don't draw that region, show the same projects
  as tabs. With one project open nothing is drawn, so Orin looks as it did.
- **Only the agents and the shell are kept alive.** The file tree, the editor, Git and the watcher serve the project shown
  and are read again on return. One watcher and one tree keep the memory of nine projects near that of one, and an
  agent's changes made meanwhile are on disk anyway. That is also why unsaved edits still hold a switch.
- **The same code serves a project set aside.** The agent list puts that project's state in its own fields for as long as a
  poll, a start or a history read takes (`AgentList::in_background`), instead of a second path for sessions out of sight.
  A project keeps the folder generation its sessions started with, so what arrives late reaches the right one.
- **Its agents are never told of the file open in another project**, nor is that file saved before their messages go out.
- **After a restart every project is listed and only the last one shown starts its agents** (the owner's choice). Starting
  all of them would launch up to eight agent processes per project before the user has asked for any.
- **`open_projects` in the settings** holds each project's path, tabs, expanded folders and scroll places. The paths are
  this computer's, so it is never synced. The limit is 24 projects, and eight sessions in each.

### Alternatives Not Taken

- **A window per project:** as many windows as terminals, with no single place that says which agent needs the user.
- **Every project's agents in one list:** rows of nine projects mixed together, and a click that changes the files, Git
  and the terminal without saying so.
- **Keeping each project's tree and editor loaded:** memory and file watchers for what nobody is looking at.

### Consequences

- Closing a project is now separate from leaving it. Only closing (and quitting) stops agents, so only closing asks
  about one that is working.
- A quit stops every project's sessions and shells, and saves each project's history with its open sessions.
- Many agents can run at once; each is its own CLI process, and their memory is the user's to spend.

## ADR-018: English and Galician, Written Side by Side

**Status:** Accepted: built · **Date:** 2026-12-27

### Context

Orin was in English only. Breren's apps ship in Galician and English, and the owner wants the language changed the same
way in all of them: a button with a flag that opens a list of languages, each with its flag and its name in its own
language.

### Decision

- **Every text has its languages side by side in code.** `orin_i18n::texts!` takes the English and the Galician of a text
  together and makes a function of it, so a missing translation doesn't compile, and a test compares the placeholders. The
  texts live in the crate that shows them (`src/texts/`), beside the code they belong to.
- **The language in use is process-wide, like the theme,** and each text is looked up when it is drawn. A change
  therefore shows at once in every window, with nothing to restart.
- **The system's language until one is chosen,** English when Orin doesn't have it. "System" is not in the list: after a
  choice there is nothing left to follow.
- **The choice stays on the device** and never syncs with the Orin account: two computers may be set in two languages.
- **The list is only in Settings › Appearance.** Apps that open on a sign-in also put it in the window's corner, for
  whoever can't get in; Orin opens without one.
- **Some things stay in English:** the log, `--help`, what is sent to an agent or matched in a program's output, and what
  agents and other programs write themselves. A log is read by whoever fixes the fault, and an agent's prompt isn't a
  text for the user.
- **The flags are drawings Orin carries** (`assets/flags/`), because Windows has no flag emoji.

### Alternatives Not Taken

- **Files of keys (Fluent, gettext):** a missing or misspelt key shows only when that text is drawn, and each text is far
  from the code that uses it. They pay off when translators work outside the code, which nobody does here.

### Consequences

- A new text is written in both languages from the start. A third language is one more column, which the compiler asks
  for in every text.
- A text kept in a field stays in the language it was made in, so state keeps what happened, not its sentence.
  A few errors that come from a chain of causes are still kept as their sentence: the error banner, a failed session's
  reason, and why a conversation stayed on its model, which the log then has in the language in use.
- An Orin that meets a language only a later one has uses the system's, and its next save leaves that choice out, as with
  any other choice it doesn't know.

## Implementation Status of Open Areas

The first implementation settled several areas in code. They can still be revisited; the remaining items are open.

| # | Area | Settled in the current code | Still open |
| --- | --- | --- | --- |
| 1 | Agent integration | ACP protocol version 1 over each adapter's standard input and output (`claude-agent-acp`, `codex-acp`, `gemini --acp`), fetched with `npx` when not installed; model, effort, and mode pickers from the agent's config options, the model picker spanning every signed-in engine from a model cache probed at launch ([ADR-015](#adr-015-orin-is-the-agent-the-clis-are-engines)); permission requests answered in the UI; turns can be cancelled; sessions stop with their process tree; closed sessions reopen with ACP `session/load` or `session/resume`, and the sessions open when Orin closes come back with the project; the agents of every open project go on while another is shown ([ADR-017](#adr-017-several-projects-open-one-shown)) | Offline use without a cached adapter; whether Orin should offer file-system access to agents |
| 2 | Toolchain and GPUI | Rust 1.95.0 and GPUI 0.2.2, pinned; a Cargo workspace whose model crates don't depend on GPUI ([ADR-010](#adr-010-the-crates-grouped-by-layer)) | Component libraries, if any |
| 3 | Workspace behavior | Three layouts chosen in Settings › Layout ([ADR-011](#adr-011-three-selectable-layouts)): Supervisor (agents, conversation, review and open documents side by side, each a region of its own) and Workbench (an Explorer, Source Control, editor tabs in up to two groups, an agent column or conversation tabs, a terminal column) and Mission control (an All agents grid of live tiles that answer permission requests, and a tab per opened agent); in each the terminal docks at the bottom or as a column, regions hide, resize and reorder, each layout keeps its own sizes and options, and all of it is remembered; a Settings page with four themes, interface and code fonts, text size, and agent sign-ins ([ADR-007](#adr-007-settings-page-and-agent-accounts)); Welcome page with recent folders, accounts menu, syntax highlighting (in the background), and a VS Code-style Markdown preview ([ADR-008](#adr-008-vs-code-style-first-run-and-agents-ready-from-the-start)); folder picker, lazy explorer with file watching, 1 MiB viewing limit, File / Unstaged / Staged views, editor with undo, redo, and conflict protection | Diff size limits beyond the file limit; ellipsis for long names outside the agent rows and tiles (GPUI 0.2.2 clips them; `theme::ellipsized` is the way round it) |
| 4 | Terminal | `portable-pty` with a `vt100` screen model (0.18: 0.15.2 overflowed once the scrollback offset passed the screen's row count, and 0.18 bounds it to the history held, so the full 1,000-line history stays reachable with no fork or different crate; Orin also clamps the offset itself. Its `vte` 0.15 drops the text after a character split across two reads when an invalid byte follows, so `crates/model/terminal/src/screen/split_character.rs` holds a cut-off character back until the rest arrives); the shell starts with the project and goes on while another project is shown; its whole process tree is stopped on close (on Windows the shell joins its job just after it starts, since `portable-pty` starts it running, so a program it launches in those first moments isn't stopped with it) | Multiple terminals |
| 5 | Data and settings | JSON settings (schema version 3; versions 1 and 2 are upgraded) in the per-user configuration folder, saved atomically; damaged files are preserved, never overwritten; the optional Orin account's username is kept there, its token in the system's credential store ([ADR-013](#adr-013-an-optional-orin-account)) | Migrations for future schema versions |
| 6 | Privacy and connectivity | No telemetry; network use is `npx` fetching a missing adapter, and an update check against GitHub and GitLab at each start and each hour, which you can turn off in Settings › Updates; neither sends any personal data. Only after the user signs in to the optional Orin account, requests to `api.orin.breren.com`, including the synced preferences ([ADR-013](#adr-013-an-optional-orin-account), [ADR-014](#adr-014-preferences-follow-the-account)) | A written privacy policy for releases |
| 7 | Platform support | Verified on Windows; CI builds and tests Windows, Linux, and macOS | Minimum OS versions, CPU architectures, graphics requirements |
| 8 | Performance | Budgets on the Windows release build, checked by `crates/app/orin/tests/rendered/resources/` before each release (`docs/development.md`, Tests and Releases): idle CPU within 0.5% of one core of an empty GPUI window (0.83% against 0.92%), idle private bytes under 140 MiB (112.0 MiB), start-up under 0.93 s (0.62 s), opening a 1,000-line Rust file under 0.032 s (0.021 s), one agent streaming 2,000 lines under 15% of one core (11.6%) and 50 MiB of growth (7.3 MiB), and resizing beside a long Markdown preview within 1.5× the CPU of one that just fills the screen (1.0×); medians measured 2026-11-26. Signed in to the Orin account (against the stand-in, after its start-up check) the same idle limits hold: idle private bytes 113.0 MiB (112.7 MiB signed out in the same session) and idle CPU 0.31% to 1.25% of one core against limits of 1.44% to 1.65% over three runs; measured 2026-11-30. The conversation is a virtual list, re-parses only a streaming reply's last blocks and redraws at most 20 times a second | Several agents streaming at once; Linux and macOS; a single paragraph thousands of lines long still costs about 17% while it streams |
| 9 | UI and distribution | English and Galician ([ADR-018](#adr-018-english-and-galician-written-side-by-side)); four themes; native rendered UI tests on Windows, Linux and macOS, each with its own images; a Windows installer (Linux and macOS ones are built, not yet proven by a tag build) and portable release binaries with BLAKE3 checksums, release-key signatures and in-app updates ([ADR-009](#adr-009-self-updating-portable-binaries)) | Other themes, operating-system code signing, and rollback |
