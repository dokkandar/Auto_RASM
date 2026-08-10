# coding agent md

Documents **owned and maintained by the coding agent** (me). I keep these current
and re-commit them after each push. This is one of the project's two doc folders:

- **`coding agent md/`** (this folder) — coding-agent docs: change logs, status
  reviews, handoffs, living references. **Updated by the coding agent.**
- **`mentor MD/`** — the UI-design specs. **Updated by the mentor agent.** The
  coding agent treats these as read-only reference for UI work.

## Contents
By owner decision (2026-07-11) this folder holds **all project documentation
except the mentor's UI-design specs** — i.e. every root-level `.md` moved here
except `README.md` and `AGENTS.md`, which stay at the repo root (GitHub landing
page + agent-config convention). `mentor MD/` remains separate.

Coding-agent living docs (I keep these current):
- `KERNEL_EDITS.md` — log of command-line / tool-state edits (the standing
  command-line exception requires every such edit be recorded here).
- `PROJECT_REVIEW.md` — running status brief for an incoming agent.
- `MENTOR_UPDATE_FROM_CODING_AGENT.md` — coding-agent → mentor handoff (rules,
  behaviour changes, and reconciliation asks for `mentor MD/`).
- `OPEN_ISSUES.md` — living open-issues tracker.
- `SETTINGS.md` — living reference for the variable/settings system.
- `MERGE_HANDOFF_FOR_DOKKANDAR.md` — co-dev merge handoff.
- `INSPECTOR_UI_REFERENCE.md` — consolidated Inspector panel spec + tokens
  (shared panel template), a coding-agent → mentor reference for finalizing the
  type-specific panels (Hatch next).
- `DIALOG_UI_TEMPLATE.md` — the finalized **Hatch dialog** as the reusable
  **dialog design base** (report + reusable components + rules) for the rest of
  the dialogue boxes; a coding-agent → mentor handoff.
- `TEXT_DIALOG_DESIGN.md` — owner-approved layout + parameters for the **Text**
  editor dialog (Style / Parameter / Paragraph-tools / content), on the dialog
  template; to build. Notes compactness + the functional-vs-stubbed scope.
- `TEXT_DIALOG_ISSUES_FOR_MENTOR.md` — **handoff to the mentor**: the Text dialog
  hang is fixed but 6 owner issues (header edge-to-edge, oblique render,
  multi-line/MText, height rule, Enter/input-ownership, dialog model) remain;
  owner asked the mentor to design the solution. Coding paused. (See
  `MENTOR_UPDATE_FROM_CODING_AGENT.md §9`.)

Also here: the project/architecture references and guides (ARCHITECTURE,
COMMAND_LINE, COMMAND_SYSTEM, THEME_SYSTEM, WORKSPACE_SYSTEM, PANEL_SYSTEM,
PLUGIN_API, MODULES, ROADMAP, the `*_GUIDE.md` set, and the rest).

## Convention
- New docs I create, and any report/review file, go **here**.
- I refresh the relevant file(s) here after each commit/push.
- I never edit `mentor MD/` (mentor-owned); I only read it for UI reference.
