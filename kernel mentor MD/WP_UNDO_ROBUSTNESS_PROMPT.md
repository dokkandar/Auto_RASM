# Coding-agent prompt — B13 / WP-undo-robustness: rollback state cleanup + do_undo cache invalidation

`cad_app/src/app.rs`. Farzad §2 remainder. Tool-state/undo → **[LOG]**. (Kernel
mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: two undo-robustness fixes (farzad Bugs §2). Anchor by symbol. (A third
> farzad §2 item — hatch-preview snapshot interleave — is DEFERRED to a separate
> batch; do NOT touch the hatch preview here.)
>
> **FIX 1 (primary, MEDIUM) — error-rollback paths leave derived state stale.**
> When a modify op fails after snapshotting, it rolls back with the inline pattern
> ```rust
> if let Some(prev) = self.undo_stack.pop() { self.doc = prev; }
> ```
> — there are **15 such sites** (grep `undo_stack.pop() { self.doc = prev`). They
> restore `self.doc` but do NOT set `index_dirty` / `gpu_dirty` or clear
> `intersections`, so the spatial index (and GPU + cached intersections) stay stale
> and can serve WRONG results until the next unrelated mutation rebuilds them.
> **Fix:** add a helper
> ```rust
> fn rollback_doc(&mut self) {
>     if let Some(prev) = self.undo_stack.pop() {
>         self.doc = prev;
>         self.intersections.clear();
>         self.index_dirty = true;
>         self.gpu_dirty = true;
>     }
> }
> ```
> and replace each of the 15 inline occurrences with `self.rollback_doc();`. **Check
> each site** before replacing: if the block does MORE than `{ self.doc = prev; }`
> (extra state cleanup, a status push, etc.), preserve that — call `rollback_doc()`
> then keep the extra lines. If a site ALREADY sets `index_dirty`/`gpu_dirty` right
> after, that becomes redundant (harmless) — you may drop the now-duplicate lines.
> Do NOT touch the offset-`u` internal-undo (that's B12, already correct) or
> `do_undo` itself (that's FIX 2).
>
> **FIX 2 (minor) — `do_undo` doesn't refresh content-keyed caches.** `do_undo`
> (~:15390) restores a prior doc and sets `index_dirty`/`gpu_dirty`/clears
> `intersections`/`selection`, but the **raster-underlay texture cache** (keyed by
> `underlay_sig`, ~:1624, rebuilt by `sync_underlay_textures` when the sig changes)
> can be stale for one frame after an undo that changed `doc.raster_images`.
> **Fix:** in `do_undo`, after `self.doc = prev`, force the underlay textures to
> re-sync — e.g. reset `self.underlay_sig` to a sentinel that guarantees
> `sync_underlay_textures` rebuilds next frame (or call the resync directly if it's
> safe to call there). This removes the one-frame stale-texture flash farzad noted.
> If you find any OTHER content-derived cache that `do_undo` leaves stale (farzad
> also mentioned "block lookups" — verify whether a persistent block-lookup cache
> actually exists; if it doesn't, note that and skip it), invalidate it the same
> way. Do the same in `do_redo` if it has the symmetric gap.
>
> **Tests (`cad_app`):**
> - FIX 1: after a `rollback_doc()` call, assert `index_dirty == true` and
>   `intersections` is empty (drive the helper directly, or a modify op whose
>   failure path rolls back). The invariant: a rollback leaves the derived state
>   marked stale.
> - FIX 2: if unit-testable, assert `do_undo` resets `underlay_sig` (or triggers the
>   resync); otherwise state it's review-verified (the egui texture path needs a
>   context).
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new tests pass; suite green
> ```
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (tool-state/undo). Commit locally
> only — **do NOT push** unless the owner says so; `dokkandar` is **fetch-only**.
> Report back: the count of rollback sites converted (expect ~15) and any that
> needed extra-cleanup preservation; whether a block-lookup cache existed for FIX 2;
> and the test results. If the rollback pattern has variants the grep missed, or a
> site's block does something you're unsure about, STOP and ask the kernel mentor.
>
> **Out of scope (deferred — do NOT do here):** the hatch-preview snapshot
> interleave (`hatch_preview_snap` interacting with a mid-preview `snapshot_doc`) —
> tracked separately as B13b.

---

*Mentor note: verified — 15 `undo_stack.pop() { self.doc = prev` rollback sites lack
derived-state invalidation; `do_undo` (15390) sets index/gpu/intersections but not
the `underlay_sig` texture cache (1624). No persistent block-lookup cache found
(farzad's "block lookups" is likely moot — have the agent confirm). Hatch-preview
interleave deferred to B13b.*
