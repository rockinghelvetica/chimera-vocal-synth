//! A purr: a glottal valve gated at the purr rate (about 25 Hz) whatever the airflow's direction,
//! so it sounds breathing in as well as out. The ordinary glottis source only vibrates under
//! positive pressure; this follows the account in which laryngeal muscles close the glottis once
//! a cycle and the sound comes as it snaps open (Remmers & Gautier 1972).
//!
//! The mechanism, its timings and the breath lengths are from jamesondh/chimera-vocal-synth#123.
//! It is kept apart from any one creature so it plugs in and out: a creature owns a [`PurrValve`],
//! steps it only while its purr dial is up ([`PurrValve::on`]), and mixes its area into the
//! glottal port. A creature that never purrs pays one comparison a sample.

use super::types::{CallKey, Curve};
use crate::math::js_min;

/// The cycle: open, easing shut (SHUT..HELD), held shut while pressure builds, then snapping open
/// (SNAP of a cycle: about 0.5 ms at 25 Hz). Estimates: no glottal imaging of purring is published.
const SHUT: f64 = 0.45;
const HELD: f64 = 0.75;
const OPEN_AT: f64 = 0.9;
const SNAP: f64 = 0.0125;
/// the leak when shut (cm²)
const LEAK: f64 = 0.003;
/// below this the purr dial counts as off
const OFF: f64 = 1e-4;

/// The glottis over one purr cycle (0 shut … 1 open). Polynomial: no transcendental per sample.
#[inline]
fn pulse(phase: f64) -> f64 {
    if phase < SHUT {
        1.0
    } else if phase < HELD {
        let r = 1.0 - (phase - SHUT) / (HELD - SHUT);
        r * r * (3.0 - 2.0 * r)
    } else if phase < OPEN_AT {
        0.0
    } else {
        js_min(1.0, (phase - OPEN_AT) / SNAP)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PurrValve {
    phase: f64,
    inc: f64,
    /// the meow ↔ purr mix (0: the valve is off and costs nothing)
    mix: f64,
    /// the valve's last area (cm²; for a source glyph)
    pub area: f64,
}

impl PurrValve {
    /// Control rate: the mix 0..1 and the purr rate (Hz) at internal rate `fs`.
    pub fn set(&mut self, mix: f64, rate: f64, fs: f64) {
        self.mix = if mix < OFF { 0.0 } else { mix };
        self.inc = rate / fs;
        if self.mix == 0.0 {
            self.phase = 0.0;
            self.area = 0.0;
        }
    }
    #[inline]
    pub fn on(&self) -> bool {
        self.mix != 0.0
    }
    /// One sample: the glottal port's area, mixing the folds' area with the valve's (open: `open`
    /// cm², a breathing opening, not a voice pulse). Call only while [`on`](Self::on).
    #[inline]
    pub fn next(&mut self, folds: f64, open: f64) -> f64 {
        self.phase += self.inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.area = LEAK + open * pulse(self.phase);
        (1.0 - self.mix) * folds + self.mix * self.area
    }
    pub fn mix(&self) -> f64 {
        self.mix
    }
}

/// Breathing out 585 ms, in 652 ms: the means of four cats (Schötz & Eklund 2011).
pub const BREATH_OUT: f64 = 0.585;
pub const BREATH_IN: f64 = 0.652;

/// The keys of a purr call of `breaths` breaths, out then in. `first` are the first key's values
/// (the gate, the purr dial up, the mouth shut…); `breath` names the creature's breath-direction
/// param (1 out … −1 in), which the keys step between 1 and `inward`.
pub fn purr_keys(first: &[(&'static str, f64)], breath: &'static str, inward: f64, breaths: usize) -> Vec<CallKey> {
    let k = CallKey::new;
    let mut keys = vec![k(0.0, first)];
    let mut t = 0.0;
    for _ in 0..breaths {
        if t > 0.0 {
            keys.push(k(t, &[(breath, 1.0)]).curve(Curve::Step));
        }
        keys.push(k(t + BREATH_OUT, &[(breath, inward)]).curve(Curve::Step));
        t += BREATH_OUT + BREATH_IN;
    }
    keys.push(k(t, &[("gate", 0.0)]).curve(Curve::Step));
    keys
}
