<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 13:19:21.692778
+ Revised: 	2026/12/27 08:42:08.873859
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **2** | **7** |

Next item number: 104

## Index

- [89. Rerun the idle budgets and the real-input tests on a quiet machine](#89-rerun-the-idle-budgets-and-the-real-input-tests-on-a-quiet-machine)
- [103. End every cut name and path with an ellipsis](#103-end-every-cut-name-and-path-with-an-ellipsis)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Keep the count table above the Index equal to the items here and in
  `BACKLOG.md`, in both files; update it whenever an item is added, deleted,
  promoted or parked.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the full test suite until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items here and do them in the same run (`BACKLOG.md` only for a
   genuinely unplanned new idea, never for follow-ups).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---

## 89. Rerun the idle budgets and the real-input tests on a quiet machine

**Why:** item 61's last budget run measured the signed-out idle CPU at 1.25%, 1.25% and 0.94% against limits of 0.92%,
1.23% and 1.54%, while other projects' test suites kept the computer about 50% busy. The empty-window baseline itself
read 0.0% to 1.9%, so the result can't tell Orin's own cost from the noise. The real-input tests of items 61, 65, 66
and 67 (`desktop_real`) haven't run, because they can't open the clipboard from Claude's shells.
**Goal:** every resource budget and every `desktop_real` test has a clean result from a quiet computer, or a fixed cause.

**Progress (2026-12-02):** still waiting for a quiet machine. Other projects' test suites and builds kept the computer
busy through the whole session, so neither the budgets nor `desktop_real` were rerun. The exit fix of that day (Orin's
threads lifted to normal priority before the process ends, `orin_process::exit`) changes no idle measurement, but a
`resources` run that timed a quit may now end sooner.

**Progress (2026-12-11):** `desktop_real` passed, all 16 tests, through the scheduled task (deleted afterwards). Its first
run failed `desktop_real_drop_a_picture_on_the_avatar`, which had never run before. The shell refused its
`<fixture>/../dropped.png` as an invalid parameter. Once that was fixed, the drag loop, on a thread that never got the
press, didn't see the release and spun forever. The press now lands on a small window of the dragging thread, as in File
Explorer, and a drag that doesn't end is cancelled and fails. Left: the budgets, once the machine is quiet. A Python job
of another project kept it 13–17% busy all morning. The release build needs `GPUI_FXC_PATH` on this computer (SDK
10.0.22000.0).

**Progress (2026-12-15):** the budgets still didn't run. The machine stayed busy: two headless Android emulators (qemu)
plus other projects' Python and `find` jobs held it near 77% CPU. A job left waiting for a quiet minute was stopped by
the low system memory. The release `orin.exe` and `examples/empty_window.exe` are already built in `target/release`.
Run the three budget passes once the emulators are closed and the machine has free memory.

**Progress (2026-12-25):** two passes on a release build of the current code had every budget within its limit, with
other projects' builds keeping the computer 22–66% busy: signed-out idle CPU 0.73% and 1.15% (limits 1.96% and 1.33%),
signed-in 1.25% both times (2.48% and 2.06%), start-up 0.82 s and 0.65 s (0.93 s), streaming 10.5% and 8.2% (15%), idle
memory at most 113.2 MiB (140 MiB). Left: the three passes on a quiet computer, whose figures go in row 8.
Two more tries that day, with every build stopped, never got under 5% within 4 and 6 minutes (8.5% and 13.9% at the
end): Windows Defender (13%) and the search indexer (8%) were still going through the files of the last builds. The same
computer was at 4.7% at 04:53, when no other work was going on, so start the passes at such an hour.

**Progress (2026-12-27):** three passes on the release build of 0.7.0, with no build or test suite running beside them,
had every budget within its limit: signed-out idle CPU 0.94%, 0.83% and 0.52% (limits 1.54%, 2.06% and 1.65%), signed-in
the same three figures (2.06%, 1.65% and 1.75%), idle memory at most 113.8 MiB (140 MiB), start-up at most 0.65 s
(0.93 s), a Rust file open in at most 0.024 s (0.032 s), streaming at most 10.8% (15%). The computer was still about 25%
busy right after them, so the quiet passes are still to be done. `desktop_real` passed, all 16, on a hosted Windows
runner (`gh workflow run ci.yml -f real_input=true`).

### Behaviour
- Before measuring, the computer's total CPU stays under 5% for a minute with no build running; until it does, wait.
- The resource budgets run one at a time on the release build, as in `docs/development.md` › Resource budgets.
- `desktop_real` runs through a one-off interactive scheduled task, as the project memory "Real-input tests" describes,
  and the task is deleted afterwards.

### Out of scope
- Changing a budget's limit without a cause: a budget over its limit on a quiet computer is a bug in Orin to fix.

### Implementation
1. Build `target/release/orin.exe` with `--features agent-fixture` and the `empty_window` example.
2. Run `cargo test -p orin --all-features --test desktop resources -- --ignored --test-threads=1` three times with
   `ORIN_TEST_BINARY` set; read every `BUDGET` line.
3. If the signed-out idle CPU is still over, profile it (which thread wakes, how often) and fix the wake-up, with a
   `regression` test.
4. Run `cargo test -p orin --all-features --test desktop desktop_real -- --ignored --test-threads=1` through the
   scheduled task, including `desktop_real_account_form`.

### Tests
- The runs above; a fix in step 3 adds its own test beside `crates/app/orin/tests/rendered/resources/idle.rs`.

### Docs
- `docs/design-decisions.md` row 8: the quiet-machine figures. Changelog only if step 3 changes code:
  "Orin uses less CPU while idle".

### Done when
- [ ] Three runs on a quiet computer have every budget within its limit.
- [x] Every `desktop_real` test passes, and the scheduled task is gone.

## 103. End every cut name and path with an ellipsis

**Why:** a name or path longer than its row is cut wherever the row ends, often through a letter, so it looks broken
and nothing says there is more. The project menu on macOS shows it: `/private/tmp/orin-tests/.tmpHm` and half a `C`.
`theme::clipped` was written before `theme::ellipsized`, which ends a cut text with "…" and is used in the agents' rows.
**Goal:** a text that doesn't fit its row ends with "…" everywhere, and one that fits looks as it does today.

### Behaviour
- A text that fits is drawn in full, without "…".
- A text that doesn't fit ends with "…", never through a letter, at 100% and at the largest text size.
- What stands at the right of the row (a shortcut, a count, a close button) keeps its place and its full width.

### Out of scope
- Shortening a path in the middle, and new tooltips.

### Implementation
1. `crates/ui/shared/src/theme/elements.rs`: make `clipped` fill the remaining width (`flex_1`) around the shortened
   text that `ellipsized` draws, and rewrite its doc comment, which says GPUI can't do it. Its callers then need no change.
2. `crates/ui/workspace/src/menus/entry/look.rs`: the entry's second text cuts itself with `overflow_hidden` and
   `whitespace_nowrap`; draw it with `theme::ellipsized`, keeping its colour and its place.
3. Look at every caller (`grep -rn "clipped(" crates/ui`) for one that sets `flex_1` or a width again, and remove the repeat.

### Tests
- `crates/ui/shared`: a short text keeps its natural width and has no "…"; a long one is no wider than its row.
- Rendered: record the pictures that change on Windows, and on Linux and macOS with
  `gh workflow run ci.yml --ref <branch> -f record=true`; look at each one before committing it.

### Docs
- Changelog, Fixed: "Fixed long names and paths in lists and menus cut through a letter: they end with "…" now".

### Done when
- [ ] No caller of `clipped` cuts a text through a letter, seen in the pictures of the three systems.
- [ ] The rendered tests pass on Windows, Linux and macOS.
