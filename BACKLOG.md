<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 17:05:10.685485
+ Revised: 	2026/12/23 17:25:45.474315
-->

# Backlog

Ideas worth keeping that aren't planned yet. Planned work lives in
`TODO.md`; nothing here is picked up by "do next". Items are light on
purpose: the full spec is written when an item is promoted to `TODO.md`,
against the code as it is then.

| To do | Backlog |
|:-----:|:-------:|
| **5** | **7** |

Next backlog number: 10

## Index

- [B2. Search files, agents and commands from the title bar](#b2-search-files-agents-and-commands-from-the-title-bar)
- [B4. Show two folders in one file tree](#b4-show-two-folders-in-one-file-tree)
- [B5. Edit files with Vim keys](#b5-edit-files-with-vim-keys)
- [B6. Share one list-selection type between the project and settings crates](#b6-share-one-list-selection-type-between-the-project-and-settings-crates)
- [B7. Sign in without sending the password to the service](#b7-sign-in-without-sending-the-password-to-the-service)
- [B8. Make Workbench look like VS Code](#b8-make-workbench-look-like-vs-code)
- [B9. Say "Ask Orin anything…" in a chat window's message box](#b9-say-ask-orin-anything-in-a-chat-windows-message-box)

## Using the backlog

- Write for someone who has never seen the conversation: what happens today,
  what is wrong with it, and the result wanted.
- Number new items with "Next backlog number" (B1, B2, …), add them at the
  end, then increase that number. Deleting leaves a gap; nothing is renumbered.
- Keep the Index in file order: one `- [B<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled or deleted.
- Keep the count table above the Index equal to the items here and in `TODO.md`,
  in both files.
- Screenshots go in `docs/todo/B<n>-<slug>.png`, linked from the item.
- To build an item, promote it: it becomes a full `TODO.md` item and leaves
  this file.
- Items older than 6 months get reviewed: keep, promote or drop.

## Template

```markdown
## B<n>. <short imperative title>

**Added:** YYYY-MM-DD
**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Notes
- What is already known: files involved, constraints, related items, links.
```

---

## B2. Search files, agents and commands from the title bar

**Added:** 2026-11-16
**Why:** the command-center box in the title bar only opens Welcome. The layout proposal labelled it "Search files,
agents, commands · Ctrl+P".
**Goal:** Ctrl+P or a click opens a search that finds project files, agent sessions by task title, and commands.

### Notes
- `crates/ui/workspace/src/layout/title_bar.rs` (`command_center`).
- The file list is already loaded lazily by the explorer; a full-project file index would need a walker that
  respects `.gitignore` off the UI thread.

## B4. Show two folders in one file tree

**Added:** 2026-11-17
**Why:** several projects can be open at once ([ADR-017](docs/design-decisions.md#adr-017-several-projects-open-one-shown)),
but one is shown at a time. The owner's everyday VS Code setup is a multi-root workspace with a
frontend and a backend repository side by side in one Explorer, with agents working across both.
**Goal:** add a second folder to the window; Files, Source Control, Changes and the status bar show each folder as
its own root, and an agent starts in the folder the user picks.

### Notes
- `WorkspaceSettings.project` is a single `Option<PathBuf>`; the watcher, Git status and terminal assume one root.
- An ACP session has one working directory, so each agent belongs to one folder.
- Related: the title bar's command-center box (B2) would list both roots.

## B5. Edit files with Vim keys

**Added:** 2026-11-17
**Why:** the owner used to program in Vim with a file tree beside it, and Orin's Workbench is now that window. Item 18
of `TODO.md` gives the editor VS Code's default keys; a Vim mode would make it feel like home.
**Goal:** an on/off setting (Settings › Appearance › Editor keys: Standard / Vim) with normal, insert and visual
modes, motions (h j k l w b e 0 $ gg G), operators (d c y with motions), counts, `.`, `/` search, `:w`, and the mode
shown in the status bar.

### Notes
- The composer stays standard; only file tabs get Vim keys.
- Builds on item 18's pure editing functions in `orin-editor` (words, lines, find).

## B6. Share one list-selection type between the project and settings crates

**Added:** 2026-11-21
**Why:** meeting the clean-code lints (no `bool` parameters) gave `orin-ui-project` and `orin-ui-settings` each their own
`Selection` enum for "this row is selected or not". The same idea is written twice.
**Goal:** one `Selection` type in `orin-ui-shared`, used by both crates, with no change on screen.

### Notes
- Grep `enum Selection` under `crates/ui/`; other two-state enums added for the same lint (`Availability`,
  `FolderState`) may belong next to it.
- Rendered baselines must stay byte-identical.

## B7. Sign in without sending the password to the service

**Added:** 2026-11-25
**Why:** the planned account service (items 58 to 63 of `TODO.md`) is reached through a Cloudflare Tunnel, which decrypts
each request before passing it on. The app sends the password when registering, signing in, changing it, recovering or
deleting the account, so Cloudflare handles it in readable form for a moment, and so does the service.
**Goal:** the user signs in with the same username and password, and the password never leaves their computer: neither
Cloudflare nor the service ever sees it. Nothing changes on screen.

### Notes
- Use OPAQUE (RFC 9807): the app proves it knows the password without sending it. Candidate crate: `opaque-ke`; check its
  audits, its maintenance and that it follows the RFC.
- It doesn't hide session tokens, pictures or preferences from Cloudflare, which could still act as a signed-in user.
  Hiding the preferences and the picture too would need end-to-end encryption, a separate idea.
- The slow hash (Argon2id) moves to the user's computer, so the server's 19 MiB hashing and its one-at-a-time queue (item
  58) go away.
- Sign-in becomes two requests. The server keeps each one's state for a short time, limited in number, and an unknown
  username must get an answer that looks like a real one, so sign-in still doesn't tell who has an account.
- The service can no longer check the password's length or that it differs from the username: only the app can.
- The server gains a long-lived secret setup. Losing it locks every account out, so it must be in the service's nightly backups.
- Recovery codes are sent today as well; decide whether they go through OPAQUE too.
- It changes the sign-in routes and the accounts table, and accounts already exist, so each account
  has to send its password once more to move over, or recover.
- Skipping Cloudflare was considered and not recommended: it needs an open port, which exposes the home address, and loses
  Cloudflare's protection.

## B8. Make Workbench look like VS Code

**Added:** 2026-12-01
**Why:** the owner looked at Workbench with the tree, an edited file, Orin's chat and the terminal on one screen and said
"that doesn't look like VS Code". Workbench was built as "VS Code without its icon bar" (ADR-011, Settings › Layout).
The visible differences:
- No activity bar: the thin icon column at the far left that switches Explorer, Search, Source Control and Agents.
- The terminal opens as a column on the right; it has to be docked by hand to sit under the editor, and its panel has
  no Problems or Output tabs.
- No menu row (File, Edit, View…) in the title bar, and the status bar is not coloured.
- File / Unstaged / Staged buttons sit above the code, which VS Code doesn't have.
- The chat column is wider than VS Code's Copilot Chat side bar and uses Orin's own message-box style.
**Goal:** a user coming from VS Code recognises Workbench at once.

### Notes
- Open question, waiting on the owner: which of the differences above to change. Asked on 2026-12-01 with four options
  (activity bar, terminal as bottom panel, chat as right side bar, VS Code chrome); no choice was made.
- `crates/app/orin/tests/rendered/layout_flow/workbench*.rs` and the `layout-workbench-*` baselines show today's look.

## B9. Say "Ask Orin anything…" in a chat window's message box

**Added:** 2026-12-01
**Why:** a plain chat window (Ctrl+Shift+N) greets with "Ask Orin anything", but its message box still says "Give this
agent an intention…", the project agents' wording.
**Goal:** an empty chat's message box reads "Ask Orin anything…"; project agents keep their wording.

### Notes
- Offered to the owner on 2026-12-01, not yet confirmed.
- The `chat-window-*` baselines change; `crates/ui/agents/src/agent_layout/chat_greeting.rs` holds the greeting.
