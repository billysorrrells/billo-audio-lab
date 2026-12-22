use audio_analysis::*;

fn sine(freq: f64, sr: u32, secs: f64, amp: f32) -> Vec<f32> {
    let n = (sr as f64 * secs) as usize;
    (0..n).map(|i| amp * (2.0 * std::f64::consts::PI * freq * i as f64 / sr as f64).sin() as f32).collect()
}

#[test]
fn peak_of_half_scale_sine() {
    let s = sine(1000.0, 48000, 1.0, 0.5);
    assert!((peak(&s) - 0.5).abs() < 1e-3, "peak {}", peak(&s));
}

#[test]
fn rms_of_half_scale_sine() {
    let s = sine(1000.0, 48000, 1.0, 0.5);
    let expected = 0.5 / 2f32.sqrt();
    assert!((rms(&s) - expected).abs() < 1e-3, "rms {}", rms(&s));
}

#[test]
fn crest_factor_of_sine_is_about_3db() {
    let s = sine(1000.0, 48000, 1.0, 0.5);
    assert!((crest_factor_db(&s) - 3.0103).abs() < 0.05, "crest {}", crest_factor_db(&s));
}

#[test]
fn fft_finds_1khz() {
    let s = sine(1000.0, 48000, 1.0, 0.9);
    let spec = magnitude_spectrum(&s, 48000, 4096);
    let (f, _) = peak_bin(&spec);
    assert!((f - 1000.0).abs() <= 48000.0 / 4096.0, "peak bin {f}");
}

#[test]
fn dc_offset_detected() {
    let s = vec![0.25f32; 4800];
    assert!((dc_offset(&s) - 0.25).abs() < 1e-6);
}

#[test]
fn clipping_detected() {
    let mut s = sine(1000.0, 48000, 0.5, 1.0);
    for x in s.iter_mut().take(100) { *x = 1.0; }
    assert!(clipping_count(&s, 0.9999) >= 100);
}

#[test]
fn silence_ratio_full() {
    let s = vec![0.0f32; 1000];
    assert!((silence_ratio(&s, 1e-4) - 1.0).abs() < 1e-6);
}

#[test]
fn lufs_approx_is_finite_and_negative_for_half_scale() {
    let s = sine(1000.0, 48000, 1.0, 0.5);
    let l = lufs_approx(&s, 48000);
    assert!(l.is_finite());
    assert!(l < 0.0, "lufs {l}");
}


#[test]
fn lufs_integrated_matches_ffmpeg_sine_reference() {
    // ffmpeg ebur128 on reports/fixtures/sine1k.wav reports I = -27.1 LUFS.
    let s = sine(1000.0, 48000, 4.0, 0.0625);
    let l = lufs_integrated(&vec![s], 48000);
    assert!((l - -27.1).abs() < 0.3, "integrated {l}");
}

#[test]
fn true_peak_close_to_sample_peak_for_sine() {
    let s = sine(1000.0, 48000, 1.0, 0.5);
    let tp = true_peak(&s, 4);
    assert!((tp - 0.5).abs() < 0.02, "true peak {tp}");
}

#[test]
fn gating_excludes_quiet_section() {
    let mut s = sine(1000.0, 48000, 2.0, 0.5);
    s.extend(sine(1000.0, 48000, 2.0, 0.005));
    let mixed = lufs_integrated(&vec![s], 48000);
    let loud = lufs_integrated(&vec![sine(1000.0, 48000, 2.0, 0.5)], 48000);
    assert!((mixed - loud).abs() < 0.6, "mixed {mixed} loud {loud}");
}
