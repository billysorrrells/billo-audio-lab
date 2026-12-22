# BILLO AUDIO LAB — baseline (as of 2026-12-13)

## What actually exists (verified this session)

- **Rust analysis crate** `crates/audio-analysis` at **v0.2.0**:
  - WAV PCM 16/24/32 + float32; peak, RMS, DC, crest, clipping, silence, radix-2 FFT, centroid.
  - BS.1770-style K-weighting + gating (`lufs_integrated`, `lufs_momentary_max`, `lufs_short_term_max`).
  - 4x polyphase true peak (`true_peak`), explicitly labeled an estimate, not a conformance meter.
  - `cargo test` → **11 passed, 0 failed** (verified this session).
  - Cross-checked against ffmpeg `ebur128` (sine -27.09 vs -27.1; gate -9.36 vs -9.4; true peak -24.07 vs -24.1).
- **Knowledge**: `knowledge/concepts.jsonl` = **25 concept cards**; 10 books + 3 standards verified with edition/ISBN in `source_catalog.jsonl` and `bibliography.bib`.
- **Eval**: 10 gold cases in `eval/gold_cases.jsonl`.
- **Fixtures**: sine1k.wav, silence.wav, clipped.wav under `reports/fixtures/`.
- **Database (BILLO)**: `audio_lab` (10 tables) + `audiolab` (plan_docs, work_packages, plan_items, agent_runs append-only ledger).

## Known gaps / not verified

- **Repos**: `billo-os` and `billo-master` do not resolve on GitHub under `billysorrrells`; `billo-master` was not found locally. The prior report's GitHub backup claim is unverified. (See `integrations.json`.)
- **BS.1770 conformance**: loudness/true-peak are validated against ffmpeg, but **not** against official ITU conformance signals.
- **Licensed corpus**: not acquired.
- **Studio items**: DAWs, rooms, devices, Billo Sound live deck state not verified this session.

## Not started (per plan)

W04 (corpus), W05 (reference dossiers), W06/W07 (vocal + ear-training labs), W09/W10 (mix/master engines), W12 (Vivian/vocal chain), W17 (AI research), W18 (QA panel), W19 (rights/security).
