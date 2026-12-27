<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:34.241299
+ Revised: 	2026/12/27 03:54:33.637439
-->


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
| Orin, one agent whose model picker spans Claude Code, Codex, and Gemini CLI over ACP | Available |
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

Orin never asks for your agents' credentials. The Accounts button in the title bar (the person icon while signed out,
your account's picture or letter while signed in; its tooltip names you) opens the **Accounts** menu: at the top the
optional Orin account (**Sign in to Orin…** while signed out, with "Sign in to keep your preferences on every computer"; your picture, your display name over `@username`,
**Manage account…** and **Sign out** while signed in), then each agent's sign-in; **Manage agent accounts…** opens **Settings › Accounts**,
where **Sign in** runs that agent's own login in the terminal. Orin works fully without an Orin account.

You start one agent, **Orin**; the CLIs above are the *engines* it runs on. Orin's model picker lists the models of
every engine you are signed in to, so you choose a model, not a CLI. At launch, Orin quietly starts each signed-in
engine it has no model list for yet, reads its models and ends it again; the lists are kept in `model-cache.json`
beside the settings file and refreshed whenever a session reports its models.

Without Node.js, and without an adapter of your own on your `PATH`, no engine can run Orin and its start button is
greyed out. The empty conversation then says what Orin needs and offers **Set up agents**, which opens
**Settings › Accounts**. For about a second after launch the button is also greyed, with "Checking which agents are
signed in", so Orin starts on an engine you are signed in to rather than on one it hasn't checked yet.

There, under **Agent accounts**, an agent whose CLI is missing shows **Install guide** on its row, which opens the
vendor's installation page.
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

The Orin logo or the box in the middle of the title bar closes the current folder and returns to Welcome, or shows the
next open project when there are [several](#several-projects-at-once).
**Close Folder** in the project menu (the folder's name at the top left) does the same. Orin stops the folder's terminal and agents
and keeps it in Recent. Save or reload unsaved edits before closing or changing folders.
While an agent of the folder is working, Orin asks before closing it: **Stop agents & continue** in the banner closes the
folder. Idle agents and the terminal never hold it up. A folder that can't be opened leaves the open one, its agents and its terminal as they were.

Once Orin quits, the status bar says *Stopping sessions and saving workspace…* and the window takes no more input until
it closes: no key acts and nothing below the title bar answers a press, since nothing typed or pressed then would be kept
or finished. The title bar still moves, minimises and maximises the window.

## Several Projects at Once

Opening another folder keeps the one you had: its agents and its terminal go on running, and you come back to them as
they were.

- With two projects or more open, **Projects** at the top of the agents region lists them in the order you opened them.
  Each row says what that project's agents are doing ("Needs you", "2 working", "Ready", "No agents") with a dot of the
  same colour, and a second dot marks news you haven't seen. Click a row to show that project; its × closes it.
- Workbench's agents column and Mission control show the projects as tabs along the top instead, above the sessions' own. The project menu also
  lists the others, under **Open projects**.
- Each project keeps its own open files, expanded folders, scroll places and selected session. Its files are read again
  when you come back, so they show what its agents changed meanwhile.
- An agent of a project you aren't looking at does all it would otherwise: it takes its queued messages and waits for your
  answer when it needs one. Ctrl+J goes on to the next project with an agent that needs you, and the count in the window
  title covers every project.
- Closing a project stops its agents and its terminal; if one of its agents is working, Orin asks first.
- After a restart every project is listed, but only the one you last had in front starts its agents. The others say
  "Not started" and bring their sessions back when you click them.
- Up to 24 projects can be open, each with up to eight sessions. Unsaved edits have to be saved or reloaded before you
  show another project.

## The Workspace

The window has its regions side by side; the conversation takes the width the others leave:

- **Agents** (left): **+ New agent** offers **Orin**, **New chat** (see [Chats](#chats)) and **Set up agents…**;
  Ctrl+N starts Orin directly, or opens the menu to say why it can't start.
  Below it, the sessions are grouped by what they need from you: **Needs you** (asking permission, needing a sign-in,
  or stopped by an error), **Working**, and **Ready**, each group in the order the sessions started. Each row shows the
  session's name: the one you gave it, else the title the agent gave it, else the task (the first line of what you
  first asked), or before that "Orin 1", with the model at the right ("Opus 4.5");
  when the row is narrow the model gives way first, then the task, each ending with "…" where it is cut. A dot in
  the status colour
  (pulsing while it works, unless Windows' "Show animations" is off), and one line on what it is doing: the
  permission it asks for, its newest step, or how many files it changed for you to review. Click a row (or press
  Ctrl+1 … Ctrl+9 for the rows as listed) to show that session, and its × (on the selected row, or on hover) to close
  it; while its message box holds an unsent message, × is off, so send or clear it first. Right-click a row (or the
  session's tab in Workbench or Mission control) for **Rename**, **Mark as unread** and **Close**. A session with news
  you haven't seen (its turn ended, or it started asking, while another session was shown) is **unread**: its row
  shows the title in bold with a small accent-coloured dot at the right, its tab a dot before the title and its
  Mission control tile a dot in the corner, until you show it. **Mark as unread** flags one to come back to; it
  stays unread until you show another session and come back to it. Rename turns the name into a field in
  place, holding the current name selected; Enter keeps the new name (up to 60 characters), Esc or a click elsewhere
  keeps the old one, and an empty name goes back to the automatic one. The name stays with the session when it is
  reopened. **Ctrl+Shift+T**
  (Cmd+Shift+T on macOS) reopens the session closed last, as a new row with its title: the agent replays its
  conversation, shown without times, or, for an agent that can only go on with it, the conversation starts with
  "Continued from an earlier session; its messages aren't shown here". Orin remembers the last 20 sessions closed in
  each open project while it runs (closing the project forgets them), for agents that can open an earlier
  session; at eight sessions it says to close one first. If the agent no longer has the session, the row says
  "Couldn't reopen this session" and why. The **history** button beside + New agent (a clock, "Past sessions";
  also in the Workbench agents column and Mission control's tab strip) lists this project's past sessions, newest
  first, with each one's title, engine and when it was last used ("2 h ago", "Yesterday", "24 Nov"); type to filter
  them by title. A click reopens one the same way (or selects it when it is open), and the × on a row removes it from
  the history only; the agent keeps its copy. Up to 100 are kept per project; sessions not used for 14 days (see
  **Settings › Agents**) leave the list, and one the agent no longer has leaves it when it fails to reopen.
  **Sessions come back with the project**: when Orin quits (an update's restart included) or you close
  the folder, the sessions open in it are remembered, in their order, with the one shown; opening the project again
  reopens them one after another (their rows say "Reopening…" meanwhile) and shows the same one. A session that was
  working or waiting for your answer when Orin closed is asked "Continue where you left off; Orin was restarted in
  the middle of your last step." once it is back, or, with **Settings › Agents › Continue interrupted work after a
  restart** off, says "Orin restarted during this step. Send a message to go on". A permission request open at
  closing can't be answered afterwards: the agent's turn ended with it. Only sessions you spoke to, of agents that
  can open an earlier session, come back.
  Ctrl+J goes to the next agent that needs you, in another open project once none further down does. While any do, the window title starts with their count, such as
  "(1) Orin — my-project". Open chats are listed last, under **Chats**; clicking one brings its window to the front.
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
  - **Language:** English or Galician. Press the button with the flag and pick one from the list; Escape or a press
    outside closes it. Everything Orin says changes at once, in every window. Until you pick one, Orin uses your
    system's language, or English when it doesn't have it. What agents and other programs write stays as they wrote it.
    The choice stays on this computer and doesn't sync with an Orin account.
  - **Theme:** Gruvbox Dark Hard (the default), Gruvbox Light, Orin Dark, or Orin Light. Each card previews its colours.
  - **Interface font** and **Code font:** pick any installed font, or the system default. A sample line shows the choice.
    The code font is used by the editor, the terminal, diffs, and code blocks.
  - **Text size:** 10 to 20 pixels (default 13). Code, rows, buttons, and spacing grow with it.
    Ctrl+- and Ctrl+= change it from anywhere, and Ctrl+0 resets it.
- **Accounts** (also from **Manage agent accounts…** in the Accounts menu) has three sections: **Orin account**,
  **Agent accounts** and **Tool folders**, each with a sentence under its name.
  - **Orin account** is one card, edited in place. Signed out, it is one row: "Not signed in" with **Sign in** and
    **Create account** at its right. Either opens the form, with the two as a switch at its top and **Not now**
    (which closes the form again) at the right: enter a username (3 to 32 of `a-z 0-9 _ -`, starting with a letter)
    and a password (10 to 128 characters; the eye shows it), and press the button under them, which stays dimmed
    until both meet those rules; while creating an account, what is missing is said under each field.
    **Forgot password?**, beside the button, asks for your recovery code and a new password instead. After creating
    an account or recovering it, Orin shows a new recovery code with **Copy**: keep it somewhere safe, then press
    **I saved it**.
  - Signed in, the card has one row per task, split by thin lines:
    1. **Profile:** your picture (without one, the first letter of your name on a colour your username picks, the
       same on every computer); beside it your **Display name** (up to 40 characters; **Enter** or leaving the field
       saves it, **Esc** puts the saved one back, an empty one shows your username again), your `@username`, and
       **Choose picture…** and **Remove picture**; **Sign out** at the right end. **Choose picture…** takes a PNG,
       JPEG or WebP of up to 20 MiB and 8,192 pixels a side, and so does dropping one on the picture: Orin turns it
       the way the camera said, keeps its centre square and sends a 256 × 256 PNG with nothing else in it (no
       location or camera details). The new picture shows at once with a ring until the service has it; if that
       fails the old one comes back, with the reason and **Retry**. **Remove picture** brings the letter back. Your
       other computers show the new picture and name when they start.
    2. **Sync preferences**, a checkbox (on unless you turn it off on this computer): your theme, text size, chosen
       layout, Markdown preview, chosen agent and its options, automatic update checks, the Settings › Agents
       choices, and changed shortcuts (kept apart for Windows, Linux and macOS, whose keys differ) follow your
       account to every computer. Your projects, paths, recent and tool folders, open files, window place and size,
       region widths, searches, the skipped version, and the two fonts never leave this computer. A change is sent
       3 seconds after your last one; the others arrive when Orin starts and when its window comes back (at most
       every 5 minutes). If two computers changed the same preference, the one you changed last on this computer
       wins; different preferences, and different shortcuts, are all kept. The first time you sign in on a
       computer, an empty account takes its preferences; otherwise the account's are applied and the row says so,
       with **Keep this computer's instead** (it works after a restart too) until you dismiss it. A layout change
       waits while a permission request or unsaved edits are on screen. Under the checkbox the row says when it
       last synced, "Waiting for a connection" while offline (it sends the change once the connection returns), or
       why it failed with **Retry**; failures are tried again after 1, 5, then every 30 minutes. A preference from
       a newer Orin is kept but not applied, and an account synced by a newer Orin pauses with "Update Orin to
       sync". Signing out keeps your preferences on this computer.
    3. **Signed-in devices**, this computer marked, with **Sign out other devices** at the right (greyed while no
       other device is signed in).
    4. **Password**, with **Change password** at the right, which opens the form for a new one under it.
    5. **Delete synced preferences**, which empties the account's copy and turns sync off, and **Delete
       account…**, which asks for the password under them and deletes the account on the service; both in red.

    While a request runs the card says so and **Esc** or **Cancel** stops waiting; if the service can't be
    reached the card says so, and the rest of Orin carries on.
  - **Agent accounts** lists each agent's sign-in, as its own CLI reports it: signed in (with the account it
    names), not signed in, or not installed. **Sign in** closes Settings and runs the agent's login in the terminal
    (`claude auth login`, `codex login`, or `gemini`), where you answer its prompts. While the terminal runs a
    program, Orin doesn't type into it and says the command to run there once it ends. **Check again**, at the
    right of the section's name, asks every agent once more. Signing in needs an open project, because the
    terminal starts in the project folder. An agent that isn't installed shows **Install guide** instead.
    A signed-in Claude Code or Codex card also has **Sign out**, which asks in place ("Sign out of Claude Code?
    **Sign out** · **Cancel**"), since a running session of that agent fails its next request, then runs the agent's
    own sign-out in the terminal (`claude auth logout` or `codex logout`), for example to sign in with another
    account. Gemini CLI has no sign-out command: its card says to delete `~/.gemini/oauth_creds.json` instead.
  - **Tool folders** lists the extra folders Orin searches for agent tools (see [Set Up Agents](#set-up-agents)).
- **Agents** (each choice a checkbox with what it does under it): **Leave out files Git ignores** (on by default)
  keeps build output and other ignored files out of the `@` mention list. **Send the open file with messages** and **Send the selected lines with messages** (both on by
  default) choose whether the file open in the editor, and the lines selected in it, go with each message.
  **Show context use from** (**0%**, **25%**, **50%** or **75%**; 50% by default) chooses how full the agent's
  context must be before the context meter shows beside Send; 0% shows it from the agent's first report.
  **Send with** chooses **Enter** (the default; Shift+Enter adds a line) or **Ctrl+Enter** (Cmd+Enter on macOS; then
  Enter adds a line), for writing long messages; the hint under the box and Send's tooltip follow it. **Escape stops
  the agent** (on by default): Esc in the message box stops a working agent as Stop does, and declines the request
  it waits on; a menu open in the box closes first. Off, only Stop stops. **Scroll to the end when sending** (on by
  default) shows the end of the conversation when a message goes, wherever you had scrolled; **Pin the message above
  its reply** (on by default) keeps a message at the top while you read its reply. **Focus view: only messages and
  replies** (off by default) folds each turn's steps into one line. **Show message times** (on by default) off
  hides both the times and the day lines. **Save open files before sending** (on by default) off sends at once,
  saving nothing.
  **Continue interrupted work after a restart** (on by default) asks a session whose step Orin's restart cut off
  to go on once it is back; off, it waits for your next message.
  **Hide sessions from history after** (**Never**, **1 day**, **2 days**, **7 days** or **14 days**; 14 days by
  default) chooses how long an unused session stays in the history button's list.
  **Launch** has a block for each agent (Claude Code, Codex, Gemini CLI): **Add variable** adds a **Name** and a
  **Value** (× removes it), and **Launch through** names a program the agent is started through, such as a sandbox
  or `direnv exec`, with the agent's command and arguments after it. Both are used the next time that agent starts.
  A name must be letters, digits and `_`, not starting with a digit; another is outlined with "Not a variable name"
  and isn't used. `PATH` is refused, since Orin builds it from the tool folders (Settings › Accounts). A program
  that isn't there is outlined with "No such program" when you leave its field, and an agent started through it
  fails with that message.
- **Layout:** where the terminal docks (**At the bottom** or **As a column**), and **Reset the layout**.
- **Keyboard:** every shortcut by what it does; see [Changing shortcuts](#changing-shortcuts).
- **About:** what Orin is, the version and build you run, who makes it (Breren), its license (PayBack License (PBL) v2.0), links to the source,
  releases, changelog and issue tracker, and **Open log folder** (see [Troubleshooting](#troubleshooting)).
- **Updates:** the version you run and the result of the last check. Orin checks for a new release two seconds after
  every start, each hour while it is open, and 15 minutes after a check that failed; **Check for updates automatically**
  turns that off, and **Check now** checks at once. If your settings file or your account's preferences were written by a
  newer Orin, it checks at once whatever that setting says, because only the new version can read them.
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
   disabled and their tooltip says why. The folder you leave [stays open](#several-projects-at-once), its agents running.
2. **Browse files** in **Files**. Click a folder to expand it and a file to open it in a tab of the documents panel.
   Each file shows an icon for its kind: README, licence, changelog, Git and lock files have their own, and other files
   are marked as code, script, document, config, data, image or archive. Folders such as src, tests, docs and build
   output have their own icons too; outside Git, build output is dimmed. Only Git's own `.git` folder is hidden.
   The list refreshes when files change on disk; the refresh button (Ctrl+Shift+R) forces it.
3. **Start Orin** with its button in the empty conversation, with **+ New agent** › **Orin** at the top of the agents
   region, or with Ctrl+N. A new session starts on the engine of the last model you chose, with that model; with
   nothing chosen yet, on the first engine that is installed and signed in (Claude Code, then Codex, then Gemini CLI).
   You can run up to eight sessions at once; each gets a row with its task, its status as a coloured dot, and what it
   is doing, and the ones that need you are listed first.
   **Choose the model** (and, where the engine offers them, the reasoning effort and mode) from the buttons inside
   the message box, at its bottom left; in a narrow box a long model name ends with "…", keeping its arrow. The model menu lists every engine under the name its models are known by,
   **Claude**, **ChatGPT** and **Gemini**, each model with its description; the current one is ticked. An engine that
   isn't installed or signed in shows its heading greyed with its status under it, worded as in Settings › Accounts
   ("Not signed in", "Not installed"; "Reading models…" while Orin first reads them), and its tooltip says what to do
   (for example "Sign in to Codex in Settings › Accounts"). The menu stays inside the window above the status bar,
   opening upward when there is more room above its button. Before the first message, choosing another engine's model starts the session again
   on that engine with that model, keeping what you typed. The effort and mode buttons are the running engine's own.
   **Changing model** to another engine's after the first message carries the conversation over: Orin starts that
   engine in the same project folder with the model, gives it the conversation so far (your messages, the replies,
   a line per tool call such as "Edited src/main.rs", and the paths of the images you sent; the oldest part is left
   out when it is longer than the model can take, never your latest message), then ends the old engine. The tab,
   the review list of changed files and any queued messages stay. Meanwhile the model chip shows a spinner and the
   message box says "Switching to GPT-5 · ChatGPT…"; what you write waits in the queue. A thin line in the
   conversation, "Switched to GPT-5 · ChatGPT" with the time, marks the switch, so the engines a conversation ran on
   read in order. If the other engine can't start or refuses the model, the conversation stays where it was and
   says why, with Retry. While the agent works or waits for your approval, the other engines' models are greyed
   ("Wait until the agent finishes"). Only the visible conversation moves: the old engine's own memory (such as
   Claude Code's compacted context) doesn't.
   Each list is the engine's own, so it follows what your plan includes. Orin remembers your choice for each engine once
   the engine accepts it, and the engine of the last model you chose is the one new sessions start on; a choice the
   engine refuses is reported and not kept.
4. **Give it an intention** in the message box, which wraps long lines and grows as you type. Enter sends;
   Shift+Enter adds a new line (or, with **Settings › Agents › Send with** set to Ctrl+Enter, Ctrl+Enter sends and
   Enter adds a line). Esc stops the agent while it works. Home and End move within the row the caret is on, and a
   long draft scrolls to keep the caret in view. Sending scrolls the conversation to its end and follows the reply.
   While you read a long reply whose message has scrolled out of view, the message stays pinned at the top of the
   conversation, cut to two lines; a click on it scrolls back to it. The **focus view** (Ctrl+Alt+F, Ctrl+Option+F
   on macOS; also the conversation's **…** menu and Settings › Agents) shows only your messages and the agent's
   replies: each turn's tool calls, reasoning and notices fold into one line, "12 steps", which reads what runs now
   ("Running Execute: cargo test", or "Thinking…") while the agent works; a click opens that turn's steps.
   Permission requests and the changed files still show. It applies to every conversation and is remembered.
   Each message shows the time it was sent, and a centred line marks each new day: "Today", "Yesterday", or the
   date ("Tue 24 Nov 2026"), in your computer's time zone; the first message gets one only when it isn't from
   today, and the lines follow the clock past midnight. Replayed messages of a reopened session have no time and
   no line. Before a message goes (at once or from the queue), every open file of the project with unsaved edits is
   saved, so the agent reads what you see; a file changed on disk since you opened it isn't saved over it, and the
   message waits with "src/app.rs changed on disk: save or reload it, then send" (a save that fails keeps it the
   same way, with the error). **Ctrl+Shift+I** (Cmd+Escape on macOS) puts the keyboard in the selected agent's message box
   from anywhere, showing its conversation, and pressed again in the box gives the keyboard back to where it was
   (the document, the terminal, a Files row), or to the open document. **Go to the last message** (no key until
   you give it one in Settings › Keyboard) puts a ring on the conversation's last row: Up and Down move it, Enter
   or Space opens or shuts a fold, Ctrl+C (Cmd+C) copies the row's text (a reply's Markdown source, a message, a
   call's title), and Esc goes back to the message box.
   While the agent works (or is still starting), Enter **queues** your message: it waits in a list just above the box,
   marked *Queued*, and goes out by itself when the agent is ready, oldest first. Each queued message has **Edit**
   (the pencil puts its text back in the box) and **Remove** (×); up to 20 can wait, and past about five the list scrolls. The box shows what the agent is
   doing, and a red **Stop** appears beside Send to end the current turn; Stop keeps the queue, which goes on once the
   agent is ready. If a queued message is refused, it stays first, the reason is shown, and the queue waits until you
   press Send. If the session ends, the queue stays on screen so you can copy the messages out; a session with
   queued messages, like one with a draft, can't be closed until they are sent or removed.
   **Images** go with a message for agents that read them (Claude Code does): paste a screenshot with Ctrl+V (Cmd+V on
   macOS), drop image files on the message box, or pick them with the paperclip at its bottom left. Each shows as a
   thumbnail above your text, with × to take it out; hover for its name. PNG, JPEG, GIF and WebP are accepted, up to
   5 MB each, 20 per message and 20 MB in all, with no limit on how many a conversation holds; anything else is
   refused with the reason above the box. Sent images show in your message; click one to open it larger and again
   to fold it. Sent images are kept in a private temporary folder while the session is open and deleted when it
   closes (or when Orin quits; a start deletes what a crash left). For an agent that doesn't read images there is
   no paperclip, and a pasted or dropped image says so.
   **Slash commands**: type `/` at the start of an empty box and a menu above it lists the agent's own commands
   (Claude Code's `/review`, `/compact`, `/init`, your skills…), each with what it does. Typing narrows it: names that
   start with what you typed come first, then names that contain it. Up and Down move the highlight, Enter or Tab puts
   `/name ` in the box (a command that takes input shows what to type after it, greyed, until you type), a click picks
   a row, and Escape closes the menu and keeps your text. While the menu is open Enter picks rather than sends, so a
   half-typed name never goes out; once it is closed Enter sends the command like any message. The `/` button at the
   bottom left of the box opens the same menu with every command. The list comes from the agent, so it is there only
   for agents that offer commands, and it follows them as they change.
   **Mentions**: type `@` at the start of the box or after a space and a menu above it lists the project's files and
   folders, narrowing as you type: `@auth` finds `auth.js` and `AuthService.ts`, and the letters only need to come in
   order (`@sapp` finds `src/app.rs`). Names that start with what you typed come first, then names and paths that
   contain it, shorter paths first; up to 50 are listed. Each row shows the file's icon, its name and its folder; it
   moves and picks like the command menu. Picking puts `@src/app.rs ` in the box (a path with a space is quoted,
   `@"docs/my notes.md"`). When the message is sent, each `@path` that names a file or folder in the project goes
   with it as a link the agent opens itself, at its current state; Orin doesn't paste the file's text, so a large
   file doesn't swell the message, and a mention that names nothing stays plain text. Files Git ignores are left out
   unless you turn off **Settings › Agents › Leave out files Git ignores**; outside a Git repository Orin lists the
   folder as it is, without `.git`. The list is read the first time you type `@` and again after the folder changes
   or you press Refresh (Ctrl+Shift+R); it holds up to 50,000 files, and says so when a project has more.
   **The open file**: above the box a chip shows the file open in the editor group you used last, with its icon and
   name, and "lines 5–10" while lines are selected there (hover it for the file's path). When the message is sent the
   file goes with it as a link, and the selected lines go too: whole, as embedded file text, for an agent that takes
   it (Claude Code does), and otherwise quoted in the message as "Selected lines 5–10 of src/app.rs:" and a code block.
   A selection over 64 KiB goes as its line numbers only, and the box says so. The chip's × leaves the file out of
   that one message; the next message, or another file, brings it back. **Settings › Agents** turns either part off.
   A diff and a file Orin can't edit (such as a binary one) show no chip. **Alt+K** (Option+K on
   macOS) in a file puts `@src/app.rs#5-10 ` (or `@src/app.rs ` without a selection) at the caret of the selected
   agent's message box and moves the keyboard there; a mention ending `#5-10` links to those lines. **Mention in
   agent message** on the right-click menu of a Files row, a Source Control row or an editor tab does the same
   without lines. With no agent session open, both just say "Start an agent first".
   **Context meter**: once the agent's context is more than half full (or the share chosen in **Settings › Agents ›
   Show context use from**), a small ring and its percentage, "62%", sit just left of Send, the ring filled clockwise
   by how much is used. It is grey until 80%, amber from 80% and red from 95%. Its tooltip gives the tokens, "53,000 of
   200,000 tokens of context used (26%)", what the session has cost so far when the agent says (" · $0.05 so far",
   other currencies after the number, "0.05 EUR"), and "Run /compact to free some" when the agent offers a
   `/compact` command. Agents that don't report their usage show no meter; a new session starts without one.
   The conversation reads in the order things happened, on a timeline: your messages, with the time you sent them;
   the agent's replies (Markdown is shown formatted, with coloured code blocks; links to web pages open in your
   browser and links to project files, with or without a line number, open in the documents; one to a file outside
   the project says it can't be opened); its reasoning, folded to "Thought for *N*s" ("Thinking…"
   while it still is; click to read it); and its tool calls, folded the way the Claude Code extension for VS Code
   folds them. Each call is a line of its own: the tool in bold, then what it worked on (the file, relative to the
   project, or the command) in the code font, red if the call failed. Its dot is amber while it runs, red if it
   failed, grey if the turn ended before it finished, and green when it is done. A command shows what it ran
   (**IN**) and what came back (**OUT**) under its line straight away; a change shows its diff instead (removed lines
   red, added lines green, the first 12 lines until you click; click the path to open the file); a read or a search
   stays one line until you click it. Each IN and OUT shows its first four lines; click it to see the rest. Click a
   call's line to fold it or open it. Once a change is written, **Accept** and **Reject** sit under its diff, for
   that change alone. **Accept** marks it "Accepted" and writes nothing. **Reject** asks "Undo this change?" first;
   **Undo** then puts back what that one change replaced and keeps the agent's other changes and your own edits, the
   block reads "Rejected" with its diff struck through, and your next message starts with "I undid your change to
   *file* (lines *a*–*b*)." so the agent knows. Reject is refused, with the reason under the diff, when a later change
   by the agent touched the same lines (reject that one first), when the file has unsaved edits in a tab, when the
   file no longer holds the change's text, or while the agent is still working on the file. Rejecting a change that
   created a file removes the file, but never one Git tracks (committed or staged): an agent may report rewriting a
   file as creating it until the write is done, so Orin waits for the agent to finish before it offers that Reject.
   Rejecting a file in Changes afterwards undoes only the changes still standing. Two or more reads that finished one after the other share a line,
   "Read a.rs, b.rs"; click it to list them. A message of yours longer than eight lines is cut with **Show more**
   (then **Show less**). Orin keeps up to 16 KiB of a call's output and marks where it shortened it. A call waiting
   for your permission is always shown open. These lines, the rows of the agents region and the tiles of Mission control also open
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
   While Git reports files in conflict (the **!** letter), **Resolve with agent** sits above the Changes list and at the
   top of Workbench's Source Control view, and **Resolve conflicts with agent** is on a conflicted file's right-click
   menu. It sends the selected agent a message naming each conflicted file (or just that one) as an @-mention, asking
   it to keep the intent of both sides and to ask you where it isn't clear which is right. The message waits in the
   queue while the agent works; with no session open, one of the agent you chose last starts and gets it.
   A binary file says "binary", as Git decides it, whatever the text's encoding. New files are counted until 64 MiB of
   them has been read, so a refresh stays quick; the rest, and any that can't be read, say "not counted".
   Selecting another agent shows its own files; Orin remembers which file you were looking at for each agent until it
   closes. The buttons under a reply, one per changed file, select that file in Changes. With the keyboard in
   the list (Tab brings it there), Up, Down, Home and End move and Enter shows the marked file's diff; Ctrl+Enter opens
   the marked file to edit it. Double-click a file or click **Open file** above the diff to edit it in its tab, where
   **File**, **Unstaged**, and **Staged** show the file or its Git changes. Tab also reaches the diff, where Up, Down,
   Page Up, Page Down, Home and End scroll it.
   **Accept** and **Reject** sit beside **Open file**. Accept stages the file in Git (`git add`), your own edits to it
   included, and its row then reads "Accepted" and stops counting in the agent's "N files to review"; outside Git it
   only marks the file reviewed. If the agent changes the file again, it needs a fresh look. Reject asks first ("Undo
   this agent's changes to src/app.rs?"); **Undo changes** then reverses each of the agent's edits to that file, newest
   first, and keeps everything else in it, your own edits too. A file the agent created is removed. Reject refuses,
   writing nothing, when the file changed where the agent edited it, an edit was too long for Orin to keep whole, or
   the file has unsaved edits in a tab ("Save or reload src/app.rs first"); it is off for a file the agent changed
   without reporting its edits (through a shell command, say), and both buttons wait while the agent is still working
   on the file. After an undo the conversation notes it, and "I undid your changes to src/app.rs." starts your next
   message, so the agent learns of it; edit or delete that line before you send. A repository whose own settings
   name a Git filter can't be staged from Orin, which says so.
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

## Chats

A chat is a conversation with Orin that belongs to no project: ask a question, draft some text, think something
through. Choose **New chat** in **+ New agent** or in the account menu at the right of the title bar, or press
Ctrl+Shift+N (Cmd+Shift+N on macOS), with or without a project open, even from Welcome. Each chat opens in a window
of its own, titled "Orin — Chat" until you send the first message, then "Orin — " and that message's first 40
characters. The window holds the conversation ("Ask Orin anything" until you write) and its message box, with the model picker inside it as in the main
window; it follows the theme and text size you chose. The first chat window is 720 × 800; later ones open at the size
and place you left the last one.

- Several chats can be open at once; with the project's sessions they count toward the eight sessions Orin runs.
- Orin works in a private scratch folder made for the chat, never in your project. Every tool call that would change
  a file asks you first, whatever mode you last chose.
- The main window lists open chats under **Chats** in the agents region; clicking one brings its window to the front.
  Opening, switching or closing a project leaves the chats running.
- Closing a chat window ends the chat and deletes its scratch folder. While Orin is still working on it, or a message
  waits unsent, the window first asks, in a strip under its title bar: **Keep chatting** or **End chat**.
- Quitting Orin, from any window, closes every chat window the same way, without asking.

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
| Start Orin (+ New agent) | Ctrl+N | Cmd+N |
| Start a chat in its own window (New chat) | Ctrl+Shift+N | Cmd+Shift+N |
| Show the 1st … 9th agent as listed | Ctrl+1 … Ctrl+9 | Cmd+1 … Cmd+9 |
| Go to the next agent that needs you | Ctrl+J | Cmd+J |
| Reopen the closed session | Ctrl+Shift+T | Cmd+Shift+T |
| Go to the message box and back | Ctrl+Shift+I | Cmd+Escape |
| Go to the last message | (none; set one in Settings › Keyboard) | (none) |
| Stop the agent (in its message box) | Escape | Escape |
| Focus view (only messages and replies) | Ctrl+Alt+F | Ctrl+Option+F |
| Mention the file in the agent's message (in a file) | Alt+K | Option+K |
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
| `--chat` | Open a chat with Orin in its own window, with or without a project |
| `--help` | Show the options |
| `--version` | Show the version |

## Your Data

- Orin reads and writes only inside the project folder you open, plus its own files: the settings file and the
  `recovery` folder beside it, its log (`orin.log`, see [Troubleshooting](#troubleshooting)), and the downloads of an
  update, in an `updates` folder of your per-user cache folder (on Windows, `%LOCALAPPDATA%\Breren\Orin\cache\updates`).
- The settings file holds the window size and position and whether it is maximized, the region order, widths, and hidden regions, wide review, the terminal drawer and its height, the open review tab, the language you chose, the theme, fonts, and text size, the open page (Welcome or Settings), the open project, the recent folders,
  each agent's chosen model, effort, and mode, the open tabs and selected files, expanded folders, view choices, the
  last find query, the Keyboard search, the shortcuts you changed, the added tool folders, and the update
  choices (automatic checks on or off, the time of the last check, and a skipped version), and the Agents choices
  (whether `@` leaves out the files Git ignores).
  It is stored in your system's per-user configuration folder (on Windows, `%APPDATA%\Breren\Orin\config\workspace.json`;
  on Linux, `~/.config/orin/workspace.json`; on macOS, `~/Library/Application Support/com.Breren.Orin/workspace.json`).
  Uninstalling keeps this folder.
  If it is damaged, Orin starts with defaults, leaves the file untouched, and doesn't overwrite it. After you repair
  it, **Retry saving** reads it again and keeps its settings, with the window and project you have open laid over them.
- Unsaved text kept when the session ended (see [Editing Files](#editing-files)) goes to the `recovery`
  folder beside the settings file: the full text of each editor group, up to 1 MiB each. Dismissing the recovery notice deletes all but
  the newest 10 copies and any older than 30 days; until then they are all kept.
- The settings file also keeps the size and place of the last chat window, for the next one.
- Settings › Agents › Launch's variables and programs are kept in the settings file in plain text, and never synced
  to your Orin account. Keep API keys in the agent's own settings. The log names the variables, never their values.
- Conversations and agents' credentials are not stored by Orin. Each agent keeps its own conversations and sign-in.
- The history button keeps one line per past session of a project, never the conversation: the engine, the
  session's id, its title and when it was last active. It is under `sessions` in your per-user data folder (on
  Windows, `%LOCALAPPDATA%\Breren\Orin\data\sessions`; on Linux, `~/.local/share/orin/sessions`; on macOS,
  `~/Library/Application Support/com.Breren.Orin/sessions`), one file per project named by a BLAKE3 hash of its
  path, and it never syncs. A damaged file is kept beside it as `.json.bad` and a fresh one started.
- Each [chat](#chats) works in a scratch folder of its own, under `chats` in your per-user data folder (on Windows,
  `%LOCALAPPDATA%\Breren\Orin\data\chats`; on Linux, `~/.local/share/orin/chats`; on macOS,
  `~/Library/Application Support/com.Breren.Orin/chats`). Ending the chat deletes its folder, and quitting deletes
  them all; folders left by an Orin that ended without quitting are deleted at the next start.
- The optional Orin account: nothing is sent until you sign in. The account service (`api.orin.breren.com`) keeps your
  username, a hash of your password and of your recovery code, and your signed-in devices with the computer's name.
  On this computer the sign-in's token is kept in the system's credential store (Windows Credential Manager, the
  macOS Keychain, or the Secret Service on Linux), never in the settings file, which keeps only the username, your
  display name and your picture's revision; without a credential store the sign-in lasts until Orin quits. A display
  name and a picture you set are kept by the service too, and the picture in Orin's cache folder on each computer
  signed in, until you remove it, sign out or delete the account. Once signed in, Orin checks the sign-in once at start-up.
  The connection passes through Cloudflare, which decrypts it on the way to the service. There is no email: losing
  both the password and the recovery code loses the account.
  The Accounts page runs `claude auth status --json` and `codex login status`, and for Gemini CLI only checks whether
  `~/.gemini/oauth_creds.json` or an API key variable exists; Orin never reads or keeps what they contain.
- Orin sends no telemetry. Its network use is `npx` fetching a missing adapter, and an update check against
  GitHub and GitLab at each start and each hour, which you can turn off in **Settings › Updates**, plus the Orin account's requests once you
  sign in to one. Neither the adapter fetch nor the update check sends any personal
  data: the update check sends only the request and `User-Agent: Orin/<version>`. What an agent sends to its vendor is
  governed by that agent and its vendor.
- Update checks, downloads and Orin account requests go through the proxy named in `ALL_PROXY`, `HTTPS_PROXY` or `HTTP_PROXY` (or their lowercase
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
