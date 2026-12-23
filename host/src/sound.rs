//! The rules a runtime's own sound mix follows, in one copy for every port
//! (user, 2026-12-12: "an approved way of handling sound and testing it").
//! Each rule names the reference it was checked against; the procedure for
//! sound work is `docs/porting-notes.md`, "Sound".
//!
//! - DirectSound's volume and pan, as Windows, Wine's `dsound`
//!   (`DSOUND_RecalcVolPan`) and DSOAL (`mB_to_gain`, `AL_PAN_SOFT`) apply
//!   them: hundredths of a decibel, the pan quietens one side only, and a mono
//!   sound at the centre plays at full level on both sides.
//! - A sound made for another rate is read between its frames, not from the
//!   nearest one: held samples mirror the sound around its own rate (Drakan's
//!   11025 Hz cave rumble became a whine at 11 kHz, 2026-12-11).
//!
//! `measure` holds what the tests use to show it.

/// DirectSound's quietest volume, `DSBVOLUME_MIN`: silence.
pub const SILENT: f64 = -10_000.0;

/// A volume in hundredths of a decibel (DirectSound's `lVolume`, -10000 to 0)
/// as a factor. -10000 and below are silence, above 0 is held to 0.
pub fn amplitude(volume: f64) -> f32 {
    if volume <= SILENT { 0.0 } else { 10f64.powf(volume.min(0.0) / 2000.0) as f32 }
}

/// The left and right factors of a pan in hundredths of a decibel (DirectSound's
/// `lPan`, -10000 left to 10000 right): only the other side gets quieter, so a
/// centred sound is at full level on both.
pub fn pan_gains(pan: f64) -> (f32, f32) {
    (amplitude(-pan.max(0.0)), amplitude(pan.min(0.0)))
}

/// The sound at `frame`, counted in fractions, of a sound of `frames` frames:
/// the straight line between the two frames around it. `read` gives a whole
/// frame's sample. The frame after the last is the first again in a loop, else
/// silence.
pub fn between(read: impl Fn(u32) -> f32, frame: f64, frames: f64, looping: bool) -> f32 {
    let whole = frame.floor();
    let fraction = (frame - whole) as f32;
    let here = read(whole as u32);
    if fraction == 0.0 {
        return here;
    }
    let next = whole + 1.0;
    let next = if next < frames {
        read(next as u32)
    } else if looping {
        read(0)
    } else {
        0.0
    };
    here + (next - here) * fraction
}

/// Measurements for sound tests: how strong one frequency is, and how far a
/// mixer's mirror tone lies below the tone it mirrors.
pub mod measure {
    /// The strength of one frequency in a mono signal (Goertzel's algorithm).
    pub fn strength(samples: &[f32], frequency: f64, rate: f64) -> f64 {
        let coefficient = 2.0 * (2.0 * std::f64::consts::PI * frequency / rate).cos();
        let (mut previous, mut before) = (0f64, 0f64);
        for &sample in samples {
            let now = sample as f64 + coefficient * previous - before;
            before = previous;
            previous = now;
        }
        (previous * previous + before * before - coefficient * previous * before).sqrt()
    }

    /// One second of a tone of `frequency` at half of full scale, made at
    /// `rate`, as 16-bit samples: the input for `mirror_below`.
    pub fn tone(frequency: f64, rate: f64) -> Vec<i16> {
        (0..rate as usize).map(|frame| (0.5 * (2.0 * std::f64::consts::PI * frequency * frame as f64 / rate).sin() * 32767.0) as i16).collect()
    }

    /// How many decibels the mirror of a `tone` (at `rate` less the tone)
    /// lies below the tone in a mixer's mono output at `mix_rate`. A mixer that
    /// holds samples gives about -35 dB for 200 Hz at 11025 Hz; reading between
    /// frames about -69 dB. Every runtime's mixer test asks for less than -55.
    pub fn mirror_below(output: &[f32], tone: f64, rate: f64, mix_rate: f64) -> f64 {
        20.0 * (strength(output, rate - tone, mix_rate) / strength(output, tone, mix_rate)).log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_are_hundredths_of_a_decibel_and_the_bottom_is_silence() {
        assert_eq!(amplitude(0.0), 1.0);
        assert!((amplitude(-600.0) - 0.501).abs() < 0.001, "-6 dB is half");
        assert!((amplitude(-2000.0) - 0.1).abs() < 1e-6);
        assert_eq!(amplitude(SILENT), 0.0);
        assert_eq!(amplitude(500.0), 1.0, "nothing louder than the sound itself");
    }

    #[test]
    fn a_pan_quietens_only_the_other_side() {
        assert_eq!(pan_gains(0.0), (1.0, 1.0));
        let (left, right) = pan_gains(2000.0);
        assert_eq!(right, 1.0);
        assert!((left - 0.1).abs() < 1e-6);
        assert_eq!(pan_gains(-10_000.0), (1.0, 0.0));
    }

    #[test]
    fn between_two_frames_is_the_line_between_them_and_a_loop_goes_round() {
        let samples = [0.0f32, 0.5, 1.0];
        let read = |frame: u32| samples.get(frame as usize).copied().unwrap_or(0.0);
        assert_eq!(between(read, 0.5, 3.0, false), 0.25);
        assert_eq!(between(read, 1.0, 3.0, false), 0.5);
        assert_eq!(between(read, 2.5, 3.0, false), 0.5, "silence after the end");
        assert_eq!(between(read, 2.5, 3.0, true), 0.5, "back to the first frame, 0.0");
        let ramp = [1.0f32, 0.0];
        assert_eq!(between(|frame| ramp[frame as usize], 1.5, 2.0, true), 0.5);
    }

    #[test]
    fn reading_between_frames_keeps_the_mirror_far_below_and_holding_does_not() {
        let tone = measure::tone(200.0, 11_025.0);
        let read = |frame: u32| tone[frame as usize % tone.len()] as f32 / 32768.0;
        let frames = tone.len() as f64;
        let step = 11_025.0 / 44_100.0;
        let mixed: Vec<f32> = (0..44_100).map(|at| between(read, at as f64 * step, frames, true)).collect();
        let held: Vec<f32> = (0..44_100).map(|at| read((at as f64 * step) as u32)).collect();
        let (mixed, held) = (measure::mirror_below(&mixed, 200.0, 11_025.0, 44_100.0), measure::mirror_below(&held, 200.0, 11_025.0, 44_100.0));
        assert!(mixed < -55.0, "between frames: only {mixed:.1} dB below");
        assert!(held > -45.0, "held samples should mirror strongly, were {held:.1} dB");
    }
}
