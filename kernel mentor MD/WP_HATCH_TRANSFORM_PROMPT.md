# Coding-agent prompt — H1: hatch transform completeness (rotate / scale / mirror)

`cad_app/src/app.rs`. Completes the `eb4e36c` hatch-move fix. Tool-state → **[LOG]**.
(Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: your `eb4e36c` fix made **move** carry a hatch's boundary — but it's wired
> ONLY into `apply_move`. **Rotate / scale / mirror of a hatch are still no-ops**
> (`Geom::Hatch` transforms are kernel no-ops — a hatch has no geometry of its own;
> it IS its boundary). Your own doc-comment on the helper already says this: *"any
> transform (move/rotate/scale/mirror) of a hatch must also transform them."*
> Finish it. Anchor by symbol.
>
> **The helper is correct — reuse it, don't rewrite.** `move_targets_with_hatch_boundaries`
> (app.rs:7849) resolves the selection + the boundary dobjects of any selected hatch,
> **de-duplicated** via a `seen` HashSet (so selecting a hatch AND its boundary can't
> double-transform it) and skipping dangling handles. Mentor-verified.
>
> **1. Rename it** — it's no longer move-specific:
> `move_targets_with_hatch_boundaries` → **`transform_targets_with_hatch_boundaries`**
> (update `apply_move`'s call at ~:7828 and the doc-comment accordingly).
>
> **2. Wire it into the IN-PLACE transforms** (these currently iterate
> `self.selection` directly):
> - `apply_rotate` (~:19805 — `let n = self.selection.len(); for &i in &self.selection { … rotated(pivot, angle) }`)
> - `apply_scale` (the in-place sibling)
> - `apply_mirror`'s **in-place** branch (`keep_original == false`)
> Replace the `self.selection` iteration with the widened target set, exactly as
> `apply_move` does. Result: rotating/scaling/mirroring a selected hatch now moves
> its boundary, so the fill actually transforms.
>
> **3. RULING — do NOT widen the COPY branches.** `apply_rotate_or_copy` (~:19857)
> when `rotate_copy` is on, `apply_scale_or_copy` when `scale_copy` is on, and
> `apply_mirror` when `keep_original` is true all build `sources` from
> `self.selection` and go through `duplicate_dobjects`. **Leave those on
> `self.selection`.** Widening them would change the semantic the dokkandar merge
> deliberately documented: *"a boundary handle pointing outside the duplicated set is
> left alone — a hatch copied alone still references the original boundary"*
> (`duplicate_dobjects` only remaps handles INSIDE the duplicated set). That's an
> intentional behaviour, not a bug. **Mentor ruling: keep it.** If you think it's
> wrong, say so — don't change it unilaterally.
>
> **4. Watch the history count.** The in-place paths report `n` (e.g.
> `"⟳ rotate: {n} dobject(s)"`). With the widened set, `n` will now include pulled-in
> boundaries. Pick whichever reads better for the user and be consistent with what
> `apply_move` does today — just don't report a count that contradicts what was
> actually transformed.
>
> **Tests (`cad_app`):**
> - **Rotate a lone hatch:** selection = [hatch only] → `transform_targets_with_hatch_boundaries()`
>   includes its boundary index, and after `apply_rotate` the BOUNDARY's geometry has
>   rotated (the fill follows). Same idea for scale + in-place mirror (at least one
>   of the three end-to-end; the helper covers the rest).
> - **Dedup (the important one):** selection = [hatch, its boundary] → after
>   `apply_rotate`, the boundary is rotated **exactly once** (not twice). Assert the
>   resulting geometry equals a single rotation, not a double.
> - **Copy semantic preserved:** with `rotate_copy` on and only a hatch selected, the
>   copy path still uses just the selection (the copied hatch keeps referencing the
>   original boundary) — assert the boundary was NOT duplicated.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new tests pass; suite green
> ```
> Runtime (owner): select a hatch, ROTATE it → the fill rotates (not a no-op); same
> for scale and mirror; select hatch+boundary and rotate → it rotates once (not 2×).
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (tool-state — transform target
> resolution). Commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. Report back: the rename, which in-place paths you
> wired, confirmation the copy branches were left alone, how you handled the history
> count, and the test results (esp. the dedup one). If an in-place path resolves its
> targets differently than `apply_rotate` does, re-anchor and ask the kernel mentor.
>
> *(Mentor note: verified — `transform_targets_with_hatch_boundaries` (7849) dedups
> via `seen` and skips dangling handles; `apply_move` (7819) uses it at 7828, but
> `apply_rotate` (19805) / apply_scale / apply_mirror iterate `self.selection` raw →
> hatch transform is a no-op there. Copy branches (19867 `duplicate_dobjects`) stay
> on the selection to preserve the documented copy-alone semantic.)*
