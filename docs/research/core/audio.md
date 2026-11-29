# Audio

## The real-time constraint

Audio runs on its own thread with a deadline: a buffer of a few milliseconds must be filled on time or the sound clicks. Rules that follow: no allocation, no locks that the main thread may hold, no file IO, and no waiting on the simulation. Commands from the game reach the audio thread through a lock-free queue. This is common practice in engines (*memory*); the exact design varies.

## Spatial audio

- **Panning and attenuation.** Gain and left-right balance from the listener's position; attenuation with distance by a chosen curve.
- **HRTF.** Head-related transfer functions model how the ear and head filter sound by direction. Binaural rendering with measured HRTFs gives convincing elevation and front-back cues (*memory*; Valve's Steam Audio and others implement it).
- **Ambisonics.** A scene representation in spherical harmonics, rotated with the listener and decoded to speakers or headphones. Michael Gerzon's work on periphony (1973, *memory*) is the origin; Ambisonics is the standard for scene-based spatial audio in engines.

## Occlusion and propagation

Sound through walls: a ray or a simplified path test from source to listener, with a filter for the blocked case, and a reflection or reverb model for the room. Full acoustic simulation (ray-traced or wave-based) is a research topic (*memory*; Valve's and Microsoft's published work).

## Determinism

Audio does not affect the simulation, so it does not need to be deterministic. Keep it out of the simulation: the game reads audio state but never reads samples back into gameplay. Sounds triggered by the simulation are queued as events with their tick, so replays fire the same events.

## Where we stand

No audio exists in WeaveEngineX. The first module would be a backend (a crate wrapping a platform audio API) and an event queue fed from the tick.

## What we take

1. A separate audio thread and a lock-free command queue, with a test that the queue never blocks the tick.
2. Simulation events queued with their tick number, so audio triggers are reproducible.
3. HRTF or Ambisonics later, once a spatial audio requirement exists.
