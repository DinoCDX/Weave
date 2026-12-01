# Accessibility and game feel

## Accessibility

### The guidelines

The Game Accessibility Guidelines (gameaccessibilityguidelines.com, **checked**) are the most used open set. They are grouped into basic, intermediate and advanced levels, and cover motor, vision, hearing, cognitive and speech needs, plus general settings. The site names the four most-complained-about issues as remapping, text size, colour-blindness, and subtitle presentation (**checked**).

The Xbox Accessibility Guidelines (XAG) are Microsoft's set, developed with the gaming and disability community, with the Gaming and Disability Player Experience Guide as a companion (**checked**: Microsoft's developer resources).

Unity's accessibility guide (2026, **checked**) gives concrete numbers: standard text needs a contrast ratio of at least 4.5 to 1 against its background, large text at least 3 to 1, and a high-contrast mode should reach 7 to 1 or more. It also recommends that no colour carries information alone (the collectibles differ by shape as well as colour).

### Requirements, mapped to the engine

| Area | Requirement | Where it lands in WeaveEngineX |
|---|---|---|
| Input | Remap every action; every action reachable by digital controls | action map (`input-ui-audio.md`) |
| Input | Support more than one device | device backends behind the normaliser |
| Text | Adjustable text size; readable default | UI text system (SDF glyphs, `input-ui-audio.md`) |
| Vision | No information by colour alone | UI and rendering review; shape cues for gameplay |
| Vision | Contrast ratios | UI theme and colour checks in the test suite |
| Vision | Screen reader support | retained UI tree exposed to platform APIs |
| Hearing | Subtitles for all important speech and sounds | subtitle keys tied to audio events (`saves-and-localisation.md`) |
| Hearing | Separate volume controls | audio bus structure (`input-ui-audio.md`) |
| Motor | Adjustable game speed | simulation time scale (fixed tick, scaled rate) |
| Motor | Stationary targets for precise menus | UI layout rule |
| Cognitive | Difficulty choice, changeable during play | game settings and the scripting layer |
| General | Settings saved; accessibility features described in game | save system; help screens |

The guidelines' own advice applies: decide the target level early, because the cost of retrofitting remapping or a screen-reader tree is much higher than designing for it.

### Testing accessibility

- **Contrast checks** as an automated test on the UI theme (the ratios above).
- **Colour-blindness simulation** of the test scenes with the standard filters (protanopia, deuteranopia, tritanopia), reviewed by a person (*memory*; the simulations are standard in graphics tools).
- **Remapping test**: every action rebound to a non-default input, and the game still functions.
- **Subtitle coverage**: every audio event in the event log has a subtitle key.
- **Playtesting with disabled players**: the guidelines and the Xbox materials both say it is needed; AbleGamers Player Panels is a service that connects studios with players (**checked**: Microsoft's list of resources).

## Game feel

Game feel is the responsiveness and weight of control: how quickly an input becomes a visible reaction, how the reaction feels, and how forgiving the rules are.

### Input latency

Latency is measured end to end: press to photon. The parts are device, sampling, simulation, render, and display. The target depends on the genre; fast action games are sensitive at tens of milliseconds, and the engine's share should be as small as possible. Measure with a light sensor and a high-speed camera on the reference machine (`input-ui-audio.md`), not by estimate.

### Input buffering and coyote time

- **Input buffering**: a press made slightly before the action is allowed (landing before a jump is ready) is remembered for a short window, and fires when the action becomes allowed. Window lengths are typically a few frames at 60 Hz (*memory*; standard in platform and fighting games).
- **Coyote time**: the action remains allowed for a short time after the condition ends (walking off a ledge and still jumping, *memory*; the name comes from the Wile E. Coyote gag, and the technique is common in platformers).

Both are rules in the simulation, so they must be deterministic: windows are counted in ticks, not in real time (`research/core/loop-and-time.md`).

### Feedback

Hit-stop, screen shake, and animation timing sell an impact. They are presentation, so they can use any clock, but any that change the simulation (a frame freeze that pauses physics) must be ticks. Screen shake and flashing are accessibility concerns as well: the photosensitivity guidance limits flashing frequency, and the option to reduce shake belongs in the settings.

### Measuring feel

Feel is not measured directly. The measurable parts are latency, the timing windows in ticks, and the number of inputs dropped or buffered; these are logged in the playtest build and reviewed.

## What we take

1. The basic guidelines as design requirements from the first UI and input features, with the target level recorded in the decision log.
2. The contrast and colour checks as automated tests; the remapping test in CI.
3. Subtitles keyed to audio events from the start.
4. Input buffering and coyote time as tick-counted rules with a test each.
5. A photosensitivity limit on flashing effects, and a setting to reduce screen shake.
