# Cat creature: handoff notes

Work in progress on adding a domestic cat to the bestiary, with the longer-term goal of a
"Bongo Cat"-style meow synth that sings melodies. This file is a handoff between sessions; delete
it once the work lands.

## Goal

1. A physically modelled cat voice in the existing engine (in progress).
2. Drive it from note input so each note is a meow variant (keys, note length and held notes
   work; a choir and a sequencer are not started).

**The target is a pop-song cat, not a field recording.** The physics is there so a note has a
mouth, a breath and a shape; where a real cat and a singable note disagree, the note wins.
That means meows sit at the played key (the tune in the reference sample runs 370 to 560 Hz, and
a 760 Hz peak was heard as too high and synthetic), pitch stays flat enough to carry a melody,
and sourced anatomy is a starting point for the ear to overrule. Don't spend work making a call
more lifelike unless it also sounds better in a song.

## What exists

- `crates/chimera/src/creatures/cat.rs`: new creature on the generic mammal airway
  (`mammal_airway`), modelled on `seal.rs`.
- `crates/chimera/src/creatures/mod.rs`: `pub mod cat;` and `cat::def()` in `CREATURES`.

Build and render:

```
cargo build --release -p chimera-cli
./target/release/chimera render creature cat out/creatures
./target/release/chimera render creature cat out/creatures --param size=1.3 --param tongue=0.2
```

The render is one WAV: a 1.2 s sustained note at the default pitch, 0.4 s release, then each call
in order (meow, mew, mrrp, yowl, hiss), each followed by 0.5 s.

## Design

- Geometry at size 1: trachea 9 cm, pharynx 3.5 cm, oral 6.5 cm (10 cm glottis to lips), nasal
  6 cm. These are estimates, not measured anatomy.
- Articulation is `mouth` (the front third of the oral tube tapers to the lip opening), `nasal`
  (velum port) and `tongue`, one degree of freedom: 0 is bunched forward under the palate ("ee":
  wide throat, a hump at 60% of the oral tube), 1 is pulled back and down ("ah": narrow throat,
  wide mouth), 0.5 is flat. Held at 150 Hz, the first two resonances measure about 450/3100 Hz at
  tongue 0, 1300/2500 Hz at tongue 1 with the mouth open, and 580/2270 Hz at tongue 1 with the
  mouth nearly shut ("oo").
- A meow is one gesture: mouth closed with velum open (nasal "m"), then ee-ah-oo as the tongue
  slides back while the jaw opens and closes, under a rise-fall pitch.
- Params: pitch, mouth, nasal, bright, breathy, rough (glottis `chaos`), trill (24 Hz breath
  pulsing for the chirrup), pressure, size, tongue.
- `size` (0.8 to 1.6) scales pharynx and oral length at runtime through `set_tube_targets`. The
  tubes are built at the smallest size so every playable size only lengthens sections (CFL-safe).
- `oversample: 2` (96 kHz internal): about 14% of real time natively. At 4x the voiced calls
  measured the same (resonances within 2%) for four times the cost.

## Listening history

- v1 (8 cm tract, wide mouth flare to 3.1 cm², bright source, meow peaking at 600 Hz): user
  verdict "a cat high on helium". Resonances measured near 1.2, 3.3 and 5 kHz.
- v2 (current): 10 cm tract, mouth flare capped at about 1.9 cm², softer glottal closure, lower
  default brightness, all call pitches down about 22% (meow now 380 → 470 → 320 Hz). Added the
  `size` control. Rendered at size 1.0 and 1.3 for A/B.

- v3 (current): the tongue control, and every call rewritten around it. In the meow the second
  resonance now falls from 3.0 to 2.3 kHz while the first goes 770 → 1150 → 840 Hz (v2: 2.3 to
  2.6 kHz and 890 → 1040 → 780 Hz, a pitch glide on one vowel). The hiss waits for the folds to
  part (no voiced blip) and is about as loud as the other calls. 2x oversampling, `GAIN` up 28%.
  **Not yet heard by the user.**

Next tuning levers if it still sounds too small: raise the `size` default, lower `bright`, lower
call pitches further (male meows peak nearer 370 Hz, females nearer 600 Hz).

## Known issues

- The hiss's level depends on the internal sample rate: with the same gains it was 2.4 times
  louder at 96 kHz than at 192 kHz. The turbulence sources are not rate-compensated, so a 16 or
  32 kHz device (other internal rates) will hiss at another level. Voiced calls are unaffected.
- The chirrup's pulses differ with `size` (they swell at 1.0, stay flat at 1.3 on v2). Not
  looked into.
- With a pitch above about 400 Hz the harmonics sample the tract too sparsely to show the "ee"
  first resonance; the falling second resonance carries the vowel change.
- The Bestiary drawing in `src/ui/creatureVisuals.ts` is a placeholder head profile. It does not
  show the tongue or the nasal tube.
- In the browser (headless Chromium in a cloud container) the cat plays all calls with no
  errors. The worklet load there read 0.7 to 1.3 at 4x, but the seal read 0.9 on the same
  machine, so that number says little; it has not been measured on a real device at 2x.
- `golden_creatures.rs` compares only the four creatures the TypeScript engine had; the cat has
  no golden audio. A behavioural test of the meow (the second resonance falls) would pin v3.
- Purring is out of scope so far; it needs a different source mechanism.

## Toward singing

The target (a sample the user supplied; not in git) is a tune on F#4 to C#5 (369-557 Hz) of
meows mostly 0.1-0.5 s long. Each sits flat on its note, within about 10 cents, with a 0.1 s
scoop in and a drop at the end, and opens bright in its last third. The plan: one cat per note
(a choir, so no single airway has to do anything impossible), and get the single note right first.

Done:

- Calls can be played as notes (`CreatureVoice::play_call_as`): a `rate` runs the call's time
  faster or slower, and a `held` call waits at its hold point (`CallDef::hold`) until
  `release_call`. `CallDef::fit(dur)` gives the rate and hold for a note of a given length.
- The cat's `sing` call ("Sung meow"): flat on the note (pitch_ref 440), a short scoop, the
  mouth opening late, hold point on the open "ah", the pitch dropping as the mouth shuts.
- In the Bestiary, a key holds its call until the keys are let go (set the Keys menu to
  "Sung meow"). The call buttons play as before.
- `chimera render creature cat out --call sing --notes "A4:0.5 F#4:0.5 -:0.3 A4:2.0"` renders a
  tune (`out/cat-notes.wav`), one voice.

- "Note length" beside the Keys menu (`src/ui/keyLength.ts`): how long a key plays the chosen
  call, from 0.12 s to twice its written length, in 0.04 s steps plus the call's own length. A
  call with a hold point starts at half length (the sung meow: 0.28 s, an eighth note near
  107 bpm; the reference tune's notes are mostly 0.1-0.25 s, its exposed meows about 0.5 s).
  Holding the key still waits at the hold point; the rest then plays at the same rate.

How short a note can be (sung meow on A4, measured, not heard): intact down to 0.14 s; at 0.10 s
the mouth opens but no longer closes; at 0.07 s it is 40% quieter and rings on to 0.13 s; at
0.05 s the vowel sweep collapses. The limit is the control smoothing (mouth and tongue 30 ms,
breath on 20 ms, off 50 ms), not the acoustics: shortening those for the sung call moves the
floor, with no change to how the sound is made.

Caching, pencilled in (nothing built): speeding up rendered audio is sampling and brings the
helium shift back, and a fast note costs the same to simulate as a slow one, so caching is not a
speed tool. Its use is the choir. A sung note is fully determined by (call, pitch, rate, hold
time, the performer's dials), and the engine is deterministic, so a song's notes can be rendered
once, off the audio thread, keyed on those values, and mixed as plain buffers: voices then cost
a mix, not a simulation each. Live playing would still need real voices (about 14% of real time
each natively at 2x) or a small pool of them. Effects (reverb, chorus, detune between cats) sit
after the mix either way. All of this is additive: a second voice path beside the engine, which
keeps the fork close to upstream.

Not done:

- Voices. The engine runs one creature at a time, so consecutive notes cut each other off and
  nothing overlaps. A song needs several cat voices mixed, live or rendered offline.
- A note-to-call mapping and a sequencer or song format; placing the "m" before the beat.
- The held "ah" is static (no vibrato or drift).
- Variants ("mmmmeow", a bare "ow").

## The purr

The purr is a separate valve (`creatures/purr.rs`, after upstream PR 123): the folds snap shut
and release about 25 times a second, driven by the muscle and not by the airflow, so it sounds
breathing in as well as out. It plugs into the cat at one point (the glottal area in `sample()`)
and three params: `purr` (the mix), `purrRate`, `breath` (in or out). The param names, the call
id and `CreatureDef::min_rate` are the same as in that PR, so a later merge lines up.

- Off, it costs one comparison per sample: the valve is not stepped while `purr` is 0. 30 s of
  meows render bit-identically with and without it, and no slower (4.0 to 5.1 s with, 5.0 to
  5.6 s without, on a noisy machine).
- `min_rate: Some(64000.0)` holds the cat's internal rate up on slow devices (a 16 kHz headset
  ran it at 32 kHz). It changes nothing at 44.1 kHz or above, and nothing for the other creatures.
- The hiss level followed the internal rate (0.098 RMS at a 48 kHz device, 0.24 at 16 kHz). The
  cat now scales its own noise gains by `fs/96000`; the engine-wide `compute_noise` is untouched,
  so the human voice and its goldens don't move. Now 0.098 to 0.112 at 16 to 96 kHz.
