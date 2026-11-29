# Character animation

## Layers of the problem

1. **Skeleton and skinning.** A tree of joints; each vertex is weighted to joints. Linear blend skinning (LBS) is the standard; its known artifact (candy-wrapper collapse at twists) is addressed by dual quaternion skinning, Kavan, Collins, Žára, O'Sullivan, *Geometric Skinning with Approximate Dual Quaternion Blending*, ACM TOG 2008 (*memory*).
2. **Clips and blending.** Pre-authored clips sampled per joint; blended by weight. Blending in the wrong space (for example, blending rotations as Euler angles) produces artifacts.
3. **Selection.** Which clip or blend plays now. The classic answer is a state machine with transitions. The modern data-driven answer is motion matching.
4. **Transitions.** Moving between two clips without a visible pop.
5. **Procedural and physics-driven motion.** Foot placement, look-at, ragdolls, and physics-driven characters.

## State machines and motion graphs

A finite state machine (FSM) with transitions is what most games shipped with until about 2015. Motion graphs (Kovar, Gleicher, Pighin, *Motion Graphs*, SIGGRAPH 2002; *memory*) generalise it to a graph over clips with automatically found transitions.

## Inertialization

David Bollo, *Inertialization: High-Performance Animation Transitions in 'Gears of War'*, GDC 2018 (**checked** as a reference in a published bibliography). The transition stores the offset between the old and new pose and decays it over time, so a transition needs no blend tree on both sides. It is the standard fix for popping at transitions.

```rust
// Inertialization sketch: keep the old-to-new pose offset and decay it.
// Each frame: pose = new_clip_pose + offset * decay(t); decay falls to 0 over time.
fn inertialize_step(offset: &mut Quat, t: f32, halflife: f32, dt: f32) -> f32 {
    let decay = (-dt / halflife * std::f32::consts::LN_2).exp();
    *offset = offset.slerp(Quat::IDENTITY, 1.0 - decay);
    decay
}
```

## Motion matching

Michael Büttner and Simon Clavet, *Motion Matching – The Road to Next Gen Animation*, nucl.ai 2015 (**checked**: cited in the published Learned Motion Matching paper). Simon Clavet, *Motion Matching and The Road to Next-Gen Animation*, GDC 2016 (**checked**: cited in the same bibliography and in Ubisoft's own description).

The idea: store a database of clip frames with feature vectors (foot positions, velocities, desired trajectory). Every few frames, search the database for the frame whose features are nearest to the current desired features, and jump to it. No state graph: animators tune features, not transitions.

Cost: the database holds all the animation data, and the search is linear in its size (or accelerated by a tree, which is a spatial-structure problem; `data-and-memory.md`).

## Learned motion matching

Daniel Holden, Oussama Kanoun, Maksym Perepichka, Tiberiu Popa, *Learned Motion Matching*, ACM TOG 39(4), Article 1, SIGGRAPH 2020, DOI 10.1145/3386569.3392440 (**checked**). The authors break motion matching into its steps and replace each with a learned model: a network that compresses the database into an output and removes the need to store clip data at runtime. The paper reports constant CPU cost and far lower memory, while keeping the controllability that made motion matching attractive.

Ubisoft describes the same approach being used in *Far Cry 6* (**checked**, Ubisoft's interview on the project).

## Neural controllers

- **Phase-functioned neural networks.** Daniel Holden, Taku Komura, Jun Saito, *Phase-Functioned Neural Networks for Character Control*, ACM TOG 36(4), SIGGRAPH 2017 (**checked** through a citing paper; *memory* for the venue details).
- **Neural state machines.** Sebastian Starke et al., 2019 (*memory*). A learned replacement for the state machine that outputs the pose directly.

## Physics-driven characters

Bergamin, Clavet, Holden, Forbes, *DReCon: Data-Driven Responsive Control of Physics-Based Characters*, ACM TOG 38(6), 2019 (**checked** through a citing paper's bibliography). A physics-simulated character that follows a data-driven reference motion, and recovers from disturbances. Relevant to physics-driven motion later, not to the first animation system.

## Other references

- Gleicher, *Retargetting Motion to New Characters*, SIGGRAPH 1998 (*memory*): moving a clip to a different skeleton, a prerequisite for shared animation libraries.
- Holden, *Character Control with Neural Networks and Machine Learning*, GDC 2018 (**checked** as a reference in a published bibliography).

## Where we stand

No skeleton, skinning, or animation system exists in WeaveEngineX. The renderer draws rigid instances. Animation is a planned phase that needs a skeleton component, a skinned vertex format, and a clip asset type.

## What we take

1. Phase 1: skeleton and linear blend skinning with a clip asset, then inertialization for transitions. Standard, shippable, testable (a pose-error test against reference clips).
2. Phase 2: motion matching with a feature database, after the clip asset exists. Measure the search cost on the GTX 1050's CPU budget.
3. Phase 3 (research): learned motion matching. The paper's claims are the test: memory and CPU cost against our motion matching, on the same clips.
4. Dual quaternion skinning when a measured twist artifact appears, not before.
