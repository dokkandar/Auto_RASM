# Coding-agent prompt — B23 / GP4: GPU init crash → graceful CPU fallback

`cad_app/src/gpu.rs` + the two GPU PaintCallback sites in `cad_app/src/app.rs`.
Medium batch. Scope = stop the crash + auto-fallback; GLES shader variants are a
DEFERRED follow-up. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: the GPU render path **hard-crashes** (aborts the app) when the GL context
> can't compile/link the `#version 330 core` shaders or create buffers — common on
> a GLES/ANGLE or GL<3.3 context (a frequent Windows fallback). And one panic
> inside the PaintCallback **poisons the renderer mutex**, so every later frame's
> `.lock().unwrap()` also panics. Make it degrade gracefully: fail soft, revert to
> CPU mode, tell the user. GP4 / WP1.7.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → GP4. Anchor by
> symbol.
>
> **SCOPE (this batch):** fallible GPU init + poison-tolerant locks + auto-revert
> to CPU with a notice. **DEFER (do NOT do here):** authoring GLES-compatible
> shader variants / a `#version` preamble to make GPU actually WORK on those
> contexts — that's a separate follow-up. With this batch, GLES users get correct
> CPU rendering (no crash); getting GPU working on GLES comes later.
>
> **1. Make GPU init fallible (`gpu.rs`).**
> - `compile` (~:386) currently `panic!`s on shader-compile (~:393) and link
>   (~:403) failure and `expect()`s on create_program/create_shader (~:387/389).
>   Change its signature to return `Result<glow::Program, String>` and replace
>   every panic/expect with `return Err(...)` carrying the info-log.
> - `ensure_init` (~:363) and the pipeline-build helpers use
>   `create_buffer().unwrap()` / `create_vertex_array().unwrap()` (~:370, 413-505).
>   Make the init path fallible too: convert those `unwrap()`s to `?` (propagate a
>   `Result<(), String>`) OR catch them, and have `ensure_init` record the failure
>   on the renderer instead of panicking. Add a field on the renderer struct, e.g.
>   `init_error: Option<String>` (default None); on ANY init failure set it and
>   return early (do not draw). Once set, `ensure_init` should no-op on subsequent
>   frames (don't retry-spam the failing compile).
>
> **2. Poison-tolerant locks (`app.rs`).** Both GPU PaintCallback sites — ~:29879
> and ~:30389 — do `let mut r = renderer.lock().unwrap();`. Replace `.unwrap()`
> with `.unwrap_or_else(|e| e.into_inner())` at BOTH sites so a poisoned mutex
> (from any earlier panic) can't cascade into an abort.
>
> **3. Auto-revert to CPU (`app.rs`, main thread).** The PaintCallback runs on the
> GL thread and can't mutate `self`, so surface the failure via the renderer's
> `init_error` and act on the MAIN thread. Early in `update` (or right before the
> render dispatch), if `self.render_mode == RenderMode::Gpu` and the renderer's
> `init_error` is set (read it via the shared `renderer` handle — `try_lock` and
> peek, or a small helper), then:
> - `self.set_render_mode(RenderMode::Cpu);` (the field is `render_mode` ~:1524,
>   there's a `set_render_mode` setter used at ~27673/27679),
> - push a status/history notice like
>   `"  ⚠ GPU renderer unavailable (shader/context) — switched to CPU"`,
> - do it ONCE (guard so it doesn't spam every frame — e.g. clear/consume the
>   error, or a `gpu_fallback_done` flag).
> The CPU path (`RenderMode::Cpu`) already renders everything, so this fully
> recovers.
>
> **Verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # suite stays green
> ```
> **Runtime note:** a real GLES/GL<3.3 context can't be forced in this environment,
> so the GLES crash path isn't directly runtime-testable here — the deliverable is
> that GPU init is now fallible and the app reverts to CPU + notice instead of
> aborting. If you CAN unit-test the fallback (e.g. a helper that sets `init_error`
> and asserts the main-thread revert flips `render_mode` to Cpu), add it; otherwise
> state that it's review-verified. Also sanity-check that normal GPU mode (on this
> working GL 3.3 machine) still renders — the fallible refactor must not regress the
> happy path.
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. No `KERNEL_EDITS.md` entry (render layer, not
> parser/tool-state). Report back: the fallible-init changes, both poison-tolerant
> lock sites, the auto-revert logic, and whether the happy path still renders. If
> the renderer struct / PaintCallback shape differs from the above, re-anchor and
> ask the kernel mentor.
>
> **Reminder:** this removes the CRASH and falls back to CPU. Making GPU actually
> run on GLES (shader variants) is a separate, later batch — do not attempt it here.
