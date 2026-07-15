# Legacy command rails — archived reference

**Date:** 2026-07-09 · **Snapshot commit:** `bd00eec`

These are the **old horizontal-grid Draw + Modify command rails** (icon grid +
names panel, with `+` add-popup / right-click remove / drag reorder / method ▼
corner), as they existed in `cad_app/src/app.rs` before the **vertical Draw rail
redesign** specified in `mentor MD/DRAW_RAIL_MENTOR.md`.

## Files
- `legacy_command_rails.rs.bak` — verbatim snapshot of the rail source:
  `render_command_rails`, `rail_inner`, and the helpers `rail_flyout_items`,
  `rail_icon_btn`, `RailDnd`, `text_button`. Extension is `.rs.bak` so it is
  **not part of the module tree and not compiled** — retained for review only.

## Status
- **Superseded by** `mentor MD/DRAW_RAIL_MENTOR.md` (new vertical, left-locked,
  icon-only Draw rail).
- The **Draw** rail was unwired from the live app and rebuilt per that spec.
- The **Modify** rail has **not** been redesigned yet; it still runs live from
  `render_command_rails()` + `rail_inner()` in `app.rs` (unchanged) until its own
  redesign pass. This snapshot is the reference for that future work.
- The intact original also lives in git history at commit `bd00eec`.
