//! The domestic cat (`creatures/cat.rs`): it holds at any device rate, its hiss is as loud at any
//! of them, and its purr (`creatures/purr.rs`) sounds on the in-breath as well as the out-breath.
//! The rate and purr checks follow jamesondh/chimera-vocal-synth#123's.
use chimera::creatures::{CreatureVoice, creature_by_id};

fn cat(fs: f64) -> CreatureVoice {
    chimera::creatures::init();
    CreatureVoice::new(creature_by_id("cat").expect("the cat is registered"), fs, &[])
}

fn render(v: &mut CreatureVoice, seconds: f64) -> Vec<f32> {
    let mut out = vec![0.0f32; (seconds * v.fs_out) as usize];
    for chunk in out.chunks_mut(128) {
        v.render(chunk);
    }
    out
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

fn call_rms(fs: f64, call: &str) -> f64 {
    let mut v = cat(fs);
    v.play_call_id(call, None, 1.0);
    let out = render(&mut v, 1.2);
    assert!(out.iter().all(|x| x.is_finite()), "{call} at {fs} Hz went NaN");
    rms(&out)
}

#[test]
fn the_cat_holds_at_any_device_rate() {
    // The cat's pharynx is under 3 cm: at 2x a 16 kHz headset (32 kHz) its three sections would
    // be shorter than the stable minimum. min_rate raises the oversampling instead. The hiss is
    // the airway's turbulence, whose level followed the internal rate (2.4x between 96 and 192 kHz).
    for fs in [8000.0, 16000.0, 22050.0, 32000.0, 44100.0, 96000.0] {
        assert!(cat(fs).fs >= 64000.0, "internal rate {} at {fs} Hz", cat(fs).fs);
    }
    for call in ["meow", "sing", "purr", "hiss"] {
        let reference = call_rms(48000.0, call);
        assert!(reference > 1e-3, "{call} is silent at 48 kHz");
        for fs in [8000.0, 16000.0, 32000.0, 44100.0, 96000.0] {
            // an 8 kHz device carries nothing above 4 kHz, where most of the hiss is
            if call == "hiss" && fs < 16000.0 {
                continue;
            }
            let r = call_rms(fs, call);
            assert!(r > 0.5 * reference && r < 2.0 * reference, "{call} at {fs} Hz: RMS {r:.4}, 48 kHz {reference:.4}");
        }
    }
}

/// The strongest envelope periodicity between 12 and 60 Hz (the shortest lag near the top).
fn pulse_rate(x: &[f32], fs: f64) -> f64 {
    let d = 48;
    let env: Vec<f64> = x.chunks(d).map(|c| c.iter().map(|s| s.abs() as f64).sum()).collect();
    let mean = env.iter().sum::<f64>() / env.len() as f64;
    let env: Vec<f64> = env.iter().map(|e| e - mean).collect();
    let efs = fs / d as f64;
    let ac = |l: usize| (0..env.len() - l).map(|i| env[i] * env[i + l]).sum::<f64>() / (env.len() - l) as f64;
    let lags: Vec<usize> = ((efs / 60.0) as usize..(efs / 12.0) as usize).collect();
    let top = lags.iter().map(|&l| ac(l)).fold(f64::MIN, f64::max);
    let best = lags.iter().copied().find(|&l| ac(l) >= 0.85 * top && ac(l) >= ac(l - 1) && ac(l) >= ac(l + 1)).expect("no envelope periodicity between 12 and 60 Hz");
    efs / best as f64
}

#[test]
fn the_purr_sounds_breathing_in_and_out() {
    let fs = 48000.0;
    let mut v = cat(fs);
    v.play_call_id("purr", None, 1.0);
    let out = render(&mut v, 5.0);
    let seg = |a: f64, b: f64| &out[(a * fs) as usize..(b * fs) as usize];
    // four breaths: out for 585 ms, then in for 652 ms; measured away from the turns
    let cycle = 0.585 + 0.652;
    let (mut re, mut ri) = (0.0, 0.0);
    for c in 0..4 {
        let t = c as f64 * cycle;
        let (exhale, inhale) = (seg(t + 0.1, t + 0.5), seg(t + 0.69, t + 1.2));
        re += rms(exhale) / 4.0;
        ri += rms(inhale) / 4.0;
        for (name, s) in [("out", exhale), ("in", inhale)] {
            let rate = pulse_rate(s, fs);
            assert!((rate - 25.0).abs() < 1.5, "breath {c} {name}: purr pulses at {rate:.1} Hz, set 25");
        }
    }
    assert!(re > 0.01, "the purr is too quiet to hear: RMS {re:.4}");
    // cats purr about 2 dB quieter breathing in (0 to 5.8 dB)
    let db = 20.0 * (ri / re).log10();
    assert!((-6.0..=0.0).contains(&db), "in-breath {db:.1} dB against the out-breath, cats about -2");
}

#[test]
fn breathing_in_without_the_purr_is_nearly_silent() {
    // The ordinary vocal folds only vibrate on positive pressure: the in-breath sound is the
    // purr valve's, not the folds'.
    let fs = 48000.0;
    let def = creature_by_id("cat").unwrap();
    let held = |purr: f64| {
        let mut v = cat(fs);
        let set = [("breath", -0.8), ("purr", purr), ("pressure", 9.0), ("mouth", 0.0)];
        v.set_params(&set.map(|(k, x)| (def.param_index(k).unwrap(), x)));
        v.set_gate(1.0);
        let out = render(&mut v, 1.0);
        rms(&out[(0.3 * fs) as usize..])
    };
    let (folds, purr) = (held(0.0), held(1.0));
    assert!(folds < 0.1 * purr, "in-breath RMS {folds:.5} with the folds, {purr:.5} purring");
}

#[test]
fn the_purr_valve_is_off_until_the_purr_is_asked_for() {
    // the meow is the same to the sample whether or not the purr's dials exist at their rest
    let def = creature_by_id("cat").unwrap();
    let mut a = cat(48000.0);
    let mut b = cat(48000.0);
    b.set_params(&[(def.param_index("purrRate").unwrap(), 33.0)]);
    a.play_call_id("meow", None, 1.0);
    b.play_call_id("meow", None, 1.0);
    assert_eq!(render(&mut a, 1.2), render(&mut b, 1.2));
}
