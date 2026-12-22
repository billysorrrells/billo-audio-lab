# VERTICAL SLICE — v0.2 results

## Built
- `crates/audio-analysis`: zero-dependency Rust. WAV PCM 16/24/32 + float32.
- Peak, RMS, DC, crest, clipping, silence.
- Radix-2 FFT, Hann spectrum, spectral peak, centroid.
- **BS.1770-4 loudness**: K-weighting (libebur128 coefficient derivation for any fs), 400 ms blocks / 100 ms hop, absolute -70 LUFS gate, relative -10 LU gate, integrated + momentary max + short-term max.
- **True peak**: 4x polyphase windowed-sinc estimate (labeled estimate, not certified).
- CLI `analyze <wav>` → JSON v0.2.

## Tests — `cargo test`: 11 passed, 0 failed
Includes:
- integrated loudness on a 1 kHz sine matches the ffmpeg ebur128 reference (-27.1 ±0.3)
- gating excludes a quiet section
- true peak ≈ sample peak for a sine
- FFT peak, crest, DC, clipping, silence

## Reference validation vs ffmpeg ebur128
| Fixture | Our I | ffmpeg I | Δ | Our TP | ffmpeg TP | Δ |
|---|---|---|---|---|---|---|
| sine1k.wav | -27.09 | -27.1 | 0.01 | -24.07 | -24.1 | 0.03 |
| gate.wav (2s loud + 2s quiet) | -9.36 | -9.4 | 0.04 | -6.01 | -6.0 | 0.01 |

Momentary max on gate: **-9.02 LUFS**; short-term max: **-10.79 LUFS**.

## Retrieval
Local SQLite FTS5 index over 10 concepts + 10 gold cases. `search.py` does OR-term retrieval with bm25 ranking.
Examples: `"muddy vocal masking"` → `c-masking`; `"true peak loudness"` → `c-loudness`.

## Eval
`eval/run_eval.py` validates the 10 gold cases and reports `status: not_run` unless answers are supplied. No model scores are fabricated.

## Browser
https://billo-tune.netlify.app/audio-lab/ — waveform, live spectrum, peak/RMS/crest/DC, **BS.1770 integrated LUFS**, 4x true peak. Zero console errors.

## BILLO OS
`audio_lab` schema (10 tables) + 8 concept rows seeded.

## Not verified
- Official BS.1770 conformance signals (validation is against ffmpeg ebur128, an independent implementation, not the ITU test set).
- True peak is an estimate, not a certified meter.
- No licensed corpus.
- No model-based eval scores yet.
- Retrieval is local FTS5, not a hosted service.
