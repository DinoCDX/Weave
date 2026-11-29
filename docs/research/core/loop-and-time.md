# The frame loop and time

## The problem

A game runs a simulation (physics, gameplay, scripts) and presents frames. The two run at different rates, and the display, the simulation, and the input sampling all have their own clocks. Get this wrong and the game runs faster on faster machines, judders, or stops being deterministic.

## Fixed timestep with an accumulator

Glenn Fiedler, *Fix Your Timestep!*, Gaffer On Games, part of his *Game Physics* series (**checked**: article and method). The simulation advances in fixed steps `dt`. Real elapsed time accumulates; each whole `dt` is one simulation tick; the remainder becomes an interpolation factor `alpha` for drawing.

```rust
// Accumulator loop with render interpolation (sketch after Fiedler 2004).
const DT: f64 = 1.0 / 60.0;
let mut accumulator = 0.0;
let mut previous = world.snapshot();
let mut last = Instant::now();
loop {
    let now = Instant::now();
    accumulator += (now - last).as_secs_f64().min(0.25); // clamp: see spiral of death
    last = now;
    input.sample();
    while accumulator >= DT {
        previous = world.snapshot();
        world.tick(DT, &input);    // the only place state changes
        accumulator -= DT;
    }
    let alpha = accumulator / DT;
    render(lerp(&previous, &world.state(), alpha));
}
```

Two properties matter. The simulation is deterministic: the same ticks with the same inputs give the same state, whatever the frame rate. The presented frame is smooth: it is interpolated between the last two ticks.

## The spiral of death

If a frame takes longer than `DT`, the accumulator grows faster than it drains. Each frame runs more ticks, which takes longer, and the game stalls. Fiedler's article notes the problem; the fix is to clamp the frame time (as in the sketch) and accept that the simulation slows down under load, rather than trying to catch up (*checked* in developer discussions of the article; the clamp is the standard remedy).

## Variants

- **Variable timestep.** Simple and fine for rendering-only work. Gameplay and physics become frame-rate dependent, which breaks determinism and replays.
- **Dewitters game loop.** A variable frame with a fixed-step update and an interpolated draw, described in Koen Witters' 2012 article (*memory*, title and date to verify). It is the same idea with a different loop shape.
- **Engine scheduling.** Bevy's engine runs the fixed-timestep systems in a `FixedMainSchedule` inside `RunFixedMainLoop`, with input accumulated before the fixed loop and camera updated after it (**checked**, Bevy's own physics-in-fixed-timestep example). This is the same pattern written as a schedule.

## Frame pacing and vsync

Presenting at the display rate removes tearing but adds latency: a frame can wait a full refresh. Frame pacing means presenting when the frame is ready and not earlier. The usual setting is vsync off with an explicit frame cap for the GPU budget, and vsync on for a final product. The choice is measured, not assumed.

## Determinism

Fixed ticks and fixed inputs give determinism only if nothing else leaks in: wall-clock reads inside a tick, unordered iteration, floating-point reordering across threads, and random numbers without a seed. Factorio's lockstep design rests on exactly this (see `networking.md`). Rules we would adopt:

1. Simulation code reads time only from the tick counter.
2. Simulation randomness comes from a seeded generator owned by the world.
3. Iteration order over objects is by stable ID, not by memory address.
4. A per-tick state hash can be computed and compared (desync detection).

## Where we stand

`weave-heart` has a lifecycle and a tick, and a revision counter for change tracking. Whether the tick is a fixed timestep with an accumulator, and whether rule 1 to 4 hold, has not been verified in this document; the first check is to read `weave-heart`'s loop and confirm each rule with a test.

## What we take

1. Fixed-timestep simulation with interpolation for drawing (Fiedler).
2. The frame-time clamp (spiral-of-death protection), with a counter in the Output dock when it triggers.
3. Determinism rules 1 to 4, each with a test.
4. A per-tick state hash, which doubles as the desync check.
