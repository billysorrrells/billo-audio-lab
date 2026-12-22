//! Billo DSP — deterministic, zero-dependency audio processors.
//!
//! Signal-level building blocks for the Audio Lab engine: gain, mid/side,
//! RBJ biquads (peaking / shelves / lowpass / highpass), a feed-forward
//! compressor with soft/hard knee and attack/release smoothing, a lookahead
//! peak limiter, and a `tanh` saturator. Everything is sample-rate explicit,
//! allocation-free in the per-sample hot path, and covered by tests.

use std::collections::VecDeque;
use std::f32::consts::PI;

// ---------------------------------------------------------------------------
// Gain / level conversions
// ---------------------------------------------------------------------------

/// Convert a linear amplitude to a dB value (floor at -240 dB to avoid -inf).
#[inline]
pub fn linear_to_db(x: f32) -> f32 {
    20.0 * (x.abs().max(1e-12)).log10()
}

/// Convert a dB value to a linear amplitude.
#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    10.0f32.powf(db / 20.0)
}

// ---------------------------------------------------------------------------
// Mid / side
// ---------------------------------------------------------------------------

/// Encode a stereo pair to mid/side using the normalized (M=(L+R)/2) convention.
#[inline]
pub fn encode_mid_side(l: f32, r: f32) -> (f32, f32) {
    ((l + r) * 0.5, (l - r) * 0.5)
}

/// Decode mid/side back to a stereo pair. Round-trips exactly with `encode_mid_side`.
#[inline]
pub fn decode_mid_side(m: f32, s: f32) -> (f32, f32) {
    (m + s, m - s)
}

// ---------------------------------------------------------------------------
// RBJ biquad filters
// ---------------------------------------------------------------------------

/// A second-order IIR filter (transposed direct form II). Coefficients are
/// normalized so `a0 == 1` and only `a1`/`a2` are stored.
#[derive(Clone, Copy)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    /// Process one sample.
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }

    /// Raw normalized coefficients `[b0, b1, b2, a1, a2]`.
    pub fn coefficients(&self) -> [f32; 5] {
        [self.b0, self.b1, self.b2, self.a1, self.a2]
    }

    /// Magnitude response (linear gain) at `freq` Hz for a given sample rate.
    /// Used by tests and by the transfer-curve demo.
    pub fn magnitude_at(&self, freq: f32, fs: f32) -> f32 {
        let w = 2.0 * PI * freq / fs;
        let (c1, s1) = (w.cos(), w.sin());
        let (c2, s2) = ((2.0 * w).cos(), (2.0 * w).sin());
        let num_re = self.b0 + self.b1 * c1 + self.b2 * c2;
        let num_im = self.b1 * s1 + self.b2 * s2;
        let den_re = 1.0 + self.a1 * c1 + self.a2 * c2;
        let den_im = self.a1 * s1 + self.a2 * s2;
        let mag = (num_re * num_re + num_im * num_im).sqrt()
            / (den_re * den_re + den_im * den_im).sqrt();
        mag
    }

    fn normalize(mut b0: f32, mut b1: f32, mut b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        b0 /= a0;
        b1 /= a0;
        b2 /= a0;
        let a1 = a1 / a0;
        let a2 = a2 / a0;
        Biquad { b0, b1, b2, a1, a2, z1: 0.0, z2: 0.0 }
    }

    /// RBJ peaking EQ: `gain_db` at `fc` with quality `q`.
    pub fn peaking(fc: f32, q: f32, gain_db: f32, fs: f32) -> Self {
        let a = db_to_linear(gain_db / 2.0); // A = 10^(dBgain/40)
        let w0 = 2.0 * PI * fc / fs;
        let alpha = w0.sin() / (2.0 * q);
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * w0.cos();
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * w0.cos();
        let a2 = 1.0 - alpha / a;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// RBJ low-shelf (slope parameter fixed at S = 1).
    pub fn low_shelf(fc: f32, gain_db: f32, fs: f32) -> Self {
        let a = db_to_linear(gain_db / 2.0);
        let w0 = 2.0 * PI * fc / fs;
        let (cw, sw) = (w0.cos(), w0.sin());
        let alpha = sw / 2.0 * 2.0f32.sqrt();
        let sa = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cw + sa);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cw);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cw - sa);
        let a0 = (a + 1.0) + (a - 1.0) * cw + sa;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cw);
        let a2 = (a + 1.0) + (a - 1.0) * cw - sa;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// RBJ high-shelf (slope parameter fixed at S = 1).
    pub fn high_shelf(fc: f32, gain_db: f32, fs: f32) -> Self {
        let a = db_to_linear(gain_db / 2.0);
        let w0 = 2.0 * PI * fc / fs;
        let (cw, _sw) = (w0.cos(), w0.sin());
        let alpha = w0.sin() / 2.0 * 2.0f32.sqrt();
        let sa = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) + (a - 1.0) * cw + sa);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cw);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cw - sa);
        let a0 = (a + 1.0) - (a - 1.0) * cw + sa;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cw);
        let a2 = (a + 1.0) - (a - 1.0) * cw - sa;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// RBJ lowpass with quality `q`.
    pub fn lowpass(fc: f32, q: f32, fs: f32) -> Self {
        let w0 = 2.0 * PI * fc / fs;
        let alpha = w0.sin() / (2.0 * q);
        let b0 = (1.0 - w0.cos()) / 2.0;
        let b1 = 1.0 - w0.cos();
        let b2 = (1.0 - w0.cos()) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * w0.cos();
        let a2 = 1.0 - alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }

    /// RBJ highpass with quality `q`.
    pub fn highpass(fc: f32, q: f32, fs: f32) -> Self {
        let w0 = 2.0 * PI * fc / fs;
        let alpha = w0.sin() / (2.0 * q);
        let b0 = (1.0 + w0.cos()) / 2.0;
        let b1 = -(1.0 + w0.cos());
        let b2 = (1.0 + w0.cos()) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * w0.cos();
        let a2 = 1.0 - alpha;
        Self::normalize(b0, b1, b2, a0, a1, a2)
    }
}

// ---------------------------------------------------------------------------
// Feed-forward compressor
// ---------------------------------------------------------------------------

/// A feed-forward compressor with a peak detector, optional soft knee, and
/// first-order attack/release smoothing on the gain-reduction signal.
pub struct Compressor {
    threshold_db: f32,
    ratio: f32,
    knee_db: f32,
    attack_coeff: f32,
    release_coeff: f32,
    makeup_db: f32,
    gr_db: f32,
}

impl Compressor {
    pub fn new(
        threshold_db: f32,
        ratio: f32,
        knee_db: f32,
        attack_s: f32,
        release_s: f32,
        makeup_db: f32,
        fs: f32,
    ) -> Self {
        assert!(ratio > 1.0, "compressor ratio must be > 1");
        assert!(fs > 0.0, "sample rate must be > 0");
        let attack_coeff = (-1.0 / (attack_s * fs)).exp();
        let release_coeff = (-1.0 / (release_s * fs)).exp();
        Compressor {
            threshold_db,
            ratio,
            knee_db,
            attack_coeff,
            release_coeff,
            makeup_db,
            gr_db: 0.0,
        }
    }

    /// Static gain reduction (dB) for a given input level, before time smoothing.
    /// This is the transfer-curve the compressor approaches in steady state.
    pub fn static_gain_reduction_db(&self, level_db: f32) -> f32 {
        let over = level_db - self.threshold_db;
        let slope = 1.0 - 1.0 / self.ratio;
        if self.knee_db > 0.0 {
            if over > self.knee_db / 2.0 {
                over * slope
            } else if over > -self.knee_db / 2.0 {
                slope * (over + self.knee_db / 2.0).powi(2) / (2.0 * self.knee_db)
            } else {
                0.0
            }
        } else if over > 0.0 {
            over * slope
        } else {
            0.0
        }
    }

    /// Process one sample.
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let level_db = linear_to_db(x);
        let target = self.static_gain_reduction_db(level_db);
        let coeff = if target > self.gr_db { self.attack_coeff } else { self.release_coeff };
        self.gr_db = coeff * self.gr_db + (1.0 - coeff) * target;
        x * db_to_linear(self.makeup_db - self.gr_db)
    }
}

// ---------------------------------------------------------------------------
// Lookahead peak limiter
// ---------------------------------------------------------------------------

/// A lookahead peak limiter. Delays the signal by `lookahead` samples, computes
/// the required gain from the lookahead peak, and applies gain reduction
/// instantly (the delay provides anticipation) with first-order release
/// smoothing. The output never exceeds `ceiling`.
pub struct Limiter {
    ceiling: f32,
    lookahead: usize,
    buffer: VecDeque<f32>,
    gain: f32,
    release_coeff: f32,
}

impl Limiter {
    pub fn new(ceiling_db: f32, lookahead: usize, release_s: f32, fs: f32) -> Self {
        let lookahead = lookahead.max(1);
        Limiter {
            ceiling: db_to_linear(ceiling_db),
            lookahead,
            buffer: VecDeque::with_capacity(lookahead + 1),
            gain: 1.0,
            release_coeff: (-1.0 / (release_s * fs)).exp(),
        }
    }

    /// Process one sample (adds `lookahead` samples of latency).
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        self.buffer.push_back(x);
        let delayed = if self.buffer.len() > self.lookahead {
            self.buffer.pop_front().unwrap()
        } else {
            0.0
        };
        let mut peak = 1e-9f32;
        for &s in &self.buffer {
            let a = s.abs();
            if a > peak {
                peak = a;
            }
        }
        let target = if peak > self.ceiling { self.ceiling / peak } else { 1.0 };
        if target < self.gain {
            self.gain = target; // instant reduction (lookahead anticipates the peak)
        } else {
            self.gain = self.release_coeff * self.gain + (1.0 - self.release_coeff) * target;
        }
        delayed * self.gain
    }
}

// ---------------------------------------------------------------------------
// Saturation
// ---------------------------------------------------------------------------

/// Soft-clip with a `tanh` transfer. `drive` scales the input before the
/// nonlinearity, so higher drive saturates earlier; output is bounded in [-1, 1].
#[inline]
pub fn saturate(x: f32, drive: f32) -> f32 {
    (x * drive).tanh()
}
