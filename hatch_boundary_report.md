# Hatch Boundary Missing in GPU Render — Root Cause Report

## Problem

1. **Boundary outline not visible in GPU mode** — hatch fills render correctly but the boundary loops (outer ring + islands) are never drawn as stroke lines.
2. **Moving a hatch leaves the fill behind** — the fill does not follow the Move command because geometric transforms on Hatch are no-ops.

---

## Root Cause 1: Geometric Transforms Are No-Ops

**File:** 

###  at line ~1093:


###  at line ~577:


###  at line ~674:


###  at line ~504:


### Comparison with Other Geometry Types

| Geometry | translated() | rotated() | scaled() |
|---|---|---|---|
| Line | a+off, b+off | rotates endpoints | scales endpoints |
| Circle | center+off | rotates | radius*factor |
| Polyline | maps all vertices | maps all vertices | maps all vertices |
| **Hatch** | **clone()** | **clone()** | **clone()** |

### The Hatch Struct (line ~328):


The  field contains all polygon loops but none of the four transform methods iterate over them.

---

## Root Cause 2: Hatch Cache Does not Store Boundary Lines

**File:**  (lines ~29920-29980)

The GPU render branch reads from :


The  struct stores: pattern fill lines, pattern circles, solid fill triangles, hole triangles.

It does **not** store boundary loop segments.

---

## Deeper Issue: Hatch Is Geometrically Orphaned

The hatch was added as an afterthought. Beyond the transform no-ops, it also returns empty results from many spatial query functions:

| File | Function | Hatch behavior |
|---|---|---|
| snap.rs:371 | snap_points() | Vec::new() |
| snap.rs:410 | snap_midpoints() | Vec::new() |
| snap.rs:564 | snap_center() | None |
| geom.rs:2163 | sub_geoms() | Vec::new() |
| trim.rs:452 | trim target | skipped |

---

## Fix Required

### Part A — Fix Geometric Transforms (4 methods in geom.rs)

For each no-op method, replace the clone with a proper transform of boundaries, e.g.:


### Part B — Add Boundary Lines to Hatch Cache

1. Add  field to .
2. When building cache, generate line segments: for each ring, iterate i and emit (ring[i], ring[(i+1)%n]).
3. In GPU render loop: 

---

## Should Hatch Stay CPU Render?

**No.** The GPU pipeline already handles lines. The boundary is just correctly transformed points (Part A) emitted as line segments (Part B).