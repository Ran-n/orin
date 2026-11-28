[//]: # ( ---------------------------------------------------------------------- )
[//]: # (+ Authors: 	Ran# <ran.hash@proton.me> )
[//]: # (+ Created: 	2026/11/11 12:19:34.241299 )
[//]: # (+ Revised: 	2026/11/28 18:22:10.680623 )
[//]: # ( ---------------------------------------------------------------------- )


# User Guide

[README](../README.md) · [Vision](vision.md) · **User guide** · [Development guide](development.md) · [Design decisions](design-decisions.md)

Everything Orin does and how to use it. New here? The [README](../README.md#getting-started) gets you to a first session in five steps.

[Availability](#current-availability) · [Set up agents](#set-up-agents) · [Welcome](#the-welcome-page) · [Workspace](#the-workspace) · [Settings](#settings) · [Using Orin](#using-orin) · [Editing files](#editing-files) · [Shortcuts](#keyboard-shortcuts) · [Command line](#command-line-options) · [Your data](#your-data) · [Troubleshooting](#troubleshooting) · [Help](#help)

## Current Availability

Orin is in early development. Download the installer for your system, or a portable program, from the [latest release](https://github.com/Ran-n/orin/releases/latest)
(see [Download and install](../README.md#download-and-install)) or run it [from source](../README.md#run-from-source).
The portable program is named `orin-<version>-<system>-portable` (`orin-<version>-windows-x86_64-portable.exe` on Windows), so it isn't mistaken for the installer.
The Windows installer adds Orin to the Start menu and Windows Installed apps, with an optional desktop shortcut.
It installs for your user without administrator access. After Orin updates itself, Installed apps shows the new version from the next start. Uninstall removes the program and shortcuts while keeping your settings.
On Linux, `sh orin-<version>-linux-x86_64-setup.sh` installs Orin into `~/.local/bin`, with a menu entry and an icon under `~/.local/share`; `sh orin-<version>-linux-x86_64-setup.sh --uninstall` removes them and keeps your settings. Orin for Linux needs a 64-bit x86 processor and glibc 2.39 or newer (Ubuntu 24.04, Debian 13, Fedora 40, or later).
On macOS, open `orin-<version>-macos-aarch64-setup.dmg` and drag **Orin** into `~/Applications`; to uninstall, drag it from there to the Trash. Your settings stay either way.
Both install without an administrator password, and both let Orin update itself in place.

| Area | Status |
| --- | --- |
| Agents, conversation, and review (Files and the code viewer and editor), with a terminal column or drawer | Available |
| Claude Code, Codex, and Gemini CLI over ACP | Available |
| Windows | Verified |
| Linux and macOS | Release downloads built, not yet verified |
| Release downloads and in-app updates | Available from 0.1.0; updates are signature-checked from 0.3.0 |
| Windows installer | Available from 0.2.0 |
| Linux and macOS installers | Built with each release from 0.4.1; not yet verified on those systems |

## Set Up Agents

Orin talks to agents through the [Agent Client Protocol](https://agentclientprotocol.com/) (ACP).
All you need is [Node.js](https://nodejs.org/) and to be signed in to the agents you use, such as Claude Code and Codex.
Orin fetches each agent's ACP adapter with `npx` the first time you start it (this first start can take a minute),
so every agent you are signed in to is ready from the start. An adapter you installed yourself is used instead.

| Agent | Command Orin runs | Fetched with `npx` when missing |
| --- | --- | --- |
| Claude Code | `claude-agent-acp` | `@agentclientprotocol/claude-agent-acp` (current 0.x release) |
| Codex | `codex-acp` | `@agentclientprotocol/codex-acp` (current 2.x release) |
| Gemini CLI | `gemini --acp` | `@google/gemini-cli` (current 0.x release) |

Orin has no account of its own and never asks for your credentials. The person button in the title bar opens the
**Accounts** menu, which shows each agent's sign-in; **Manage agent accounts…** opens **Settings › Accounts**, where
**Sign in** runs that agent's own login in the terminal. Signing in to Orin itself (for example to sync settings)
is shown in the menu but isn't available yet.

Without Node.js, and without an adapter of your own on your `PATH`, an agent's start button is greyed out. The empty
conversation then says what a greyed-out agent needs and offers **Set up agents**, which opens **Settings › Accounts**.

There, an agent whose CLI is missing shows **Install guide** on its card, which opens the vendor's installation page.
Under **Tool folders**, use **Add tool folder…** if a CLI or Node.js is installed outside the detected locations.
Choose the folder containing `claude`, `codex`, `gemini`, or `npx`; the folder is listed there, remembered across
restarts, and removed with its ×.
VS Code extensions alone are not CLI installations. After changing tool folders, restart an already running
Terminal before using it to sign in; newly launched agents use the new folders immediately.

## The Welcome Page

When no project is open, Orin starts on **Welcome**, like VS Code's start page:

- **Start:** the **Open Folder…** button (Ctrl+Shift+O) picks a project folder with your system's folder browser; **Settings** below it opens Settings.
- **Recent:** the last ten folders you opened, newest first. Click one to open it; × removes it from the list
  (the folder itself is not touched). Hover a folder to see its full path.
- **Get started:** shortcuts to the theme and fonts, the agent accounts, and the layout.

The Orin logo or the box in the middle of the title bar closes the current folder and returns to Welcome.
**Close Folder** in the project menu (the folder's name at the top left) does the same. Orin stops the folder's terminals and agents,
clears the active project, and keeps it in Recent. Save or reload unsaved edits before closing or changing folders.
While an agent is working, Orin asks first: **Stop agents & continue** in the banner leaves the folder. Idle agents and
the terminal never hold it up. A folder that can't be opened leaves the open one, its agents and its terminal as they were.

Once Orin quits, the status bar says *Stopping sessions and saving workspace…* and the window takes no more input until
it closes: no key acts and nothing below the title bar answers a press, since nothing typed or pressed then would be kept
or finished. The title bar still moves, minimises and maximises the window.

## The Workspace

The window has its regions side by side; the conversation takes the width the others leave:

- **Agents** (left): **+ New agent** (Ctrl+N) starts Claude Code, Codex, or Gemini CLI (or opens **Set up agents…**).
  Below it, the sessions are grouped by what they need from you: **Needs you** (asking permission, needing a sign-in,
  or stopped by an error), **Working**, and **Ready**, each group in the order the sessions started. Each row shows the
  task (the first line of what you first asked, or "Claude 1" before that), the agent, a dot in the status colour
  (pulsing while it works, unless Windows' "Show animations" is off), and one line on what it is doing: the
  permission it asks for, its newest step, or how many files it changed for you to review. Click a row (or press
  Ctrl+1 … Ctrl+9 for the rows as listed) to show that session, and its × (on the selected row, or on hover) to close
  it; while its message box holds an unsent message, × is off, so send or clear it first. Ctrl+J goes to the next agent that needs you. While any do, the window title starts with their count, such as
  "(1) Orin — my-project".
- **Conversation** (centre): the selected session, with its status and **Stop** in the header while it works. It
  reads like Claude Code in VS Code: the agent's steps run down a thin timeline, each with a coloured dot, your
  messages are full-width boxes with the time you sent them, and the model, effort, and mode sit inside the message
  box beside **Send** (or a red **Stop** while the agent works).
- **Review** (right): the listings, **Changes** and **Files**. **Changes** lists what the selected agent
  changed (see *Review changes* below). **Files** shows the project's tree. It colours names by Git change and shows
  VS Code's letters: **M** modified, **A** added, **U** untracked, **D** deleted, **R** renamed, and **!** for a merge
  conflict; a folder with changes inside gets a dot. Files and folders Git ignores, such as build output, are shown in
  grey. An open folder with nothing in it says so. With the keyboard in the tree (Tab brings it there), the arrow keys
  move and open or close folders, and Enter opens the marked file or folder.
- **Documents** (beside the review, while a file is open): a tab per file you opened, as VS Code's editor tabs (● while
  a file has unsaved edits, × to close it, "(changes)" when it shows a diff). Opening a file from Files, or from its
  path above a diff in Changes, gives it a tab here, ready to edit. The listing it came from stays where it was: the
  two never take each other's place. The editor's **…** menu contains Save, Undo, Redo, and Reload from disk. Reload
  from disk takes the file's text on disk, and your unsaved edits come back with Ctrl+Z; Ctrl+S,
  Ctrl+Z, and Ctrl+Y also work while editing. A line over 20,000 bytes ends in "…" where drawing stops; the rest is
  still in the file, where editing and Find reach it without showing it. Closing the last tab closes the panel. On a
  window too narrow for everything, the agents step aside for an open document; Ctrl+B brings them back in its place,
  and the documents' title-bar button does the reverse.
- **Terminal**: a 320 px column at the far right, closed until you open it with Ctrl+\` or the **Terminal** item in
  the status bar; opening it puts the keyboard in the shell. Its **…** menu moves it to the bottom as a drawer under
  the conversation, the review and the documents (**Move to the bottom**; drag the drawer's top edge to make it taller) and back
  (**Move to the right**); the same choice is in **Settings › Layout**. A dock you chose before is kept.

The title bar holds the project button (the folder and, in a Git repository, its branch), the box that returns to
Welcome, buttons that show and hide the agents (Ctrl+B), the review (Ctrl+Alt+B) and the documents (greyed out while
no file is open), the Accounts menu, and Settings.
The status bar shows the Git branch and the terminal on the left, and the open file's language on the right.

- **Hide** the agents, the review or the documents with their title-bar buttons or shortcuts; the conversation takes
  their width. A lit button means the region is shown.
- **Wide review:** the ⤢ button (Ctrl+Shift+Enter) gives the conversation's width to the documents, or to the review
  while no document is shown; press it again to bring the conversation back. A review you hid stays hidden.
- **Resize** a region by dragging the divider next to it. Between the review and the documents, the divider moves width
  from one to the other. On a small window the review shrinks first, then the documents, then the agents, never below
  their minimum widths.
- **Move** a region by dragging the grip at the left of its header, or with **Move left** and **Move right** in its
  **…** menu; the others make room as you go.
- **Reset** the order, widths, hidden regions, and the drawer under **Settings › Layout**.
- Orin remembers all of it: the order, every width, what is hidden, wide review, the drawer and its height, the
  open review tab, and the open documents. A file comes back at the line it was scrolled to when you return to its tab
  or restart Orin, and so does the Files tree; the newest 200 files are kept until you open another folder. Hover any icon button to see what it does.

## Choosing a Layout

**Settings › Layout** shows a card for each layout; click one to switch at once. Each layout keeps its own sizes,
order and options, so switching away and back puts everything where you left it.

- **Supervisor** (the default): agents, conversation, review and documents side by side, as described above.
- **Workbench**, arranged like VS Code without its icon bar: the sidebar view, the editor, an agents column and a
  terminal column.
  - The **sidebar** shows **Explorer** (the file tree, Ctrl+Shift+E), **Source Control** (every changed file, as
    Staged and Changes; click one to see its diff, Ctrl+Shift+G), or **Agents** (the agents grouped by what they
    need, Ctrl+Shift+A). Its **…** menu lists the three views too. Ctrl+B hides and shows the sidebar.
  - The **editor** has a tab per open file, with the path as a breadcrumb under the tabs and the Markdown preview
    button at its right. A diff tab reads "*file* (changes)". **Split right** (Ctrl+\\) and **Split down**, in the
    editor's **…** menu, move the open tab into a second group; files then open in the group you last clicked.
    Right-click a tab for **Split right**, **Split down** and **Close** (the splits are greyed while two groups are
    open). Closing a group's last tab closes the group.
  - On a window too narrow for the sidebar, asking for a view (Ctrl+Shift+E, G or A, or the **…** menu) shows it
    and sets the agents column aside for the moment; Ctrl+B hides the view and brings the agents back.
  - **Agents appear as** a column (one tab per agent, then its conversation and message box) or as **tabs in the
    editor** beside your files. Starting or selecting an agent opens its tab; closing the tab leaves the agent
    running.
  - **Terminal docks** as a column (the default) or at the bottom, under the editor and agents.
  - The conversation looks the same as in Supervisor: tool calls fold into one line per run, reasoning into
    "Thought for *N*s".
  - On a small window the terminal column steps aside first, then the sidebar view, then the agents narrow; they
    come back as the window grows. Opening the terminal (Ctrl+\`) shows it all the same, and the sidebar view steps
    aside instead until you ask for it.
- **Mission control**, for many agents at once: an **All agents** tab, a tab for each agent you open, and **+ New
  agent** at the right.
  - **All agents** shows one tile per agent, those that need you first (with an orange border), then those working,
    then those ready. A tile shows the agent's task and state, its last four steps (✓ done, ● running, – stopped
    before it finished, or the start of a reply) and, at the bottom, the provider, how many files it changed and how
    long its turn has run.
  - A tile asking permission shows the question, the first line of what it would run or change, **+2 more** when
    two lines follow (point at it to read them) and the agent's choices: answer there, as in the conversation.
  - Click a tile to open the agent in its own tab: its conversation with the review beside it, as in Supervisor.
    Ctrl+1 … Ctrl+9 open the agents as listed; **Ctrl+Shift+A** goes back to All agents. Closing a tab leaves the
    agent running.
  - Ctrl+Shift+E (Files) or Ctrl+Shift+G (Changes) in All agents opens the review beside the grid. All agents and the
    agent tabs each keep their own review width and tab.
  - The grid has one column per 320 px of width, up to four. The terminal drawer spans the whole window.
- **Reorder** any layout's regions by dragging a header or with **Move left** / **Move right** in its **…** menu.
- **Reset the layout** puts the chosen layout's order, widths and options back, and the terminal's height, which every layout shares; the other layouts keep their regions, and
  open files stay open.

Shortcuts follow the layout: Ctrl+B shows or hides the agents in Supervisor and the sidebar view in Workbench;
Ctrl+Shift+G and Ctrl+Shift+E show Changes and Files in Supervisor, and Source Control and the Explorer in Workbench.
Ctrl+Alt+B and Ctrl+Shift+Enter belong to the review and do nothing in Workbench. Mission control has no agents list,
so Ctrl+B does nothing there.

## Settings

The gear button in the title bar (Ctrl+,) opens **Settings** in place of the regions; × or Escape closes it, and without a
folder open goes back to Welcome.
Every choice applies at once and is remembered. Tab and Shift+Tab go through its controls, and the page
scrolls to keep the one you are on in view.

- **Appearance**
  - **Theme:** Gruvbox Dark (the default), Gruvbox Light, Orin Dark, or Orin Light. Each card previews its colours.
  - **Interface font** and **Code font:** pick any installed font, or the system default. A sample line shows the choice.
    The code font is used by the editor, the terminal, diffs, and code blocks.
  - **Text size:** 10 to 20 pixels (default 13). Code, rows, buttons, and spacing grow with it.
    Ctrl+- and Ctrl+= change it from anywhere, and Ctrl+0 resets it.
- **Accounts** (also from **Manage agent accounts…** in the Accounts menu): each agent's sign-in, as its own CLI reports it: signed in (with the account it names), not signed in,
  or not installed. **Sign in** closes Settings and runs the agent's login in the terminal (`claude auth login`,
  `codex login`, or `gemini`), where you answer its prompts. While the terminal runs a program, Orin doesn't type into it and
  says the command to run there once it ends. **Check again** asks every agent once more.
  Signing in needs an open project, because the terminal starts in the project folder.
  An agent that isn't installed shows **Install guide** instead, and **Tool folders** lists the extra folders Orin
  searches for agent tools (see [Set Up Agents](#set-up-agents)).
- **Layout:** where the terminal docks (**At the bottom** or **As a column**), and **Reset the layout**.
- **Keyboard:** every shortcut by what it does; see [Changing shortcuts](#changing-shortcuts).
- **About:** what Orin is, the version and build you run, who makes it (Breren), its license (PayBack License (PBL) v2.0), links to the source,
  releases, changelog and issue tracker, and **Open log folder** (see [Troubleshooting](#troubleshooting)).
- **Updates:** the version you run and the result of the last check. Orin checks for a new release about a day after the last check
  (and at least a minute after it starts); **Check for updates automatically** turns that off, and **Check now** checks at once.
  When a newer version has a build for your system, a banner says so: **Skip this version** stays quiet until a newer one
  appears (**Stop skipping** in Settings › Updates offers it again), and × hides the banner until Orin starts again
  or a different version is offered. **Update and restart** downloads the new version (**Cancel** stops it), checks that
  it is signed with Orin's release key and matches its published BLAKE3 checksum, and reopens your project in it (unsaved edits are asked about first, as on
  every quit). While an agent is working, Orin doesn't cut it off: the banner offers **Restart now** instead. If Orin
  can't replace itself (for example in a protected folder), download it from the release page.
  A copy you built from source doesn't check: update it with `git pull` and a new build.

## Using Orin

1. **Open a project.** Choose **Open Folder…** on Welcome, a folder under **Recent**, or the project button at the top
   left of the title bar, which lists the recent folders, **Open Folder…** (Ctrl+Shift+O), and **Close Folder**. Orin
   reopens it next time. To switch folders, first save or reload an edited file; until then those entries are
   disabled and their tooltip says why. A working agent holds the switch until you choose **Stop agents & continue**.
2. **Browse files** in **Files**. Click a folder to expand it and a file to open it in a tab of the documents panel.
   Each file shows an icon for its kind: README, licence, changelog, Git and lock files have their own, and other files
   are marked as code, script, document, config, data, image or archive. Folders such as src, tests, docs and build
   output have their own icons too; outside Git, build output is dimmed. Only Git's own `.git` folder is hidden.
   The list refreshes when files change on disk; the refresh button (Ctrl+Shift+R) forces it.
3. **Start an agent** with its button in the empty conversation (**Claude Code**, **Codex**, or **Gemini CLI**), or
   with **+ New agent** at the top of the agents region.
   You can run up to eight sessions at once; each gets a row with its task, its status as a coloured dot, and what it
   is doing, and the ones that need you are listed first.
   **Choose the model** (and, where the agent offers them, the reasoning effort and mode) from the buttons inside
   the message box, at its bottom left.
   The list is the agent's own, so it follows what your plan includes. Orin remembers your choice for each agent once the
   agent accepts it, and new sessions of that agent start with it; a choice the agent refuses is reported and not kept.
4. **Give it an intention** in the message box, which wraps long lines and grows as you type. Enter sends;
   Shift+Enter adds a new line. Home and End move within the row the caret is on, and a long draft scrolls to keep
   the caret in view.
   While the agent works, you can draft your next message: the box keeps it until the agent is ready, and you send it
   then. The box shows what the agent is doing, and a red **Stop** takes the place of Send to end the current turn.
   The conversation reads in the order things happened, on a timeline: your messages, with the time you sent them;
   the agent's replies (Markdown is shown formatted, with coloured code blocks; links to web pages open in your
   browser and links to project files, with or without a line number, open in the documents; one to a file outside
   the project says it can't be opened); its reasoning, folded to "Thought for *N*s" ("Thinking…"
   while it still is; click to read it); and its tool calls, folded to one line per run between two messages, such
   as "Read 3 files, ran 2 commands". The run's dot is amber while a call runs, red if one failed (the line ends
   with "· *N* failed"), grey if the turn ended before a call finished, and green when all are done; while a call runs,
   the line ends with what it is doing. Click the line to list the calls, one line each with the tool in bold, and
   click a call to see what it ran (**IN**) and what came back (**OUT**, the first six lines; click to see the rest).
   Orin keeps up to 16 KiB of a call's output and marks where it shortened it. A run with a call waiting for your
   permission is shown open. These lines, the rows of the agents region and the tiles of Mission control also open
   from the keyboard, with Enter or Space. When the agent shares a plan, it is pinned above the message box as a
   checklist that follows the agent's progress. If you sign in again during a session, a note in the conversation says
   that the agent started afresh and doesn't remember what came before.
5. **Answer permission requests.** When an agent asks to change files or run a command, the request is pinned above the
   message box with the command and the files it names, and the agent's own choices (such as *Allow once* or *Reject*)
   plus **Decline**. The first way to allow it is highlighted. The agent waits for your answer.
   Which actions ask first is set by each agent's own permission settings.
6. **Review changes.** The review's **Changes** tab (Ctrl+Shift+G) lists the files the selected agent changed, with a
   count on the tab. Until you pick another tab yourself, the review shows Changes whenever the selected agent has
   changed files. Each file shows its Git letter and how many lines were added and removed since the last commit;
   below the list is the selected file's diff against the last commit, staged and unstaged edits together, with the
   old and new line numbers in two gutters as in VS Code's inline diff. A file that
   matches the last commit again stays listed with "no changes left", and a deleted file shows every line removed.
   A binary file says "binary", as Git decides it, whatever the text's encoding. New files are counted until 64 MiB of
   them has been read, so a refresh stays quick; the rest, and any that can't be read, say "not counted".
   Selecting another agent shows its own files; Orin remembers which file you were looking at for each agent until it
   closes. The buttons under a reply, one per changed file, select that file in Changes. With the keyboard in
   the list (Tab brings it there), Up, Down, Home and End move and Enter shows the marked file's diff; Ctrl+Enter opens
   the marked file to edit it. Double-click a file or click **Open file** above the diff to edit it in its tab, where
   **File**, **Unstaged**, and **Staged** show the file or its Git changes. Tab also reaches the diff, where Up, Down,
   Page Up, Page Down, Home and End scroll it.
   Outside a Git repository, Changes shows each file as it is now, without letters or counts. If Git's status can't be
   read, Changes says so instead, and Refresh the project tries again. Ctrl+Shift+E goes back to **Files**.
   Reading a project never runs a program its own Git config names: a content filter set up in the repository itself
   (not in your own Git config, as Git LFS is) is left out of the diff, and a submodule is listed only when it is at
   another commit.
7. **Edit by hand** in the file's tab in the documents panel. Its × closes the file (save or reload first if you have unsaved edits);
   undo, redo, reload, and save are in the tab strip's **…** menu.
   Code is coloured by language, as in VS Code, using the same TextMate-style grammars (Rust, Python, JavaScript,
   TypeScript, JSON, HTML, CSS, Markdown, shell, C, C++, Go, Java, and many more). The status bar shows the file's language.
   If the file changes on disk while you have unsaved edits, Orin keeps your edits and warns you instead of overwriting either version.
   For a Markdown file, the eye button (Ctrl+Shift+V) shows it rendered the way VS Code's built-in Markdown preview does
   (its type sizes, spacing, rules, quote bars, tables, and coloured code blocks), and follows your unsaved edits; the pencil button switches back to the source. Links to web pages open in your browser and
   links to project files open in the documents. Tab and Shift+Tab go through the links on screen, here and in agents' replies,
   and Enter or Space opens the one that is ringed. Raw HTML in the file isn't shown in the preview. Orin remembers which view you used.
8. **Run commands** in the terminal: your system shell starts in the project folder as soon as the project opens, and
   its output is waiting when you open the drawer. The stop button ends it and the play button starts a new one.
   Ctrl+Shift+C copies the screen and Ctrl+Shift+V pastes (Cmd+C and Cmd+V on macOS); each pasted line break counts as
   Enter, unless the program in the shell asks for pasted text as one piece. Shift+Page Up / Page Down scroll the
   history, and typing returns to the newest output. Ctrl and Alt reach the shell with the arrows and the other keys, so
   Ctrl+← or Alt+B move by word where your shell does that; on macOS, Option types its own characters instead.

## Editing Files

A document edits the way VS Code does by default. On macOS, Cmd takes Ctrl's place and Option takes Alt's.

- **Moving:** Ctrl+← / Ctrl+→ jump by word (letters, digits and `_` form a word; a run of punctuation is one), and
  Ctrl+Backspace / Ctrl+Delete delete to the word's start / end. Home goes to the first non-blank character, and a
  second Home to the start of the line. Ctrl+Home / Ctrl+End go to the start / end of the file, and Page Up / Page Down
  move by a screen. Hold Shift with any of them to select.
- **Mouse:** double-click selects a word, triple-click the line, and Shift+click extends the selection.
- **Indentation:** Enter keeps the line's indentation, one level more after `{`, `(`, `[` or `:`. Tab with several
  lines selected indents them all; Shift+Tab outdents. A level is four spaces, or a tab in a file indented with tabs.
- **Lines:** Alt+↑ / Alt+↓ move the current or selected lines; Shift+Alt+↑ / ↓ copy them. Ctrl+Shift+K deletes them,
  and Ctrl+L selects the line (press again for the next). With nothing selected, Ctrl+C and Ctrl+X copy and cut the
  whole line.
- **Comments:** Ctrl+/ comments or uncomments the lines with the language's token (`//`, `#`, `--`, or `<!-- -->`
  around the line in Markdown and HTML).
- **Brackets and quotes:** typing `(`, `[`, `{`, `"`, `'` or `` ` `` adds the closing one (not before a word); typing
  the closing one steps over it; Backspace between an empty pair deletes both. With text selected, it is wrapped.
- **Find:** Ctrl+F opens the find bar above the text (a selected word fills it). Matches are highlighted and the bar
  says "3 of 12". Enter or F3 goes to the next, Shift+Enter or Shift+F3 to the previous; **Aa** matches case. Esc closes
  the bar and leaves the match selected. Ctrl+H adds a replace field with **Replace** and **Replace all**. Orin
  remembers the last search and the case setting.
- **Go to line:** Ctrl+G asks for a line number; Enter moves there. Text that is no number keeps the bar open with a note.
- **Unsaved edits:** a tab with unsaved edits shows ● in place of its ×; hover it to see the ×.
- **Sign-out, shutdown, or restart:** on Windows, unsaved edits hold these back as they hold a quit: Windows lists Orin
  as preventing it, and Orin's banner offers **Discard & close**. If the session ends anyway, the edits are kept first;
  on macOS, which ends Orin without asking, that is so for Quit in the Dock and for logging out, and on Linux for
  logging out. Each editor group's text is copied as it is to a new file in the `recovery` folder beside the settings file, named by the
  time it was kept and the file's path; the project file is not changed. A text edited past 1 MiB, the most a file
  opens with, is not copied, and only the log says so: save such a file before the session ends. Orin logs the path. Orin does not reopen
  these copies yet: copy the text back into the file by hand.
- **The recovery notice:** at start, when copies are new, a banner says "Unsaved text from your last session was
  kept." **Show folder** opens the folder; **Dismiss** hides the banner until the next copy is kept. Dismissing also
  deletes old copies: only the newest 10 are kept, and any older than 30 days are deleted. Nothing is deleted before
  the banner has been dismissed.
- The caret's line has a faint background, and the bracket matching the one at the caret is boxed.

Every command is one step for Ctrl+Z. The agent message box gets the moves, the mouse and word deletion, but not the
file commands.

## Keyboard Shortcuts

| Action | Windows and Linux | macOS |
| --- | --- | --- |
| Open project | Ctrl+Shift+O | Cmd+Shift+O |
| Refresh project | Ctrl+Shift+R | Ctrl+Shift+R |
| Open or close the terminal | Ctrl+\` | Ctrl+\` |
| Show or hide the agents | Ctrl+B | Cmd+B |
| Start an agent (+ New agent) | Ctrl+N | Cmd+N |
| Show the 1st … 9th agent as listed | Ctrl+1 … Ctrl+9 | Cmd+1 … Cmd+9 |
| Go to the next agent that needs you | Ctrl+J | Cmd+J |
| Show all agents (Supervisor: the list; Workbench: the Agents view; Mission control: All agents) | Ctrl+Shift+A | Cmd+Shift+A |
| Show or hide the review (Supervisor, Mission control) | Ctrl+Alt+B | Cmd+Alt+B |
| Widen the review over the conversation | Ctrl+Shift+Enter | Cmd+Shift+Enter |
| Show what the selected agent changed (Workbench: Source Control) | Ctrl+Shift+G | Cmd+Shift+G |
| Show the project's files (Workbench: Explorer) | Ctrl+Shift+E | Cmd+Shift+E |
| Show the next / previous tab of the editor group in use (from the editor or the tabs, the keyboard goes along) | Ctrl+Page Down / Ctrl+Page Up | Option+Cmd+→ / Option+Cmd+← |
| Close the tab (not while the terminal or an agent's message box has the keyboard) | Ctrl+W | Cmd+W |
| Split the editor right (Workbench) | Ctrl+\\ | Cmd+\\ |
| Larger text | Ctrl+= | Cmd+= |
| Smaller text | Ctrl+- | Cmd+- |
| Default text size | Ctrl+0 | Cmd+0 |
| Preview Markdown or edit its source | Ctrl+Shift+V | Cmd+Shift+V |
| Find / replace in a file | Ctrl+F / Ctrl+H | Cmd+F / Cmd+H |
| Go to line | Ctrl+G | Cmd+G |
| Choose in an open menu | Up / Down, then Enter | Up / Down, then Enter |
| Toggle line comment | Ctrl+/ | Cmd+/ |
| Move / copy lines | Alt+↑↓ / Shift+Alt+↑↓ | Option+↑↓ / Shift+Option+↑↓ |
| Delete lines | Ctrl+Shift+K | Cmd+Shift+K |
| Select line | Ctrl+L | Cmd+L |
| Open Settings | Ctrl+, | Cmd+, |
| Close Settings or a menu | Escape | Escape |
| Go to the next / previous control (outside a file and the terminal) | Tab / Shift+Tab | Tab / Shift+Tab |
| Press the control with the ring | Enter or Space | Enter or Space |
| Move in the Files tree / open or close a folder / open (while it has the keyboard) | ↑ ↓ Home End / ← → / Enter | ↑ ↓ Home End / ← → / Enter |
| Quit | Ctrl+Shift+Q | Cmd+Q |

These are the keys Orin starts with. Tooltips and menus show the keys in force, including the ones you changed.

### Changing Shortcuts

**Settings › Keyboard** lists every shortcut that isn't part of editing text, grouped as Agents, Layout, Review,
Editor, Terminal, Text size and Window; the search box above filters by name or key.

- **Change one:** click its keys, then press the new ones. A key needs Ctrl, Alt or Cmd (or is a function key such as
  F5), since a plain letter, digit or Shift+letter would type into the composer; Esc stops recording. A key that edits
  text, such as Ctrl+C or Ctrl+Z, is refused: it would stop working wherever you type.
- **No key:** click its keys and press Backspace (or Delete); the row reads "No key" and the action runs only from
  its button or menu.
- **A key that is taken:** both rows say so in yellow. **Use here** gives the key to the new action and leaves the
  other without it ("No key"); **Cancel** keeps both as they were. **Reset** asks the same way when another action has
  taken a default key, and two actions that share a key in a hand-edited file say so on both rows.
- **Reset** beside a changed shortcut puts its keys back (both of them for Larger text); **Reset all shortcuts** at the
  bottom puts every one back after asking "Reset all?" in place.

The change applies at once and is remembered. Text editing keys (caret movement, selection, copy, paste, undo, find)
follow the platform and can't be changed. On macOS the stored keys are kept as written, so a keymap copied from
Windows keeps its Ctrl keys.

## Command-Line Options

| Option | Effect |
| --- | --- |
| `--project PATH` | Open this project folder |
| `--settings FILE` | Use this settings file instead of the default one |
| `--help` | Show the options |
| `--version` | Show the version |

## Your Data

- Orin reads and writes only inside the project folder you open, plus its own files: the settings file and the
  `recovery` folder beside it, its log (`orin.log`, see [Troubleshooting](#troubleshooting)), and the downloads of an
  update, in an `updates` folder of your per-user cache folder (on Windows, `%LOCALAPPDATA%\Breren\Orin\cache\updates`).
- The settings file holds the window size and position and whether it is maximized, the region order, widths, and hidden regions, wide review, the terminal drawer and its height, the open review tab, the theme, fonts, and text size, the open page (Welcome or Settings), the open project, the recent folders,
  each agent's chosen model, effort, and mode, the open tabs and selected files, expanded folders, view choices, the
  last find query, the Keyboard search, the shortcuts you changed, the added tool folders, and the update
  choices (automatic checks on or off, the time of the last check, and a skipped version).
  It is stored in your system's per-user configuration folder (on Windows, `%APPDATA%\Breren\Orin\config\workspace.json`;
  on Linux, `~/.config/orin/workspace.json`; on macOS, `~/Library/Application Support/com.Breren.Orin/workspace.json`).
  Uninstalling keeps this folder.
  If it is damaged, Orin starts with defaults, leaves the file untouched, and doesn't overwrite it. After you repair
  it, **Retry saving** reads it again and keeps its settings, with the window and project you have open laid over them.
- Unsaved text kept when the session ended (see [Editing Files](#editing-files)) goes to the `recovery`
  folder beside the settings file: the full text of each editor group, up to 1 MiB each. Dismissing the recovery notice deletes all but
  the newest 10 copies and any older than 30 days; until then they are all kept.
- Conversations and credentials are not stored by Orin. Each agent keeps its own history and sign-in.
  The Accounts page runs `claude auth status --json` and `codex login status`, and for Gemini CLI only checks whether
  `~/.gemini/oauth_creds.json` or an API key variable exists; Orin never reads or keeps what they contain.
- Orin sends no telemetry. Its network use is `npx` fetching a missing adapter, and a daily update check against
  GitHub and GitLab, which you can turn off in **Settings › Updates**. Neither sends any personal
  data: the update check sends only the request and `User-Agent: Orin/<version>`. What an agent sends to its vendor is
  governed by that agent and its vendor.
- Update checks and downloads go through the proxy named in `ALL_PROXY`, `HTTPS_PROXY` or `HTTP_PROXY` (or their lowercase
  forms), except to hosts in `NO_PROXY`. With `socks5h://` and `socks4a://` (and an HTTP proxy) the proxy looks the server's name up; `socks5://`
  and `socks4://` look it up on your computer first, as those schemes always do. For Tor, use `socks5h://`. A variable Orin can't read is
  skipped for the next one in that order that it can; when none can be read, the check stops and says so, and Orin
  never connects without the proxy. So check the spelling of the one you mean, such as `socks5h://127.0.0.1:9050`.
- Update downloads wait in the cache folder (on Windows, `%LOCALAPPDATA%\Breren\Orin\cache\updates`) only until they
  are installed; a download that fails, isn't signed with Orin's release key, doesn't match its checksum, or is interrupted is deleted.

## Troubleshooting

| What you see | What to do |
| --- | --- |
| Windows says it "protected your PC", or macOS won't open Orin | Orin isn't code-signed for Windows or macOS yet. Follow the note under [Download and install](../README.md#download-and-install). |
| An agent's start button is greyed out | Its command-line tool or Node.js wasn't found. Choose **Set up agents**, then use **Install guide** on its card or **Add tool folder…** (see [Set Up Agents](#set-up-agents)). A VS Code extension alone isn't a CLI installation. |
| An agent's first start takes a long time | Orin is fetching its adapter with `npx`, which can take a minute the first time. |
| An agent shows as not signed in | **Settings › Accounts** › **Sign in** runs its own login in Terminal (open a project first), then **Check again**. |
| **Sign in** can't find the tool after you added a tool folder | Stop and start the Terminal: a terminal that was already running still has the old folders. |
| The **Open** buttons are disabled | Save or reload the file you edited, and stop the running agents and terminal. The buttons' tooltip says what is still in the way. |
| A warning says the file changed outside the editor | Orin kept your unsaved edits. Reload to see the version on disk before you save. |
| Orin says it couldn't replace itself when updating | It is in a folder it can't write to. Download the new version from the release page, or move Orin to a folder you can write to. |
| Orin says this copy "was already updated or moved" | Another Orin window updated it while this one stayed open. Close this window and start Orin again. |
| No update is ever offered | A copy built from source doesn't check; update it with `git pull` and a new build. Otherwise look at the status line under **Settings › Updates** and press **Check now**. |
| Settings aren't remembered | The settings file may be damaged: Orin then starts with defaults and leaves the file alone. Repair it (see [Your Data](#your-data)), then choose **Retry saving** in the status bar. |

For a bug report, Orin's log helps. Orin always keeps one: `orin.log` in its data folder (on Windows
`%LOCALAPPDATA%\Breren\Orin\data\orin.log`). **Settings › About › Open log folder** shows it in your file manager.
It records what Orin does, why it quit, and any crash, never what you type or what agents say. When it reaches 5 MiB
it becomes `orin.log.1` (replacing the older one), so at most about 10 MiB is kept (while another program holds the log open it can't be moved, so it grows on and says so in itself). Set
`ORIN_LOG=orin=debug` before starting Orin for more detail. Check it for anything private before attaching it.

## Help

Report problems through [Reporting Bugs](../CONTRIBUTING.md#reporting-bugs) and send proposals through
[Suggesting Features](../CONTRIBUTING.md#suggesting-features).
