//! Billo Audio Lab — deterministic analysis core.
//! Peak/RMS/DC/crest/clipping, radix-2 FFT spectra, and an APPROXIMATE loudness
//! meter. The loudness function is explicitly not BS.1770 conformance-verified.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub sample_rate: u32,
    pub channels: Vec<Vec<f32>>,
}

impl AudioBuffer {
    pub fn frames(&self) -> usize { self.channels.first().map(|c| c.len()).unwrap_or(0) }
    pub fn duration_sec(&self) -> f64 {
        if self.sample_rate == 0 { 0.0 } else { self.frames() as f64 / self.sample_rate as f64 }
    }
}

pub fn read_wav(path: &Path) -> Result<AudioBuffer, String> {
    let b = fs::read(path).map_err(|e| e.to_string())?;
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".into());
    }
    let mut pos = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;

    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let size = u32::from_le_bytes([b[pos + 4], b[pos + 5], b[pos + 6], b[pos + 7]]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(b.len());
        if id == b"fmt " && size >= 16 {
            let format = u16::from_le_bytes([b[start], b[start + 1]]);
            let ch = u16::from_le_bytes([b[start + 2], b[start + 3]]);
            let rate = u32::from_le_bytes([b[start + 4], b[start + 5], b[start + 6], b[start + 7]]);
            let bits = u16::from_le_bytes([b[start + 14], b[start + 15]]);
            fmt = Some((format, ch, rate, bits));
        } else if id == b"data" {
            data = Some(&b[start..end]);
        }
        pos = start + size + (size & 1);
    }

    let (format, ch, rate, bits) = fmt.ok_or("missing fmt chunk")?;
    let data = data.ok_or("missing data chunk")?;
    if ch == 0 { return Err("zero channels".into()); }
    let ch = ch as usize;
    let bps = (bits as usize + 7) / 8;
    let frame_bytes = bps * ch;
    if frame_bytes == 0 { return Err("bad format".into()); }

    let frames = data.len() / frame_bytes;
    let mut channels = vec![Vec::with_capacity(frames); ch];
    for i in 0..frames {
        for c in 0..ch {
            let off = i * frame_bytes + c * bps;
            let s = &data[off..off + bps];
            let v = match (format, bits) {
                (1, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
                (1, 24) => {
                    let x = (s[2] as i32) << 16 | (s[1] as i32) << 8 | (s[0] as i32);
                    let x = if x & 0x800000 != 0 { x | !0xFFFFFF } else { x };
                    x as f32 / 8388608.0
                }
                (1, 32) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2147483648.0,
                (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
                _ => return Err(format!("unsupported format {} / {} bits", format, bits)),
            };
            channels[c].push(v);
        }
    }
    Ok(AudioBuffer { sample_rate: rate, channels })
}

pub fn peak(ch: &[f32]) -> f32 { ch.iter().fold(0.0f32, |m, &x| m.max(x.abs())) }

pub fn rms(ch: &[f32]) -> f32 {
    if ch.is_empty() { return 0.0; }
    (ch.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>() / ch.len() as f64).sqrt() as f32
}

pub fn dc_offset(ch: &[f32]) -> f32 {
    if ch.is_empty() { return 0.0; }
    (ch.iter().map(|&x| x as f64).sum::<f64>() / ch.len() as f64) as f32
}

pub fn crest_factor_db(ch: &[f32]) -> f32 {
    let r = rms(ch);
    if r <= 1e-12 { 0.0 } else { 20.0 * (peak(ch) / r).log10() }
}

pub fn clipping_count(ch: &[f32], threshold: f32) -> usize {
    ch.iter().filter(|&&x| x.abs() >= threshold).count()
}

pub fn silence_ratio(ch: &[f32], threshold: f32) -> f32 {
    if ch.is_empty() { return 0.0; }
    ch.iter().filter(|&&x| x.abs() < threshold).count() as f32 / ch.len() as f32
}

pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f64::consts::PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let ur = re[i + k];
                let ui = im[i + k];
                let vr = re[i + k + len / 2] * cr - im[i + k + len / 2] * ci;
                let vi = re[i + k + len / 2] * ci + im[i + k + len / 2] * cr;
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + len / 2] = ur - vr;
                im[i + k + len / 2] = ui - vi;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
            i += len;
        }
        len <<= 1;
    }
}

pub fn magnitude_spectrum(samples: &[f32], sample_rate: u32, nfft: usize) -> Vec<(f64, f64)> {
    let n = nfft.next_power_of_two().max(2);
    let mut re = vec![0.0f64; n];
    let mut im = vec![0.0f64; n];
    let m = samples.len().min(n);
    for i in 0..m {
        let w = 0.5 - 0.5 * ((2.0 * std::f64::consts::PI * i as f64) / (m.max(2) as f64 - 1.0)).cos();
        re[i] = samples[i] as f64 * w;
    }
    fft(&mut re, &mut im);
    let mut out = Vec::with_capacity(n / 2);
    for k in 0..n / 2 {
        let mag = (re[k] * re[k] + im[k] * im[k]).sqrt() / n as f64;
        out.push((k as f64 * sample_rate as f64 / n as f64, mag));
    }
    out
}

pub fn spectral_centroid(spec: &[(f64, f64)]) -> f64 {
    let (mut num, mut den) = (0.0, 0.0);
    for &(f, m) in spec { num += f * m; den += m; }
    if den <= 1e-20 { 0.0 } else { num / den }
}

pub fn peak_bin(spec: &[(f64, f64)]) -> (f64, f64) {
    let mut best = (0.0, 0.0);
    for &(f, m) in spec { if m > best.1 { best = (f, m); } }
    best
}

#[derive(Clone, Copy)]
struct Biquad { b0: f64, b1: f64, b2: f64, a1: f64, a2: f64, z1: f64, z2: f64 }

impl Biquad {
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
    fn highpass(fc: f64, q: f64, fs: f64) -> Self {
        let w = 2.0 * std::f64::consts::PI * fc / fs;
        let alpha = w.sin() / (2.0 * q);
        let (cw, _sw) = (w.cos(), w.sin());
        let a0 = 1.0 + alpha;
        Self {
            b0: (1.0 + cw) / 2.0 / a0, b1: -(1.0 + cw) / a0, b2: (1.0 + cw) / 2.0 / a0,
            a1: -2.0 * cw / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0,
        }
    }
    fn high_shelf(fc: f64, gain_db: f64, fs: f64) -> Self {
        let a = 10f64.powf(gain_db / 40.0);
        let w = 2.0 * std::f64::consts::PI * fc / fs;
        let alpha = w.sin() / 2.0 * (2.0f64).sqrt();
        let (cw, _sw) = (w.cos(), w.sin());
        let sa = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cw + sa;
        Self {
            b0: a * ((a + 1.0) + (a - 1.0) * cw + sa) / a0,
            b1: -2.0 * a * ((a - 1.0) + (a + 1.0) * cw) / a0,
            b2: a * ((a + 1.0) + (a - 1.0) * cw - sa) / a0,
            a1: 2.0 * ((a - 1.0) - (a + 1.0) * cw) / a0,
            a2: ((a + 1.0) - (a - 1.0) * cw - sa) / a0,
            z1: 0.0, z2: 0.0,
        }
    }
}

/// Approximate loudness. NOT BS.1770 conformance-verified — no gating, no true peak.
pub fn lufs_approx(ch: &[f32], sample_rate: u32) -> f32 {
    if ch.is_empty() { return f32::NEG_INFINITY; }
    let fs = sample_rate as f64;
    let mut hp = Biquad::highpass(60.0, 0.707, fs);
    let mut shelf = Biquad::high_shelf(1500.0, 4.0, fs);
    let mut sum = 0.0f64;
    for &x in ch {
        let y = shelf.process(hp.process(x as f64));
        sum += y * y;
    }
    let ms = sum / ch.len() as f64;
    (-0.691 + 10.0 * ms.max(1e-20).log10()) as f32
}

// ---------------------------------------------------------------------------
// BS.1770-4 loudness (K-weighting + gating) and 4x true-peak estimate.
// Coefficients follow the published libebur128 derivation for arbitrary fs.
// Status: implemented against ffmpeg ebur128 reference fixtures; see tests.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Biquad2 { b0: f64, b1: f64, b2: f64, a1: f64, a2: f64, z1: f64, z2: f64 }

impl Biquad2 {
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

pub struct KWeight { s1: Biquad2, s2: Biquad2 }

impl KWeight {
    pub fn new(fs: f64) -> Self {
        let f0 = 1681.974450955533;
        let g = 3.999843853973347;
        let q = 0.7071752369554196;
        let k = (std::f64::consts::PI * f0 / fs).tan();
        let vh = 10f64.powf(g / 20.0);
        let vb = vh.powf(0.4996667741545416);
        let a0 = 1.0 + k / q + k * k;
        let s1 = Biquad2 {
            b0: (vh + vb * k / q + k * k) / a0,
            b1: 2.0 * (k * k - vh) / a0,
            b2: (vh - vb * k / q + k * k) / a0,
            a1: 2.0 * (k * k - 1.0) / a0,
            a2: (1.0 - k / q + k * k) / a0,
            z1: 0.0, z2: 0.0,
        };
        let f0b = 38.13547087602444;
        let qb = 0.5003270373238773;
        let kb = (std::f64::consts::PI * f0b / fs).tan();
        let a0b = 1.0 + kb / qb + kb * kb;
        let s2 = Biquad2 {
            b0: 1.0, b1: -2.0, b2: 1.0,
            a1: 2.0 * (kb * kb - 1.0) / a0b,
            a2: (1.0 - kb / qb + kb * kb) / a0b,
            z1: 0.0, z2: 0.0,
        };
        Self { s1, s2 }
    }
    pub fn process(&mut self, x: f64) -> f64 { self.s2.process(self.s1.process(x)) }
}

fn kweighted(channels: &[Vec<f32>], fs: u32) -> Vec<Vec<f64>> {
    channels.iter().map(|ch| {
        let mut k = KWeight::new(fs as f64);
        ch.iter().map(|&x| k.process(x as f64)).collect()
    }).collect()
}

fn block_powers(channels: &[Vec<f32>], fs: u32, block: usize, hop: usize) -> Vec<f64> {
    if channels.is_empty() { return vec![]; }
    let n = channels[0].len();
    if block == 0 || n < block { return vec![]; }
    let filtered = kweighted(channels, fs);
    let mut out = Vec::new();
    let mut start = 0usize;
    while start + block <= n {
        let mut sum = 0.0f64;
        for ch in &filtered {
            let mut s = 0.0f64;
            for i in start..start + block { s += ch[i] * ch[i]; }
            sum += s / block as f64;
        }
        out.push(sum);
        start += hop;
    }
    out
}

fn block_lufs(p: f64) -> f64 { -0.691 + 10.0 * p.max(1e-20).log10() }

pub fn lufs_integrated(channels: &[Vec<f32>], fs: u32) -> f64 {
    let p = block_powers(channels, fs, (0.4 * fs as f64) as usize, (0.1 * fs as f64) as usize);
    if p.is_empty() { return f64::NEG_INFINITY; }
    let abs: Vec<f64> = p.iter().filter(|&&x| block_lufs(x) >= -70.0).cloned().collect();
    if abs.is_empty() { return f64::NEG_INFINITY; }
    let mean_abs = abs.iter().sum::<f64>() / abs.len() as f64;
    let rel = mean_abs * 10f64.powf(-10.0 / 10.0);
    let gated: Vec<f64> = abs.iter().filter(|&&x| x >= rel).cloned().collect();
    if gated.is_empty() { return f64::NEG_INFINITY; }
    let mean = gated.iter().sum::<f64>() / gated.len() as f64;
    block_lufs(mean)
}

pub fn lufs_momentary_max(channels: &[Vec<f32>], fs: u32) -> f64 {
    let p = block_powers(channels, fs, (0.4 * fs as f64) as usize, (0.1 * fs as f64) as usize);
    p.iter().map(|&x| block_lufs(x)).fold(f64::NEG_INFINITY, f64::max)
}

pub fn lufs_short_term_max(channels: &[Vec<f32>], fs: u32) -> f64 {
    let p = block_powers(channels, fs, (3.0 * fs as f64) as usize, (0.1 * fs as f64) as usize);
    p.iter().map(|&x| block_lufs(x)).fold(f64::NEG_INFINITY, f64::max)
}

/// 4x true-peak estimate via windowed-sinc polyphase interpolation.
/// Label: estimate, not a conformance-verified meter.
pub fn true_peak(ch: &[f32], os: usize) -> f32 {
    let os = os.max(1);
    let taps = 32usize;
    let mut peak = 0.0f64;
    for p in 0..os {
        let frac = p as f64 / os as f64;
        let mut h = vec![0.0f64; taps];
        for k in 0..taps {
            let t = k as f64 - (taps as f64 - 1.0) / 2.0 - frac;
            let sinc = if t.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * t).sin() / (std::f64::consts::PI * t) };
            let w = 0.54 - 0.46 * (2.0 * std::f64::consts::PI * k as f64 / (taps - 1) as f64).cos();
            h[k] = sinc * w;
        }
        let sum: f64 = h.iter().sum();
        if sum != 0.0 { for v in h.iter_mut() { *v /= sum; } }
        for i in 0..ch.len() {
            let mut acc = 0.0f64;
            for k in 0..taps {
                let idx = i as isize - k as isize + (taps / 2) as isize;
                if idx >= 0 && (idx as usize) < ch.len() { acc += h[k] * ch[idx as usize] as f64; }
            }
            peak = peak.max(acc.abs());
        }
    }
    peak as f32
}
