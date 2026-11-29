# Materials research

Parameter names and formulas follow the glTF 2.0 specification (see `sources.md`, entry 27). Sketches are illustrative and untested.

Materials are the next big gap. Today an object has a colour, a metallic value and a roughness value per instance, and nothing else. This document is the basis for the material system.

## Models

**Microfacet specular (GGX):** Walter, Marschner, Li, Torrance, *Microfacet Models for Refraction through Rough Surfaces*, EGSR 2007 (the GGX distribution). Smith's masking-shadowing function: Smith, *Geometrical Shadowing of a Random Rough Surface*, IEEE TAP 1967.

**Fresnel:** Schlick's approximation, `F = F0 + (1 - F0) (1 - cos θ)^5`, Schlick 1994.

**Diffuse:** Lambert for the first version. Burley's diffuse (*Physically Based Shading at Disney*, SIGGRAPH 2012 course) adds retroreflection and is an option later.

**Disney principled BRDF:** Burley 2012. Its parameters (base colour, metallic, roughness, specular, clearcoat, sheen, subsurface) are the feature list most artists expect. We adopt the metallic-roughness subset first.

**glTF 2.0 PBR (metallic-roughness):** Khronos, *glTF 2.0 Specification*, section 3.9 (materials). This is the interchange format we import, so our material parameters match it exactly: base colour factor and texture, metallic and roughness factor and texture (roughness in green, metallic in blue), normal texture with scale, occlusion texture, emissive factor and texture.

**MaterialX:** ILM and Autodesk's open standard for material networks (materialx.org). We do not implement it now. It is a reason to keep our material parameters named and typed so a future graph can target them.

## Core formulas (sketch, Rust)

```rust
// GGX normal distribution, alpha = roughness^2.
fn d_ggx(n_dot_h: f32, alpha: f32) -> f32 {
    let a2 = alpha * alpha;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    a2 / (std::f32::consts::PI * d * d)
}

// Height-correlated Smith visibility term (Heitz 2014 form).
fn v_smith_ggx(n_dot_v: f32, n_dot_l: f32, alpha: f32) -> f32 {
    let a2 = alpha * alpha;
    let gv = n_dot_l * (n_dot_v * n_dot_v * (1.0 - a2) + a2).sqrt();
    let gl = n_dot_v * (n_dot_l * n_dot_l * (1.0 - a2) + a2).sqrt();
    0.5 / (gv + gl).max(1e-5)
}

// Schlick Fresnel.
fn f_schlick(f0: [f32; 3], v_dot_h: f32) -> [f32; 3] {
    let k = (1.0 - v_dot_h).powi(5);
    std::array::from_fn(|i| f0[i] + (1.0 - f0[i]) * k)
}
```

The shading equation for one light is `(kd * albedo / PI + D * V * F) * radiance * n_dot_l`, with `F0 = mix(0.04, albedo, metallic)` and `kd = (1 - F) * (1 - metallic)`.

## Material pipeline (plan)

1. **Material asset** (`.wmat`, binary, same container rules as `.wobj`): named parameters, texture references by asset ID, a version, and a schema hash. Stored as a component reference, not copied per object.
2. **Textures:** BC-compressed on import (BC7 for colour, BC5 for normals). Mip chain built at import. Our normal-map code already builds mips on the CPU; move that to import.
3. **glTF import:** read the glTF 2.0 PBR parameters into the material asset. Models with embedded textures are unpacked into assets.
4. **Inspector:** a material editor in the Godot style: a resource picker, parameter rows, texture slots with previews.
5. **Shader permutations:** one shader with branches first (cheap to write); specialised variants only when a measurement says the branches cost too much on the GTX 1050.

## Tests and measurements

- Energy conservation test: for a white furnace, a surface of albedo 1 under uniform white light should reflect no more than 1 in total. Integrate the BRDF numerically over the hemisphere in a test and assert the bound.
- Round-trip test for `.wmat`.
- A benchmark of the material shader against the current Lambert shader on the same scene, recorded with its command.
