# Particles and visual effects

## What a particle system is

A large number of small, short-lived elements (sparks, smoke, dust, rain, snow, magic) that are emitted, simulated for a short time, and drawn, usually as camera-facing quads. Their cost is almost all in fill rate (pixels shaded and blended) and in the number of draw calls, not in the simulation itself. The design decisions follow from that.

## Where the simulation runs

- **CPU simulation.** Each particle is updated in a loop. Simple and flexible, and costly past a few thousand particles because the CPU writes each particle's data to the GPU every frame.
- **GPU simulation.** Particles live in a GPU buffer. A compute shader emits, updates, and compacts them; the draw uses an indirect argument written by the same compute pass, so the CPU never reads the count back. This is the standard for large systems (*memory* for the general technique; the indirect draw is the same mechanism our renderer already uses, `weave-eye`'s GPU culling, `D-R1` to `D-R15`).

A GPU particle pipeline has three passes, each a compute or draw dispatch:

```wgsl
// 1. Emit: append new particles to a ring buffer with an atomic counter (sketch).
@compute @workgroup_size(64)
fn emit(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= emit_count) { return; }
    let slot = atomicAdd(&live_count, 1u) % MAX_PARTICLES;
    particles[slot] = spawn_particle(seed_for(id.x, frame));   // seeded, deterministic
}

// 2. Update: integrate and mark dead particles; compact survivors.
@compute @workgroup_size(64)
fn update(@builtin(global_invocation_id) id: vec3<u32>) {
    var p = particles[id.x];
    p.age += dt;
    if (p.age >= p.life) { return; }                 // dead: not copied to the survivor list
    p.vel += gravity * dt;
    p.pos += p.vel * dt;
    let out = atomicAdd(&survivor_count, 1u);
    survivors[out] = p;
}

// 3. Draw: indirect draw with the survivor count written by pass 2 (no CPU readback).
```

The compute passes need the seeded random source and the fixed iteration rules of the determinism plan (`research/core/loop-and-time.md`). Particle simulation is cosmetic; it does not need to be deterministic across machines for gameplay, but it should be reproducible on one machine for replays and captures.

## Sorting and transparency

Particles are transparent, so their drawing order matters with the over operator. Three options, each covered in full in `../graphics/transparency.md`:

- **Sort by depth** per emitter (back to front, on the CPU or with a GPU radix sort). Correct for a single emitter; costly for many.
- **Order-independent transparency** (weighted blended, `transparency.md`). No sorting; the approximation is acceptable for smoke and sparks, which have soft edges and no sharp layering.
- **Additive blending** for light-like particles (fire, sparks, glow). Additive is commutative, so no sorting is needed at all. Most of the bright effects in games use it.

## Off-screen rendering

Particles often cover much of the screen but contribute soft colour. Rendering them at a lower resolution cuts their fill cost by the square of the scale. Iain Cantlay, *High-Speed, Off-Screen Particles*, GPU Gems 3 chapter 23 (**checked**, the NVIDIA chapter page; the book is dated 2007 with the chapter credited to Cantlay):

1. Render opaque geometry with depth writes.
2. Downsample the depth buffer to the particle target's size. Cantlay's key point: the downsampling function must be chosen for the artifact, not for correctness. A point sample produces halos around foreground objects; a maximum over several full-resolution samples removes them, at the price of particles encroaching into solid edges. "There is absolutely no physical or theoretical basis for this. It just looks better than halos" (**checked**, Cantlay's wording).
3. Render the particles to the small target, depth-testing against the small depth buffer.
4. Composite the small target over the full-resolution frame, upsampling.

**Nearest-depth upsampling.** When upsampling the particle target, a bilinear filter blends particle colour across depth edges, which produces haloes. A depth-aware upsample picks the particle sample whose depth matches the full-resolution pixel's depth. Jansen and Bavoil describe this *nearest-depth* filter for mixed-resolution rendering (NVIDIA whitepaper, 2010–2011; **checked**: the paper's section on nearest-depth filtering, which is cross-bilateral in spirit). NVIDIA's particle upsampling sample uses a combination of reduced-resolution particle rendering with cross-bilateral upsampling and soft particle depth fetches (**checked**, the sample's description).

The renderer's cost to make this pay: a second depth target, the downsample pass, and the upsample pass, which together must be cheaper than the full-resolution particle fill they replace. Measure it; the saving depends on the overdraw of the scene.

## Soft particles

A particle that intersects geometry shows a hard line where it meets the surface. A soft particle fades its alpha by the distance between the particle's depth and the scene depth behind it:

```wgsl
// Soft particle fade (sketch). scene_depth and particle_depth are linear view-space depths.
let fade = clamp((scene_depth - particle_depth) / SOFT_RANGE, 0.0, 1.0);
out_alpha *= fade;
```

Used in CryEngine's particle system and documented in its slides (**checked**: Crytek's "Secrets of CryENGINE 3 Graphics Technology" appears in the same deck the Off-Screen Particles slides cite). It needs the scene depth at the particle's pixel, which the off-screen path provides at the reduced resolution.

## Sprite sheets and flipbooks

A texture atlas with frames of an animation (smoke puffs, explosion frames). Particles store a frame index; the shader selects the sub-rectangle. Blending between frames (soft flipbook) hides the step. Standard practice (*memory*).

## Lighting particles

Particles are usually unlit or lit by a single ambient term. Lit particles use the surface normal of a faked sphere, or sample the probe nearest the emitter. The cost is one lighting evaluation per particle, not per pixel; the saving is the reason effects rarely light per pixel.

## Costs

The budgets that matter for a particle system on the reference GPU:

- **Fill rate:** total covered pixels times overdraw. The off-screen path and the particle count control it.
- **Draw calls:** one indirect draw per emitter, or one per material. Batch emitters that share a material.
- **Simulation:** one thread per particle per pass; cheap per particle, so the count is limited by fill, not compute.
- **Memory:** the particle buffer, stride times maximum count; the survivor buffer doubles it.

None of these are measured for WeaveEngineX. The first particle benchmark is: 10,000 additive sparks with a compute update, at 1080p, on the reference GPU, with and without off-screen rendering.

## Where we stand

No particle system exists. The renderer's indirect draws and GPU culling (`weave-eye`) are the mechanism a GPU particle system would reuse. Soft particles need the depth buffer, which the renderer has.

## What we take

1. **GPU simulation** with the three-pass structure above: emit, update with compaction, indirect draw. The determinism rules and the seeded source apply.
2. **Additive blending first** for fire and sparks, as the simplest correct transparency. Over-blended particles (smoke) use weighted blended OIT (`transparency.md`).
3. **Soft particles** from the start: the depth buffer is already there, and it removes the most visible artifact.
4. **Off-screen rendering** as an option per emitter, with the downsample function chosen by the artifact (Cantlay's approach), and a measured saving before it becomes the default.
5. **Nearest-depth upsampling** if off-screen rendering is used.
6. **Benchmark:** 10,000 additive sparks, 1080p, reference GPU, recorded with the command.
