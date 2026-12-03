# Lighting

The renderer has no quality tiers. Each lighting feature is a toggle, and each toggle can be changed at run time.

| feature | renderer call | showcase flag | default | cost |
|---|---|---|---|---|
| directional shadows (first directional light) | `set_shadows(bool)` | `--shadows on\|off` | on | shadow pass plus a four-tap lookup per lit pixel |
| screen-space ambient occlusion | `set_ambient_occlusion(bool)` | `--ao on\|off` | on | half-resolution pass, eight samples, nine-tap blur |
| baked ambient occlusion (per vertex) | `set_baked_lighting(bool)` | `--bake on\|off` | on | one-off CPU bake at load (about 1 s for the armadillo); free at run time |
| environment reflection on metals | `set_environment_reflections(bool)` | `--reflections on\|off` | on | a few arithmetic operations per lit pixel |
| clustered or direct light path | `set_light_path(LightPath)` | `--light-path auto\|direct\|clustered` | auto | see B-013 |

Baked occlusion is computed by `Mesh::with_baked_occlusion(BakeOptions)`. It casts cosine-weighted rays from each vertex over the mesh's own triangles, using a BVH, and stores the open fraction in `Vertex::ao`. Meshes with no bake keep `ao = 1.0`, so they are unaffected.

Baked occlusion covers self-occlusion only. Contact with other objects, such as a cube standing on the floor, still comes from screen-space occlusion.

Not built: baked lightmaps (these need UVs, and the mesh format has none), baked diffuse bounce light, and light probes.

## Normal maps

Each object has its own normal map. Maps are loaded with `NormalMap::load_png(path)` (or built from RGBA bytes with `NormalMap::from_rgba`, which also builds a mip chain), collected into a slice, and set with `Renderer::set_normal_maps`. The maps are stored in one texture array, and each instance picks its map with `DrawInstance::with_normal_layer(index)`. Up to 64 maps are supported. Maps of different sizes are resampled to the size of the first map. The showcase gives the sphere, the ground and the cubes three different procedural maps. `--normal-map PATH` replaces the sphere's map with a PNG. `Renderer::set_normal_tiling` sets how many texels of the map cover one world unit (default 0.35).

Each instance chooses its normal strength with `DrawInstance::with_normal_strength` (0 is off, 1 is full). The showcase switch is `--normal on|off`.

Normal mapping is triplanar: the map is projected along the three world axes and blended by the surface normal. This needs no UV coordinates or tangents, so it works on meshes such as the OBJ armadillo, which has none.

## Bake quality

The bake casts 64 cosine-weighted rays per vertex (the default). Each ray takes the closest blocker within `max_distance`, and its visibility falls off with that distance, so nearby geometry darkens more than distant geometry. Rays that hit nothing count as fully visible. The closest-hit search is tested against brute force.

## Distance haze (fog)

`Renderer::set_fog(density)` adds distance haze to every surface. The fragment is mixed toward the sky colour by `1 - exp(-density * view_depth)` before the tone curve. Density 0 (the default) is off and leaves every other output unchanged. The density is clamped to `[0, 1]`. The value is written in the frame block's `detail.y` slot, next to the normal tiling.

Look-development (`cargo run --release -p lookdev -- showcase`, `docs/media/lookdev/showcase.png`): density 0.004 with exposure 0.85 gives a clear depth cue without washing out the far rows. At 0.012 the far rows were nearly white. The haze colour is the sky colour, so changing the sky changes the haze.

Not yet measured on the reference GPU; the cost is one exponential per shaded fragment.

## Post-processing stage

The frame now draws into an intermediate colour target, runs a post pass into a second target, and the upscaler copies that to the output. The post pass (`shaders/post.wgsl`, `renderer/post.rs`) does:

- **Bloom.** A 16-tap spiral over a 14-pixel radius picks up pixels brighter than 0.8 and adds them back, scaled by `set_post(bloom, _)`. The surface shader applies ACES before this pass, so the input is already tone-mapped; bloom only shows where the tone-mapped output is above the threshold. Scenes with real highlights (emissive surfaces, bright lights in view) get a glow. The showcase has none, so its bloom is not visible.
- **Vignette.** Darkens the corners in proportion to the squared distance from the centre, scaled by `set_post(_, vignette)`.

`set_post(0.0, 0.0)` is the default and is a pass-through except for the upscaler's sharpen. The lookdev showcase uses bloom 0.35 and vignette 0.25.

The post stage has no timing yet beyond its graph slot; its cost is one 16-tap pass per frame at render resolution.

## Post options and the highlights scene

`Renderer::set_post_options(PostOptions)` sets the whole post stage at once. Fields:

- `bloom` (0 to 2): strength of the glow added from pixels above `threshold`.
- `threshold` (0 to 4): the luminance above which a pixel blooms. The surface shader applies ACES first, so output rarely exceeds 1; a threshold of 0.8 to 0.9 is the usable range.
- `radius` (0.25 to 4): scales the bloom's 14-pixel sampling radius.
- `vignette` (0 to 1): darkens the corners.
- `contrast` (0.5 to 2) and `saturation` (0 to 2): applied last, around mid-grey and around luminance.

`lookdev highlights` renders the new highlights scene: a dark floor, six light cubes, and six strong warm accent lights. It is the scene that shows bloom. The floor's soft pools come mostly from the accent lights' falloff; bloom adds the glow around the brightest cubes. The showcase and highlights scenes use different post settings, both set in the lookdev program.

Limits: the post pass works on the tone-mapped output, so the highlights are clipped at 1 before bloom. A true HDR path (wider scene target, tone mapping in the post pass) is still to do; that also makes a tone-curve choice possible.
