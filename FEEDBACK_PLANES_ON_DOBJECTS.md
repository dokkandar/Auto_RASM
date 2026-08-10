# Feedback on PLANES_ON_DOBJECTS_DESIGN_AND_TODO.md

## 1. Tilted plane visibility in 2D draw mode

The design says "other planes render as reference (greyed, snappable)" (§D7) and
references locked-layer semantics. But a tilted plane's geometry cannot be
meaningfully rendered in the active plane's 2D view — the coordinates live in
different 2D spaces. Projecting tilted geometry onto the wrong plane would show
distorted shapes.

**Recommendation:** Clarify that the 2D drawing panel shows ONLY the active
plane (camera face-on). The 3D view panel (the other half of the split, §6.1) is
where all planes are visible together as greyed reference, with free orbit.

## 2. Between-plane volumes (walls, extrusion)

The design handles 2D profiles ON planes but doesn't address the space between
them. A wall from floor to ceiling would be sketched on one plane and extruded —
that's `cad_solid` territory (Phase F1), not a plane concept. Planes answer
"where does this 2D profile live?" — solids answer "what 3D volume connects
them?"

This is mostly already covered by Phase F, but worth stating explicitly in §3:
planes define surfaces, not volumes. The connection between two planes (floor
and ceiling, two walls) is always a solid operation.

## 3. Multi-plane drawing interaction

The doc says tools filter by active plane (§3.1) to prevent cross-plane
trim/snap. But if planes on different tilts are visible simultaneously, users
will try to use geometry on one plane as a reference for drawing on another
(e.g., tracing a wall outline from the floor plan onto a vertical wall plane).
This should either be explicitly supported (projected snap) or explicitly
blocked with a clear message — not silently ignored.

## 4. What "enter a plane" looks like to the user

§5 says "entering a plane becomes exactly as cheap and safe as switching the
current layer" — but switching a layer has no camera effect. Entering a plane
presumably aligns the camera normal to the plane. This needs to be spelled out:
is it an instant camera snap? A smooth transition? User-configurable?
