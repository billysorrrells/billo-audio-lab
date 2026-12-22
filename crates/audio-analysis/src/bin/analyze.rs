use std::path::PathBuf;
use audio_analysis::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = match args.next() { Some(p) => PathBuf::from(p), None => { eprintln!("usage: analyze <file.wav>"); std::process::exit(2); } };
    let buf = match read_wav(&path) { Ok(b) => b, Err(e) => { eprintln!("error: {e}"); std::process::exit(1); } };
    let sr = buf.sample_rate;
    let n = buf.channels.len();
    let mut peak_max = 0.0f32;
    let mut rms_max = 0.0f32;
    let mut clip_total = 0usize;
    let mut chans = String::new();
    for (i, ch) in buf.channels.iter().enumerate() {
        let p = peak(ch); let r = rms(ch); let d = dc_offset(ch);
        let c = crest_factor_db(ch); let cl = clipping_count(ch, 0.9999);
        peak_max = peak_max.max(p); rms_max = rms_max.max(r);
        clip_total += cl;
        if i > 0 { chans.push(','); }
        chans.push_str(&format!(
            "{{\"channel\":{},\"peak_dbfs\":{:.4},\"rms_dbfs\":{:.4},\"dc_offset\":{:.6},\"crest_factor_db\":{:.3},\"clipping_samples\":{}}}",
            i, if p > 0.0 { 20.0 * p.log10() } else { -120.0 },
            if r > 0.0 { 20.0 * r.log10() } else { -120.0 }, d, c, cl));
    }
    let mono: Vec<f32> = if n == 1 { buf.channels[0].clone() } else {
        let len = buf.frames();
        (0..len).map(|i| buf.channels.iter().map(|c| c[i]).sum::<f32>() / n as f32).collect()
    };
    let spec = magnitude_spectrum(&mono, sr, 4096);
    let (pf, pm) = peak_bin(&spec);
    let centroid = spectral_centroid(&spec);
    let lufs = lufs_integrated(&buf.channels, sr);
    let mom = lufs_momentary_max(&buf.channels, sr);
    let st = lufs_short_term_max(&buf.channels, sr);
    let tp = buf.channels.iter().map(|c| true_peak(c, 4)).fold(0.0f32, f32::max);
    println!(
        "{{\"file\":\"{}\",\"sample_rate\":{},\"channels\":{},\"frames\":{},\"duration_sec\":{:.3},\"peak_dbfs\":{:.4},\"rms_dbfs\":{:.4},\"crest_factor_db\":{:.3},\"clipping_samples\":{},\"silence_ratio\":{:.4},\"spectral_peak_hz\":{:.1},\"spectral_peak_mag\":{:.6},\"spectral_centroid_hz\":{:.1},\"lufs_integrated\":{:.2},\"lufs_momentary_max\":{:.2},\"lufs_short_term_max\":{:.2},\"true_peak_dbfs\":{:.2},\"loudness_standard\":\"ITU-R BS.1770-4 (K-weighting + gating)\",\"true_peak_note\":\"4x polyphase estimate; not a conformance meter\",\"channel_metrics\":[{}],\"analysis_version\":\"0.2.0\"}}",
        path.display(), sr, n, buf.frames(), buf.duration_sec(),
        if peak_max > 0.0 { 20.0 * peak_max.log10() } else { -120.0 },
        if rms_max > 0.0 { 20.0 * rms_max.log10() } else { -120.0 },
        crest_factor_db(&mono), clip_total, silence_ratio(&mono, 1e-4),
        pf, pm, centroid,
        if lufs.is_finite() { lufs } else { -120.0 },
        if mom.is_finite() { mom } else { -120.0 },
        if st.is_finite() { st } else { -120.0 },
        if tp > 0.0 { 20.0 * tp.log10() } else { -120.0 },
        chans
    );
}
