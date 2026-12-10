//! Domestic cat: a small larynx (folds ~0.75 cm, f0 a few hundred Hz to 1 kHz+) under a very short
//! tract (~10 cm). The "meow" is one gesture: closed mouth and open velum (the nasal "m"), then
//! "ee-ah-oo" as the tongue slides back while the jaw opens and closes, under a rise–fall pitch.
//! Modelled as the generic mammal airway at cat scale with a mouth aperture, a velum, a tongue
//! with one degree of freedom, and a trill (amplitude pulsing) for the closed-mouth chirrup.

use super::build::{CMH2O, fill_areas};
use super::mammal::{MammalAirway, MammalSpec, mammal_airway, mammal_noise};
use super::purr::{PurrValve, purr_keys};
use super::types::{CallDef, CallKey, CreatureDef, CreatureGroup, CreatureSim, Curve, GateTimes, ParamDef};
use crate::airway::network::{AirwayNetwork, Tube};
use crate::math::{PI, exp, js_max, js_min, sin};

const PITCH: usize = 0;
const MOUTH: usize = 1;
const NASAL: usize = 2;
const BRIGHT: usize = 3;
const BREATHY: usize = 4;
const ROUGH: usize = 5;
const TRILL: usize = 6;
const PRESSURE: usize = 7;
const SIZE: usize = 8;
const TONGUE: usize = 9;
const PURR: usize = 10;
const PURR_RATE: usize = 11;
const BREATH: usize = 12;

/// the purr's glottis between closures (cm²): the cat breathes through it, about half the trachea
const PURR_AREA: f64 = 0.22;
/// the in-breath's strength, set so it purrs a little quieter than the out-breath, as cats do
const PURR_IN_BREATH: f64 = -0.8;

/// pharynx and oral lengths (cm) at size 1; the tubes are built at the smallest size, so every
/// playable size only lengthens their sections (stable)
const PHARYNX_LEN: f64 = 3.5;
const ORAL_LEN: f64 = 6.5;
const SIZE_MIN: f64 = 0.8;

/// resting areas (cm²)
const PHARYNX_AREA: f64 = 0.9;
const ORAL_AREA: f64 = 1.3;
/// where along the oral tube the jaw/lip taper starts, and the lip opening it reaches (cm²)
const JAW_FROM: f64 = 0.65;
const LIPS_CLOSED: f64 = 0.01;
const LIPS_RANGE: f64 = 1.9;
/// the tongue's reach, as log area change at full deflection: forward it widens the throat and
/// humps under the palate; back it narrows the throat and opens the mouth
const TONGUE_FRONT_THROAT: f64 = 0.6;
const TONGUE_FRONT_PALATE: f64 = 1.6;
const TONGUE_BACK_THROAT: f64 = 1.1;
const TONGUE_BACK_MOUTH: f64 = 0.7;
const PALATE_AT: f64 = 0.6;
const PALATE_WIDTH: f64 = 0.3;

/// turbulence at the mouth's narrowest point with the folds fully apart
const HISS_GAIN: f64 = 1.6e-4;

/// chirrup pulse rate (Hz)
const TRILL_RATE: f64 = 24.0;

pub struct Cat {
    a: MammalAirway,
    velum: usize,
    tubes: Vec<(&'static str, Tube)>,
    trill_phase: f64,
    purr: PurrValve,
    fs: f64,
    /// scale on every noise gain, fs/96000: the airway's turbulence is scaled by √(96000/fs)
    /// (`AirwayNetwork::compute_noise`), which makes the hiss louder the slower the internal rate
    /// (2.5x at 32 kHz). Found and measured in jamesondh/chimera-vocal-synth#123; the network is
    /// shared with the human voice, so it is left alone and the cat scales its own gains.
    noise_rate: f64,
}

fn create(fs: f64) -> Box<dyn CreatureSim> {
    // (length cm, area cm²): pharynx + oral = 10 cm glottis to lips at size 1
    let mut a = mammal_airway(fs, MammalSpec { trachea: (9.0, 0.45), pharynx: (PHARYNX_LEN * SIZE_MIN, 0.9), oral: (ORAL_LEN * SIZE_MIN, 1.3), nasal: Some((6.0, 0.3)), wall: None, wall_radiation: Some(0.3), coarse: None, nasal_radiates: None }, |_, _| {});
    let g = &mut a.glottis_src;
    g.params.jitter = 0.006;
    g.params.shimmer = 0.04;
    g.params.drift = 8.0;
    let velum = a.velum.expect("cat has a velum");
    let tubes = vec![("trachea", a.trachea), ("pharynx", a.pharynx), ("oral", a.oral)];
    Box::new(Cat { a, velum, tubes, trill_phase: 0.0, purr: PurrValve::default(), fs, noise_rate: fs / 96000.0 })
}

impl CreatureSim for Cat {
    fn net(&self) -> Option<&AirwayNetwork> {
        Some(&self.a.net)
    }
    fn net_mut(&mut self) -> Option<&mut AirwayNetwork> {
        Some(&mut self.a.net)
    }
    fn tubes(&self) -> &[(&'static str, Tube)] {
        &self.tubes
    }
    fn gain(&self) -> f64 {
        GAIN
    }
    fn control(&mut self, p: &[f64], gate: f64, dt: f64) {
        let a = &mut self.a;
        self.trill_phase += TRILL_RATE * dt;
        self.trill_phase -= self.trill_phase.floor();
        let pulse = 1.0 - p[TRILL] * (0.5 + 0.5 * sin(2.0 * PI * self.trill_phase));
        // breath < 0 breathes in: the lungs pull, and only the purr valve still sounds
        a.net.set_fixed_pressure(a.lungs, p[PRESSURE] * CMH2O * gate * pulse * p[BREATH]);
        self.purr.set(p[PURR], p[PURR_RATE], self.fs);
        let breathy = p[BREATHY];
        let g = &mut a.glottis_src.params;
        g.f0 = p[PITCH];
        // the folds stop vibrating once they are held apart (the hiss is turbulence only)
        g.amplitude = 0.035 * js_max(0.0, 1.0 - (breathy / 0.85) * (breathy / 0.85));
        g.abduction = 0.06 * breathy * breathy;
        g.open_quotient = 0.68 - 0.2 * p[BRIGHT] + 0.25 * breathy;
        g.closure_sharpness = 0.15 + 0.6 * p[BRIGHT];
        g.effort = 0.45 + 0.5 * p[BRIGHT];
        g.chink = 0.002 + 0.01 * breathy;
        g.chaos = p[ROUGH];
        let mouth = p[MOUTH];
        let size = js_max(SIZE_MIN, p[SIZE]);
        // tongue: −1 bunched forward under the palate ("ee": wide throat, narrow front cavity),
        // +1 pulled back and down ("ah": narrow throat, wide mouth)
        let tongue = 2.0 * p[TONGUE] - 1.0;
        let (front, back) = (js_max(0.0, -tongue), js_max(0.0, tongue));
        // a purring cat breathes through its nose
        a.net.set_port_target(self.velum, 0.02 + 0.3 * js_max(p[NASAL], p[PURR]));
        let ph_areas = fill_areas(a.pharynx, |u| PHARYNX_AREA * exp(TONGUE_FRONT_THROAT * front - TONGUE_BACK_THROAT * back * (0.4 + 0.6 * u)), &mut a.phar_area);
        a.net.set_tube_targets(a.pharynx, ph_areas, Some(PHARYNX_LEN * size), None);
        // the front third of the oral tube is the jaw/lip aperture, tapering to the lip opening.
        // The taper is measured to the last section's centre, so the lips reach the same area
        // whatever the section count (device sample rate).
        let last = (a.oral.n as f64 - 0.5) / a.oral.n as f64;
        let lips = LIPS_CLOSED + LIPS_RANGE * mouth;
        let or_areas = fill_areas(
            a.oral,
            |u| {
                // the palatal hump of the bunched tongue, and the mouth floor dropping with it back
                let hump = exp(-((u - PALATE_AT) / PALATE_WIDTH) * ((u - PALATE_AT) / PALATE_WIDTH));
                let body = ORAL_AREA * exp(TONGUE_BACK_MOUTH * back * u - TONGUE_FRONT_PALATE * front * hump);
                if u > JAW_FROM {
                    let f = js_min(1.0, (u - JAW_FROM) / (last - JAW_FROM));
                    body + (lips - body) * f
                } else {
                    body
                }
            },
            &mut a.oral_area,
        );
        a.net.set_tube_targets(a.oral, or_areas, Some(ORAL_LEN * size), None);
        let nr = self.noise_rate;
        mammal_noise(a, (3e-6 + 4e-5 * breathy) * nr, Some((2e-5 * breathy + HISS_GAIN * breathy * breathy * breathy * breathy) * nr));
    }
    #[inline]
    fn sample(&mut self) -> f64 {
        let a = &mut self.a;
        let dp = a.net.p[a.trachea.last_node()] - a.net.p[a.pharynx.first_node()];
        let folds = a.glottis_src.next(dp);
        // the purr valve runs only while the purr dial is up
        let area = if self.purr.on() { self.purr.next(folds, PURR_AREA) } else { folds };
        a.net.set_port_area(a.glottis, area);
        a.net.step()
    }
    fn flush_tiny(&mut self) {
        self.a.glottis_src.flush_tiny();
    }
    fn source_state(&self, out: &mut Vec<(&'static str, f64)>) {
        out.clear();
        let mix = self.purr.mix();
        let area = (1.0 - mix) * self.a.glottis_src.area + mix * self.purr.area * (0.05 / PURR_AREA);
        out.push(("glottis", js_min(1.0, area / 0.05)));
    }
}

const GAIN: f64 = 4.6e-7;

pub fn def() -> CreatureDef {
    let k = CallKey::new;
    CreatureDef {
        id: "cat",
        name: "Domestic cat",
        latin: "Felis catus",
        group: CreatureGroup::Mammal,
        blurb: "A tiny larynx under a 10 cm tract: the meow is the tongue sliding back while the jaw opens and closes, under a rise-fall pitch.",
        role: "Meowed melodies, chirrups, yowling leads",
        oversample: 2,
        min_rate: Some(64000.0),
        gate_times: Some(GateTimes { attack: 0.02, release: 0.05 }),
        params: vec![
            ParamDef::new("pitch", "Pitch", 120.0, 1600.0, 420.0).unit("Hz").log().smooth(0.012).pitch(),
            ParamDef::new("mouth", "Mouth opening", 0.0, 1.0, 0.6).smooth(0.03),
            ParamDef::new("nasal", "Velum (nose)", 0.0, 1.0, 0.3).smooth(0.03),
            ParamDef::new("bright", "Brightness", 0.0, 1.0, 0.35).smooth(0.02),
            ParamDef::new("breathy", "Breath / hiss", 0.0, 1.0, 0.15).smooth(0.03),
            ParamDef::new("rough", "Roughness", 0.0, 0.8, 0.0).smooth(0.05),
            ParamDef::new("trill", "Trill", 0.0, 1.0, 0.0).smooth(0.02),
            ParamDef::new("pressure", "Breath pressure", 2.0, 30.0, 10.0).unit("cmH₂O").smooth(0.01),
            ParamDef::new("size", "Body size", SIZE_MIN, 1.6, 1.0).smooth(0.05),
            ParamDef::new("tongue", "Tongue (ee to ah)", 0.0, 1.0, 0.5).smooth(0.03),
            ParamDef::new("purr", "Meow ↔ purr", 0.0, 1.0, 0.0).smooth(0.04),
            ParamDef::new("purrRate", "Purr rate", 18.0, 35.0, 25.0).unit("Hz").smooth(0.05),
            ParamDef::new("breath", "Breath in ↔ out", -1.0, 1.0, 1.0).smooth(0.08),
        ],
        calls: vec![
            CallDef::new(
                "meow",
                "Meow",
                "Nasal onset, then ee-ah-oo: the tongue slides back as the jaw opens and closes, under a rise-fall pitch",
                Some(470.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 380.0), ("mouth", 0.0), ("nasal", 1.0), ("tongue", 0.15), ("trill", 0.0), ("breathy", 0.1), ("rough", 0.0)]),
                    k(0.09, &[("pitch", 400.0), ("mouth", 0.03), ("nasal", 1.0), ("tongue", 0.1)]),
                    k(0.2, &[("mouth", 0.4), ("nasal", 0.3), ("tongue", 0.1)]),
                    k(0.26, &[("pitch", 470.0)]).curve(Curve::Exp),
                    k(0.5, &[("pitch", 460.0), ("mouth", 1.0), ("nasal", 0.2), ("tongue", 0.95)]),
                    k(0.85, &[("gate", 1.0), ("pitch", 320.0), ("mouth", 0.08), ("nasal", 0.4), ("tongue", 1.0), ("breathy", 0.25)]).curve(Curve::Exp),
                    k(0.95, &[("gate", 0.0), ("pitch", 290.0), ("mouth", 0.05)]),
                ],
            ),
            // the meow as a sung note: the pitch sits on the note (a short scoop in, a drop as the
            // mouth shuts), the mouth opens late, and it waits on the open "ah" while the note is held
            CallDef::new(
                "sing",
                "Sung meow",
                "A meow on one note: hold it on the open ah, let go for the ow",
                Some(440.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 414.0), ("mouth", 0.0), ("nasal", 1.0), ("tongue", 0.1), ("bright", 0.5), ("trill", 0.0), ("breathy", 0.1), ("rough", 0.0)]),
                    k(0.05, &[("pitch", 440.0)]).curve(Curve::Exp),
                    // lips shut for 100 ms: at the default note length (half speed) that is still a
                    // 50 ms hum, longer than the mouth's 30 ms smoothing, so the "m" survives
                    k(0.1, &[("mouth", 0.0), ("nasal", 1.0), ("tongue", 0.1), ("bright", 0.5)]),
                    k(0.18, &[("mouth", 0.45), ("nasal", 0.3)]),
                    k(0.3, &[("pitch", 440.0), ("mouth", 1.0), ("nasal", 0.15), ("tongue", 0.95), ("bright", 0.8)]),
                    k(0.38, &[("pitch", 440.0)]),
                    k(0.5, &[("gate", 1.0), ("pitch", 365.0), ("mouth", 0.08), ("nasal", 0.4), ("tongue", 1.0), ("bright", 0.6), ("breathy", 0.25)]).curve(Curve::Exp),
                    k(0.56, &[("gate", 0.0)]),
                ],
            )
            .hold(0.3),
            CallDef::new(
                "mew",
                "Mew",
                "Short, high, kitten-like",
                Some(720.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 600.0), ("mouth", 0.05), ("nasal", 0.8), ("tongue", 0.1), ("trill", 0.0), ("bright", 0.5)]),
                    k(0.1, &[("pitch", 720.0), ("mouth", 0.55), ("nasal", 0.2), ("tongue", 0.15)]).curve(Curve::Exp),
                    k(0.3, &[("gate", 1.0), ("pitch", 640.0), ("mouth", 0.3), ("tongue", 0.55)]),
                    k(0.36, &[("gate", 0.0), ("mouth", 0.1)]),
                ],
            ),
            CallDef::new(
                "purr",
                "Purr",
                "Four breaths, purring out and in, mouth shut",
                None,
                purr_keys(&[("gate", 1.0), ("purr", 1.0), ("mouth", 0.0), ("nasal", 1.0), ("breathy", 0.1), ("trill", 0.0), ("rough", 0.0), ("pressure", 9.0), ("breath", 1.0)], "breath", PURR_IN_BREATH, 4),
            ),
            CallDef::new(
                "mrrp",
                "Chirrup",
                "Closed-mouth rising trill through the nose",
                Some(480.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 260.0), ("mouth", 0.0), ("nasal", 1.0), ("tongue", 0.5), ("trill", 0.85), ("breathy", 0.15)]),
                    k(0.32, &[("pitch", 440.0), ("trill", 0.7)]).curve(Curve::Exp),
                    k(0.42, &[("gate", 1.0), ("pitch", 480.0), ("mouth", 0.2), ("trill", 0.0)]),
                    k(0.48, &[("gate", 0.0)]),
                ],
            ),
            CallDef::new(
                "yowl",
                "Yowl",
                "Long, wide-mouthed and unstable",
                Some(400.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 260.0), ("mouth", 0.1), ("nasal", 0.7), ("tongue", 0.3), ("rough", 0.1), ("pressure", 18.0), ("trill", 0.0)]),
                    k(0.5, &[("pitch", 400.0), ("mouth", 1.0), ("nasal", 0.15), ("tongue", 1.0), ("rough", 0.35)]).curve(Curve::Exp),
                    k(1.3, &[("pitch", 370.0), ("rough", 0.5)]),
                    k(1.9, &[("gate", 1.0), ("pitch", 210.0), ("mouth", 0.15), ("tongue", 0.9), ("rough", 0.6)]).curve(Curve::Exp),
                    k(2.05, &[("gate", 0.0), ("rough", 0.0)]),
                ],
            ),
            CallDef::new(
                "hiss",
                "Hiss",
                "Folds apart, tongue humped under the palate: turbulence only",
                None,
                // the breath waits until the folds are apart, or the hiss starts with a voiced blip
                vec![
                    k(0.0, &[("gate", 0.0), ("breathy", 1.0), ("mouth", 0.7), ("nasal", 0.0), ("tongue", 0.0), ("pressure", 22.0), ("trill", 0.0)]),
                    k(0.07, &[("gate", 1.0)]).curve(Curve::Step),
                    k(0.77, &[("gate", 1.0), ("pressure", 14.0)]),
                    k(0.87, &[("gate", 0.0)]),
                ],
            ),
        ],
        events: vec![],
        create,
    }
    .resolved()
}
