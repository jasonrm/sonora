use serde::{Deserialize, Serialize};

const TAPER_DB: f32 = 50.;
/// A doubling of perceived loudness takes roughly 10 dB. Since dB = 20 log10(gain),
/// each halving of the slider should divide gain by the square root of ten.
const LOUDNESS_EXPONENT: f32 = 0.5 * std::f32::consts::LOG2_10;

/// How the local volume slider maps to linear amplitude.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VolumeCurve {
    #[default]
    Decibel,
    Perceptual,
}

impl VolumeCurve {
    pub fn gain(self, level: f32) -> f32 {
        let level = level.clamp(0., 1.);
        if level == 0. {
            return 0.;
        }
        match self {
            Self::Decibel => 10f32.powf(TAPER_DB * (level - 1.) / 20.),
            Self::Perceptual => level.powf(LOUDNESS_EXPONENT),
        }
    }

    /// Keep playback at the same gain when switching curves. Below the decibel
    /// taper's floor, prefer silence to raising the volume.
    pub fn level_for_gain(self, gain: f32) -> f32 {
        let gain = gain.clamp(0., 1.);
        match self {
            Self::Decibel => (1. + 20. * gain.log10() / TAPER_DB).max(0.),
            Self::Perceptual => gain.powf(1. / LOUDNESS_EXPONENT),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::VolumeCurve::{Decibel, Perceptual};

    #[test]
    fn halves_perceived_loudness_every_ten_decibels() {
        for (level, db) in [(0.5, -10.), (0.25, -20.), (0.125, -30.)] {
            assert!((20. * Perceptual.gain(level).log10() - db).abs() < 1e-5);
        }
        assert!((20. * Decibel.gain(0.5).log10() + 25.).abs() < 1e-5);
    }

    #[test]
    fn both_curves_rise_from_silence_to_unity() {
        for curve in [Decibel, Perceptual] {
            assert_eq!(curve.gain(-1.), 0.);
            assert_eq!(curve.gain(0.), 0.);
            assert_eq!(curve.gain(1.), 1.);
            assert_eq!(curve.gain(2.), 1.);
            for step in 1..=100 {
                assert!(curve.gain(step as f32 / 100.) > curve.gain((step - 1) as f32 / 100.));
            }
        }
    }

    #[test]
    fn switching_curves_preserves_gain_where_the_ranges_overlap() {
        for (from, to) in [(Decibel, Perceptual), (Perceptual, Decibel)] {
            assert_eq!(to.level_for_gain(0.), 0.);
            for step in 1..=100 {
                let gain = from.gain(step as f32 / 100.);
                let level = to.level_for_gain(gain);
                if level == 0. {
                    assert!(gain < 10f32.powf(-2.5));
                } else {
                    assert!((to.gain(level) - gain).abs() < 1e-6);
                }
            }
        }
    }
}
