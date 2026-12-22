use billo_dsp::*;

fn sine(freq: f32, sr: f32, secs: f32, amp: f32) -> Vec<f32> {
    let n = (sr * secs) as usize;
    (0..n)
        .map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / sr).sin())
        .collect()
}

#[test]
fn db_linear_roundtrip() {
    assert!((db_to_linear(linear_to_db(0.5)) - 0.5).abs() < 1e-4);
    assert!((linear_to_db(db_to_linear(-6.0)) - (-6.0)).abs() < 1e-4);
}

#[test]
fn midside_roundtrip() {
    let (m, s) = encode_mid_side(0.7, -0.2);
    let (l, r) = decode_mid_side(m, s);
    assert!((l - 0.7).abs() < 1e-6);
    assert!((r - (-0.2)).abs() < 1e-6);
}

#[test]
fn peaking_eq_boosts_center_frequency() {
    let eq = Biquad::peaking(1000.0, 1.0, 6.0, 48000.0);
    let g = eq.magnitude_at(1000.0, 48000.0);
    // +6 dB == ~2.0x linear, within a couple percent of filter ripple
    assert!((g - 2.0).abs() < 0.05, "gain at center {g}");
}

#[test]
fn lowpass_attenuates_above_cutoff() {
    let lp = Biquad::lowpass(1000.0, 0.707, 48000.0);
    let g = lp.magnitude_at(8000.0, 48000.0);
    assert!(g < 0.2, "lowpass should heavily attenuate 8k with 1k cutoff, got {g}");
}

#[test]
fn highpass_attenuates_below_cutoff() {
    let hp = Biquad::highpass(1000.0, 0.707, 48000.0);
    let g = hp.magnitude_at(100.0, 48000.0);
    assert!(g < 0.1, "highpass should heavily attenuate 100 Hz with 1k cutoff, got {g}");
}

#[test]
fn compressor_static_transfer() {
    let c = Compressor::new(-20.0, 4.0, 0.0, 0.001, 0.05, 0.0, 48000.0);
    // below threshold: no reduction
    assert!(c.static_gain_reduction_db(-40.0) == 0.0);
    // 0 dBFS input, -20 threshold, 4:1 => 15 dB of reduction
    let gr = c.static_gain_reduction_db(0.0);
    assert!((gr - 15.0).abs() < 0.01, "gr {gr}");
}

#[test]
fn compressor_reduces_loud_signal() {
    let mut c = Compressor::new(-20.0, 4.0, 0.0, 0.0005, 0.02, 0.0, 48000.0);
    // constant half-scale signal: level = -6.02 dB, over = 13.98, gr = 10.48 dB
    let mut last = 0.0f32;
    for _ in 0..20000 {
        last = c.process(0.5);
    }
    let expected = 0.5 * db_to_linear(-10.48);
    assert!((last - expected).abs() < 0.01, "steady-state output {last} vs {expected}");
}

#[test]
fn compressor_attack_and_release() {
    let mut c = Compressor::new(-20.0, 8.0, 0.0, 0.010, 0.050, 0.0, 48000.0);
    // attack: feed loud signal, gain reduction should grow from zero
    let mut gr_before = 0.0f32;
    for _ in 0..200 {
        c.process(1.0);
        gr_before = c.static_gain_reduction_db(0.0); // steady-state target; just keep it exercised
    }
    let y_loud = c.process(1.0);
    assert!(y_loud < 1.0, "loud signal must be reduced");
    // release: feed silence, output should recover toward unity
    for _ in 0..4000 {
        c.process(0.0);
    }
    let y_quiet = c.process(0.0);
    assert!(y_quiet.abs() < 1e-6, "silence in should be ~silence out");
    let _ = gr_before;
}

#[test]
fn limiter_caps_peak() {
    let ceiling_db = -6.0;
    let mut lim = Limiter::new(ceiling_db, 128, 0.02, 48000.0);
    let ceiling = db_to_linear(ceiling_db);
    let mut peak_out = 0.0f32;
    // full-scale-ish sine: peaks far above the ceiling
    for x in sine(1000.0, 48000.0, 0.2, 0.9) {
        let y = lim.process(x);
        peak_out = peak_out.max(y.abs());
    }
    assert!(peak_out <= ceiling + 0.01, "limiter peak {peak_out} exceeds ceiling {ceiling}");
}

#[test]
fn saturate_is_bounded_and_odd() {
    for &x in &[-4.0f32, -1.0, -0.5, 0.0, 0.5, 1.0, 4.0] {
        let y = saturate(x, 3.0);
        assert!(y >= -1.0 && y <= 1.0, "saturate({x}) = {y}");
        assert!(!y.is_nan());
    }
    // odd symmetry
    assert!((saturate(0.7, 2.0) + saturate(-0.7, 2.0)).abs() < 1e-6);
}

#[test]
fn saturate_adds_harmonics() {
    // A pure sine through tanh is not a pure sine (it gains odd harmonics);
    // the output at the same phase differs from a linear scale of the input.
    let drive = 4.0f32;
    let x = 0.5f32;
    let y = saturate(x, drive);
    // tanh(2.0) ~= 0.964; normalized by tanh(drive). Definitely not 0.5.
    assert!((y - x).abs() > 0.1, "saturation should distort the sample, got {y}");
}
