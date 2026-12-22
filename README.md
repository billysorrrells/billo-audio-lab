# Billo Audio Lab

Browser-first audio engineering academy + measurement workstation + Rust DSP engine, wired into **BILLO** (the one OS). Backed up to Google Drive and BILLO.

## What's here
- `crates/audio-analysis/` — zero-dependency Rust analyzer: WAV read (PCM16/24/32 + f32), peak/RMS/DC/crest, clipping/silence, radix-2 FFT, BS.1770 K-weighting + gated loudness (`lufs_integrated`/`momentary`/`short_term`), 4x polyphase true peak. `cargo test` = 11 passing.
- `knowledge/` — 25 concept cards + verified bibliography (10 books, edition/ISBN) + standards registry (ITU-R BS.1770-5, EBU R 128, ATSC A/85).
- `audit/` — W01 integration / workflow / baseline / permissions.
- `eval/` — 10 gold evaluation cases.
- `plan/` — the full master wishlist (`billo-audio-lab-master-wishlist-v1.json`).
- `db/migrations/` — BILLO schema + seed SQL.

## Where it lives
- **BILLO** (`hnzekejoaamsnmtqtwie`): `audio_lab` (10 tables) + `audiolab` (plan tracking).
- **Google Drive**: "Billo Audio Lab Knowledge 2026-12-13".

## Rules
- No unverified measurement, no invented ISBN, no "I heard it" claim without an audition.
- `lufs_integrated` / `true_peak` are BS.1770-style implementations, **not** official conformance meters.
- Books are verified citations only — no redistributed copyrighted PDFs.
