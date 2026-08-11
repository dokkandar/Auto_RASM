# GPU Rendering Optimizations for Auto_RASM

Based on analysis of `src/wgpu_state.rs`, `dobject/src/lib.rs`, and the plugin architecture.

## Current Architecture Highlights
- Wgpu-based, Vulkan/Metal/DX12 backend.
- Instanced rendering via fullscreen triangle per shape type.
- Per-plugin instance buffers, cached bind groups.
- R-tree spatial index for hit-testing.
- Three-instance-update paths: full rebuild, dirty partial, cached replay.
- Per-layer interleaved fill/stroke passes.
- Overlay system with separate fullscreen passes.

## Optimization Opportunities

### 1. GPU-Driven Culling and Indirect Drawing
**Problem:** CPU-side frustum culling is done per-shape in `update_instances()`, but it's a linear scan of all shapes (flat `Vec<ShapeData>`). The R-tree is rebuilt only on `shapes_changed`.

**Solution:**
- Use a **compute shader** to evaluate bounding boxes against the camera frustum.
- Store instance data in a GPU buffer with a **visibility flag**.
- Use `vkCmdDrawIndirect` / `wgpu`'s `RenderPass::multi_draw_indirect` to draw only visible instances.
- This reduces CPU work to almost zero during pan/zoom.

### 2. Coalesce Instance Buffer Updates
**Problem:** `write_chunked()` and `write_chunked_partial()` perform one `queue.write_buffer()` per chunk. For many small updates, this starves the GPU queue.

**Solution:**
- Use a **ring buffer of persistent staging buffers** (double/triple buffered).
- Write all dirty instance data into a single CPU-side buffer, then one DMA copy to the final GPU buffer.
- Use `wgpu::BufferUsages::MAP_WRITE` + `queue.write_buffer_with` for zero-copy.

### 3. Precompute and Cache Bind Groups
**Problem:** Bind groups for chunks are created lazily; `render_overlays` creates a new encoder + bind group per overlay.

**Solution:**
- Pre-create all bind group variants at startup (or when plugins register).
- For overlays, reuse the same bind group across frames; only re-upload property data.
- Use a single command encoder for all overlays instead of one per overlay.

### 4. Reduce Number of Draw Calls
**Problem:** Each plugin gets its own draw call per chunk per layer. With 20 plugins, 10 layers → 200 draw calls per frame.

**Solution:**
- Use **multi-draw indirect** (MDI) to batch all chunks into one draw call.
- Combine all instance buffers into a single large buffer per draw mode (fill/stroke) with an offset into the buffer per plugin. Use `first_instance` parameter.

### 5. Use Push Constants for Camera Uniform
**Problem:** Camera uniform is a buffer that requires a bind group. For every draw call, the bind group is set.

**Solution:**
- Use **push constants** (where supported) to pass camera data directly in the shader without a binding.
- Reduces state changes and driver overhead.

### 6. Improve R-tree for Hit Testing
**Problem:** R-tree is rebuilt from scratch on any create/delete/reorder. For 100K shapes, this is heavy.

**Solution:**
- Use a **dynamic R-tree** (or BVH) that supports incremental insert/remove.
- Maintain the tree on a background thread, swap pointer when ready.
- Use a hybrid: keep a full BVH for query and a separate `HashMap<id, AABB>` for incremental updates until next rebuild.

### 7. GPU Selection Highlighting
**Problem:** `render_highlights()` creates a separate dedicated instance buffer and draw call per plugin for each selected shape. For large selections, this is many draw calls.

**Solution:**
- Use a **compute shader** to mark selected instances in a flag buffer.
- During the main shape pass, shader reads the flag and blends selection highlight.
- Eliminates separate highlight pass entirely.

### 8. Asynchronous Uploads
**Problem:** `queue.write_buffer` is synchronous from the CPU perspective.

**Solution:**
- Use a manually managed staging pool with fence-based synchronization.
- Overlap CPU preparation with GPU execution.

### 9. Reduce Per-Frame Overhead
**Problem:** `render()` creates a new command encoder every frame. If the scene is static, this encoder is empty but still submitted.

**Solution:**
- Cache the command buffer for static scenes. Reuse it until a shape/layer/selection/camera change occurs.
- Only rebuild command buffer when `shapes_changed || selection_changed || camera_changed`.

### 10. Use Depth Buffer for Overlap Detection
**Problem:** No depth testing is used. All shapes are drawn with painter's algorithm. For large overlapping shapes, overdraw is high.

**Solution:**
- Add a **depth buffer** (e.g., `Depth24PlusStencil8`).
- Assign each layer a depth range and use depth testing to reduce fill rate.

### 11. Profile GPU Bottlenecks
Use RenderDoc or Xcode GPU Frame Capture to measure:
- Vertex processing time vs fragment processing time.
- Number of draw calls vs fill rate.
- Memory bandwidth usage.

## Implementation Priority

1. **Multi-draw indirect** + GPU culling (biggest win for large scenes)
2. **Persistent staging buffers** for instance data
3. **Dynamic incremental R-tree** / BVH
4. **Compute-shader selection highlighting** (removes separate pass)
5. **Cached command buffers** for static frames
6. **Push constants** for camera

These changes can push the rendering from tens of thousands of shapes at 60 fps to millions.
