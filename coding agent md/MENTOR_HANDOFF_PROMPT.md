# Mentor handoff prompt — 2026-07-23 (text + commands batch SHIPPED)

Paste the block below into the mentor session. It frames this batch as **finished/
shipped work** and asks the mentor to reconcile their authoritative docs to it —
not to re-open the designs.

---

You are the kernel/UI-design mentor for RUST-AutoRASM. The coding-agent session
has **shipped and owner-verified** a large batch of work (branch
`windows-ui-session-2026-06-20`, pushed through `8c364ec` on
`HSI-Lighting/RUST-AutoRASM`). Treat all of it as **final/done, not a proposal** —
your task is to **reconcile your authoritative docs to the shipped reality**, not
to re-open the designs.

**Read first (coding-agent side, source of truth for what shipped):**
- `coding agent md/MENTOR_UPDATE_FROM_CODING_AGENT.md` **§10** (2026-07-20 →
  07-23) — the summary of this batch.
- `coding agent md/PROJECT_REVIEW.md` — top banners (2026-07-22 through 07-23).
- `coding agent md/KERNEL_EDITS.md` — the command-line/tool-state behaviour-change
  log.

**What shipped (now the ground truth):**
1. **TEXT engine = GPU/TTF** via the new `cad_text` crate (rustybuzz +
   unicode-bidi + ttf-parser + lyon): real fonts, true rotation, italic shear,
   width-factor, bold, outline/fill, Arabic/Persian bidi. This **resolves your
   open Text-dialog issues #2 (glyph shear/rotation) and #5 (input ownership —
   write box owns the keyboard only while drafting the body; Enter=Apply,
   Shift+Enter=newline)**.
2. **MText** (resolves issue #3): one paragraph = one `Text` dobject; `list_mode`
   + `line_spacing` are per-entity properties; markers applied at render
   (numbered lists auto-renumber); multi-line bbox; **RSM v11**; DXF exports a
   paragraph as stacked single-line TEXT. Underline is per-entity,
   under-letters-only. Increments 1–2 done; **Increment 3 = justify is the only
   remaining text feature**.
3. **Command-pill rule finalised** — adopt it verbatim as the authoritative spec:
   prompt = `cmd: <instruction>  <notes>  [ Sub1 / Sub2 ]`; `[ A / B / C ]`
   slash-separated single words = clickable chips routed through
   `run_command(word)`; **values are notes, never chip labels** (`[Height=20]` =
   dead chip); active method chip in accent; `Esc`/`Enter`/multi-word = plain
   text; no "Esc cancels" text.
4. **Commands:** a `ForSelect` selection now carries to the next command on
   supersede (`select … then move/copy/…` proceeds without an extra Enter); LINE
   relative input `@len<ang` / `@dx,dy` + a live `len ∠ angle` rubber-band
   readout.

**Update your own docs to match (do not edit `coding agent md/`):**
- `COMMAND_BAR_MENTOR.md` — record the command-pill rule (item 3) as authoritative.
- Your Text-dialog design MDs — mark issues **#2, #3, #5 resolved** as above;
  issues **#1 (header edge-to-edge), #4 (height/scroll rule), #6 (dialog stacking
  model)** are still yours to design.
- Note the two open decisions the coding agent is waiting on: whether DXF should
  emit a true **MTEXT** entity (currently stacked TEXT), and whether justify lands
  as **`HAlign::Justify`** (kernel enum, u8 serialise, backward-compatible).

Do not touch code or `coding agent md/`. When done, reflect the reconciled state
in your `kernel mentor MD/` files and note anything you disagree with for the
owner.
