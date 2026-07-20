# Findings for mentor — `add_window_selection` O(N²) dedup (P-Test #1 hotspot)

**Author:** coding agent · **Date:** 2026-07-20 · **Status:** fix implemented
locally, **awaiting mentor ruling** (pick-path change → per standing rule).
**Area:** `cad_app/src/app.rs::add_window_selection` (~:7969). App-layer
select session; touches no kernel code.

---

## 1. How it surfaced

The built-in **P-Test** benchmark (Tools ▸ Run P-Test) now emits per-step
`Instant` timings. On a 1.5M-dobject scene, a single **window-select of 465,360
dobjects** measured:

```
⏱ P-Test[select] add_window_selection (465360 sel) = 18,644 ms
```

For comparison in the same run: `generate_array+ensure_index` = 438 ms,
`apply_move` (incl `snapshot_doc` clone) = 133 ms, `doc_extents+zoom_fit` = 80 ms.
Selection is **140× a move** and dominates the whole workflow. This matches the
owner's manual dumps (a ~464k select sat 8–18 s with no events in the gap).

## 2. Root cause — quadratic dedup

The candidate set comes from `query_bbox` in **one** call (cheap). The cost is
the per-hit dedup inside the loop:

```rust
} else if !self.selection.contains(&i) {   // O(N) linear scan of the basket
    self.selection.push(i);
```

`Vec::contains` scans the growing `self.selection` for **every** hit, so a
fresh select of N hits is `∑ k ≈ N²/2`. For N = 465,360 that's ≈ **1.1 × 10¹¹**
comparisons — at release scan speed ≈ the 18.6 s observed. The `want_remove`
arm has the same shape (`iter().position()` + `Vec::remove`, both O(N) per hit).

Note: for a **fresh** window-select the basket is `clear()`ed first (line ~7992)
and `query_bbox` returns **unique** indices, so `contains` is not just slow — it
is **entirely redundant**.

## 3. Fix implemented (identical semantics)

Mirror the basket in a `HashSet<usize>` for O(1) membership; keep pushing to the
`Vec` in candidate order so contents **and order are byte-identical**:

```rust
let mut in_basket: std::collections::HashSet<usize> =
    self.selection.iter().copied().collect();
...
if want_remove {
    if in_basket.remove(&i) { changed += 1; }
} else if in_basket.insert(i) {           // insert() == "was not present"
    self.selection.push(i);
    changed += 1;
}
...
// removes: rebuild the Vec once, order-preserving — O(N), not O(N²)
if want_remove && changed > 0 {
    self.selection.retain(|x| in_basket.contains(x));
}
```

**Complexity:** O(N²) → O(N). **Expected:** 18.6 s → tens of ms (~500×).

## 4. Why this is safe (semantics argument)

- **Add path:** `in_basket.insert(i)` returns `true` iff `i` was absent — exactly
  the `!contains` predicate. Pushes still happen in candidate order → the basket
  Vec is identical element-for-element to before.
- **Remove path:** `in_basket.remove(&i)` is `true` iff present — same condition
  as `position().is_some()`. `retain` preserves the surviving elements' original
  order → identical to sequential `Vec::remove`.
- `changed` counting, the recorder verdict dump, and every other branch are
  untouched. No classification / crossing-vs-inside / visibility logic changes.

## 5. Risk / scope

- Extra memory: one transient `HashSet<usize>` (~N·8–16 B; ~4–7 MB at 465k) freed
  when the fn returns. Negligible vs the 300 MB doc.
- Pure pick-path **performance** change; no kernel touch, no behavioural change.
- Logged in `coding agent md/KERNEL_EDITS.md` (entry 047) per the command-line /
  select-session standing rule.

## 6. Ask

Confirm the semantics argument (§4) and that an O(1)-dedup swap in a select
session is within the coding agent's remit given it changes no selection
behaviour. If approved, this becomes the template for the same O(N²) pattern
elsewhere (e.g. `duplicate_dobjects` handle remap, any other `Vec::contains`
in hot pick/selection paths — to be audited separately).
