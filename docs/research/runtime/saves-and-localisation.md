# Save systems and localisation

## Save systems

### What a save is

A save is a snapshot of the world at a point the player chose, plus enough metadata to load it. For WeaveEngineX the snapshot is the scene format (`weave-loom`'s `.wsc` with its checksums and schema hash), not a separate format. The save-specific concerns are slot management, atomic writes, versioning, and recovery.

### Atomic writes

A save written in place can be corrupted by a crash mid-write. The standard pattern: write to a temporary file in the same directory, flush and sync it to disk, then rename it over the old file, which is atomic on the same file system on Windows and Linux (*memory*; POSIX `rename`, and `MoveFileEx` with replace on Windows). Keep the previous save as a backup, so one bad write never destroys the only copy.

```rust
// Atomic save (sketch): temp file in the same directory, sync, then rename over the target.
fn save_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;                 // data reaches the disk before the rename
    }
    std::fs::rename(&tmp, path)        // atomic replace on the same volume
}
```

### Corruption and recovery

The scene format already validates before applying (`D-S14`, `D-S15`: a failed load changes nothing) and checks each chunk's CRC32. A save that fails validation is reported with the section and chunk named, and the previous backup is offered. Never load a partially valid save silently.

### Versioning and migration

A save outlives the game version that wrote it. Two rules, from the scene format:

1. Refuse to load a newer format version with a message, never guess (`SceneError::Version`).
2. For an older version, migrate with declared, tested conversions. The scene format does not have migrations yet (`scripting-and-tooling.md`); a save format needs them before the first release.

Schema hashes change when a component's fields change; a save written under an old schema must either migrate or be refused with the changed fields named.

### Slots, metadata, and cloud

Each slot stores a small header (name, time, play time, a screenshot, the version) so a menu can list saves without loading them. Cloud saves (platform services, *memory*) sync files; a conflict policy is needed (last write wins is simplest; a merge is rarely worth it).

### Determinism and replays

A save at a tick boundary, with the tick number and the input log from that point, can reproduce the game exactly (`research/core/networking.md`, `loop-and-time.md`). Saves that capture only visual state cannot be replayed. This is a reason to make the save the full simulation state.

### Plan

Atomic writes with a backup, the scene format as the save format, slot headers, and a migration test that loads each shipped version's sample save.

## Localisation

### Scope

Everything the player reads or hears as language: UI strings, subtitles, dialogue, item names, tutorial text, and voice-over. Localisation is mostly a data problem with a few hard rendering and layout problems.

### String tables and keys

Every user-visible string is referred to by a stable key, not by its English text. Translators work on a table of keys with context notes. Missing translations fall back to the default language and are reported in a build check (*memory*; standard practice, and the format most engines use is a key-value table, often in XLIFF or PO files).

### Plurals, gender, and formatting

Plural rules differ by language (English has two forms; Arabic has six; *memory*, the Unicode CLDR plural rules). A message format (ICU MessageFormat, *memory*) expresses plurals, selects, and numbers, dates and currency in one string. Never build a sentence by concatenating fragments: word order differs across languages.

### Text direction and fonts

- **Right-to-left** languages (Arabic, Hebrew) need the bidirectional algorithm (Unicode UAX #9, *memory*), mirrored layouts for UI, and shaping (HarfBuzz, `input-ui-audio.md`).
- **Font coverage**: a font lacks glyphs for many scripts; fallback fonts per script are needed, and their metrics must match for layout (*memory*).
- **CJK** needs line breaking rules (UAX #14, *memory*) that differ from space-separated languages.
- **Text expansion**: German and Finnish strings are often 30 to 40 percent longer than English (*memory*). UI layouts must allow it, with truncation or wrapping rules.

### Voice and subtitles

Subtitle timing is per language, not a translation of the English timing. Audio files are per language; the subtitle file is keyed to the same events (*memory*).

### Tooling

An export of the key table with context to translators, an import that checks placeholders (a translation that drops `{name}` is an error), and a screenshot tool showing each string in its UI context.

### Plan

String keys from the first UI string, an ICU-style message format, RTL and CJK tests in the UI layout, and placeholder validation in the build.

## What we take

1. Atomic saves with a backup, and the scene format as the save format.
2. Refuse newer versions; migrate older ones with tests; save the full simulation state so saves replay.
3. Stable string keys with a message format; never concatenated sentences.
4. Layout tests with long strings, RTL text, and CJK line breaking before any second language is added.
