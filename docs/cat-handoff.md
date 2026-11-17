# Cat creature: handoff notes

Work in progress on adding a domestic cat to the bestiary, with the longer-term goal of a
"Bongo Cat"-style meow synth that sings melodies. This file is a handoff between sessions; delete
it once the work lands.

## Goal

1. A physically modelled cat voice in the existing engine (in progress).
2. Later: drive it from note input so each note is a meow variant (not started).

## What exists

- `crates/chimera/src/creatures/cat.rs`: new creature on the generic mammal airway
  (`mammal_airway`), modelled on `seal.rs`.
- `crates/chimera/src/creatures/mod.rs`: `pub mod cat;` and `cat::def()` in `CREATURES`.

Build and render:

```
cargo build --release -p chimera-cli
./target/release/chimera render creature cat out/creatures
```

The render is one WAV: a 1.2 s sustained note at the default pitch, 0.4 s release, then each call
in order (meow, mew, mrrp, yowl, hiss), each followed by 0.5 s.

## Design

- Geometry at size 1: trachea 9 cm, pharynx 3.5 cm, oral 6.5 cm (10 cm glottis to lips), nasal
  6 cm. These are estimates, not measured anatomy.
- Flat tongue, so no vowel space. The only articulation is `mouth` (the front third of the oral
  tube is the jaw/lip aperture) and `nasal` (velum port).
- A meow is one gesture: mouth closed with velum open (nasal "m"), mouth opens (resonances rise),
  mouth closes (they fall), under a rise-fall pitch.
- Params: pitch, mouth, nasal, bright, breathy, rough (glottis `chaos`), trill (24 Hz breath
  pulsing for the chirrup), pressure, size.
- `size` (0.8 to 1.6) scales pharynx and oral length at runtime through `set_tube_targets`. The
  tubes are built at the smallest size so every playable size only lengthens sections (CFL-safe).
- `oversample: 4` (192 kHz internal) to give the short tubes enough sections. About 50% of real
  time natively.

## Listening history

- v1 (8 cm tract, wide mouth flare to 3.1 cm², bright source, meow peaking at 600 Hz): user
  verdict "a cat high on helium". Resonances measured near 1.2, 3.3 and 5 kHz.
- v2 (current): 10 cm tract, mouth flare capped at about 1.9 cm², softer glottal closure, lower
  default brightness, all call pitches down about 22% (meow now 380 → 470 → 320 Hz). Added the
  `size` control. Rendered at size 1.0 and 1.3 for A/B. **Not yet heard by the user.**

Next tuning levers if it still sounds too small: raise the `size` default, lower `bright`, lower
call pitches further (male meows peak nearer 370 Hz, females nearer 600 Hz).

## Known issues

- `crates/chimera/tests/golden_creatures.rs` fails in two tests
  (`defs_serialise_like_typescript`, `preview_telemetry_serialises_like_typescript`). They compare
  the creature list against a golden snapshot of the original four. The cat needs adding to the
  goldens, or the tests need to skip creatures without a TypeScript reference. All other
  `cargo test -p chimera` tests passed on v1; the suite has not been re-run on v2.
- The CLI pitch check reports about 836 Hz against a 420 Hz target at size 1.3. This is an octave
  error in the estimator: the 421 Hz fundamental is present in the spectrum, but the second
  harmonic sits on the first resonance and dominates.
- Output level is low after the retune (peak about 0.33 to 0.44). `GAIN` in `cat.rs` can come up.
- The hiss is the weakest call, and v1 showed faint tonal remnants at its tail.
- The formant movement during the mouth gesture looked subtle on the v1 spectrogram. If the meow
  reads as a pitch glide with no "e-a-o-u" change, the aperture profile in `control()` needs more
  range, or the tongue needs one degree of freedom.
- No UI visuals: `src/ui/creatureVisuals.ts` has no `cat` entry, and the Bestiary has not been
  run in the browser with the cat. The WASM build has not been built or tested.
- 4× oversampling may be too heavy for the AudioWorklet; try 2×.
- The CLI cannot override creature params, so A/B renders currently mean editing a default and
  rebuilding. A `--param key=value` option on `render creature` would speed up tuning.
- Purring is out of scope so far; it needs a different source mechanism.

## Toward singing

- Calls carry a `pitch_ref`, and the keyboard path scales call pitches to the played note, so the
  Bestiary keyboard should already play pitched meows.
- The Sing tab (lyrics and piano roll) is wired to the human airway only. A meow song needs a
  note-to-call mapping: pick mew, meow or a held "maaa" by note length, stretch the gesture to the
  note duration, and place the nasal onset before the beat as the human singer does consonants.
