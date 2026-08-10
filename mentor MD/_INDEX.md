# mentor MD — THE authoritative UI-design specs (single source of truth)

**The files in this `mentor MD/` folder are the ONLY authoritative UI-design specs.**
Read UI design **ONLY** from here. On **any** conflict, a `mentor MD/` doc **wins** — over
the foundational reference docs, and over **any** other / older / self-authored design doc
(which is **superseded**).

---

## The canonical set (read these for design)

| Doc | Owns |
|---|---|
| `METHOD_ACCESS_MENTOR.md` | method access (menu + palette); **shared flyout design §2.1** |
| `HEADER_STANDARD_MENTOR.md` | shared header foundation + Panel/Floating variants |
| `DIALOG_STANDARD_MENTOR.md` | **the shared dialog foundation** — shell, header+collapse, pp_section, value box, spec bar, method glyphs, angle dial, Apply button, live prompt, behaviours (base for ALL dialogs) |
| `MENU_DROPDOWN_MENTOR.md` | category dropdown menus — rows, metrics, icons §7, non-command rows §8, flyouts §9, positioning §10 |
| `INSPECTOR_DESIGN_MENTOR.md` | the Inspector panel |
| `COMMAND_REGISTRY_MENTOR.md` | the command registry |
| `SPEC_RAIL_MENTOR.md` | the Specs rail (current-spec rail in the menu bar) |
| `CANVAS_RAIL_MENTOR.md` | docked canvas icon-rails (Zoom, Dimension) — **THE reference for any new rail** |
| `DRAW_RAIL_MENTOR.md` | the vertical left draw tool rail (glyphs, method triangle, add picker, reorder) |
| `MODIFY_RAIL_MENTOR.md` | the vertical left modify tool rail — inherits ALL draw-rail rules; owns the 23 modify glyphs + order |
| `HATCH_DIALOG_MENTOR.md` | the Hatch dialog — Inspector-style panel (method glyphs, style grid, angle dial, scale/layer/color) |
| `COMMAND_BAR_MENTOR.md` | the command bar |

## Foundational reference (consulted, but mentor docs override where they overlap)

`THEME_SYSTEM.md` (tokens; icons §5.12; menus §5.10 superseded by MENU_DROPDOWN) ·
`WORKSPACE_SYSTEM.md` · `COMMAND_SYSTEM.md` · `PANEL_SYSTEM.md` · `PLUGIN_API.md` ·
`ARCHITECTURE.md` · `CONTENT_STYLE.md` · `INSPECTOR_DESIGN.md` (superseded by the MENTOR
version). Read these only when a mentor doc points to them.

---

## Rules for the implementer (coding agent)

1. **Read UI design ONLY from `mentor MD/`** (the set above). Do **NOT** read design from
   your own docs, notes, or older copies.
2. **On any conflict, `mentor MD/` wins.**
3. **Do not author or keep your own design docs.** Implementation *tracking*
   (PROJECT_REVIEW / OPEN_ISSUES) is fine — that's status, not design authority.
4. When a task names a file (e.g. `COMMAND_BAR_MENTOR.md §3`), read **that exact file** in
   `mentor MD/` — not a copy.
5. **Any prior / self-authored design doc that overlaps these is SUPERSEDED** — delete it
   or ignore it; never read design from it. If unsure whether a doc is authoritative, it
   is authoritative **only if it lives in `mentor MD/`**.
