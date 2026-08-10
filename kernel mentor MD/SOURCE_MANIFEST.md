# SOURCE MANIFEST — what to read, and where

The docs in this folder are a **snapshot** for context. The CODE must be read
**live from the repo** (paths below) — a review has to be against the current
source, not a copy. Repo root: `D:\HSI_cad_Rust-AutoRASM`.

## The kernel — `cad_kernel/src/` (~12,600 lines, the primary review target)

| File | Lines | Role |
|---|---|---|
| `geom.rs` | 3168 | Core geometry: `Geom` enum + every primitive (Line, Circle, Arc, Ellipse, EllipseArc, Polyline, Spline, Point, Hatch, Text, Dim, Wall, BlockRef); bbox, transforms, sampling. |
| `snap.rs` | 1290 | Object-snap engine (end/mid/center/perp/tan/…). |
| `fillet.rs` | 1089 | Fillet geometry. |
| `trim.rs` | 803 | Trim/extend geometry. |
| `dim.rs` | 788 | Dimension model + measurement. |
| `parser.rs` | 740 | **Command-line parser** — `parse(&str) -> Result<Command, _>`. |
| `intersect.rs` | 589 | Curve/curve intersections. |
| `modify.rs` | 435 | Move/copy/rotate/scale/mirror/array ops. |
| `join.rs` | 412 | Join/boundary-chain. |
| `construct.rs` | 392 | Constructions (arc-3pt, etc.). |
| `patterns.rs` | 369 | Hatch pattern library (`.pat`) + `Pattern` (Families / Tile). |
| `blockdiff.rs`,`block.rs` | 312/253 | Block compare + block table. |
| `color.rs`,`spatial.rs` | 285/261 | ACI/truecolor; spatial index. |
| `text.rs`,`document.rs`,`layer.rs`,`linetype.rs`,`dobject.rs`,`lineweight.rs`,`style.rs`,`wallstyle.rs`,`pen.rs`,`math.rs`,`lib.rs` | small | Doc model, layers, styles, handles, math. |

## The application command engine — `cad_app/src/`

| File | Lines | Role |
|---|---|---|
| `app.rs` | **34,812** | The monolith: `CadApp` + `eframe::App::update`, **`run_command`** (dispatch, ~line 3533), the parsed-command `match` (~4969), every tool-state machine (`self.tool`, `*_state`, select sessions, `queued_op`), the canvas, panels. **This is where the command-line / tool-state work logged in `KERNEL_EDITS.md` lives.** Use offset/limit + Grep; do not read whole. |
| `command.rs` | 256 | `Command` registry / `CommandInfo` (dispatch/title/tooltip/icon/category). |
| `settings.rs` | 431 | `env` settings (persisted vars). |
| `varreg.rs` | 606 | Variable registry (SETVAR). |
| `hatch_trace.rs` | 1144 | Async hatch boundary-trace worker (BPOLY). |
| `dock.rs` | 462 | Docking abstraction (panels) — mostly UI, but the host trait matters for architecture. |
| `param_editor.rs`, `aci_picker.rs`, `dbg_recorder.rs`, `gpu.rs`, `theme.rs` | — | Parametric sketch, colour picker, session recorder, GPU renderer, theme tokens. |

## Key `app.rs` anchors for the command engine

- `fn run_command(&mut self, raw)` — ~3533 (entry; recorder, pre-parser intercepts).
- `let parsed = parse(&effective)` + `match parsed { … }` — ~4927 / ~4969 (dispatch).
- `command_internal_undo` — the per-command "U" handler.
- Tool-state fields on `CadApp` — `tool`, `trim_state`, `extend_state`, `fillet_state`,
  `chamfer_state`, `offset_state`, `select_mode`, `queued_op`, `cmd_flow`, hatch state.
- `supersede_active_command()` — new-command-cancels-old logic.

## Async / GPU anchors

- **Async:** `hatch_trace.rs` (the worker); in `app.rs` — `spawn_hatch_worker` /
  `spawn_hatch_worker_scoped`, `poll_hatch_worker` (drains the mpsc result each
  frame), `op_cancel: AtomicBool` (cooperative cancel read by the worker),
  `HatchWorkerResult` (Success/Failure/Cancelled). Convention: `Background_Ops_Pattern.md`.
- **GPU:** `gpu.rs` (pipelines + buffers); in `app.rs` the `RenderMode::Gpu` branch
  of the central-panel paint, `gpu_dirty` / `index_dirty` invalidation, and the
  CPU path (`RenderMode::Cpu`) it must stay in parity with. Status:
  `GPU_RENDER_UPDATE.md`, `GPU_RENDER_PUSH_STATUS.md`.
- **Recorder:** `dbg_recorder.rs` + `dbg_event!` call sites (the session dumps the
  owner uses to report bugs).

## Doc snapshots in this folder (context)

`AGENTS.md` (21 rules — ⚠ describes an `.so`-plugin arch; verify vs the current
single-binary `cad_kernel`+`cad_app` before enforcing), `KERNEL_EDITS.md`
(command-line/tool-state change log, newest first), `PROJECT_REVIEW.md` (status),
`OPEN_ISSUES.md`, `ARCHITECTURE.md`, `COMMAND_SYSTEM.md`, `COMMAND_LINE.md`(+`_CURRENT`),
`MODULES.md`, `SETTINGS.md`, `Variables.md`, `PLUGIN_API.md`, `WORKSPACE_SYSTEM.md`,
`PROJECT_NOTES.md`, `MENTOR_UPDATE_FROM_CODING_AGENT.md`.
