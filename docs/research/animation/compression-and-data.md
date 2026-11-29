# Animation compression and data

## The problem

A skeleton of 100 joints at 30 frames a second, with a full transform per joint, is about 100 × 30 × 40 bytes = 120 KB per second of animation, uncompressed. A game with thousands of clips and crowds of characters needs an order of magnitude less, without visible loss.

## Quaternion encoding

Rotations are unit quaternions, four floats each. Common compressions:

- **Drop W.** Store (x, y, z) and recover `w = sqrt(1 − x² − y² − z²)` with a sign. Three floats instead of four. Its known weakness: the reconstructed w loses precision when the stored components are small or the sign flips between frames.
- **Smallest three.** Store the index of the largest component (2 bits) and the other three, the largest being recovered from unit length. Better precision across the sphere; the usual choice in shipping formats (*memory*; a standard technique, described in several engine codebases).

Nicholas Frechette's ACL project (below) states the W-drop problem directly: "the longer a clip is the more likely it is to contain a bad quaternion W that fails to reconstruct properly" (**checked**, ACL release notes, v0.4.0, 2017).

## Keyframe reduction

Remove keys that linear interpolation of their neighbours already reproduces within a tolerance. This is the method Unreal's default animation compression uses (**checked**: Frechette's comparison, which states that Unreal "removes samples that can be linearly interpolated from their neighbors" and that ACL "retains every sample" instead). The trade-off: removal is cheap to decode but makes the error depend on how far the interpolation is from the original curve, which the tolerance must bound.

## The error metric that matters

Error should be measured where it is seen. Frechette's ACL measures error by approximating the skinning deformation of a mesh rather than the raw joint values (**checked**: ACL's "error measured through compression by approximating the skinning deformation typically done with a graphical mesh"). A small error in a joint near the root can move a fingertip a lot; a metric in joint space would miss that.

## The Animation Compression Library

Nicholas Frechette, *Animation Compression Library* (ACL), MIT-licensed (**checked**: the repository licence and the author's release notes). Goals stated by the project: state-of-the-art, production-ready algorithms, and easy integration into engines. Versions: v1.0 in 2018, v2.1 in December 2023. Epic made ACL the default codec in Unreal Engine 5.3 (**checked**: the author's 2023 note that ACL "is the default codec in Unreal Engine 5.3" and that Epic has taken over plugin development). ACL keeps every sample and uses compression levels from five settings (**checked**: the Unreal documentation's compression-level description).

## Segmenting and streaming

Long clips are split into segments; a segment decodes independently, so a player can seek without decoding from the start. ACL's 0.4.0 release added segmenting (**checked**, release notes). Useful for long cinematics and for streaming animation data from disk.

## Budgets

Animation memory is usually budgeted per character class and per frame:

- Bytes per second of animation per character, from the compression result.
- Decode time per character per frame on the CPU (the budget that the Animation Budget Allocator enforces, `crowds-and-lod.md`).
- Total clip memory resident at once (streaming decides this, `research/core/` and `scripting-and-tooling.md`).

## Test data

Compression is measured on real clips, not synthetic ones: Frechette's benchmarks use Paragon and Fortnite animation under a research permission (**checked**: the author's posts). We will need our own corpus. Until then, the mocap sets listed in `docs/models.md`, if any, and clips authored for the test characters are the sources; their licences must be recorded.

## What we take

1. A clip format with smallest-three quaternions, not W-drop, from the start.
2. An error metric on the skinned mesh (sample a set of vertices, measure their displacement), with a tolerance in centimetres (Unreal uses this unit; **checked** in ACL's Unreal documentation).
3. Keyframe reduction with the mesh metric as the tolerance check, and a fallback to uncompressed for clips that fail it (ACL's fallback, checked: "falls back automatically to safer settings" when error exceeds 1 cm).
4. Segmenting from the first version of the clip format, so streaming does not need a format change later.
5. A corpus and a benchmark: bytes per second and decode time per character, recorded with the command.
