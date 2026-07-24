# Kernel-mentor handoff prompt — 2026-07-24 (command-pill sweep + POLYGON/POINT SHIPPED)

Paste the block below into the **kernel/architecture mentor** session. It frames
this batch as **finished/shipped work** and asks the mentor to reconcile their
authoritative docs to it (and to log/accept the two additive parser edits) — not
to re-open the designs.

---

You are the kernel/architecture mentor for RUST-AutoRASM. The coding-agent session
has **shipped and owner-verified** a large batch (branch
`windows-ui-session-2026-06-20`, pushed through `c378c53` on
`HSI-Lighting/RUST-AutoRASM`). Treat all of it as **final/done, not a proposal** —
your task is to reconcile your authoritative docs to the shipped reality and to
confirm/log the two kernel-parser edits, not to re-open the designs.

**Read first (coding-agent side, source of truth):**
- `coding agent md/MENTOR_UPDATE_FROM_CODING_AGENT.md` **§11** (2026-07-23 → 07-24)
  — this batch, with §11.1 = the only kernel/parser touches.
- `coding agent md/PROJECT_REVIEW.md` — top banners (2026-07-23 (c) through
  2026-07-24 (e)).
- `coding agent md/KERNEL_EDITS.md` — the command-line/tool-state behaviour log.

**KERNEL / PARSER — the ONLY kernel touches (additive, backward-compatible):**
1. **`ToolKind::Polygon` + `parse("polygon"|"pol") → SetTool(Polygon)`** — the new
   AutoCAD POLYGON tool. **No new geometry type**: a polygon commits as a CLOSED
   `Polyline` (one LWPOLYLINE), exactly like RECTANG. Question for you: is keeping
   POLYGON a Polyline (vs. a first-class kernel entity) acceptable long-term? (I
   believe yes — DXF/DWG round-trip is cleaner as LWPOLYLINE.)
2. **`parse_point`: bare `point`/`po` now returns `SetTool(ToolKind::Point)`** (was
   `Err("usage: point x,y")`, so the command never entered the interactive tool).
   `point x,y` still adds a point directly. Mirrors `parse_polyline`.
   → Please **log both in `KERNEL_EDITS.md`** and confirm they're within the
   command-line exception. Nothing else touched the kernel/geometry/format.
   `Point { style:u8 /*PDMODE*/, size:f32 /*PDSIZE*/ }` fields already existed and
   are now fully used (render dispatch + Size % + style picker).

**Behaviour patterns established (fold into the command-bar / interaction spec):**
3. **Generic "type a value OR pick two points"** for every scalar prompt
   (`scalar_pick_label` + `value_pick_click`): a typed value and a 2-point canvas
   measure feed the SAME handler. Armed for rect fillet/chamfer/dim, fillet/chamfer
   tools, polygon width & edge-length, wall thickness. Live rubber-band + readout.
4. **Command-state registration rule (GOTCHA worth documenting).** Any multi-step
   command driven by a state field (not `self.tool`) must be added to
   `any_edit_active`, `any_command_active`, and `supersede_active_command`, and its
   click intercept keyed on the STATE — else the frame-end wipes its live prompt and
   clicks misroute (bit POLYGON during wiring).
5. **F8/CARD mute list** (`apply_constraints`): CARD is muted for point picks where
   an H/V lock breaks the geometry — rectangle opposite corner, ELLIPSE/ELLIPSE-ARC
   axis picks, CIRCLE 3P/2P points-on-circle. Same fn feeds commit + ghost.
6. **Op completion deselects.** Move already cleared the selection on apply; ROTATE
   now matches (`apply_rotate` + rotate-copy). Please make **"an operation that
   commits → clears the selection"** the documented rule (so finished ops read as
   "fixed", no lingering grips / Esc).
7. **Command-pill hygiene:** no "Esc/Enter cancels" text anywhere; sub-commands are
   `[ Word ]` chips, live state shown as `<note>`. Fixed a mislabel — WALL
   "corners" → **Centerline** (`WlCnL` = the dashed wall centerline, not corner-join).

**UI (the UI mentor owns these — cross-reference `MENTOR_HANDOFF_PROMPT_UI.md`):**
File/Quick-Access + View/Zoom glyph redesigns, POINT-style picker, rail-hover accent
underline, and the read-only *selectable* command log. Two owner-directed glyph
**sizing deviations** are recorded there (fill the 24-box content window, not the
literal 86% inset).

Do not touch code or `coding agent md/`. When done, reflect the reconciled state in
your `kernel mentor MD/` files, log the two parser edits, and note anything you'd
decide differently for the owner. The only remaining text feature is
**Increment 3 = justify** (`HAlign::Justify` — kernel enum, u8 serialise,
backward-compatible — still awaiting your ruling).
