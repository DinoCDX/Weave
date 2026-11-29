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
