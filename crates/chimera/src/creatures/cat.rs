//! Domestic cat: a small larynx (folds ~0.75 cm, f0 a few hundred Hz to 1 kHz+) under a very short
//! tract (~10 cm) with a high larynx and a flat tongue. There is almost no vowel space: the "meow"
//! is one gesture — closed mouth and open velum (the nasal "m"), the jaw opening (resonances
//! rise: "e-a"), then closing again (they fall: "o-u") — under a rise–fall pitch contour.
//! Modelled as the generic mammal airway at cat scale with a mouth aperture, a velum, and a
//! trill (amplitude pulsing) for the closed-mouth chirrup.

use super::build::{CMH2O, fill_areas};
use super::mammal::{MammalAirway, MammalSpec, mammal_airway, mammal_noise, step_glottis};
use super::types::{CallDef, CallKey, CreatureDef, CreatureGroup, CreatureSim, Curve, GateTimes, ParamDef};
use crate::airway::network::{AirwayNetwork, Tube};
use crate::math::{PI, js_max, js_min, sin};

const PITCH: usize = 0;
const MOUTH: usize = 1;
const NASAL: usize = 2;
const BRIGHT: usize = 3;
const BREATHY: usize = 4;
const ROUGH: usize = 5;
const TRILL: usize = 6;
const PRESSURE: usize = 7;
const SIZE: usize = 8;

/// pharynx and oral lengths (cm) at size 1; the tubes are built at the smallest size, so every
/// playable size only lengthens their sections (stable)
const PHARYNX_LEN: f64 = 3.5;
const ORAL_LEN: f64 = 6.5;
const SIZE_MIN: f64 = 0.8;

/// chirrup pulse rate (Hz)
const TRILL_RATE: f64 = 24.0;

pub struct Cat {
    a: MammalAirway,
    velum: usize,
    tubes: Vec<(&'static str, Tube)>,
    trill_phase: f64,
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
    Box::new(Cat { a, velum, tubes, trill_phase: 0.0 })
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
        a.net.set_fixed_pressure(a.lungs, p[PRESSURE] * CMH2O * gate * pulse);
        let breathy = p[BREATHY];
        let g = &mut a.glottis_src.params;
        g.f0 = p[PITCH];
        g.amplitude = 0.035 * (1.0 - breathy * breathy);
        g.abduction = 0.06 * breathy * breathy;
        g.open_quotient = 0.68 - 0.2 * p[BRIGHT] + 0.25 * breathy;
        g.closure_sharpness = 0.15 + 0.6 * p[BRIGHT];
        g.effort = 0.45 + 0.5 * p[BRIGHT];
        g.chink = 0.002 + 0.01 * breathy;
        g.chaos = p[ROUGH];
        let mouth = p[MOUTH];
        let size = js_max(SIZE_MIN, p[SIZE]);
        a.net.set_port_target(self.velum, 0.02 + 0.3 * p[NASAL]);
        let ph_areas = fill_areas(a.pharynx, |_| 0.9, &mut a.phar_area);
        a.net.set_tube_targets(a.pharynx, ph_areas, Some(PHARYNX_LEN * size), None);
        // flat tongue: a uniform oral tube whose front third is the jaw/lip aperture, flaring
        // toward the lips as the jaw drops
        let or_areas = fill_areas(
            a.oral,
            |u| {
                if u > 0.65 {
                    let front = (u - 0.65) / 0.35;
                    let open = 1.3 + (0.8 * mouth - 0.2) * front;
                    js_min(open, 1.3 + (1.9 * mouth - 1.29) * front)
                } else {
                    1.3
                }
            },
            &mut a.oral_area,
        );
        a.net.set_tube_targets(a.oral, or_areas, Some(ORAL_LEN * size), None);
        mammal_noise(a, 3e-6 + 4e-5 * breathy, Some(2e-5 * breathy));
    }
    #[inline]
    fn sample(&mut self) -> f64 {
        step_glottis(&mut self.a);
        self.a.net.step()
    }
    fn flush_tiny(&mut self) {
        self.a.glottis_src.flush_tiny();
    }
    fn source_state(&self, out: &mut Vec<(&'static str, f64)>) {
        out.clear();
        out.push(("glottis", js_min(1.0, self.a.glottis_src.area / 0.05)));
    }
}

const GAIN: f64 = 3.6e-7;

pub fn def() -> CreatureDef {
    let k = CallKey::new;
    CreatureDef {
        id: "cat",
        name: "Domestic cat",
        latin: "Felis catus",
        group: CreatureGroup::Mammal,
        blurb: "A tiny larynx under a 10 cm tract with no vowel space to speak of: the meow is the jaw opening and closing under a rise-fall pitch.",
        role: "Meowed melodies, chirrups, yowling leads",
        oversample: 4,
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
        ],
        calls: vec![
            CallDef::new(
                "meow",
                "Meow",
                "Nasal onset, jaw opens and closes under a rise-fall pitch",
                Some(470.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 380.0), ("mouth", 0.0), ("nasal", 1.0), ("trill", 0.0), ("breathy", 0.1), ("rough", 0.0)]),
                    k(0.09, &[("pitch", 400.0), ("mouth", 0.03), ("nasal", 1.0)]),
                    k(0.26, &[("pitch", 470.0), ("mouth", 0.9), ("nasal", 0.25)]).curve(Curve::Exp),
                    k(0.5, &[("pitch", 460.0), ("mouth", 1.0)]),
                    k(0.85, &[("gate", 1.0), ("pitch", 320.0), ("mouth", 0.12), ("nasal", 0.4), ("breathy", 0.25)]).curve(Curve::Exp),
                    k(0.95, &[("gate", 0.0), ("pitch", 290.0), ("mouth", 0.05)]),
                ],
            ),
            CallDef::new(
                "mew",
                "Mew",
                "Short, high, kitten-like",
                Some(720.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 600.0), ("mouth", 0.05), ("nasal", 0.8), ("trill", 0.0), ("bright", 0.5)]),
                    k(0.1, &[("pitch", 720.0), ("mouth", 0.55), ("nasal", 0.2)]).curve(Curve::Exp),
                    k(0.3, &[("gate", 1.0), ("pitch", 640.0), ("mouth", 0.3)]),
                    k(0.36, &[("gate", 0.0), ("mouth", 0.1)]),
                ],
            ),
            CallDef::new(
                "mrrp",
                "Chirrup",
                "Closed-mouth rising trill through the nose",
                Some(480.0),
                vec![
                    k(0.0, &[("gate", 1.0), ("pitch", 260.0), ("mouth", 0.0), ("nasal", 1.0), ("trill", 0.85), ("breathy", 0.15)]),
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
                    k(0.0, &[("gate", 1.0), ("pitch", 260.0), ("mouth", 0.1), ("nasal", 0.7), ("rough", 0.1), ("pressure", 18.0), ("trill", 0.0)]),
                    k(0.5, &[("pitch", 400.0), ("mouth", 1.0), ("nasal", 0.15), ("rough", 0.35)]).curve(Curve::Exp),
                    k(1.3, &[("pitch", 370.0), ("rough", 0.5)]),
                    k(1.9, &[("gate", 1.0), ("pitch", 210.0), ("mouth", 0.3), ("rough", 0.6)]).curve(Curve::Exp),
                    k(2.05, &[("gate", 0.0), ("rough", 0.0)]),
                ],
            ),
            CallDef::new(
                "hiss",
                "Hiss",
                "Folds apart, mouth wide: turbulence only",
                None,
                vec![k(0.0, &[("gate", 1.0), ("breathy", 1.0), ("mouth", 0.7), ("nasal", 0.0), ("pressure", 22.0), ("trill", 0.0)]), k(0.7, &[("gate", 1.0), ("pressure", 14.0)]), k(0.8, &[("gate", 0.0)])],
            ),
        ],
        events: vec![],
        create,
    }
    .resolved()
}
