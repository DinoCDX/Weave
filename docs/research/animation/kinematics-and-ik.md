# Kinematics and inverse kinematics

## Forward kinematics

A skeleton is a tree of joints. Each joint has a local transform relative to its parent; a joint's world transform is the product of its ancestors' local transforms. Forward kinematics (FK) computes world transforms from local ones. Every animation pipeline starts here: clips store local transforms, and FK turns them into world poses for skinning.

```rust
// World transform of a joint chain (FK). Joints are stored parent-first.
fn fk(joints: &[Joint], locals: &[Transform], world: &mut [Mat4]) {
    for i in 0..joints.len() {
        let local = locals[i].to_mat4();
        world[i] = match joints[i].parent {
            Some(p) => world[p] * local,
            None => local,
        };
    }
}
```

Parent-first ordering is a rule the data must hold; the loop above depends on it. The same loop is a natural compute-shader job for many skeletons at once.

## Inverse kinematics

Inverse kinematics (IK) solves for joint angles that put an end effector (a hand, a foot, a weapon tip) at a target. It is the tool for hands on objects, feet on uneven ground, and aiming.

### Analytic two-bone IK

For a chain of two bones (an arm or a leg), the joint angles have a closed form from the law of cosines, with a pole vector to choose the bend direction. It is exact, cheap, and used for the limbs of most character rigs. Its limit: only two bones.

```rust
// Two-bone IK, planar form (sketch). Returns the angle at the middle joint.
fn two_bone_angle(l1: f32, l2: f32, target_dist: f32) -> f32 {
    let d = target_dist.clamp(1e-4, l1 + l2 - 1e-4);   // clamp to reachable
    ((d * d - l1 * l1 - l2 * l2) / (2.0 * l1 * l2)).clamp(-1.0, 1.0).acos()
}
```

### Cyclic coordinate descent (CCD)

Rotate each joint, from the end of the chain toward the root, so that the end effector points at the target, and repeat until close enough. Simple and robust; known for unnatural, spiral-like poses on long chains and for slow convergence. Used in games since the 1990s; Jeff Lander, *Making Kine More Flexible*, Game Developer, 1998 (**checked**: cited in the FABRIK project page's references).

### FABRIK

Andreas Aristidou and Joan Lasenby, *FABRIK: A Fast, Iterative Solver for the Inverse Kinematics Problem*, Graphical Models 73(5), 2011, DOI 10.1016/j.gmod.2011.05.003 (**checked**).

FABRIK works on joint positions, not angles. A forward pass moves the end effector to the target and pulls each joint toward it at its bone length; a backward pass fixes the root and moves the chain back toward it. Repeat until the end is close enough. The paper compares it with CCD and Jacobian-transpose methods on very large chains and reports fewer iterations and more natural poses; it also avoids rotation matrices, which is why it is simple to implement.

```rust
// One FABRIK iteration on a chain of joint positions p[0] (root) .. p[n] (end). (sketch)
fn fabrik_iterate(p: &mut [Vec3], bone: &[f32], root: Vec3, target: Vec3) {
    let n = p.len() - 1;
    // Forward: move the end to the target, pull each joint back along the bone length.
    p[n] = target;
    for i in (0..n).rev() {
        let dir = (p[i] - p[i + 1]).normalize();
        p[i] = p[i + 1] + dir * bone[i];
    }
    // Backward: fix the root, push each joint forward along the bone length.
    p[0] = root;
    for i in 0..n {
        let dir = (p[i + 1] - p[i]).normalize();
        p[i + 1] = p[i] + dir * bone[i];
    }
}
```

Constraints (joint limits, orientation) are added by projecting positions into allowed cones; Aristidou, Chrysanthou, Lasenby, *Extending FABRIK with Model Constraints*, Computer Animation and Virtual Worlds, 2016 (**checked**: the paper's title and authors on the authors' site).

### Jacobian methods

The Jacobian maps joint velocities to end-effector velocity. Jacobian transpose is simple but slow to converge; the pseudoinverse and damped least squares (DLS) converge faster and handle singularities with damping. Samuel Buss, *Introduction to Inverse Kinematics with Jacobian Transpose, Pseudoinverse and Damped Least Squares Methods*, 2004 (*memory*; a standard tutorial). Used in robotics and in some high-quality character rigs.

### Full-body IK

Several end effectors (both feet, both hands, the pelvis) solved together, with a centre-of-mass or pelvis constraint. Common in animation tools (Unreal's Full Body IK node and Control Rig, Unity's Animation Rigging package; both *memory*, documented by their engines). FABRIK's multi-end-effector support (the 2011 paper) is the solver family behind several of these.

### Foot placement

The standard game use of IK: a ray from the hip or the foot finds the ground height; a two-bone IK puts the foot on the ground; the pelvis drops so that both feet reach. A pass per foot per frame, with smoothing so the foot does not snap. Its failure modes: feet that slide when the ground is steep and feet that clip through stairs when the ray misses an edge (*memory*; standard in shipping games).

## Constraints

- **Joint limits.** Each joint has an allowed range; the solver clamps or projects into it.
- **Pole vectors.** Choose the bend direction for two-bone chains (knees, elbows). Without a pole, the bend flips between frames.
- **Look-at.** Rotate a head or eyes toward a target within limits. A one-bone or small-chain IK.

## Costs on our targets

Two-bone IK is a few hundred floating-point operations per limb: negligible. FABRIK on a 20-joint chain is tens of iterations of short loops: small, but it scales with chain length and iteration count. Full-body IK with a centre-of-mass solve costs more and belongs on a budget (see `crowds-and-lod.md`).

## Where we stand

WeaveEngineX has no skeleton. The IK solvers above are all pure functions of joint positions or angles and can be written and tested without a renderer, which makes them the first animation code to build.

## What we take

1. Forward kinematics with a parent-first joint layout and a rule test (each joint's parent appears earlier).
2. Two-bone analytic IK with pole vectors for limbs. Test: the end lands on the target when reachable, and at the closest point when not.
3. FABRIK for chains longer than two bones, with a test against an analytic answer on a straight chain.
4. Foot placement as a per-foot IK with ground-height smoothing, after the skeleton exists.
5. Full-body IK only when a measurement shows the foot-placement result is not enough.
