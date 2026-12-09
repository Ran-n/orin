<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 12:19:34.514712
+ Revised: 	2026/12/02 16:35:34.097906
-->


# Orin — Vision

[README](../README.md) · **Vision** · [User guide](user-guide.md) · [Development guide](development.md) · [Design decisions](design-decisions.md)

Orin is an **agent-first development environment** by **Breren**: a native desktop workspace for developers
who mostly direct AI coding agents rather than write code by hand.

**Tagline: From intention to creation.**

## The Problem

Traditional IDEs are built around the code editor. The AI agent is added as a side panel or a separate terminal.
Developers who work mainly through agents end up arranging their work around the editor instead:

- Each agent CLI — Claude Code, Codex, Gemini CLI — runs in its own terminal window, with no shared view of what each one is doing.
- Following several agents at once means switching between windows and scrolling through raw terminal output.
- Reviewing an agent's changes means switching again to a separate editor, diff tool, or Git client.
- The tools that do centre on agents are usually tied to a single vendor, or are heavyweight applications.

## What Orin Is

Orin puts the agents at the centre and arranges everything else around supervising them.
The developer directs the work, reviews the results, and manages the project.

| Workspace area | Purpose |
| --- | --- |
| **Agent Workspace** | The centre of the application: hold conversations, delegate tasks, and supervise several agents at once |
| **Review: Files** | Navigate the project's folders and files |
| **Documents** | Inspect files, changes, and diffs, and edit files directly whenever a manual change is needed |
| **Terminal** | Run commands and interact with the development environment |

## What Sets Orin Apart

- **Supervision first.** Orin is designed for watching, comparing, and reviewing several agents' work at once,
  not as an editor with a chat panel attached.
- **Vendor-neutral.** The developer starts one agent, Orin, whose model picker spans every signed-in engine:
  Claude (Claude Code), ChatGPT (Codex) and Gemini (Gemini CLI), so the developer still chooses the best model for
  each task without thinking about which CLI runs it.
- **Uses the CLIs you already have.** Orin runs the agent CLIs the developer has already installed and signed in to.
  It adds no model or subscription of its own; an Orin account is optional, never required.
- **Chats beside the work.** A question that has nothing to do with the project opens a chat with Orin in a window of
  its own, without a project, while the project's agents go on.
- **Native and light.** Orin is written in Rust with GPUI rather than a browser runtime, prioritizing fast startup
  and low memory and CPU use while agents stream output, held to written budgets that tests check before
  every release ([design decisions](design-decisions.md#implementation-status-of-open-areas), row 8).

## An Example Session

This is the experience Orin is built around. Each step works today; [Using Orin](user-guide.md#using-orin) describes them in detail.

1. The developer opens a project and starts two Orin sessions: one on a GPT model for a bug fix, one on a Claude
   model for a new test suite, each chosen from the same model picker.
2. Both sessions appear in the Agent Workspace, each showing its model, its status and recent activity.
3. One agent stops to ask a question. The developer answers it without losing sight of the other.
4. When an agent finishes, the developer opens its changes in the review, reviews the diff, and fixes a line by hand.
5. The developer runs the test command in the Terminal, then sends the agent its next instruction.

## Scope

**In scope:** a desktop application for Windows, Linux, and macOS, offering the four workspace areas above.
That includes a working code editor for manual changes, which supports agent-driven work rather than replacing it.

**Out of scope:**

- Web and mobile applications
- Orin's own AI model or agent service. Orin coordinates existing agent tools. An Orin account is optional and never required.
- Replacing a full IDE's feature set. Language tooling beyond what reviewing and small edits require is not a goal.

## Philosophy

Traditional IDEs are built for humans writing code. **Orin is built for humans directing intelligence that writes code.**

Its priorities are speed, simplicity, minimal resource consumption, and efficient agent supervision.

**The developer directs. Orin executes.**

## Name & Etymology

**Orin** is an invented name built from two Galician words:

- **Or** — from *orixe* (origin): the beginning of an idea, creation, or project.
- **In** — from *intelixencia* (intelligence): reasoning, autonomy, and the ability to turn ideas into reality.

Together, **Orin means "Intelligence at the Origin of Creation"**: human intention starts the work,
and artificial intelligence carries out the implementation.

The [logo and mascot](../assets/branding/orin-mascot.png) is a germinating **landra** (acorn): a small beginning that holds the potential for growth.

## Status

Orin is in early development, with [downloads](../README.md#download-and-install) for Windows, Linux, and macOS. See the [user guide](user-guide.md#current-availability) for what is currently available,
and [design decisions](design-decisions.md) for the approved technical direction and the decisions still open.
