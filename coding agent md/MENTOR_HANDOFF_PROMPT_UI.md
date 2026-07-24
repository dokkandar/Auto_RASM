# UI-mentor handoff prompt — 2026-07-24 (glyphs + pickers + command-pill UI SHIPPED)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
frames this batch as **finished/shipped UI** and asks the UI mentor to reconcile
their `mentor MD/` design docs to it — not to re-open the designs. (A separate
`MENTOR_HANDOFF_PROMPT.md` covers the kernel/arch mentor.)

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has **shipped and owner-verified** a
large UI batch (branch `windows-ui-session-2026-06-20`, pushed through `5e28ab7`
on `HSI-Lighting/RUST-AutoRASM`). Treat it as **final/done, not a proposal** —
reconcile your `mentor MD/` docs to the shipped reality.

**Read first (coding-agent side, source of truth for what shipped):**
- `coding agent md/MENTOR_UPDATE_FROM_CODING_AGENT.md` **§10 + §11** — batch summary
  (§11.3 is the glyph/picker UI work).
- `coding agent md/PROJECT_REVIEW.md` — top banners (2026-07-23 (c) → 2026-07-24 (e)).

**Shipped UI — now the ground truth:**

1. **File / Quick-Access glyphs** (`FILE_GLYPHS_MENTOR.md`) — the 1.6px
   `paint_qat_icon` is retired; New·Open·Save·Save As·Import·Undo·Redo draw in the
   0.75 line-art family via `paint_qat_icon(painter,r,act,tone,accent)`. Menus flat
   grey (`accent=false`); the category bar tints ONE identity element cyan; Undo/Redo
   stay tone. NEW Import glyph; Undo/Redo = the owner's `undo copy.svg` contour as a
   thin outline. **DEVIATION (owner):** drop the spec's `r.shrink(0.07)` inset and
   magnify the content so a File glyph fills the SAME envelope as a Draw glyph; the
   category-bar glyph box is 20×20 (matches the Zoom/Dim rail). → update
   `FILE_GLYPHS_MENTOR.md` §1/§5 to "fill the Draw/Modify envelope."

2. **View / Zoom glyphs** (`VIEW_GLYPHS_MENTOR.md`) — shared magnifier badge on every
   View glyph (cyan on rail / tone in menu via a new `accent` param on
   `paint_zoom_icon`); motifs per §2 (Extents fit-arrows, Window dashed marquee,
   **Previous = two stacked frames** not an arc, **Reset = viewport+crosshair+dot**
   not a house, Selected gains the badge); NEW `ZoomIcon::All`; `MenuIcon::Zoom`;
   View menu rows all show glyphs with a **Zoom All** row added (order
   Extents/All/Window/Previous/Reset). **DEVIATION (owner, same as File):** map the
   24-box CONTENT WINDOW to fill the box (glyphs match the other rail/menu glyphs),
   not the literal 86% inset. → update `VIEW_GLYPHS_MENTOR.md` §3.

3. **POINT-style picker** (`POINT_STYLE_MENTOR.md`) — all 8 PDMODE styles render at
   every canvas site (`paint_point_style`), Size % (PDSIZE). Draw-rail ▾ on the
   Point glyph opens the picker flyout: caption + **4×2 tile grid** (0.75 line-art,
   hover=surface-2, current=2px cyan) + a **Size % slider/value** row; picking
   applies to new points AND the current selection; stays open, closes on
   click-outside. A `[ Style ]` **pill chip** opens it too, with the current style
   shown in the live prompt. → record the shipped picker as authoritative.

4. **Rail hover affordance (owner request, note in `CANVAS_RAIL_MENTOR.md`).** The
   draw-rail's cyan hover bar, rotated to the horizontal canvas rail as a **2px
   ACCENT underline** under the hovered icon — applied to BOTH the zoom and dimension
   rails (shared `render_canvas_rail`).

5. **Command bar** — the history **log** above the pill is now a read-only
   *selectable* label (drag-select + Ctrl+C; left-aligned, bottom-anchored). NOTE:
   the pill's **live-prompt text stays non-selectable** (its clickable chips
   conflict with drag-select) — document that only the log is selectable.

6. **Command-pill live prompts (COMMAND_BAR_MENTOR.md).** The rule from §10.3 is now
   applied consistently to WALL, POINT, MOVE/COPY, ROTATE: glyph + NAME + step +
   `<state note>` + `[ Word ]` chips; **no "Esc/Enter cancels" text**; sub-commands
   are single-word chips; live state shown as `<note>`. New behaviours to fold in:
   - **"Type a value OR pick two points"** for every scalar prompt (width/distance/
     radius/edge-length/pen-width) — a typed value and a 2-point canvas measure feed
     the same handler, with a live rubber-band + readout.
   - **A finished operation deselects** (move already did; rotate now matches) — the
     objects read as "fixed," no lingering grips.
   - Mislabel fixed: WALL "corners" → **Centerline** (`WlCnL` draws the dashed wall
     centerline, not corner-joins).

**Still yours to design (Text dialog, unchanged):** issues **#1 (header
edge-to-edge), #4 (height/scroll rule), #6 (dialog stacking model)**. Issues
#2/#3/#5 remain resolved (see §10). The only remaining text FEATURE is
**Increment 3 = justify**.

**Do:** reconcile `FILE_GLYPHS_MENTOR.md` (item 1), `VIEW_GLYPHS_MENTOR.md`
(item 2), `POINT_STYLE_MENTOR.md` (item 3), `CANVAS_RAIL_MENTOR.md` (item 4), and
`COMMAND_BAR_MENTOR.md` (items 5–6) to the shipped reality. **Do not** edit code or
`coding agent md/`. Note anything you'd design differently for the owner.
