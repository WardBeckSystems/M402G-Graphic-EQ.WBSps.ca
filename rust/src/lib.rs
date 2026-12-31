// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M402G Graphic Equalizer: 31 faders on the ISO (International Organization for Standardization) third-octave
//! centres, 20 hertz … 20 kilohertz, ±12 decibels each.
//!
//! Each fader is a constant-Q bell (Q: quality factor; the M462 family's, Ward-Beck-Plugin-Core `filter-design`
//! `rbj.rs`, magnitude-matched to its analogue prototype up to Nyquist). Neighbouring bells overlap, so a fader alone
//! does not give its reading: the gains the bells run at are **solved** so that the response at every band's centre is
//! that band's fader. The solve: interaction × gains = faders, with the interaction the bells' decibels at the centres
//! per decibel of gain, then Newton steps on the exact response (the bells are not quite linear in decibels), and again
//! on the running digital response. The quality factor is 2.5: with it the faders all at +12 give +12 ± 0.5 decibels
//! from 25 hertz to 16 kilohertz between the centres too (DSP (Digital Signal Processing) audit 2026-12-13, issue 126).
//!
//! Why: a loudspeaker or a PA (Public Address) zone is tuned by its curve; the curve should be what the faders draw.
//!
//! Build with it: `examples/use_it.rs`.

use serde_json::{json, Map, Value};
use wbs_filter_design::biquad::{Cascade, Coefficients};
use wbs_filter_design::rbj::{self, Shape};
pub use wbs_filter_design::THIRD_OCTAVES as CENTRES;

/// The bands: 31 third octaves.
pub const BANDS: usize = 31;
/// The quality factor of every bell. Why: the widest that still solves cleanly; narrower (4.3, the third octave's)
/// dips 2.5 decibels between the centres when all faders are up.
pub const QUALITY_FACTOR: f64 = 2.5;
/// A fader's travel, decibels.
pub const RANGE: f64 = 12.0;
/// The most a bell is driven to by the solve, decibels. Why: alternate faders at ±12 ask about ±31.
const GAIN_LIMIT: f64 = 36.0;
/// The reference gain the interaction matrix is taken at, decibels.
const REFERENCE_GAIN: f64 = 12.0;

/// Gives the solution of matrix × unknowns = right side (Gaussian elimination, partial pivoting). Why: 31 equations
/// once a change.
fn solve(matrix: &[[f64; BANDS]; BANDS], right_side: &[f64; BANDS]) -> [f64; BANDS] {
    let mut rows = *matrix;
    let mut unknowns = *right_side;
    for column in 0..BANDS {
        let pivot = (column..BANDS).max_by(|&first, &second| rows[first][column].abs().total_cmp(&rows[second][column].abs())).unwrap_or(column);
        rows.swap(column, pivot);
        unknowns.swap(column, pivot);
        for row in column + 1..BANDS {
            let factor = rows[row][column] / rows[column][column];
            for inner_column in column..BANDS {
                rows[row][inner_column] -= factor * rows[column][inner_column];
            }
            unknowns[row] -= factor * unknowns[column];
        }
    }
    for column in (0..BANDS).rev() {
        let remainder = unknowns[column] - (column + 1..BANDS).map(|inner_column| rows[column][inner_column] * unknowns[inner_column]).sum::<f64>();
        unknowns[column] = remainder / rows[column][column];
    }
    unknowns
}

/// Gives the bells' summed analogue response at `frequency` with the bells at gains `gains`, decibels. Why: the solve
/// and the test.
pub fn bells_decibels(gains: &[f64; BANDS], frequency: f64) -> f64 {
    (0..BANDS).filter(|&band| gains[band].abs() > 1e-9).map(|band| rbj::analogue_decibels(Shape::Bell, frequency / CENTRES[band], QUALITY_FACTOR, gains[band])).sum()
}

/// Gives the interaction matrix at gains `gains`: the decibels of one bell at another band's centre per decibel of its
/// gain (its secant from 0 decibels at its own gain, or at 12 decibels while it is flat). Why: a bell's shape changes
/// with its gain (a deep one is narrower at the skirts); the matrix at the gains in hand makes each Newton step land.
fn interaction(gains: &[f64; BANDS]) -> [[f64; BANDS]; BANDS] {
    let mut matrix = [[0.0; BANDS]; BANDS];
    for (centre, row) in matrix.iter_mut().enumerate() {
        for (band, entry) in row.iter_mut().enumerate() {
            let gain = if gains[band].abs() < 0.5 { REFERENCE_GAIN } else { gains[band] };
            *entry = rbj::analogue_decibels(Shape::Bell, CENTRES[centre] / CENTRES[band], QUALITY_FACTOR, gain) / gain;
        }
    }
    matrix
}

/// Moves the gains `gains` by Newton steps until `response(gains)` (the response at the 31 centres) is `faders` (8
/// steps). Why: the analogue solve and the running one (the digital sections) are the same iteration on a different
/// response.
fn newton(faders: &[f64; BANDS], gains: &mut [f64; BANDS], mut response: impl FnMut(&[f64; BANDS]) -> [f64; BANDS]) {
    for _ in 0..8 {
        let now = response(gains);
        let residual: [f64; BANDS] = std::array::from_fn(|band| faders[band] - now[band]);
        if residual.iter().all(|error| error.abs() < 1e-4) {
            break;
        }
        let step = solve(&interaction(gains), &residual);
        for band in 0..BANDS {
            gains[band] = (gains[band] + step[band]).clamp(-GAIN_LIMIT, GAIN_LIMIT);
        }
    }
}

/// Gives the gains to run the analogue bells at so that the response at each centre is `faders`, decibels. Why: the
/// faders read true even where their bells overlap; the face's curve is drawn from these.
pub fn solve_gains(faders: &[f64; BANDS]) -> [f64; BANDS] {
    let mut gains = [0.0; BANDS];
    if faders.iter().any(|fader| fader.abs() > 1e-9) {
        newton(faders, &mut gains, |gains| std::array::from_fn(|band| bells_decibels(gains, CENTRES[band])));
    }
    gains
}

/// Gives the bell at `frequency` with gain `gain`: a boost magnitude-matched (rbj.rs), a cut the boost of −gain turned
/// upside down (the prototype's cut is exactly the inverse of its boost; the boost's zeros are inside the unit circle,
/// so the inverse is stable). Why: the matched fit of a deep cut near Nyquist is narrow by several decibels (a −17.6
/// decibels bell at 16 kilohertz read −3.3 decibels at 12.5 kilohertz for the prototype's −7.3), and the solve then
/// rings between neighbours.
fn bell(frequency: f64, gain: f64, rate: f64) -> Coefficients {
    if gain >= 0.0 {
        return rbj::section_matched(Shape::Bell, frequency, QUALITY_FACTOR, gain, rate);
    }
    let boost = rbj::section_matched(Shape::Bell, frequency, QUALITY_FACTOR, -gain, rate);
    let leading = boost.numerator[0];
    Coefficients { numerator: [1.0 / leading, boost.denominator[0] / leading, boost.denominator[1] / leading], denominator: [boost.numerator[1] / leading, boost.numerator[2] / leading] }
}

/// Writes the bells for gains `gains` at `rate` into `out`, giving how many. Why: the design and the digital solve.
fn bells(gains: &[f64; BANDS], rate: f64, out: &mut [Coefficients; BANDS]) -> usize {
    let mut count = 0;
    for (band, &gain) in gains.iter().enumerate() {
        if gain.abs() > 1e-9 && CENTRES[band] < 0.49 * rate {
            out[count] = bell(CENTRES[band], gain, rate);
            count += 1;
        }
    }
    count
}

/// The M402G insert.
pub struct M402G {
    /// IN: false passes the audio straight through
    pub on: bool,
    /// the faders, decibels
    pub faders: [f64; BANDS],
    /// the gains of the analogue bells that give the faders at the centres, decibels
    gains: [f64; BANDS],
    /// the gains the running (digital) bells are at: `gains` moved on until the digital response at the centres is
    /// the faders too, decibels
    running_gains: [f64; BANDS],
    rate: u32,
    cascade: Cascade,
    scratch: [Coefficients; BANDS],
}

impl Default for M402G {
    fn default() -> Self {
        M402G::new()
    }
}

impl M402G {
    /// Makes the insert IN, every fader at 0 decibels. Why: put on a flow it changes nothing until a fader moves.
    pub fn new() -> M402G {
        M402G { on: true, faders: [0.0; BANDS], gains: [0.0; BANDS], running_gains: [0.0; BANDS], rate: 0, cascade: Cascade::new(BANDS), scratch: [Coefficients::UNITY; BANDS] }
    }

    /// Solves the running gains at the known rate and designs the bells into the cascade (no allocation). Why: after
    /// a change or a new rate; the matched sections are within a few tenths of their prototypes near Nyquist, and 31
    /// of them add up, so the faders are met again on the digital response.
    fn design(&mut self) {
        if self.rate == 0 {
            return;
        }
        let rate = self.rate as f64;
        let mut gains = self.gains;
        if gains.iter().any(|gain| gain.abs() > 1e-9) {
            let mut sections = [Coefficients::UNITY; BANDS];
            let top = CENTRES.iter().filter(|centre| **centre < 0.49 * rate).count();
            let faders: [f64; BANDS] = std::array::from_fn(|band| self.faders[band]);
            newton(&faders, &mut gains, |gains| {
                let count = bells(gains, rate, &mut sections);
                std::array::from_fn(|band| if band < top { wbs_filter_design::biquad::decibels(&sections[..count], CENTRES[band], rate) } else { faders[band] })
            });
        }
        self.running_gains = gains;
        let count = bells(&self.running_gains, rate, &mut self.scratch);
        self.cascade.set(&self.scratch[..count]);
    }

    /// Runs planar audio in place (nothing while out). Why: the `Dsp` trait's process.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate != self.rate && sample_rate > 0 {
            self.rate = sample_rate;
            self.cascade.reset();
            self.design();
        }
        if self.on {
            self.cascade.process(channels);
        }
    }

    /// Gives the magnitude of the running design at `frequency`, decibels. Why: the known-answer test.
    pub fn response_decibels(&self, frequency: f64) -> f64 {
        if self.rate == 0 {
            return 0.0;
        }
        wbs_filter_design::biquad::decibels(self.cascade.sections(), frequency, self.rate as f64)
    }

    /// Gives the settings: IN, the 31 faders as `g1` … `g31` (decibels), and `gains`, what the bells are solved to
    /// (read only, decibels). Why: each fader of the face is one key; the face draws its curve from the gains.
    pub fn settings(&self) -> Value {
        let mut settings = Map::new();
        settings.insert("insert".into(), json!(self.on));
        settings.insert("gains".into(), json!(self.gains.iter().map(|gain| (gain * 1000.0).round() / 1000.0).collect::<Vec<_>>()));
        for (band, fader) in self.faders.iter().enumerate() {
            settings.insert(format!("g{}", band + 1), json!(fader));
        }
        Value::Object(settings)
    }

    /// Changes controls (`insert`, `g1` … `g31` in ±12 decibels, `flat`: true sets every fader to 0; `gains` is
    /// ignored); nothing changes when one is wrong. Why: racks.json gives back what `settings` gave; a face moves one
    /// fader at a time.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut faders = self.faders;
        let mut on = self.on;
        for (name, value) in changes {
            if name == "insert" {
                on = value.as_bool().ok_or("insert must be true or false")?;
            } else if name == "gains" {
                // read only: given back by a saved setting
            } else if name == "flat" {
                if value.as_bool() == Some(true) {
                    faders = [0.0; BANDS];
                }
            } else if let Some(band) = name.strip_prefix('g').and_then(|number| number.parse::<usize>().ok()).filter(|band| (1..=BANDS).contains(band)) {
                let fader = value.as_f64().ok_or_else(|| format!("{name} must be a number"))?;
                if !(-RANGE..=RANGE).contains(&fader) {
                    return Err(format!("{name} must be -12 … 12"));
                }
                faders[band - 1] = fader;
            } else {
                return Err(format!("M402G has no control '{name}'"));
            }
        }
        if faders != self.faders {
            self.gains = solve_gains(&faders);
        }
        self.faders = faders;
        self.on = on;
        self.design();
        Ok(())
    }

    /// Gives each meter of `meters` by name, as a number (a flag 0 or 1; no reading: NaN, not a number), without
    /// building JSON (JavaScript Object Notation).
    ///
    /// Why: a plugin reads the meters on its audio thread, which must not allocate (WBSps.ca-Site-building-tools#43).
    pub fn read_meters(&self, visit: &mut dyn FnMut(&'static str, f32)) {
        visit("lamp", f32::from(u8::from(self.on)));
    }

    /// Gives the meters: `lamp` (IN). Why: the IN lamp.
    pub fn meters(&self) -> Value {
        json!({"lamp": self.on})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sets the faders `faders` on a new M402G running at `rate`.
    fn equaliser(faders: [f64; BANDS], rate: u32) -> M402G {
        let mut module = M402G::new();
        let mut changes = Map::new();
        for (band, fader) in faders.iter().enumerate() {
            changes.insert(format!("g{}", band + 1), json!(fader));
        }
        module.set(&changes).unwrap();
        module.process(rate, &mut []);
        module
    }

    /// The issue's first known answer: every fader at +12 gives +12 ± 1 decibel from 25 hertz to 16 kilohertz (every
    /// 1/48 octave), the analytic sum and the running design both. It holds to ± 0.5.
    #[test]
    fn all_faders_up_is_flat_twelve() {
        for rate in [48000, 96000] {
            let module = equaliser([12.0; BANDS], rate);
            let step_count = (48.0 * (16000.0f64 / 25.0).log2()).ceil() as usize;
            for step in 0..=step_count {
                let frequency = 25.0 * (16000.0f64 / 25.0).powf(step as f64 / step_count as f64);
                let (analytic, digital) = (bells_decibels(&module.gains, frequency), module.response_decibels(frequency));
                assert!((analytic - 12.0).abs() <= 0.5, "analytic {analytic:.2} dB at {frequency:.0} Hz");
                assert!((digital - 12.0).abs() <= 0.5, "{rate}: running {digital:.2} dB at {frequency:.0} Hz");
            }
        }
    }

    /// The issue's second known answer: one band at −12 reads −12 ± 0.5 decibels at its centre (every band in turn),
    /// and the others' centres stay at 0 ± 0.5.
    #[test]
    fn one_fader_down_reads_its_centre() {
        for band in 0..BANDS {
            let mut faders = [0.0; BANDS];
            faders[band] = -12.0;
            let module = equaliser(faders, 48000);
            for (centre_index, &centre) in CENTRES.iter().enumerate() {
                let want = if centre_index == band { -12.0 } else { 0.0 };
                assert!((module.response_decibels(centre) - want).abs() <= 0.5, "band {} at {centre} Hz: {:.2}", band + 1, module.response_decibels(centre));
            }
        }
    }

    /// Every centre reads its fader for a rough curve (alternate ±12, then a random-looking tilt), 48 kilohertz, ± 0.5
    /// decibels (16 kilohertz and up: the running design near Nyquist, ± 0.5 too).
    #[test]
    fn centres_read_their_faders() {
        let shapes: [[f64; BANDS]; 2] = [
            std::array::from_fn(|band| if band % 2 == 0 { 12.0 } else { -12.0 }),
            std::array::from_fn(|band| ((band * 7 % 11) as f64 - 5.0) * 2.0),
        ];
        for faders in shapes {
            let module = equaliser(faders, 48000);
            for (band, &centre) in CENTRES.iter().enumerate() {
                assert!((bells_decibels(&module.gains, centre) - faders[band]).abs() <= 0.05, "analytic band {}: {:.3}", band + 1, bells_decibels(&module.gains, centre));
                assert!((module.response_decibels(centre) - faders[band]).abs() <= 0.5, "band {} at {centre} Hz: {:.2} want {}", band + 1, module.response_decibels(centre), faders[band]);
            }
        }
    }

    /// A 1 kilohertz sine through the running insert with the 1 kilohertz fader at +6 comes out 6 decibels up (RMS
    /// (Root Mean Square)), ± 0.1.
    #[test]
    fn audio_through_reads_the_fader() {
        let mut faders = [0.0; BANDS];
        faders[17] = 6.0;
        let mut module = equaliser(faders, 48000);
        let sample_count = 48000;
        let mut samples: Vec<f32> = (0..sample_count).map(|index| (2.0 * std::f64::consts::PI * 1000.0 * index as f64 / 48000.0).sin() as f32 * 0.1).collect();
        module.process(48000, &mut [&mut samples[..]]);
        let root_mean_square = |block: &[f32]| (block.iter().map(|sample| (*sample as f64).powi(2)).sum::<f64>() / block.len() as f64).sqrt();
        let decibels = 20.0 * (root_mean_square(&samples[sample_count / 2..]) / (0.1 / 2f64.sqrt())).log10();
        assert!((decibels - 6.0).abs() < 0.1, "{decibels:.3} dB");
    }

    /// Every bell the design can make is stable (its poles inside the unit circle), cuts included, up to 20 kilohertz
    /// at 44.1 kilohertz. Why: a cut is a boost turned upside down; its poles are the boost's zeros.
    #[test]
    fn every_bell_is_stable() {
        for rate in [44100.0, 48000.0, 96000.0] {
            for &centre in CENTRES.iter().filter(|centre| **centre < 0.49 * rate) {
                for gain in [-36.0, -12.0, -1.0, 1.0, 12.0, 36.0] {
                    let section = bell(centre, gain, rate);
                    let (feedback_1, feedback_2) = (section.denominator[0], section.denominator[1]);
                    assert!(feedback_2.abs() < 1.0 && feedback_1.abs() < 1.0 + feedback_2, "{centre} Hz {gain} dB at {rate}: a1 {feedback_1} a2 {feedback_2}");
                    let want = rbj::analogue_decibels(Shape::Bell, 1.0, QUALITY_FACTOR, gain);
                    assert!((section.decibels(centre, rate) - want).abs() < 0.01, "{centre} Hz {gain} dB at {rate}: centre {:.3}", section.decibels(centre, rate));
                }
            }
        }
    }

    /// Settings round-trip; a fader out of range, or an unknown control, changes nothing; `flat` zeros them.
    #[test]
    fn settings_round_trip_and_are_checked() {
        let original = equaliser(std::array::from_fn(|band| (band as f64 - 15.0) / 2.0), 48000);
        let mut copy = M402G::new();
        copy.set(original.settings().as_object().unwrap()).unwrap();
        assert_eq!(copy.settings(), original.settings());
        let before = copy.settings();
        assert!(copy.set(json!({"g3": 13.0}).as_object().unwrap()).is_err());
        assert!(copy.set(json!({"g32": 1.0}).as_object().unwrap()).is_err());
        assert_eq!(copy.settings(), before);
        copy.set(json!({"flat": true}).as_object().unwrap()).unwrap();
        assert!(copy.faders.iter().all(|fader| *fader == 0.0));
    }

    /// `read_meters` gives the same names and values as `meters`, before any audio and after a second of it.
    #[test]
    fn read_meters_gives_what_meters_gives() {
        let mut module = M402G::new();
        for round in 0..2 {
            if round == 1 {
                let mut left: Vec<f32> = (0..48_000).map(|sample_index| (sample_index as f32 * 0.13).sin() * 0.5).collect();
                let mut right = left.clone();
                for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    module.process(48_000, &mut [left_block, right_block]);
                }
            }
            let expected = module.meters();
            let mut count = 0;
            module.read_meters(&mut |name, value| {
                count += 1;
                let wanted = match &expected[name] {
                    serde_json::Value::Bool(flag) => f32::from(u8::from(*flag)),
                    serde_json::Value::Null => f32::NAN,
                    number => number.as_f64().expect("a meter is a number or a flag") as f32,
                };
                assert!(value == wanted || (value.is_nan() && wanted.is_nan()), "{name}: {value} is not {wanted}");
            });
            assert_eq!(Some(count), expected.as_object().map(|meters| meters.len()));
        }
    }
}
