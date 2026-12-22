# SECOND LOOK — WHAT I DIDN'T LOOK AT
**2026-12-13.** The first pass checked `music`, a few `mutants` tables, and the Madicin registry. This pass read the rest.

## The corrections

| I said | Actually |
|---|---|
| "No transcription." | `mutants.take_transcripts` has **328** real transcripts (lyrics/takes). `mutants.spoken_audio` has **525** rows but only **2** transcribed. `music.transcripts` is 0. |
| "No rights gate." | `mutants.song_paperwork` has **150** songs. But **0/150 are ready_to_release**; ISRC, UPC, BMI work ID, MLC, distributor and splits are all null/false. |
| "No clearance." | `mutants.clearance_flags` has **108** rows: 53 check, 19 check beat license, 29 clearance needed, **7 ok**. Shazam/ISRC/Apple matching already runs. |
| "Specials not distributed." | `music.dc_specials` has **11**: **8 released**, 3 unreleased. `music.dist_setup` has **23** steps: 3 done, 15 todo, 3 check, 2 blocked. |
| "No knowledge graph." | `atlas` has **144 entities, 328 links, 30 claims, 374 findings** (mythology domain, same schema pattern). |
| "No run ledger." | `agents.runs` has **12** runs; `agents.registry` 5 agents. |
| "No beat catalog." | `beatlab` has **32 tracks, 192 stems, 32 licensing rows, 32 patterns, 16 generations**. |

## What exists, exactly

| Area | Table | Rows |
|---|---|---|
| Transcripts | mutants.take_transcripts | 328 |
| Spoken word | mutants.spoken_audio | 525 (2 transcribed) |
| Paperwork | mutants.song_paperwork | 150 (0 ready) |
| Clearance | mutants.clearance_flags | 108 (7 ok) |
| Drive index | mutants.drive_inventory | 8,979 |
| File labels | mutants.file_labels | 6,503 |
| Beat stems | mutants.beat_stem | 5,557 |
| Originals | mutants.originals | 4,873 |
| Session tracks | mutants.session_tracks | 505 |
| Track files | mutants.track_files | 258 |
| Song versions | mutants.song_versions | 29 |
| Engineer chains | mutants.engineer_chains | 6 |
| Specials | music.dc_specials | 11 (8 released) |
| Distribution setup | music.dist_setup | 23 (3 done) |
| Catalog | music.dc_catalog | 1,105 |
| Compliance | music.dc_compliance | 13 |
| Slate | music.dc_slate | 13 |
| Beat catalog | beatlab.tracks | 32 |
| Beat stems | beatlab.stems | 192 |
| Beat licensing | beatlab.licensing | 32 |
| Knowledge graph | atlas.entities / links / claims | 144 / 328 / 30 |
| Run ledger | agents.runs | 12 |
| Player | player.items / photos | 284 / 80 |
| Build registry | madicin.param / module / skin / page | 41 / 8 / 4 / 3 |

## What is actually missing
1. **0 of 150 songs are release-ready.** The table exists; the data does not.
2. **101 of 108 clearance flags are unresolved** — 29 "clearance needed" plus 19 "check beat license".
3. **15 distribution steps are todo and 2 are blocked.**
4. **523 of 525 spoken files are untranscribed**; `music.transcripts` is empty.
5. **`beatlab.tracks.drive_path` is null** — the beat catalog has no file mapping.
6. `music.artists`/`songs`/`videos`/`transcripts` are empty; the live catalog is in `mutants` and `music.dc_catalog`.
7. No RLS on `audio_lab`; no canonical asset ID; no official BS.1770 signals; no licensed corpus.
8. The teardown's 64-page crawl and 50-product scorecard are not in the database.
9. The 232 dead OS queue tasks from the 12/09 report are not triaged.

## What I built that overlaps
- `audio_lab.runs` overlaps `agents.runs`.
- `audio_lab.assets` overlaps `music.dc_vault`, `music.dc_catalog`, `mutants.media_index`.
- `audio_lab.claims`/`concepts` follow the `atlas` pattern (different domain, same shape).
- `audio_lab.journal` and `audio_lab.backlog` are genuinely new.

**Rule going forward:** extend the existing tables first; only add a table when there is no home.

## The Specials, from their own table
- **Bet It All** — unreleased. "BET ON THIS FIRST." Needs 3 signatures, then a January premiere.
- **Come Clean** — unreleased. Blocked until cams 1–2 and audio come in from Quinton.
- **Love Them and Leave Them** — unreleased. Footage missing; texts went to Chavo Editor, Trey, Jay Producer.
- 8 others released, including Raised By Wolves (812K views).

## Next five
1. Fill `song_paperwork` for the 3 unreleased Specials + top 10 catalog songs: splits, ISRC, UPC, distributor.
2. Clear the 48 clearance blockers (29 needed + 19 beat license).
3. Finish the 15 distribution todos; unblock the 2 blocked steps.
4. Transcribe 523 spoken files + 41 videos into `spoken_audio` / `music.transcripts`.
5. Load the 64-page crawl + scorecard; reconcile `audio_lab` with `agents.runs` and `atlas`.
