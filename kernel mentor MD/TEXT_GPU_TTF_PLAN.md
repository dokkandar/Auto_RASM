# TEXT — GPU/TTF rendering plan (RUST-AutoRASM)

**Author:** coding agent · **Date:** 2026-07-21 · **Status:** implementing (P0).
Corrected port of `auto_rasm`'s `text-guide.md`. Owner scope decision:
**full capability incl. Arabic/bidi.**

Goal: replace the CPU egui `painter.text` (app.rs:35587) with real TTF fonts,
outline/fill modes, true rotation, multi-line, and bidirectional (Arabic)
shaping — while keeping the CPU path as a fallback.

---

## Corrections to the source guide (why this plan diverges)

1. **No new GPU pipeline.** The guide adds a whole `GpuTextPipeline`. Our
   `gpu.rs` already has a **fill pipeline** (`FillVertex` = {x,y,color} triangle
   soup, non-instanced `glDrawArrays`) and a **line pipeline** (`LineInstance`).
   Glyph FILLS → `FillVertex` triangles; glyph OUTLINES → `LineInstance`
   segments. Reusing them means text is **automatically inside the B25 render
   cache** and needs almost no `gpu.rs` change.
2. **Glyph cache lives in the APP, not the kernel entity.** The guide puts
   `RefCell<GlyphCache>` on `cad_kernel::Text` — that breaks `Send`/`Sync`
   (Text is used by the spatial index + worker threads) AND creates a circular
   crate dep (`cad_text::TextVertex` inside `cad_kernel`, while `cad_text`
   depends on `cad_kernel`). Instead: an app-layer `HashMap<Handle, …>` cache,
   invalidated on edit. Kernel `Text` stays pure data.
3. **`cad_text` produces WORLD-space geometry** (already positioned/scaled/
   rotated/aligned), returned as plain `Vec<[Vec2;3]>` fills + `Vec<[Vec2;2]>`
   outlines. The app folds `world_offset` in when packing FillVertex/LineInstance
   (camera-relative, same as every other primitive). No `TextVertex` type needed
   in the kernel → no circular dep.
4. **Windows fonts.** Guide scans `~/.fonts` `/usr/share/fonts`. We enumerate
   `C:\Windows\Fonts` (+ per-user `%LOCALAPPDATA%\Microsoft\Windows\Fonts`), plus
   one embedded fallback TTF (Liberation/DejaVu, OFL/permissive).
5. **Keep CPU fallback + tiny-text skip.** `RenderMode::Cpu` and sub-pixel text
   still use `painter.text`. GPU path is additive.
6. **AA.** `FillVertex` triangles have no AA (fine for hatch, jaggy for small
   glyphs). Deferred to P3: MSAA on the offscreen, or coverage-AA. Acceptable to
   ship P2 without it for a first look.

---

## Crate wiring (no cycle)

```
cad_kernel (pure data: Text)  ◄── cad_text (TTF engine) ◄── cad_app
                                     rustybuzz + unicode-bidi + ttf_parser + lyon
```
`cad_text` depends on `cad_kernel` (for `Vec2`) ONE way. `cad_kernel` gains
nothing. `cad_app` depends on both.

---

## Phases (each compiles + is verifiable)

- **P0 — scaffold.** New `cad_text` crate + workspace member; public types
  (`RenderedGlyphs`, `FontManager`, `TextRenderer`) as compiling stubs. No
  behavior change. *(this commit)*
- **P1 — engine (headless).** Windows font enumeration + embedded fallback;
  `TextRenderer`: rustybuzz shaping (+ unicode-bidi runs for RTL), ttf_parser
  glyph outlines → lyon `FillTessellator` (NonZero = TrueType rule) for fills +
  flattened contours for outlines; per-(glyph,size) cache. Unit-testable, zero
  GPU/UI.
- **P2 — render (first visible).** App-layer glyph cache keyed by Handle;
  instance-builder `Geom::Text` arm emits fills→FillVertex + outlines→LineInstance
  in world coords; font from `TextStyle.font_name`. Keep CPU fallback. Single-
  line, left/baseline first.
- **P3 — quality + fields.** Per-entity fields on kernel `Text`
  (`fill_mode/line_width/bold/italic/font_name` override) + dialog/props wiring;
  alignment offsets; multi-line; **bidi/Arabic**; AA.
- **P4 — round-trip.** DXF/RSM read+write of the new fields (backward-compatible
  defaults); undo/redo; the guide's validation checklist as the gate.

Construction sites to touch when P3 adds fields (found P0): app.rs:11135,
app.rs:20475, dxf.rs:442, dxf.rs:1672, rsm.rs:919 (+ `Text::empty`). Use
`..Text::empty()` spread to stay non-invasive.
