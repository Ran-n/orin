<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:33.826510
+ Revised: 	2026/12/27 11:27:41.862420
-->


# Changelog

All notable changes to Orin will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Fixed

- Fixed Orin's page drawn at half its size, in a corner of the window, on a Mac whose screen isn't a Retina one: a window now knows its screen's scale before it is shown

## [0.7.0] - 2026-12-27

### Added

- Orin speaks Galician as well as English: it starts in the system's language, and Settings › Appearance › Language opens a list, each language with its flag and its own name, that changes every window at once; the choice stays on the computer and is never synced; the model, effort and mode options have Galician names too, and what an agent writes itself stays as it wrote it
- Every text shown on screen is written in both languages side by side, so one without its translation doesn't compile, and the rendered tests draw the pages in Galician in a narrow window
- The rendered UI tests run on Linux and macOS too, each against its own images (Ubuntu 24.04 and macOS 26, whose fonts they hold), for every pull request and release (the long diff they scroll has a tenth of the lines on Linux, whose virtual display turns the wheel one notch at a time); `gh workflow run ci.yml -f record=true` records the images again
- The tests that need the real mouse and keyboard can run on a hosted Windows runner (`gh workflow run ci.yml -f real_input=true`), so a release doesn't have to wait for somebody to step away from the PC
- The rendered tests wait for a slow computer: a control is clicked once it is drawn where it is, a picture is taken once Git has answered, and a program the system is slow to open or end is waited for, and it is always ten in the morning, so the times in the pictures match (those of a switched model were recorded again), the test's folder has a name about as wide each time, and a tooltip left by the last click is gone before a picture; on Linux, one that opens no window has what each of its threads waits for in the error
- The rendered tests' window on macOS answers as one in use would, beside the screen where nobody sees it: it keeps drawing, over other tests' windows and at the scale of the main screen, and its fields learn that they lost the keyboard
- The log names a background job that waited or ran for 2 s or more, and one still running as Orin quits, by the place in the code that asked for it

### Changed

- Orin looks for a new version 2 s after every start and each hour while it is open, and 15 minutes after a check that failed; until now it could take a day
- A settings file or account preferences written by a newer Orin make it look for an update at once, whatever the setting, and offer a version you skipped or hid too
- Git status is read in less time on a busy computer: two of the three Git commands it takes now run at the same time
- The checks are one script, `packaging/ci.sh`, run on the PC before each push; GitHub runs it on Windows, Linux and macOS only for pull requests and by hand, and on Linux and macOS for releases
- Updated `serde` to 1.0.230 and `pin-project-lite` to 0.2.19, because the versions used before were withdrawn from crates.io

### Fixed

- Fixed the terminal's own test failing now and then: it read a file the shell had made but not yet written
- Fixed Git staying "unavailable", or a changed file's diff or count showing an error, until the next change on disk after one Git command ran out of time: each is now read once more, and so is the list of files to mention with `@`
- Fixed undoing or saving a file failing on Windows when another program opened it at the wrong moment: the replacement is now tried again
- Fixed the session history, the agents' model list, the profile picture and the recovery copy of unsaved edits not being saved on Windows when another program had the file open at that moment: the replacement is tried again there too
- Fixed a model, session or project name ending in "…" on Linux although it fitted, and a long theme name in Settings › Appearance, or what an agent is doing in its row, cut through a letter
- Fixed the cards in Mission control showing three letters of each text on macOS ("Ple" for "Please update the main program."): a text once shortened to nothing kept that length
- Fixed an Orin that an update had restarted on macOS never hearing the system's request to end (such as `kill`): the old Orin started it with signals blocked
- Fixed a request to end that comes while Orin is starting on Linux or macOS ending it without a save: it now stops and saves once its window is there
- Fixed Settings › Agents and the message box naming Ctrl+Enter on macOS, where Cmd+Enter sends, and gaps inside the text of Save open files before sending
- Fixed the coverage check before a push failing on programs left from an older commit: they are cleared first
- Fixed two account tests failing before a push on a very busy computer: the tests' client now waits 180 s for its local stand-in service
- Fixed the test of an agent changing its own mode failing now and then: it sent the next message before the turn had ended
- Fixed the Windows installer showing a generic icon instead of Orin's acorn
- Fixed quitting keeping 0.4 s for a restart even when none follows: the last settings save now gets that time, which a slow disk may need

### Removed

- Removed Codeberg from the documentation: code, issues and new releases are on GitHub and GitLab only; what is already on Codeberg stays there

## [0.6.0] - 2026-12-23

### Added

- Added `orin-sign sign-other`, which signs files that aren't Orin's own (the account service's binaries) with the release key, in a form Orin's updater never accepts
- Added several projects open at once: opening another folder keeps the agents and the terminal of the one you leave running, and a click brings them back as they were
- Added a Projects list at the top of the agents region (tabs in Workbench's agents column and Mission control) that says what each project's agents are doing and which one needs you; Ctrl+J and the count in the window title cover every open project
- Added open tabs, expanded folders, scroll places and the selected session remembered per project; after a restart every project is listed, and each brings its sessions back when first shown

### Changed

- Changed opening another folder to no longer stop the agents of the one left, nor ask about a working one; closing a project still does both
- Changed closing a folder to show the next open project, and Welcome only after the last

### Fixed

- An image sent in one chat while another chat closed could stay in memory instead of moving to its file: the closing chat removed the shared images folder the new one had just made
- Tests: the real-input test that drops a picture on the avatar drags as File Explorer does, from a window that got the press, and ends with an error instead of hanging when the drop never comes; a dragged file's path may hold `..`
- Tests: the snapshot test waits for the agent's commands, which arrive after the session is ready, before calling the session idle
- Tests: the terminal test that types a command beside a running program waits for the shell to finish starting, so a `.bashrc` that runs programs of its own no longer fails it
- Tests: the screenshots that show a diff or Git's marks wait until they have arrived, so a busy computer no longer fails them

## [0.5.0] - 2026-12-10

### Added

- Added slash commands: type / in the message box to pick one of the agent's commands
- Added @-mentions: type @ in the message box to pick a project file or folder for the agent
- Added the open file and selected lines to agent messages, Alt+K to mention them, and Mention in agent message on file menus
- Added a message queue: Enter while the agent works queues the message above the box, and it goes out by itself when the agent is ready; each queued message can be edited or removed, and Stop keeps the queue
- Added images to messages for agents that read them: paste a screenshot, drop image files on the message box or pick them with the paperclip (PNG, JPEG, GIF and WebP, up to 5 MB each, 20 and 20 MB per message)
- Added an inline diff under each change an agent makes, with the changed file's path to open it
- Added a context meter beside Send that shows how full the agent's context is
- Added Ctrl+Shift+T to reopen the last closed agent session with its conversation
- Added session history: list a project's past agent sessions and reopen one
- Added restoring agent sessions when a project reopens, continuing interrupted work
- Added renaming an agent session from its right-click menu
- Added unread marks on agent sessions with news you haven't seen
- Added shortcuts to move the keyboard to the agent's message box and back, and to its last message
- Added a choice of Enter or Ctrl+Enter to send, and Escape to stop the agent
- Added scrolling to the end on send and a pinned message above its reply
- Added a focus view that hides tool calls and shows only messages and replies
- Added date lines where the day changes in a conversation, and a setting to hide message times
- Added saving open files before a message goes to an agent
- You can create an optional Orin account and sign in from Settings › Accounts.
- Your Orin account has a profile picture and a display name.
- Your preferences follow your Orin account to every computer.
- The Settings › Agents choices sync with your Orin account
- Added: switching an Orin conversation to another agent's model carries the conversation over.
- Added Accept and Reject for an agent's change to a file in Changes: Accept stages it in Git, Reject undoes only the agent's edits to it
- Added Accept and Reject on each change an agent makes, in the conversation: Reject undoes that one change and keeps the agent's others
- Added: New chat (Ctrl+Shift+N) opens a chat with Orin in its own window, without a project.
- Added environment variables and a launch wrapper for each agent in Settings › Agents
- Added Resolve with agent for merge conflicts
- Added Sign out for Claude Code and Codex in Settings › Accounts

### Changed

- Changed the tests: more of the Orin account's worker, pictures and sync, update checks, Git status and the agents' attachments, images, mentions, updates and model probes are tested, and two tests no longer fail on a slow or macOS machine
- The log (at debug level) times each read of the review's changed files and diffs, and names an answer dropped as outdated, so a review stuck on "Loading…" can be traced
- Changed: + New agent starts Orin, whose model picker lists the models of every signed-in agent, grouped as Claude, ChatGPT and Gemini
- Changed agent rows and Mission control tiles to show only the model beside the task, the model giving way first in a narrow row and both ending with "…" instead of being cut mid-letter
- Fixed menus near the window's foot running over the status bar: a menu now stays inside the window, opening upward or scrolling when it is long
- Changed the default Gruvbox Dark theme to the standard Gruvbox hard-contrast palette: a darker `#1d2021` window and panels, a blue accent and the original code colours
- Removed the conversation length limits (2 MiB of text, 1,000 messages, 1,000 tool calls) that ended a long session with "start a new session"; messages and tool calls are now shared between the window's copies instead of copied on every update, so a long conversation stays as fast as a short one
- Changed the conversation to fold the way the Claude Code extension for VS Code does: one line per tool call, commands showing what they ran and what came back at once, finished reads in a row sharing one line, and long messages of yours cut with Show more
- Removed the 100 MB image limit per conversation; sent images wait in a temporary folder deleted when the session closes
- Changed rendered-test baseline updates (`ORIN_UPDATE_BASELINES=1`) to rewrite only the images whose comparison would fail, each named in an `UPDATED` line
- Tidied Settings › Accounts into sections with one row per task, and drew settings checkboxes as checkboxes
- Fixed the model, effort and mode buttons in the message box scrolling sideways and cutting a long model's name mid-letter: the name now ends with "…" and the button keeps its arrow
- Fixed Orin going on running for up to half a minute after quitting on a busy computer with an NVIDIA graphics card, which also held up a restart

## [0.4.1] - 2026-11-28

0.4.0 was tagged but never released, because its checks failed on Linux and macOS; this is the first release with its changes, listed under 0.4.0 below.

### Fixed

- Fixed four dependency advisories by updating serde_json to 1.0.157 and curve25519-dalek to 5.1.0
- Fixed Orin starting on an engine you aren't signed in to (such as Codex) when started with its button, menu or Ctrl+N in the first second after launch: the button now waits, greyed, until the sign-ins are checked
- Fixed stopping an agent or terminal on macOS failing with "Cannot stop session process" when its last processes exited at that moment
- Fixed a change an agent reported through another spelling of the open folder (a link, `..`, a Windows short name such as `RUNNER~1`) being called outside the folder instead of opening

### Changed

- Changed the quit tests to quit through the application's own context, so they no longer read freed memory and crash on Linux
- Changed the keyboard tests to use each platform's own default keys, so they pass on macOS

## [0.4.0] - 2026-11-27

### Added

- Added changing any keyboard shortcut in Settings › Keyboard: record a new key, see which action already uses it, and put one or all back; tooltips and menus show the keys in force
- Added how long the agent thought ("Thought for 4s") to its reasoning, folded until clicked
- Added a right-click menu to editor tabs: Split right, Split down and Close
- Added word jumps, smart indent, line moves, comments, auto-closing pairs, find and replace, and go to line to the editor
- Added a log file (Settings › About › Open log folder) that records crashes and the reason for every exit
- Added Settings › About: Orin's version and build, its author and Breren with its logo, its license, and links to the source, releases, changelog and issue tracker
- Added performance budgets for idle CPU, memory, start-up, opening a Rust file and a streaming agent, checked by tests on the release build before each release
- Added a hidden paste prompt to `orin-sign`, so the release key can be copied from a password manager without resting in a file
- Documented how Orin's release signing compares with common practice, and how to check a download's build attestation with `gh attestation verify`
- Published Orin's two release keys in the README; `orin-sign keys` prints them
- Added Ctrl+Page Down and Ctrl+Page Up to move between tabs and Ctrl+W to close one (Option+Cmd+Right, Option+Cmd+Left and Cmd+W on macOS)
- Added walking the changed files with the keyboard: Tab, the arrow keys, Enter or Space for a diff, Ctrl+Enter to open the file; diffs and the preview scroll from the keyboard
- Added keyboard use to every control, session row, tile and folded conversation line (Tab, Shift+Tab, Enter and Space), with a ring around the one in focus; Tab leaves the message box
- Added keyboard use to the links in agents' replies and the Markdown preview: Tab stops on each, ringed and in view, and Enter or Space opens it
- Added remembering where each file and the Files tree are scrolled, across tabs and restarts

### Changed

- Changed menus to work with the arrow keys, Home, End and Enter, and to give the keyboard back when they close
- Changed tabs to keep the width their name needs, in a strip that scrolls
- Changed Retry saving to stay in the status bar, and Discard & close to show only while closing is held
- Changed every theme's text to read at 4.5:1 contrast or better on its page and panels
- Changed shortcuts to refuse keys that edit text, and putting one back to ask first when another action has taken its key
- Changed a setting's choice from a newer Orin to fall back to the default instead of refusing the whole settings file
- Changed signing in again during a session to note in the conversation that the agent starts afresh
- Split the interface into one crate per part of the window (agents, editor, project, settings, terminal, updates) around a shared base and the window's shell, so no part can reach into another
- Changed an agent's tool calls to fold into one line per run, such as "Read 3 files, ran 2 commands"; click to see each call and its output. A failed or running call shows on the folded line, and a call waiting for your permission is shown open
- Changed the conversation to look like Claude Code in VS Code: the agent's steps on a timeline with status dots, your messages in full-width boxes with the time you sent them, the model, effort and mode pickers inside the message box, a message box you can draft in while the agent works, and a red Stop
- Gave Supervisor a tab per opened file, as VS Code's editor, and its diffs old and new line numbers; a diff's path opens the file, in place of the Open button
- Changed Supervisor's terminal to start as a column at the far right; a dock you chose before is kept
- Changed a narrow Workbench so that asking for a sidebar view shows it and sets the agents column aside until Ctrl+B
- Moved opened files to a documents panel of their own, beside the review's Changes and Files instead of inside it: each file gets a tab there, the listing stays on screen, and neither ever replaces the other. The panel resizes, moves and hides on its own (a title-bar button) and closes with its last tab
- Changed a divider between two panels that both have a width of their own to move width from one to the other, so it follows the pointer
- Changed a narrow review to show Changes and Files as icons, so the header's buttons keep their room
- Changed a tab with unsaved edits to show ● in place of its × until hovered, as in VS Code
- Optimised and stripped release builds fully, so `orin.exe` is about a fifth smaller (24.2 MB to 18.9 MB)
- Reworked the README: a shorter header with fewer badges, a hero screenshot of an agent at work, a walk through a session, a download table that says which file to pick, download checks folded away, new questions on updating, a greyed-out agent and the name, a Contributing section, and a Breren footer with its logo
- Linked the documents together: each guide starts with a line of links to the others and a contents line, the user guide gains a Troubleshooting section, the development guide lists HTTPS clone URLs, and the vision no longer says Orin only runs from source
- Changed release signatures to minisign's format: each asset has a `.minisig`, so a download can be checked with `minisign -Vm <file> -P <key>`. The release keys are the same. The older `.sig` is still published, so Orin 0.3.0 can update itself
- Changed the updater to also check the signature against the downloaded bytes, after checking the signed version, file name and checksum before the download
- Changed the update check to ask GitHub and GitLab together and offer the newest release either reports, so one forge can't hide a release
- Changed the rendered UI tests to keep Orin's window hidden: it never shows on the screen, in the taskbar or in Alt+Tab, and never takes the foreground, unless `ORIN_SHOW_TEST_WINDOW=1` asks to watch
- Changed the window to take no more input once Orin quits: no shortcut acts and nothing below the title bar answers a press, while the window can still be moved, minimised or maximised
- Changed quitting while an update replaces Orin to wait up to 30 s more for it, so it never exits halfway and leaves no program; a system session end still answers Windows within its 4 s
- Changed the terminal to check whether it is busy off the UI thread
- Tightened the start-up (0.93 s) and file-opening (0.032 s) budgets from medians measured 2026-11-26; the idle-memory and start-up budgets take the median of five runs
- Documented in the user guide what Your Data holds (the log, the recovery folder, update downloads), the lowercase proxy variables and how unreadable ones are skipped, when recovery copies are pruned, and that text edited past 1 MiB isn't copied when the session ends
- Documented in the README that the Linux and macOS installers come with this release, in CONTRIBUTING both clippy runs CI does, and in the design decisions that on Windows a program the shell starts in its first moments isn't stopped with the terminal

### Fixed

- Fixed resizing next to a long Markdown preview lagging: the preview lays out only the blocks on screen
- Fixed a long agent reply slowing Orin down while it streams: the conversation lays out only the rows on screen
- Fixed opening a file or reading a reply with code pausing the window while its colours load
- Fixed Orin waking the processor while idle: its workers sleep until there is work instead of checking on timers every few milliseconds
- Fixed Move left and Move right also moving the neighbouring region past a hidden one
- Fixed the log recording a terminal session's stop twice
- Fixed the window not moving when dragged by the title bar's empty space on Windows
- Fixed the Welcome screenshot baselines showing the Windows user name of whoever recorded them: rendered tests now run from a shared folder outside the user's profile, and the test driver refuses any state that names the user
- Fixed Windows Installed apps still showing the version first installed after Orin updated itself
- Fixed the Linux and macOS lint check failing on the tool-path tests
- Fixed a failed update on Windows being able to leave no Orin to start: the previous version is put back
- Fixed Cancel being ignored just as a download finished; it dims while the update installs
- Fixed the new Orin starting after an update with older settings when the old one was still saving its own
- Fixed a line jumped to far away in a file staying blank until something else redrew the window
- Fixed the window opening on the primary monitor, at a default size, when it had been left on another one (Windows)
- Fixed skipping a version during a check bringing its banner back
- Fixed a pre-release on one forge hiding a stable release on the other
- Fixed a stalled update download ending without saying that it timed out
- Fixed a second window left open after an update downloading again before it failed: it says to close it and start Orin again
- Fixed a mistyped `ORIN_LOG` stopping Orin from starting
- Fixed logging stopping when a full log could not be renamed
- Fixed `--version` and `--help` writing to the log
- Fixed the Linux installer replacing the installed copy before checking the processor and that Orin starts there
- Fixed the files of an interrupted update staying on disk: the next start tidies them
- Fixed a long tool output ending the agent's session: Orin keeps up to 16 KiB per call and marks the cut
- Fixed calls left unfinished when a turn ends showing as still running: they show as stopped
- Fixed closing a session switching away from the conversation being read
- Fixed agent errors hiding the real reason, such as a message too long or a session that ended
- Fixed links in replies with a full path, `file://` or a line number not opening the project file
- Fixed an approval request leaving out part of the command's arguments
- Fixed a remembered effort and mode being applied before the remembered model
- Fixed a stray output line from an adapter ending the session
- Fixed a greyed-out agent in the empty conversation not saying why, such as eight agents already open
- Fixed unsaved edits being lost after viewing a diff, or when another editor group's last tab closed
- Fixed deeply nested Markdown crashing Orin, and a paragraph with very many marks being slow to draw
- Fixed quitting waiting on a terminal whose shell was still starting
- Fixed the terminal ignoring backgrounds, inverse, underline and italic, and characters drifting out of their columns
- Fixed Ctrl and Alt combinations not reaching the terminal, Alt+F4 not closing the window from it, large pastes being refused, and its failures not being shown
- Fixed one unreadable entry hiding its whole folder in Files; empty folders say so, and the arrow keys move through the tree
- Fixed Changes staying on "Loading…", or showing a diff under another file's name, and its errors naming Git's internals
- Fixed a save that succeeded being reported as failed
- Fixed staging from outside Orin going unnoticed in a subfolder or a worktree
- Fixed replacing with the find bar open after an edit or undo crashing or changing the wrong text
- Fixed a long find query, many agent options or a non-Unicode path stopping the settings from being saved
- Fixed resetting the Workbench layout closing the open files
- Fixed letters typed with AltGr running shortcuts
- Fixed a deleted open folder raising an error on every refresh, and constantly changing files putting a refresh off for ever
- Fixed Tab reaching controls scrolled out of view without showing them
- Fixed diffs misnumbering and miscolouring lines such as `-- note`
- Fixed the find bar covering the first lines of the text, and the open tab's × being cut off when its strip scrolls
- Fixed large folders in Files slowing the window, and Files losing its place when the project refreshes
- Fixed a folder that is being read, or could not be read, looking empty in Files
- Fixed Markdown lists written with blank lines between items losing the space between them
- Fixed a file shown outside Git colouring lines that start with + or -
- Fixed unsaved edits being lost when closing a tab merged two editor groups, or when they sat behind another edited file
- Fixed opening a folder that fails leaving no folder open: the current one stays. A working agent holds the switch, with Stop agents & continue
- Fixed shortcuts not working from the first frame, or after the terminal or a page closed
- Fixed the second editor group's documents being out of reach in some layouts
- Fixed Workbench opening an agent's changed file as plain text instead of a diff
- Fixed the terminal staying hidden on a narrow window after it was asked for
- Fixed agent shortcuts and rows not showing the conversation wherever it is
- Fixed repaired settings closing the open tabs, and settings messages not saying what is wrong
- Fixed the window forgetting that it was maximized, and the size it returns to
- Fixed Windows sign-out ending Orin with unsaved edits unasked: it waits for them, and when the session ends anyway the text is kept in a recovery copy that the next start points to
- Fixed a settings save stalled on a slow disk overwriting a newer one, and a busy notice staying after the save went through
- Fixed an unselected session's × being out of the keyboard's reach
- Fixed Reload from disk dropping unsaved edits for good: they come back with one undo
- Fixed an unreadable Git folder looking like one outside Git, and Changes counting files outside the project
- Fixed a crash in the update check or download leaving it stuck until a restart
- Fixed a shell that could not start keeping the command typed for it
- Fixed the go-to-line bar not saying why it refused
- Fixed Settings › Appearance pausing while the fonts were listed
- Fixed a save error staying in the banner after the next save worked, and a failed save forgetting that the file changed on disk
- Fixed a folder opened while a shell was starting getting no terminal
- Fixed changing folders while Orin is busy freezing the window, or stopping a working agent at the next change
- Fixed characters typed with AltGr, such as @, reaching the terminal as control codes on some Windows keyboards
- Fixed a message past a conversation's limit ending the session: it is refused
- Fixed stopping an agent waiting several times its limit
- Fixed the settings no longer being saved after a crash inside a save
- Fixed signing out of Windows while Orin closes cutting its last save short
- Fixed very many, or very long, open folders stopping the settings from being saved
- Fixed a tool folder past the limit of 32 being dropped without a word
- Fixed the log growing without limit while Orin runs
- Fixed the Linux menu entry when the home folder has a backslash or a percent sign
- Fixed a damaged layout choice in the settings file opening Supervisor instead of being refused
- Fixed quitting taking longer than 5 seconds with several agents or a shell still starting
- Fixed drags of drawers and dividers, Source Control not saying why it is empty or that Git is still being read, and greyed-out agents and options not saying why
- Fixed widening the documents showing a hidden review
- Fixed Up and Down losing the column, input-method candidates opening away from the caret, and Copy with nothing selected emptying the clipboard
- Fixed emoji and combined wide characters shifting the rest of a terminal line
- Fixed closing Orin waiting for an account check that hangs
- Fixed one tool folder with an unusable name making every agent look uninstalled
- Fixed a terminal whose shell could not be watched or ended refusing a new shell
- Fixed a permission request past a conversation limit blaming the adapter instead of naming the limit
- Fixed tool calls staying shown as running after a cancelled turn
- Fixed one process that cannot be stopped keeping the others running on Linux and macOS
- Fixed the terminal cursor leaving the grid after a full line
- Fixed a file's byte order mark being editable text instead of kept in front
- Fixed uncommenting a Markdown or HTML line moving the caret
- Fixed moving a line up losing the caret's column in files with mixed line endings
- Fixed commands that change nothing dropping redo
- Fixed agent replies with bare carriage returns repeating blocks, and deeply nested emphasis exhausting memory
- Fixed the Changes list failing when an agent reports the project folder itself
- Fixed files in submodules being shown as new
- Fixed Changes in SHA-256 repositories without commits, and bare repositories reporting a Git error
- Fixed diffs of non-ASCII file names
- Fixed saving on Linux and macOS losing a file's owner, group and hard links, or replacing a file you can't write
- Fixed settings from a newer Orin with an unknown agent not opening
- Fixed update checks and downloads ignoring SOCKS proxies
- Fixed updates when Orin starts through a symlink
- Fixed an update downloading before finding Orin's folder can't be written
- Fixed the last update check hiding its date when it wasn't today
- Fixed a restarted Orin ending with the terminal it was started from
- Fixed windows sharing a log losing lines
- Fixed the Linux installer leaving files behind on failure or Ctrl+C
- Fixed uninstalling leaving update leftovers
- Fixed unsaved text not being kept on a forced sign-out from short Windows paths, and on macOS and Linux quits past the window
- Fixed opening the folder already open stopping its agents and closing its tabs
- Fixed Ctrl+Shift+V not pasting in the terminal
- Fixed the window opening off screen when saved on a larger display
- Fixed agent shortcuts and rows not revealing a hidden conversation
- Fixed quitting during a save not quitting once it is saved
- Fixed closing Settings without a folder not returning to Welcome
- Fixed a repaired settings file's tool folders waiting for a restart
- Fixed the dismissed recovery notice coming back
- Fixed a double click answering the next approval, or stopping or closing whatever took its place
- Fixed Mission control tiles not showing what an approval would run, and commands awaiting approval shown with parts of paths missing
- Fixed text composed with an input method not showing in the terminal, and its window opening away from the cursor
- Fixed a terminal resized while busy keeping its old size after it catches up
- Fixed a refused sign-in command being typed into a later shell
- Fixed Changes loading forever when files couldn't be read
- Fixed an agent that fails to start reporting in another project or blocking further starts
- Fixed a tool folder whose name can't be used in a search path being accepted
- Fixed a chosen font being called "not installed" while fonts load, or when the list doesn't offer it
- Fixed an agent's edit to the open file taking the keyboard, selection, undo and find bar
- Fixed Reload from disk losing your place, and changing the text size moving files and diffs off their line
- Fixed pasted text and Enter ignoring the file's line endings
- Fixed the find bar: Enter presses its buttons, and Ctrl+F/H/G/S work while typing in it
- Fixed the line-number note staying after it is corrected or closed
- Fixed selected blank lines being invisible
- Fixed very long lines and code blocks slowing drawing, wide Markdown code blocks not scrolling sideways, and long code blocks and diffs with wide characters stopping short of their end
- Fixed unreadable files, folders and diffs being reported more than once, or after they became readable
- Fixed a refused read showing "Loading…" instead of saying the workspace is busy
- Fixed command rows not showing the exact command, and tiles not saying how many lines a request leaves out
- Fixed double clicks cancelling an update, hiding its offer or opening a tile
- Fixed composed terminal text lingering
- Fixed refused change counts not being retried
- Fixed a failed account check saying tools are missing
- Fixed refreshing or reopening the open folder replacing text typed meanwhile, undo and the find bar
- Fixed the outside-change warning repeating, hiding Discard & close, or staying once settled
- Fixed a double click on an error's × dismissing the recovery notice, and one on a tab's × closing two tabs
- Fixed a folder of links looping back showing a refresh error on Linux
- Fixed a permission past the text limit leaving a call behind
- Fixed a file rewritten as it was counting as changed outside and stopping saves
- Fixed staging going unnoticed when `.git` is a link on Linux and macOS
- Fixed a double click on a file tab's × closing two files, and one on a shortcut's Reset recording a key
- Fixed a save on Windows that the system stops half way losing the new text
- Fixed a file changing while it is opened being described as unsaved edits
- Fixed a save under way reporting its own write as an outside change
- Fixed `file://` links in agent replies opening web or share addresses, and a full path beside the project not saying it can't be opened on Linux and macOS
- Fixed Sign in typing into a program running in the terminal; it says the command to run there
- Fixed another folder's Files tree opening where the last folder was scrolled
- Fixed a failure to start (a bad option, a log that can't open) ending unseen on Windows; it is shown in a message box
- Fixed a link to a folder asking for a refresh instead of saying it is a folder
- Fixed a permission answered with a double click showing "no longer pending"
- Fixed Open file being on for a reported file that was deleted, also outside Git
- Fixed an open menu losing its button when the window resizes
- Fixed the second press of a double click on a menu row acting on what lay under the menu
- Fixed the Linux installer replacing the program, icon or menu entry before writing all of them, so a full disk could leave a mix
- Fixed Sign in claiming a program runs when Orin can't tell whether the terminal is busy
- Fixed theme and layout cards not looking dimmed while Orin is closing
- Fixed a very long first line of an agent reply overflowing its tile, as long failures and permission titles did in the summary
- Fixed a full log held by another program saying so only on a console the release build doesn't have
- Fixed a full path to a project file written without its drive not opening on Windows
- Fixed a double click on Open folder (Welcome, Files, an agent's tool folders) opening two folder pickers
- Fixed the terminal's warning that it couldn't take its pane's size going at the next key instead of once a size is taken
- Fixed an agent whose processes couldn't be ended at its first stop, or whose threads never started, being left running when its session goes
- Fixed Changes calling a new text file of another size or encoding binary; it counts lines as Git does, reads at most 64 MiB of new files per refresh, says "not counted" for the rest and unreadable ones, and leaves out a new file deleted during the count
- Fixed a terminal shell that couldn't be ended at its first stop being left running when its session goes
- Fixed an agent option's menu staying open unseen and coming back when the agent stops offering that option
- Fixed a double click on a folder in Files, or on a folded line of a conversation, opening and closing it
- Fixed a link in the Markdown preview that leads outside the project not saying so, as one in an agent reply does
- Fixed a double click on Install guide opening two browser tabs, and one on Open file in Changes reading the file twice
- Fixed the Windows installer build putting a relative `-OutputDirectory` elsewhere, and the launch soak keeping its logs outside your profile
- Fixed a release's gh calls outlasting the publish job's limit, so a stalled upload now says why
- Fixed a link in the Markdown preview with a broken escape or another scheme not saying Orin can't open it
- Fixed processes a terminal's shell left running staying after the terminal closes, even once the shell itself exited
- Fixed syntax colours staying off after the line the grammar failed on is edited; that line's rest is shown plain
- Fixed Ctrl+/ moving a caret out of the indentation
- Fixed a region name in the settings that this version doesn't know being dropped without a log line
- Fixed a tab's menu staying open when the tab closes (Ctrl+W), so its Split opened the closed file again
- Fixed Skip this version, Stop skipping, Show folder (recovery) and Open log folder acting twice on a double click
- Fixed About pointing at an error output the release build doesn't have when a run has no log file
- Fixed the automatic update checks switch showing ticked in a build from source
- Fixed a key that edits text, written into the settings file as a shortcut, taking it from the editors; it is left to them with a warning
- Fixed an agent session with an unsent message being closed by its ×; it waits until the message is sent or cleared
- Fixed an account staying "Not signed in" when a sign-in happened while its check ran
- Fixed a link from the root, such as `/src/main.rs`, not opening the project's file when the project sits under a folder of that name
- Fixed the Linux uninstaller removing an empty `~/.local/bin` that was there before
- Fixed the Linux installer's message for a program that can't start not naming both causes, an older glibc (2.39 is what Ubuntu 24.04, Debian 13 and Fedora 40 have) or a missing library
- Fixed a link with another scheme (`tel:`, `data:`…) opening a tab for a file that doesn't exist; in agent replies it is no longer called "outside the project"
- Fixed the session end's four seconds not counting the copy of unsaved text, while still giving the settings their time to save
- Fixed a recovery copy kept after the clock was set back not being announced at the next start
- Fixed a link with a broken `%` escape (`%+1` too) not saying Orin can't open it, also when written as a full path with a drive
- Fixed the settings save and the restart into an update being skipped when the system can't start a thread for them while quitting
- Fixed closing a folder when the system can't start a thread for its cleanup leaving the window loading; a replaced shell or an agent stopped then is stopped too, and a failure is reported
- Fixed a second Sign in while the terminal still starts for the first replacing the first unseen
- Fixed new binary files using up the line-count budget
- Fixed quitting when the system can't start a thread for stopping a shell or an agent waiting for that stop past the quit limit
- Fixed an agent started for a folder since closed, stopped while the background queue is full, showing a "busy" banner
- Fixed refused change counts, diffs, Git status reads and folder listings leaving a "busy" banner or a stale view; they are said where they belong and asked again a moment later
- Fixed a refused file read, refresh, check for an outside change or reload replacing the warning it would settle, or saying it more than once
- Fixed a reload of a file not open in an editor leaving the banner's message when the reload is refused
- Fixed "Reload it again" staying after the editor took the file's new text, the edits were saved, or the file turned out to hold what the editor does; it stays while unsaved edits are still there
- Fixed Refresh dropping a diff on screen before the new one arrives
- Fixed messages about a file that couldn't be shown or read staying once another file is read or shown, or it is closed
- Fixed a reload whose read fails not saying why, and the warning that the file changed under unsaved edits going for good instead of coming back at the next check
- Fixed edits undone back to the file's text keeping a failed save's message, or dropping their redo; a change on disk they stood in the way of stays said
- Fixed a refused read's "busy" text not giving way to why the file can't be read
- Fixed opening the open folder by another path while the background queue is full showing a "busy" banner
- Fixed a new file growing while its lines are counted being read past what the budget was charged for
- Fixed a terminal's console host spinning after its stop on Windows when the system can't start the thread that answers it
- Fixed the warning that a file changed under unsaved edits covering another part's message such as the quit's Discard & close, coming back after it was dismissed, or staying after another file is shown in its place
- Fixed a reload or check that read the file before a save wrote it taking the editor back to the text before the save, which the next save would have written over the saved edits
- Fixed closing a folder, or opening another, leaving its unreadable folders on the banner
- Fixed settings changing once Orin is closing, by a shortcut, a menu, a folder picker answering late, the font or shortcut rows, a tool folder or a theme, since the change would be lost; those rows look dimmed then
- Fixed a plan with more steps than Orin keeps ending the agent's session; it is skipped, and long plan steps are cut like other labels
- Fixed a key typed as the shell exits showing "Terminal failed" instead of how the shell ended, and closing a terminal whose last key couldn't be written saying it failed
- Fixed signing an asset again losing the signatures it had when one can't be written, and `orin-sign` naming files before both were in place
- Fixed the terminal drawer's edge and the column dividers moving while Orin closes
- Fixed the title bar's logo and search box, About's links and its Open log folder button looking usable while Orin quits
- Fixed a folder that finishes opening, a repaired settings file read again, or an update check that finishes after Orin began to quit acting on the closing window
- Fixed failures that come back after the window closed going unlogged: a file save, the settings save, an update, a terminal or agent that failed to start
- Fixed a release whose draft upload breaks off not saying a half-filled draft may be left, also when the releases can't be listed or read then
- Fixed a double click on an About link opening two browser tabs, and Reset the layout not saying it also restores the terminal's height
- Fixed a folder that couldn't be read and is then deleted keeping its error on the banner, and opening another folder while the workers are busy showing a "busy" banner for the old folder's watcher
- Fixed a diff still loading when you go back to the file reporting its failure over the editor
- Fixed a save refused for a change on disk staying said after a reload or a save takes the disk's text, and Reload from disk in a diff view forgetting the file is shown
- Fixed "Save the edited file…" and a refused reload going while the edits or save that hold them are still there, or staying once the edits are saved or undone
- Fixed why a file can't be read not coming back once a message that covered it is over
- Fixed reloading a file clearing another editor group's warning, and a late check of a file just left speaking of the file chosen

### Security

- Stopped Git from running the filters, hooks or fetch helpers that an opened project's own configuration names
- Limited Git to being run from absolute search folders, never one relative to the project
- Limited the libraries Orin loads to those in its own and the system's folders, never from a project's
- Stopped starting an agent or checking an account on Windows from running a program planted in the opened project
- Stopped opening a diff from running a program a submodule's Git config names
- Limited `file://` links in agent replies to project files, never web or share addresses
- Stopped update checks connecting directly when a proxy setting can't be read

## [0.3.0] - 2026-11-14

### Added

- Added a Close Folder button, and made the Orin logo and title bar box close the current folder and return to Welcome
- Added saved agent tool folders and per-agent setup links in Settings › Agent accounts
- Added Claude, OpenAI, and Gemini logos to agent tabs, launchers, and setup cards
- Added an editor "…" menu holding Save, Undo, Redo, and Reload from disk
- Added formatted agent replies: Markdown with headings, lists, links, and coloured code blocks
- Added the agent's plan as a checklist pinned above the message box
- Added the command and files an approval request names to its panel, with paths shown relative to the project
- Added launch buttons for each agent in the empty Agents column, with Set up agents when one can't start
- Added an Install guide button on the account card of an agent whose CLI is missing
- Added signed releases: each asset has a `.sig` made with `orin-sign`, and the updater installs only what a release key signed
- Added a backup release key, so a lost or stolen signing key can be replaced without stranding installed copies
- Added build provenance attestations to release builds, checked before a release is signed

### Changed

- Changed file and agent tabs to a flat, VS Code-style look and removed the redundant Code and Agents headings
- Changed agent discovery to also search standard user installations and Windows' current user and machine paths
- Changed conversations to show tool calls where they happened, each with a status mark, instead of the last four below the reply
- Changed the message box to wrap long lines, grow with its text, use the interface font, and show Stop in place of Send while the agent works
- Changed Open Folder on Welcome to a prominent button
- Changed model, effort, mode, and font pickers to show their value followed by a chevron
- Changed empty columns to a centred icon and hint, and an empty diff to say which changes are absent
- Changed Settings › Accounts to list tool folders in their own section
- Changed Home and End in the message box to move within the wrapped row the caret is on
- Changed the Orin logo to fill its space: larger in the title bar, on Welcome, in the empty Agents column, and as the Windows icon

### Fixed

- Fixed Recent folders not opening while the automatically started shell was running
- Fixed the installed app not finding agent CLIs when launched from Explorer or the Start menu
- Fixed terminal input dropping characters when its input queue was full
- Fixed one malformed agent update ending the whole session
- Fixed an agent's plan being appended to its reasoning again on every update
- Fixed a file in another encoding hiding its Git diff and every Git decoration
- Fixed a non-repository folder reporting a Git error when Git answers in another language
- Fixed a file deleted while its folder was listed failing the whole folder
- Fixed quitting waiting without limit on a background job blocked by an unreachable folder
- Fixed a program that floods terminal queries without reading the answers growing memory without limit
- Fixed long conversations being copied and re-measured on every poll and streamed chunk
- Fixed the message box and the editor not scrolling to keep the caret in view
- Fixed a second Orin window deleting the update another window was still downloading
- Fixed stopping a session on Linux and macOS being able to signal an unrelated process that reused its process id

### Security

- Updates are refused unless signed with one of Orin's release keys for that exact version and file, so a forge account or download host alone can no longer deliver a build

## [0.2.0] - 2026-11-13

### Added

- Added a Windows installer with per-user installation, Start menu and optional desktop shortcuts, and uninstall support
- Added installer install, reinstall, shortcut, version, and uninstall checks to Windows release builds

### Fixed

- Fixed an extra console window opening when launching Orin on Windows
- Fixed release checks comparing the ACP handshake against an outdated version

## [0.1.0] - 2026-11-13

### Added

- Added Orin's product vision, Galician name etymology, and agent-first workspace requirements
- Documented the approved Rust + GPUI desktop stack for Windows, Linux, and macOS
- Showed the Orin logo as the window icon in the Windows title bar and taskbar
- Added repository licensing, contributor records, contribution guidelines, and development documentation
- Added file-type icons and colours in the Files column and Code header
- Added icons for open and well-known folders, with build output dimmed
- Greyed Git-ignored files and folders in Files
- Added release builds for Windows, Linux and macOS with BLAKE3 checksums
- Added a daily update check with a Settings › Updates section and an opt-out
- Added one-click updates that download, verify and restart into the new version
- Added Cancel for an update download and Stop skipping in Settings › Updates

### Changed

- Build output folders (`target`, `node_modules`, `dist`, `build`, `.venv`) are listed in Files, greyed, instead of hidden; only `.git` stays hidden

### Fixed

- Reading Git status no longer rewrites the index and triggers an extra refresh
- Opening a folder no longer runs a program named by its Git `core.fsmonitor` setting
- A broken symlink no longer stops its folder from listing in Files
- Changes inside a nested `build` or `dist` folder (such as `src/build/`) now refresh Files
- An agent that takes a few seconds to cancel keeps its session instead of being failed after 5 s
- An agent refusing a message or a picker change shows the reason and keeps the session
- Programs in the Terminal that ask for the cursor position get the right answer
- Stopping a session or quitting no longer waits forever on a process that kept its output open
- Sign-in is refused, with a message, for a CLI whose path contains `%`, which cmd.exe would expand
- Retry saving re-reads a settings file that couldn't be read at start, so a repaired file isn't overwritten
- Loading a folder no longer discards unsaved edits made while it loaded
- Open buttons and Recent folders are disabled, with the reason, while opening would be refused
- A finished update waits for busy agents before restarting, and quitting mid-install finishes the install first
- A failed update check keeps the version already offered, and × keeps the banner hidden for that version
- Fixed agents failing to start on Windows when `npx` is a `.cmd` launcher (nvm4w, nvm-windows, the Node.js installer): adapter package specs no longer use `^`, and the error banner now shows the underlying cause
