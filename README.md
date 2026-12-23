<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:33.694237
+ Revised: 	2026/12/23 17:25:46.323705
-->

<div align="center">

<img src="assets/branding/orin-mascot.png" alt="Orin mascot: a germinating acorn with a quiet smile and young oak leaves" width="144" />

# Orin

### From intention to creation.

A desktop workspace for developers who direct AI coding agents.<br />
Start Orin, pick any model from Claude, ChatGPT or Gemini, answer what it asks, and review what it changed.

[![Download Orin](https://img.shields.io/badge/Download_Orin-245A73?style=for-the-badge)](https://github.com/Ran-n/orin/releases/latest)

[![GitHub releases](https://img.shields.io/badge/GitHub-releases-181717?style=flat-square&logo=github&logoColor=white)](https://github.com/Ran-n/orin/releases)
[![GitLab releases](https://img.shields.io/badge/GitLab-releases-181717?style=flat-square&logo=gitlab&logoColor=white)](https://gitlab.com/Ran-n/orin/-/releases)
[![Codeberg releases](https://img.shields.io/badge/Codeberg-releases-181717?style=flat-square&logo=codeberg&logoColor=white)](https://codeberg.org/ran-n/orin/releases)

[![Latest release](https://img.shields.io/github/v/release/Ran-n/orin?label=version&color=245A73)](https://github.com/Ran-n/orin/releases/latest)
[![Windows, Linux, and macOS](https://img.shields.io/badge/runs_on-Windows%20%7C%20Linux%20%7C%20macOS-245A73)](#download-and-install)
[![Status: early development](https://img.shields.io/badge/status-early_development-666666)](docs/design-decisions.md#implementation-status-of-open-areas)
[![PayBack License (PBL) v2.0](https://img.shields.io/badge/license-PBL_v2.0-245A73)](LICENSE)

<img src="crates/app/orin/tests/rendered/baselines/windows/agent-report-1280.png" alt="Orin's regions side by side: the agent sessions on the left, Claude Code reporting its progress with a plan and the file it changed next to them, the change's diff in the review, and the changed Rust file open in the documents on the right" width="900" />

[Why Orin?](#why-orin) · [A closer look](#a-closer-look) · [A session](#a-session-in-orin) · [Download](#download-and-install) · [Getting started](#getting-started) · [Your data](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source) · [Technical details](#technical-details)

</div>

> [!NOTE]
> Orin is in **early development**. It has been verified on Windows; the Linux and macOS downloads are built but not yet verified on those systems.
> See [what's planned](TODO.md), [what's still undecided](docs/design-decisions.md#implementation-status-of-open-areas), and [what changed in each version](CHANGELOG.md).

---

## Why Orin?

Most editors put the code in the middle and the AI agent in a side panel.
If you mostly direct agents, you end up with one terminal per agent, a separate editor to review their work, and a lot of window switching.
Orin puts the agents in the middle and arranges everything else around supervising them.

- **Supervision first.** Follow, compare, and review several agents' work at once.
- **All your projects in one window.** Open several folders at once: their agents and terminals go on running while you look at another, and a list says which project needs you.
- **Vendor-neutral.** You start one agent, Orin, whose model picker lists the models of every agent CLI you are signed in to (Claude Code, Codex, Gemini CLI), so you pick the best model for each task, and can move a conversation to another one mid-way.
- **Uses the agents you already have.** No model or subscription of its own, and an Orin account is optional: it runs the CLIs you have installed and signed in to.
- **Everything its own CLI takes.** Paste a screenshot, mention a file with `@`, run the agent's own `/` commands, queue the next message while it works, and see how full its context is.
- **You stay in charge.** When an agent wants to change a file or run a command, it waits for your answer.
- **Review and edit in place.** See each agent's changes as diffs and fix a line by hand without opening another editor.
- **Chats beside the work.** Ctrl+Shift+N opens a chat with Orin in its own window, without a project, for a question that has nothing to do with it.
- **Native and light.** Written in Rust, not on a browser runtime, for fast startup and low memory use while agents stream output.

---

## A closer look

The conversation sits in the middle, with your agents on one side and their work on the other. Every region can be
moved, resized, and hidden:

| Region | What it's for |
| --- | --- |
| **Agents** | Switch between your open projects and their agents' sessions, each with a status dot, and start new ones |
| **Conversation** | Talk to the selected agent, hand it tasks (the open file and the lines you selected go along), and answer its permission requests |
| **Review** | Browse the project's files with their Git status, and see what the agents changed |
| **Documents** | Open files beside the review, a tab each: read and edit them, preview Markdown, and inspect unstaged and staged changes; widen them over the conversation when you need room |
| **Terminal** | A drawer (or a region of its own) with your shell, already started in the project folder |

<table>
  <tr>
    <td width="50%"><img src="crates/app/orin/tests/rendered/baselines/windows/agent-permission-1280.png" alt="An agent waiting for permission to change a file" /><br /><b>Answer permission requests</b><br />The agent waits until you allow or reject each change.</td>
    <td width="50%"><picture><source media="(prefers-color-scheme: light)" srcset="crates/app/orin/tests/rendered/baselines/windows/markdown-preview-light-1280.png" /><img src="crates/app/orin/tests/rendered/baselines/windows/markdown-preview-1280.png" alt="A README shown as a formatted Markdown preview in the review" /></picture><br /><b>Preview Markdown</b><br />Rendered like VS Code's preview, following your unsaved edits.</td>
  </tr>
  <tr>
    <td width="50%"><img src="crates/app/orin/tests/rendered/baselines/windows/agent-model-menu-1280.png" alt="The model picker of an agent session" /><br /><b>Pick the model</b><br />The agent's own model, effort, and mode lists, remembered per agent.</td>
    <td width="50%"><img src="crates/app/orin/tests/rendered/baselines/windows/source-1280.png" alt="A Rust file open in the documents panel, beside the project's files" /><br /><b>Edit by hand</b><br />Code coloured by language, with its unstaged and staged changes.</td>
  </tr>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: light)" srcset="crates/app/orin/tests/rendered/baselines/windows/settings-appearance-light-1280.png" /><img src="crates/app/orin/tests/rendered/baselines/windows/settings-appearance-1280.png" alt="Appearance settings with the four themes" /></picture><br /><b>Make it yours</b><br />Four themes, interface and code fonts, and text size.</td>
    <td width="50%"><img src="crates/app/orin/tests/rendered/baselines/windows/account-menu-1280.png" alt="The Accounts menu showing each agent's sign-in" /><br /><b>See your agent accounts</b><br />Each agent's sign-in, as its own CLI reports it.</td>
  </tr>
</table>

It looks and works like VS Code where that helps: Git decorations in Files, the branch in the status bar, a Welcome page with your recent folders, and a Markdown preview that looks like VS Code's.
Files refresh when they change on disk, and if a file you are editing changes underneath you, Orin keeps your edits and warns you.
Orin remembers your layout, theme, fonts, open projects, and each agent's model between runs.

---

## A session in Orin

1. You open a project and start two Orin sessions: one on a GPT model for a bug fix, one on a Claude model for a new test suite. Each gets its own row with its model and a status dot.
2. You type what you want in plain words. Each agent's replies, plan, and tool calls appear in the order they happen.
3. One agent asks to change a file. The request is pinned above the message box, and the agent waits while you keep an eye on the other.
4. When an agent finishes, the files it changed are listed under its conversation. One click opens its diff in the review, and another opens the file beside it, where you fix a line by hand.
5. You open the terminal with Ctrl+\`, run the tests, then send the agent its next instruction.

---

## Download and install

Get the file for your system from the [latest release](https://github.com/Ran-n/orin/releases/latest), also on [GitLab](https://gitlab.com/Ran-n/orin/-/releases) and [Codeberg](https://codeberg.org/ran-n/orin/releases).
The Linux and macOS installers come with every release from 0.4.1; earlier releases have only the portable files for those systems.

| System | File | What it is |
| --- | --- | --- |
| Windows (64-bit) | `orin-<version>-windows-x86_64-setup.exe` | **The installer. Pick this one on Windows.** Installs for your user only, with no administrator password; adds a Start menu entry, an optional desktop shortcut, and an uninstaller |
| Windows (64-bit) | `orin-<version>-windows-x86_64-portable.exe` | Portable: a single program you can run from any folder |
| Linux (64-bit) | `orin-<version>-linux-x86_64-setup.sh` | **The installer. Pick this one on Linux.** A script that installs for your user only, with no password: the program goes in `~/.local/bin`, with a menu entry and an icon. Run `sh orin-<version>-linux-x86_64-setup.sh`; add `--uninstall` to remove Orin and keep your settings |
| Linux (64-bit) | `orin-<version>-linux-x86_64-portable` | Portable. Both Linux files need glibc 2.39 or newer (Ubuntu 24.04, Debian 13, Fedora 40) |
| macOS (Apple silicon) | `orin-<version>-macos-aarch64-setup.dmg` | **The installer. Pick this one on macOS.** Open the disk image and drag **Orin** into `~/Applications`, your per-user Applications folder; no administrator password |
| macOS (Apple silicon) | `orin-<version>-macos-aarch64-portable` | Portable |

Orin checks for a new version once a day and updates itself from **Settings › Updates**, so you only download it once. You can turn the check off there.
Your settings are kept when you update, reinstall, or uninstall.

> [!NOTE]
> Orin isn't yet code-signed for Windows or macOS, so your system may warn you the first time.
> **Windows:** SmartScreen may say it "protected your PC"; choose **More info** › **Run anyway**.
> **Linux:** run the installer with `sh orin-*-setup.sh`; for the portable file, first make it executable with `chmod +x orin-*`.
> **macOS:** after you drag Orin into `~/Applications`, run `xattr -dr com.apple.quarantine ~/Applications/Orin.app` in Terminal before opening it. For the portable file, run `chmod +x orin-*` and `xattr -d com.apple.quarantine orin-*` first.

<details>
<summary><b>Check that a download is genuine</b></summary>

Every file has a `.b3` checksum and a `.minisig` signature next to it. Orin itself refuses any update that isn't signed with one of its release keys. To check a download by hand:

- **It arrived intact:** `b3sum --check <file>.b3` (with [b3sum](https://github.com/BLAKE3-team/BLAKE3)).
- **The release workflow built it from that version's tag:** `gh attestation verify <file> --repo Ran-n/orin --signer-workflow Ran-n/orin/.github/workflows/release.yml --source-ref refs/tags/v<version>`.
- **The release key signed it:** with the `.minisig` file in the same folder, `minisign -Vm <file> -P RWT8DghQIR807kO8U/rCuCOEWjgRBu/o7PjvN3RtSLTvZIER4p45UPvY` (with [minisign](https://jedisct1.github.io/minisign/)). It also prints the version and file name the signature was made for; check they are the ones you downloaded.

Releases are signed with the key above. If that key is ever lost, they are signed with the backup key, `RWQDWSbcmy6LuOjJax65HX9Ga+u6+ow+fuzk3S14apyURauKnl/OrkR6`. <!-- gitleaks:allow: the public minisign backup key, published on purpose so downloads can be checked -->
The `.sig` files are an older format, kept so that Orin 0.3.0 can still update itself.

</details>

---

## Getting started

1. [Download Orin](#download-and-install), or [run it from source](#run-from-source).
2. Install [Node.js](https://nodejs.org/) and sign in to the agents you use, such as Claude Code and Codex. Orin fetches what it needs to talk to them (see [Set up agents](docs/user-guide.md#set-up-agents)).
3. On the Welcome page, choose **Open Folder…** or a recent folder.
4. Start Orin, pick a model, tell it what you want, and answer its permission requests as they appear.
5. Review its changes in the review region, edit a file by hand in the documents beside it if needed, and run commands in the terminal (Ctrl+`).

The [user guide](docs/user-guide.md) covers every region, setting, and keyboard shortcut.

---

## Privacy and your data

- **No account needed, no telemetry.** Orin works on folders on your computer and runs the agents you already use. An Orin account is optional, and nothing is sent to it until you sign in.
- **What goes over the network:** `npx` fetching a missing agent adapter, and a daily update check against GitHub and GitLab, which you can turn off in **Settings › Updates**. Neither sends any personal data. If you sign in to an Orin account, Orin also talks to `api.orin.breren.com`: your sign-ins, one check at start-up, your profile picture and display name, and your synced preferences (theme, text size, layout, Markdown preview, chosen agent and its options, automatic update checks and changed shortcuts; never your projects, paths, files, fonts or window places). **Sync preferences** in the account card turns that last part off on a computer.
- **Your agents are still your agents'.** What an agent sends to its vendor's service is governed by that agent and its vendor, not by Orin.
- **Nothing happens behind your back.** When an agent asks permission to change files or run a command, nothing proceeds until you answer. Which actions ask first is set by each agent's own permission settings.
- **What Orin saves:** its window layout, appearance, open project, recent folders, each agent's chosen model, view choices, and update choices, in a settings file on your computer. It does not store your conversations or credentials.

---

## Questions

<details>
<summary><b>Is it free?</b></summary>

Yes, for people. The [PayBack License (PBL) v2.0](LICENSE) permits free personal and non-commercial use.
Commercial use is subject to its revenue-sharing terms.

</details>

<details>
<summary><b>Do I need an Orin account or API key?</b></summary>

No. Orin runs the agents you have already installed and signed in to, and works fully without an Orin account.
The Accounts menu shows whether each agent is signed in, and **Settings › Accounts** can start an agent's own login for you in the terminal.
An Orin account is optional: create one in **Settings › Accounts** with a username and a password, and Orin stays signed in between runs.
The service keeps only the username, a hash of the password, the recovery code's hash and your signed-in devices; the sign-in itself is kept in your system's credential store.
There is no email: losing both the password and the recovery code loses the account.
Each agent's own vendor terms and data handling still apply.

</details>

<details>
<summary><b>Which coding agents does it support?</b></summary>

Claude Code, Codex, and Gemini CLI, through the [Agent Client Protocol](https://agentclientprotocol.com/) (ACP).
Orin fetches the ACP adapters for Claude Code and Codex with `npx` (Node.js needed); Gemini CLI supports ACP directly.
Each agent's own model list appears in a picker, so you can choose any model your plan includes.

</details>

<details>
<summary><b>Which computers does it run on?</b></summary>

Windows, Linux, and macOS desktops. It has been verified on Windows; the Linux and macOS builds are not yet verified. Web and mobile are out of scope.

</details>

<details>
<summary><b>Does it replace my editor?</b></summary>

Orin includes an editor for the changes you make by hand while reviewing agents' work.
It is not meant to replace a full IDE's language tooling.

</details>

<details>
<summary><b>How do I update it?</b></summary>

When a new version is out, a banner says so. **Update and restart** downloads it, checks it is signed with Orin's release key, and reopens your project in the new version.
If an agent is in the middle of its work, Orin waits and offers **Restart now** instead of cutting it off.
A copy you built from source doesn't update itself: use `git pull` and build again.

</details>

<details>
<summary><b>An agent's button is greyed out. What now?</b></summary>

That agent's command-line tool or Node.js wasn't found. Choose **Set up agents** in the empty conversation: it opens **Settings › Accounts**, where each agent shows whether it is installed and signed in, **Install guide** opens its vendor's instructions, and **Add tool folder…** points Orin at a tool installed somewhere unusual.
More fixes are in [Troubleshooting](docs/user-guide.md#troubleshooting).

</details>

<details>
<summary><b>What does the name mean?</b></summary>

Orin is built from two Galician words: *orixe* (origin) and *intelixencia* (intelligence). Your intention starts the work, and the agents carry it out.
The mascot is a germinating *landra* (acorn): a small beginning that holds a whole oak. More in the [vision](docs/vision.md#name--etymology).

</details>

<details>
<summary><b>How do I report a problem or suggest a feature?</b></summary>

Open an issue on [GitHub](https://github.com/Ran-n/orin/issues), [GitLab](https://gitlab.com/Ran-n/orin/-/issues),
or [Codeberg](https://codeberg.org/ran-n/orin/issues), following [Reporting Bugs](CONTRIBUTING.md#reporting-bugs)
or [Suggesting Features](CONTRIBUTING.md#suggesting-features).

</details>

---

## Run from source

You need [Git](https://git-scm.com/) and [Rust](https://www.rust-lang.org/tools/install) (the repository pins the exact toolchain).
Linux also needs the native libraries listed in the [development guide](docs/development.md#prerequisites).

```sh
git clone https://github.com/Ran-n/orin.git
cd orin
cargo run -p orin --release
```

**Open a project directly:**

```sh
cargo run -p orin --release -- --project PATH
```

**Test it:**

```sh
cargo test --workspace --all-features   # the test suite
cargo coverage                          # the coverage gate (needs cargo-llvm-cov)
```

Mirror URLs, the installer build, and the release steps are in the [development guide](docs/development.md).

---

## Contributing

Bug reports, ideas, and changes are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to report a bug, propose a feature, and send a change, and the commit style to follow.
Contributors are recorded in [CONTRIBUTORS](CONTRIBUTORS), which is also the license's revenue-share record.

---

## Technical details

| Document | What's in it |
| --- | --- |
| [Product vision](docs/vision.md) | The problem, what sets Orin apart, scope, philosophy, and the name |
| [User guide](docs/user-guide.md) | Agent set-up, the workspace, settings, shortcuts, command-line options, your data, and troubleshooting |
| [Development guide](docs/development.md) | Prerequisites, build and run, tests, repository layout, engineering standards, and releases |
| [Design decisions](docs/design-decisions.md) | Why it's built this way, and the decisions still open |
| [Contributing](CONTRIBUTING.md) | Bug reports, feature proposals, changes, and commit style |
| [Changelog](CHANGELOG.md) | What changed in each version |
| [Backlog](TODO.md) | What's planned, in priority order |
| [Contributors](CONTRIBUTORS) | The ownership and revenue-share record |

**Built with** Rust and [GPUI](https://gpui.rs/).

**Credits:** icons from [Lucide](https://lucide.dev/) (ISC license) and agent logos from [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT license); see [assets/icons/LICENSE](assets/icons/LICENSE).
The default colours are the [Gruvbox](https://github.com/morhetz/gruvbox) palette by Pavel Pertsev (MIT license), in its hard-contrast dark variant.

---

## License

[PayBack License (PBL) v2.0](LICENSE): free for personal and non-commercial use; commercial use is subject to the license's revenue-sharing terms.

---

<div align="center">

<a href="https://breren.com"><img src="assets/branding/breren-logo.svg" alt="Breren logo: a hillfort seen from above" width="56" /></a>

Made by **[Breren](https://breren.com)**

</div>
