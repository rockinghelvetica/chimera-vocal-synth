//! A call played as a note: run faster or slower, and held at its hold point until let go.
use chimera::creatures::{CreatureVoice, creature_by_id};

const FS: f64 = 48000.0;

fn run(v: &mut CreatureVoice, sec: f64) {
    let mut buf = vec![0.0f32; (sec * FS) as usize];
    for b in buf.chunks_mut(128) {
        v.render(b);
    }
}

#[test]
fn a_held_call_waits_at_its_hold_point_until_let_go() {
    let def = creature_by_id("cat").unwrap();
    let sing = def.call_index("sing").unwrap();
    let (pitch, mouth) = (def.param_index("pitch").unwrap(), def.param_index("mouth").unwrap());
    let mut v = CreatureVoice::new(def, FS, &[]);
    // as written the sung meow is over in 0.56 s; held, it is still sounding 3 s on, on its note
    // with the mouth open
    v.play_call_as(sing, Some(330.0), 1.0, 1.0, true);
    run(&mut v, 3.0);
    assert_eq!(v.active_call(), Some("sing"));
    assert!(v.gate > 0.9, "gate {}", v.gate);
    assert!((v.values()[pitch] - 330.0).abs() < 1.0, "pitch {}", v.values()[pitch]);
    assert!(v.values()[mouth] > 0.95, "mouth {}", v.values()[mouth]);
    // let go: the rest of the call (0.26 s) plays, and it ends
    v.release_call();
    run(&mut v, 0.15);
    assert_eq!(v.active_call(), Some("sing"));
    run(&mut v, 0.25);
    assert_eq!(v.active_call(), None);
}

#[test]
fn a_call_not_held_or_without_a_hold_point_plays_through() {
    let def = creature_by_id("cat").unwrap();
    let mut v = CreatureVoice::new(def, FS, &[]);
    v.play_call_as(def.call_index("sing").unwrap(), None, 1.0, 1.0, false);
    run(&mut v, 0.7);
    assert_eq!(v.active_call(), None);
    // the mew has no hold point: holding it changes nothing
    v.play_call_as(def.call_index("mew").unwrap(), None, 1.0, 1.0, true);
    run(&mut v, 0.5);
    assert_eq!(v.active_call(), None);
}

#[test]
fn rate_runs_a_call_faster_or_slower() {
    let def = creature_by_id("cat").unwrap();
    let meow = def.call_index("meow").unwrap();
    let mut v = CreatureVoice::new(def, FS, &[]);
    // the meow is 0.95 s as written (+0.05 s before the voice lets it go)
    v.play_call_as(meow, None, 1.0, 2.0, false);
    run(&mut v, 0.4);
    assert_eq!(v.active_call(), Some("meow"));
    run(&mut v, 0.15);
    assert_eq!(v.active_call(), None);
    v.play_call_as(meow, None, 1.0, 0.5, false);
    run(&mut v, 1.9);
    assert_eq!(v.active_call(), Some("meow"));
    run(&mut v, 0.2);
    assert_eq!(v.active_call(), None);
}

#[test]
fn a_call_is_fitted_to_a_notes_length() {
    let def = creature_by_id("cat").unwrap();
    let sing = &def.calls[def.call_index("sing").unwrap()];
    // shorter than the call (0.56 s): the whole gesture runs faster, let go at its hold point
    let (rate, hold) = sing.fit(0.28);
    assert!((rate - 2.0).abs() < 1e-12 && (hold - 0.15).abs() < 1e-12, "{rate} {hold}");
    // longer: as written, waiting at the hold point for the difference
    let (rate, hold) = sing.fit(2.0);
    assert!(rate == 1.0 && (hold - (0.3 + 2.0 - 0.56)).abs() < 1e-12, "{rate} {hold}");
}
