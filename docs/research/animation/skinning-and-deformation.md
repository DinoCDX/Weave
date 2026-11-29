# Skinning and deformation

## Linear blend skinning (LBS)

A vertex is attached to joints with weights. Its position is the weighted sum of its position transformed by each joint's skinning matrix (the joint's world transform times its inverse bind pose). It is fast and universal, and it has one famous artifact: collapse at joints under twist (the "candy wrapper"), because blending rotation matrices shrinks the volume.

```wgsl
// Linear blend skinning in a vertex shader (sketch). Up to four joints per vertex.
fn skin(pos: vec3<f32>, joints: vec4<u32>, weights: vec4<f32>) -> vec3<f32> {
    var out = vec3<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        let m = skin_matrix[joints[i]];                 // world * inverse bind
        out += weights[i] * (m * vec4<f32>(pos, 1.0)).xyz;
    }
    return out;
}
```

Limit four joints per vertex: the usual GPU vertex format. Bone weights must sum to one, and the normal is skinned with the inverse transpose of the upper-left 3×3 (*memory*; the standard normal-matrix rule).

## Dual quaternion skinning

Ladislav Kavan, Steven Collins, Jiří Žára, Carol O'Sullivan, *Geometric Skinning with Approximate Dual Quaternion Blending*, ACM TOG 27(4), 2008 (*memory*, the venue and year; the technique is widely implemented). Blend the joint transforms as dual quaternions and normalise: rotations blend on the unit sphere, which removes the volume collapse at twist. Cost: a few more operations per joint; the same memory layout. The standard fix once twist artifacts show up in a measurement.

## Blend shapes

Each shape is a set of per-vertex offsets; the output is the base mesh plus a weighted sum of offsets. Used for faces, expressions, and corrective shapes at joints. Costs memory per shape per vertex; compress the offsets (sparse storage, quantisation). DirectX 10 blend shapes are the subject of GPU Gems 3 chapter 3 (**checked**: the chapter title and author in the book's contents).

## Facial animation

**FACS.** Paul Ekman and Wallace Friesen's Facial Action Coding System (1978; *memory*) describes facial movement as combinations of action units (AUs): brow raise, lip corner pull, and so on. Most face rigs map AUs to blend shapes or bones.

**ARKit blend shapes.** Apple's face tracking exposes 52 blend-shape coefficients (*memory*; the list is public in Apple's ARKit documentation). Many game face pipelines target that set so that tracked performance can drive any character.

**Practice.** Authoring a face is a larger job than the code: the shapes, the correctives, and the timing. The engine's part is blending shapes efficiently and letting the editor preview them.

## Vertex animation textures (VAT)

Store per-vertex positions for each frame of an animation in a texture (x, y, z in RGB, one row per frame). A vertex shader reads its position from the texture at the current frame. Crowds of identical characters play the same clip with no skeleton and no CPU skinning. The cost is texture memory and a fixed animation set. Unreal's *AnimToTexture* tool does the baking (*secondary*: a community tutorial that describes it, checked in the tutorial's text; the tool is documented by Epic in the Mass crowd context).

```wgsl
// Vertex animation texture lookup (sketch): one texel per vertex per frame.
let texel = vec2<i32>(i32(vertex_id), i32(frame));
let p = textureLoad(vat_position, texel, 0).xyz;   // baked position, object space
```

Compression: VAT textures are often 16-bit or lower precision, with the bounds stored per clip (*memory*). The memory cost grows as vertices × frames, so short loops and shared clips are the usual budget tools.

## Skinning on the GPU versus CPU

- **Vertex shader skinning** (most common): the skinning matrices are uploaded per instance, and the vertex shader does the work. Cheap on the GPU, and it needs no CPU work per vertex.
- **Compute skinning:** skin into a buffer once per frame, then use the result for several passes (shadows, depth, the main pass). Saves repeated work when a character is drawn many times (*memory*; a standard technique). Our renderer draws several passes per object (depth prepass, shadows, main), so compute skinning would pay off once skeletons exist.
- **CPU skinning:** only for debugging or very small counts.

## Where we stand

No skinning exists. Our instance format carries transforms and material values; a skinned path needs a skinned vertex format (joints and weights), a skinning matrix buffer per instance, and a shader path. The existing render graph can carry a compute skinning pass.

## What we take

1. Linear blend skinning with four weights per vertex as the first skinned format, tested with a pose reproduction test (a rest pose must render the bind pose exactly).
2. Compute skinning once a skeleton is drawn in more than one pass.
3. Dual quaternion skinning when a measured twist artifact appears (a visible test case, not a guess).
4. Blend shapes with sparse, quantised storage for faces, after the skinned path.
5. VAT for crowds (see `crowds-and-lod.md`).
