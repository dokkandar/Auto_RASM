# HATCH MENU — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Hatch** dialog. Single
> hand-off artifact for the UI mentor — update THIS file on any Hatch change.
> Design authority: `mentor MD/HATCH_DIALOG_MENTOR.md` (mentor-owned, read-only)
> + `DIALOG_STANDARD_MENTOR.md` for the shell. NOTE: the older
> `coding agent md/HATCH_GUIDE.md` describes the retired modal design and is
> stale — this file supersedes it for the dialog UI.

- **Status:** shipped + owner-verified. Rebuilt as an Inspector-style docked
  panel with a **live on-canvas preview** (no confirm step).
- **Code:** `cad_app/src/app.rs` — `render_hatch_dialog` (~10708),
  `hatch_panel_body` (~10773), `hatch_style_grid` (~11567),
  `hatch_parameter_section` (~11631), `commit_hatch` (~11533),
  `render_hatch_live_preview` (~8894). Command: `Command::Hatch` (`hatch`).

---

## 1. Entry points
- Command **`hatch`** (bare, no args) → opens the panel (`hatch_dialog_open`,
  `hatch_running`), seeds boundary from the pickfirst selection, arms the
  last-used method. With args (`hatch <pattern> <scale> <angle>`) it skips the
  panel and applies directly.
- Draw rail glyph. Dockable Right (default) / Left; floats by default.

## 2. Window & chrome (DIALOG_STANDARD)
- `DockConfig` id `"hatch"`, title **"Hatch"**, `rail_header:true`,
  `collapsible:true`, width **264** (max 340), `flush_body:true`,
  `float_max_h_frac 0.9`. Body inner margin L/R 16, top 12, bottom 14.
- Shared dock rail header: **collapse chevron** (left) + **grip → right-click
  Close** (right). Close only via grip; chevron minimises to the header.

## 3. Method row
- Two glyph-only buttons (each `btn_w × 46`): **Select** (draw-rail cursor glyph)
  and **Pick point** (crosshair ±8 + centre dot, no square). Hover-only 20×20
  `SURFACE_3` backfill; name painted **beneath** in caption font.
- Active method = cyan glyph + cyan name — **except Pick point**, where the
  crosshair stays grey and only the **centre dot goes cyan** (owner rule).

## 4. HATCH STYLE section (`pp_section`, collapsible)
- Grid from `cad_kernel::patterns::PATTERN_NAMES` (incl. SOLID). **4 columns**,
  36px rectangular swatches, `ScrollArea` capped at 3 rows + a 12px right gutter
  so the floating scrollbar never overlaps the last column.
- Each cell: `SURFACE_0` fill, pattern via `paint_pattern_preview` (per-pattern
  normalised scale `hatch_swatch_ppu`); SOLID = filled block. Selected = 2px
  accent border + accent name; else 1px border.

## 5. PARAMETER section (`pp_section`, collapsible)
- Two columns (8px gap):
  - **Col 1 — Angle:** caption + `hatch_angle_dial` (the finalized `angle_dial`:
    24-tick ring, 0° right / CCW+, outer cyan **signed** sweep arc, centred
    frameless DragValue Mono-12 with `°` suffix, range −360…360, drag ring to
    set). Sized to align its bottom with col-2's three stacked fields.
  - **Col 2:** **Scale** value box (`hatch_num_box`, speed 0.01, 0.05…100) · 8px ·
    **Layer** spec bar (swatch + name + `pp_arrow` → layer popup, no label) · 8px ·
    **Color** spec bar (→ ACI picker, no label).

## 6. Apply / live prompt / preview
- **Apply** button: full width × 24, radius 12 (pill). Enabled = accent fill +
  `ON_ACCENT` text, shows `Apply  ({n} boundary)`; disabled = `SURFACE_2` +
  `TEXT_DISABLED`. Centred hint `Enter = Apply · Esc = cancel`.
- **Live command-bar prompt** (`hatch_prompt`): `hatch: {step}
  [ Select / Pick / Undo / Apply ]`, re-established each frame from
  `hatch_running`.
- **Live on-canvas preview** (`render_hatch_live_preview`): renders the fill
  directly on the armed boundary (or, in pick-point mode, the smallest region
  under the cursor) at ~165 alpha, updating with pattern/scale/angle/color.
- **Commit** (`commit_hatch` → `apply_hatch`): commits immediately, pushes the
  pre-hatch snapshot to undo, **keeps the panel open**, clears the committed
  boundary, keeps the method armed. **No confirm panel.** Esc drops the boundary
  but leaves the panel open.

## 7. Field-box spec
- Uses hatch-specific twins of the Inspector primitives — `hatch_num_box` and
  `hatch_spec_bar` — that replicate the exact look: **24px** (`PP_ROW_H =
  CONTROL_H`), `SURFACE_0` fill, **unclipped** 1px border, radius 4, Mono-12
  (`data_value`), 8px pad, `pp_arrow`. No height/font deviation; the only
  divergence is that they are **duplicate functions** rather than the shared
  `pp_box`/`pp_num_field` (candidate for unification).

## 8. Known deltas vs HATCH_DIALOG_MENTOR.md (for mentor reconciliation)
1. **"Maintain boundary" checkbox DROPPED** (mentor §2/§6 required it, default
   ON). Field `hatch_maintain_boundary` still exists but is unused (removal
   comment at app.rs ~28200).
2. **Method-button hover backfill is 20×20** (mentor said ~18×18); glyph cells
   46px tall.
3. **Confirm panel / "Choose Hatch Attributes" modal REMOVED** — live flow
   ships (`apply_hatch` commits + pushes undo). `render_hatch_confirm_panel`
   (~11713) is **dead code** (`hatch_confirm_open` never set).
4. **Debug window no longer auto-opens** (§7 fixed) — but a **stale comment** at
   the `hatch` dispatch (~7471) still claims it does; the called fn is the no-op.
5. Angle dial = finalized `angle_dial` (matches the mentor's as-shipped header,
   differs only from the doc's §4 draft text). Scale is a value box (slider
   gone), 0.05…100.

## 9. Deferred / open
- Unify `hatch_num_box`/`hatch_spec_bar` into shared `pp_box`/`pp_num_field`.
- Delete the dead confirm-panel + edit-mode code paths (or wire them).
- Pick-point live preview only covers the cheap single-region path; multi-
  primitive traced boundaries still hatch only on the confirming click.
- Pattern engine still the hardcoded 17-pattern catalog (`.pat` loader is infra
  only; `HatchPattern::Composite` + dashed line families unimplemented) — bounds
  what the style grid can show. Pattern-subsystem gap, not a dialog gap.
