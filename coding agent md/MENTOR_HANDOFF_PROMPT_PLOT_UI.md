# UI-mentor handoff prompt — 2026-08-04 (Plot dialog + Preview window, SHIPPED + PUSHED)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
hands over the **Plot dialog + Print-preview window** UI, which iterated across
several owner rounds and is now **built, owner-verified, and PUSHED** (so the
mentor can pull it, unlike the earlier local-only batches). It asks the mentor to
**reconcile the design docs to the shipped reality**. The plot *pipeline* changes
(clip / dashes / lineweight / curves) are the **kernel/arch mentor's** — see the
fence at the bottom.

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has **built + owner-verified** the
Plot dialog and a new Print-preview window on branch
`windows-ui-session-2026-06-20`, and it is now **PUSHED** to
`HSI-Lighting/RUST-AutoRASM` (commits `…ee847fa`, pull to see it). Treat it as
**final/done, not a proposal** — please **reconcile your design docs to it**.

**Read first (ground truth for what shipped):**
- **`coding agent md/PLOT_MENU.md`** — the living as-built spec for the Plot
  dialog + Preview window (update-in-place, one MD per menu).
- `coding agent md/PLOTSTYLE_EDITOR_MENU.md` — the Plot Style (CTB) editor.
- The design spec these reconcile against: `kernel mentor MD/PRINT_PLOT_MENTOR.md`
  `§5` (Plot dialog) + `§8` (editor), and `DIALOG_STANDARD_MENTOR.md` for the
  shared field primitives.

## Shipped UI — now the ground truth

### 1. Plot dialog (`render_plot_dialog`)
- Standalone floating window, DIALOG_STANDARD chrome, header **"Plot"** +
  owner Close-×. **Fixed 724px, two columns** split by a vertical hairline.
- **UPPERCASE section headers** with a hairline above each (DESTINATION /
  AREA & SCALE / PEN & QUALITY / OPTIONS / PREVIEW / ORIENTATION / COPIES /
  PAPER SIZE).
- **Every field = the Inspector's `pp_box` / `pp_num_field` (24px)** — same
  primitive, same height/font. Checkboxes = cyan square + white check.
- **DESTINATION**: Printer `PDF (cad_plot)`; ☑ Plot to file + muted hint
  "choose folder + name on Plot" (**no standalone Browse** — see the flow).
- **AREA & SCALE**: What-to-plot `Extents / Window / Display`. Window → a **Pick
  window <** button + a **Preview** button **right next to it** (owner rule; for
  Extents/Display the Preview button sits on the row below What-to-plot). **Fit to
  paper** shows a live `1 <unit> = N units` readout; a **mm / inch unit dropdown**
  (default mm) drives the readout / ratio / offset. Center + X/Y offset (chosen
  unit).
- **PEN & QUALITY / OPTIONS**: plot-style popup + editor pencil; object-lw /
  plot-styles / scale-lw toggles; honest greys for the C-2 items.
- **RIGHT column PREVIEW pane** (`plot_preview_paint(full=false)`): the sheet +
  printable margin + a **single red footprint rectangle** = the plotted area's
  proportion + position on the paper (**nothing rendered inside** — this pane is
  the paper-layout indicator only). Width label under the sheet; **height label
  rotated 90° with a `mm` suffix**. Paper-size dropdown **lists each size's mm
  dimensions** (`A4    210 × 297 mm`).

### 2. Print-preview window (`render_plot_preview_window`) — the "Preview" button
Standalone window (DIALOG_STANDARD chrome, "Print preview · <paper> · W×H mm" +
Close-×). A large preview box renders the **real plotted output** — geometry with
pens, linetype dashes, and the window clip, EXACTLY as it prints (same
`cad_plot::build_scene`). Footer: muted "This is exactly what will print." +
**Close** + accent **Confirm — Plot** (→ proceeds to write + open the PDF). This
is the content preview; the dialog's small pane is only the paper-layout
footprint.

### 3. Flow — Plot → Save → open
Pressing **Plot** (or **Confirm — Plot**) opens the **Save dialog** (choose folder
+ file name; Format = **PDF (\*.pdf)**), writes the PDF, then **opens it in the OS
viewer**. The Window pick draws **only the red rubber-band** (the blue/green
selection marquee is suppressed during the pick).

## What we'd like from you
1. **Reconcile** `PRINT_PLOT_MENTOR §5` (Plot dialog) + `§8` (editor) to
   `PLOT_MENU.md` / `PLOTSTYLE_EDITOR_MENU.md` — the shipped layout is the design
   now (owner-approved, iterated to match the mockup).
2. Confirm the **24px `pp_box` field standard** (already codified in
   `DIALOG_STANDARD_MENTOR §3`) holds across this dialog. **Open exception:** the
   Plot Style editor still uses stock egui widgets (not `pp_box`) — flag/track a
   sweep (`PLOTSTYLE_EDITOR_MENU §9`).
3. Flag any spacing / label / hierarchy polish — especially the new **Preview
   button placement** and the **two preview surfaces** (footprint pane vs full
   Preview window), which are the newest owner decisions.

## Not for you this batch (kernel/arch mentor — `PRINT_PLOT_MENTOR`)
The plot **pipeline** work is `cad_plot` / kernel, not UI: window **clip**
(Liang-Barsky / Sutherland-Hodgman), **linetype dashes**, **lineweight accuracy**
(0.00/Default → thin 0.1 mm, distinct from 0.25; the kernel `DEFAULT_LINEWEIGHT_MM
= 0.25` vs UI-0.00 mismatch is theirs to reconcile app-wide), the **empty-PDF**
stroke floor, and **smooth curve tessellation**. Those go via
`MENTOR_HANDOFF_PROMPT.md`.
