# State machines, blending, and selection

This is a summary. The full treatment of state machines, inertialization, and motion matching, with sources and sketches, is in `research/core/animation.md`.

## Selection

What clip or blend plays now is decided by one of three families:

1. **State machines.** Explicit states and transitions with conditions (most shipped games until about 2015).
2. **Blend trees and blend spaces.** Clips blended by a continuous parameter (speed, direction). Blend spaces interpolate in two dimensions between sample clips.
3. **Motion matching.** Pick the clip frame whose features best match the desired motion (Büttner and Clavet 2015; Clavet GDC 2016; **checked**, `research/core/animation.md`).

## Blending rules

- Blend rotations as quaternions (slerp or normalised lerp), never Euler angles. Euler blends produce gimbal artifacts and wrong paths.
- Blend in local space for body parts; blend in world space only for offsets such as a foot IK correction.
- Blend additively for layers: a hit reaction or an aim offset added on top of a locomotion pose (*memory*; the standard layered approach).

## Transitions

Inertialization (David Bollo, GDC 2018; **checked** as a reference in a published bibliography): store the difference between the old and new pose at the transition and decay it over time. No blend tree on both sides is needed.

## Syncing

Matching the phase of two clips (walk cycles) so that a blend does not put the left foot forward on one clip and back on the other (*memory*; the standard sync-marker technique). Motion matching removes the need for explicit sync by matching features.

## What we take

1. Quaternion blends and local-space layering as rules, with tests (a slerp midpoint test; a layered additive test).
2. A state machine first (explicit, debuggable in the editor), blend spaces second, motion matching third (`research/core/animation.md`).
3. Inertialization for transitions from the first version of the state machine.
