# JOURNAL — BILLO AUDIO LAB / BILLO SOUND
**Period:** 2026-12-09 → 2026-12-13 · **Operator:** lead agent · **Owner:** Billy Sorrells

This is the honest build journal. It records what happened, what broke, what was decided, and what is still open. It is wired into BILLO as `audio_lab.journal` (7 entries).

---

## 2026-12-09 — Design and VST build-out
- Rebuilt BILLO SOUL from a web card into a dark hardware console with cyan arcs, chrome trim, live meters, 17 artist presets.
- Added real artist portraits (Deezer public API, 1000×1000, cropped to 640).
- Added per-section glyphs and micro header graphics.
- Added the header credit: **Styled by ERIC RASHAD MUSIC · Powered through BILLO TECH**.
- Made the app offline: 20 local WOFF2 fonts, service worker caching 40 assets, PWA manifest.
- **Decision:** character, not master — profiles and chains, never ship the recording.

## 2026-12-10 — Madicin One
- Confirmed Madicin One is the Eric Rashad Edition: seven modules, real meters, 500-series chassis.
- Added credit bar, serial plate (`MADICIN ONE · ER-1969 · BILLO TECH`), offline fonts.
- **Tear-down finding:** `assets/knob.webp` was 404. Generated the texture and deployed. Now 200.

## 2026-12-11 — Storage crisis and offload
- Free space fell to **776 MB**. Offloaded ~155 GB to a 1.8 TB ExFAT drive.
- **Failure:** ExFAT 128 KB clusters inflated 85 GB of real data to ~155 GB. Photos (14 GB) became 44 GB; BSE-LLC (4 GB) became 24 GB.
- **Failure:** the drive disconnected. Nine symlinks broke (Photos, Claude, Chrome, Messages, Voice Memos, Python, BillySorrells, BillyOS, BILLO_BACKUPS). Photos library integrity was never verified after a partial delete.
- Work backed up to Nadji Films and `~/BILLO_BACKUP_LOCAL`.
- **Lesson:** 3-2-1 before any move; check allocation size; never point live paths at one removable drive.

## 2026-12-11 — VST launch + Eric Rashad
- Deployed the `/sound/` hub linking BILLO SOUL, Madicin One, FX Vault. Later added the full build map at `/builds/`.
- Found `ericrashadmusic@gmail.com` in the AGENT-BOARD.
- **Failure:** five send paths failed — Mail.app (timeout; data on the missing drive), gws (no auth), Brevo (dead key), iCloud SMTP (535), Gmail SMTP (connection closed).
- **Fix:** Composio Gmail. Sent the intro (`1a266dcb14f12e31`) and the full build map (`1a266e5257c7cf96`).
- **Decision:** Composio is now rule #4 in AGENTS.md — first integration, every session.

## 2026-12-13 — Billo Audio Lab vertical slice
- Built a zero-dependency Rust core: WAV PCM16/24/32 + float32; peak/RMS/DC/crest/clipping/silence; radix-2 FFT; spectrum; centroid; CLI JSON.
- 8 tests passed. Added 3 schemas, 8 concept cards, 10 gold eval cases.
- Applied `audio_lab` schema (10 tables) inside BILLO.
- Deployed the browser analyzer at `/audio-lab/`.
- **Decision:** zero external crates, so the build works offline and the math is auditable.

## 2026-12-13 — BS.1770 conformance
- Implemented K-weighting (libebur128 coefficient derivation), 400 ms blocks / 100 ms hop, −70 LUFS absolute gate, −10 LU relative gate; integrated, momentary, short-term.
- Implemented a 4× polyphase true-peak estimate.
- **11/11 tests pass.**
- Validated against ffmpeg ebur128:
  - sine: −27.09 vs −27.1 LUFS; TP −24.07 vs −24.1.
  - gated fixture: −9.36 vs −9.4 LUFS; TP −6.01 vs −6.0.
- Browser LUFS code tested in Node: −27.09 / −24.08. Deployed, zero console errors.
- Seeded 8 concepts into `audio_lab.concepts`; built FTS5 retrieval and the eval harness.
- **Decision:** validate against an independent implementation before claiming conformance.

## 2026-12-13 — Retrospective
- **Learned:** integration order matters; independent references beat self-certification; filesystem choice is a product decision; single-drive symlinks are a data-loss trap; "10/10" needs a rubric.
- **Missed:** RLS, redundancy, official conformance signals, licensed corpus, E2E upload tests, distribution execution.
- **Open risk:** Photos library integrity; broken symlinks; `music.videos` and `music.transcripts` are empty; no signed licenses; no RLS.
- Created the 100-item backlog (`audio_lab.backlog`, 28 P0) and `MISSING-100.md`.

---

## Decisions
1. Character, not master. 2. Deterministic code for numbers. 3. Independent reference before conformance claims. 4. Composio first. 5. One database (BILLO). 6. No fabricated measurements or scores.

## Open risks
- Photos library may be incomplete after the partial delete.
- Nine symlinks broken until Five Drive returns.
- `audio_lab` has no RLS.
- Artist photos in the UI are not licensed yet.
- One external copy of the offload.

## Next
Official BS.1770 signals → RLS → 3-2-1 backups → canonical asset ID → rights gate → ship one Specials release.

---

## 2026-12-13 — Second look (correction)
Re-read the schemas I skipped. The first pass was wrong in four places: transcription exists (`mutants.take_transcripts` 328), the rights gate exists (`mutants.song_paperwork` 150, but 0 ready), clearance scanning exists (108 flags, 7 ok), and the Specials pipeline exists (11, 8 released). The real work is data, not schema: 0/150 release-ready, 101/108 clearance unresolved, 15 distribution todos, 523/525 spoken files untranscribed. Also found `atlas` (144 entities), `agents.runs` (12), `beatlab` (32 tracks/192 stems), and the 64-page teardown crawl with a 50-product scorecard. See `SECOND-LOOK.md`.
