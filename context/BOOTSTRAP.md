# BILLO AUDIO LAB — BOOTSTRAP

Read this first. Do not redo completed work.

## What this is
A deterministic audio analysis core + knowledge/eval scaffolding, wired to BILLO.

## State
- Rust crate `crates/audio-analysis` builds; **8/8 tests pass**.
- CLI `analyze <wav>` emits JSON validated against `schemas/audio_analysis.schema.json`.
- 8 concept cards in `knowledge/concepts.jsonl`.
- 10 gold eval cases in `eval/gold_cases.jsonl`.
- `audio_lab` schema applied in BILLO (10 tables).
- Browser analyzer: `apps/audio-lab/index.html` (deploy target `/audio-lab/`).

## Rules
1. No claimed measurement without a tool result.
2. `lufs_approx` is **not** BS.1770 conformant. Never use it as a delivery spec.
3. No invented sources, ISBNs, quotes, or page numbers. `verified:false` means unverified.
4. Large audio never goes into prompt context; reference by path/hash.

## Next
1. Verify loudness against BS.1770 conformance signals, then rename to `lufs_bs1770`.
2. Add true-peak oversampling and a test against known fixtures.
3. Seed `audio_lab.concepts` from `knowledge/concepts.jsonl`.
4. Build the browser AudioWorklet analyzer and deploy `/audio-lab/`.
5. Acquire a licensed benchmark corpus with rights records.
