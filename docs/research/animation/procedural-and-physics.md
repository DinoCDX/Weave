# Procedural and physics-based animation

Procedural animation generates motion from rules or physics instead of playing clips. It covers secondary motion (hair, fat, cloth-like parts), locomotion generated from a model, and characters whose motion is produced by a physics simulation.

## Secondary motion: springs

A damped spring pulls a value toward a target: `a = k(target − x) − c·v`. Chains of springs give hair, tails, and jiggle. Unity's *dynamic bone* and Unreal's *AnimDynamics* nodes are the common forms (*memory*, both are documented engine features).

```rust
// Damped spring step (semi-implicit Euler), per scalar or per vector component.
struct Spring { x: f32, v: f32, k: f32, c: f32 }
impl Spring {
    fn step(&mut self, target: f32, dt: f32) {
        let a = self.k * (target - self.x) - self.c * self.v;
        self.v += a * dt;
        self.x += self.v * dt;
    }
}
```

Stability: semi-implicit Euler is stable for a fixed step; the step must be fixed (the same rule as physics, `research/core/loop-and-time.md`) or the spring behaves differently on different frame rates. Critical damping (`c = 2·sqrt(k)`) gives a non-oscillating response; a lower `c` gives a jiggle.

## Procedural locomotion

**SIMBICON.** Yin, Loken, van de Panne, *SIMBICON: Simple Biped Locomotion Control*, ACM TOG 26(3), SIGGRAPH 2007 (*memory* for the venue; the paper's title and year are **checked** in the UBC list of van de Panne's papers). A feedback controller for a physically simulated biped: a state machine of stance and swing phases, with joint targets computed from the body's balance and velocity. The controller walks, turns, and recovers from pushes without reference clips.

**Phase-functioned networks.** Holden, Komura, Saito, SIGGRAPH 2017 (**checked** through a citing paper). A network whose weights depend on the gait phase, producing kinematic locomotion from motion data. Bridges procedural and data-driven motion.

## Physics-driven characters

**DeepMimic.** Xue Bin Peng, Pieter Abbeel, Sergey Levine, Michiel van de Panne, *DeepMimic: Example-Guided Deep Reinforcement Learning of Physics-Based Character Skills*, ACM TOG 37(4), Article 143, SIGGRAPH 2018, DOI 10.1145/3197517.3201311 (**checked**). Reinforcement learning trains a policy that imitates a reference clip in simulation and adds a task objective (walk toward a target). The paper shows recovery from perturbations, motion-captured flips and spins, and retargeted motion. The reward combines a pose-tracking term with a task term; the policy outputs joint torques.

**DReCon.** Bergamin, Clavet, Holden, Forbes, *DReCon: Data-Driven Responsive Control of Physics-Based Characters*, ACM TOG 38(6), 2019 (**checked** through a citing paper). A kinematic controller provides a reference; a physics character follows it and recovers from disturbances. A practical middle ground: data-driven control with physical reactions.

**Ragdolls and blends.** A ragdoll is a skeleton of rigid bodies joined by joint constraints (*memory*). Blending between an animated pose and a ragdoll (partial ragdoll, active ragdoll) is how modern games react to hits. The blend is the hard part: the ragdoll pose is only a target, and the transition must keep the body from snapping.

**Physics-driven muscles.** Muscle-based biped models (*memory*; the Peng and van de Panne group's work on muscle-based bipeds, cited in the DeepMimic project page **checked**). Research-grade; not a game-ready system.

## Euphoria and the procedural-animation tradition

NaturalMotion's Euphoria, used in several Rockstar titles of the Grand Theft Auto era (*memory*, widely reported), blends physically simulated responses into keyframed animation to make reactions depend on the situation. Public descriptions are press and developer talks; the internals are not published. We take the idea (physics reacts, keyframes guide), not the system.

## Costs

A spring chain costs a few operations per bone per tick: negligible. A physics-driven character costs a physics solve per joint and a controller: a real budget (one character is affordable; a crowd is not). Reinforcement learning policies cost a neural network evaluation per tick plus training offline (*memory*; the DeepMimic paper reports its training on large compute).

## Determinism

Springs and controllers are deterministic if their steps are fixed and their floating-point order is fixed (`research/core/physics.md`). Learned policies are deterministic at inference if the network runs in a fixed order with fixed precision; their training is not part of the simulation.

## Where we stand

No procedural animation exists. Springs are the first candidate: small, testable, and useful for hair and props before a skeleton is complete.

## What we take

1. Damped springs for secondary motion, with a fixed step and a test: critically damped response, and identical results at different frame rates (the step is fixed).
2. SIMBICON-style feedback controller as the first physics-driven character, once rigid-body physics exists (`research/core/physics.md`). Test: the controller walks for N steps without falling on flat ground.
3. Partial ragdoll blending as the hit-reaction system, after the physics engine and the skeleton are in place.
4. DeepMimic-style learning as a research track only; its training is offline, so a trained policy is an asset, and its inference cost must be measured on the reference CPU first.
