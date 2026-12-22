# BILLO OS — WHAT IS ACTUALLY THERE
**Corrected 2026-12-13 after the second look.**

## The correction
The first pass checked `music`, a few `mutants` tables, and the Madicin registry. The real system is in `mutants`, `beatlab`, `atlas`, `agents`, `player` and `madicin`.

## Verified inventory
| Area | Table | Rows |
|---|---|---|
| Transcripts (takes) | mutants.take_transcripts | 328 |
| Spoken word | mutants.spoken_audio | 525 (2 transcribed) |
| Paperwork | mutants.song_paperwork | 150 (0 ready) |
| Clearance | mutants.clearance_flags | 108 (7 ok) |
| Drive index | mutants.drive_inventory | 8,979 |
| File labels | mutants.file_labels | 6,503 |
| Beat stems | mutants.beat_stem | 5,557 |
| Originals | mutants.originals | 4,873 |
| Session tracks | mutants.session_tracks | 505 |
| Track files | mutants.track_files | 258 |
| Specials | music.dc_specials | 11 (8 released) |
| Distribution setup | music.dist_setup | 23 (3 done) |
| Catalog | music.dc_catalog | 1,105 |
| Compliance | music.dc_compliance | 13 |
| Beat catalog | beatlab.tracks | 32 |
| Beat stems | beatlab.stems | 192 |
| Beat licensing | beatlab.licensing | 32 |
| Knowledge graph | atlas.entities / links / claims | 144 / 328 / 30 |
| Run ledger | agents.runs | 12 |
| Player | player.items / photos | 284 / 80 |
| Build registry | madicin.param / module / skin / page | 41 / 8 / 4 / 3 |
| Contacts | music.contacts | 1 |
| Meetings | music.meetings | 2 |

## The real gaps
- 0/150 songs release-ready (paperwork empty).
- 101/108 clearance flags unresolved.
- 15 dist todos, 2 blocked.
- 523/525 spoken files untranscribed; `music.transcripts` empty.
- `beatlab.tracks.drive_path` null.
- 64-page crawl + 50-product scorecard not in DB.
- 232 dead OS tasks not triaged.
- No RLS on `audio_lab`.

## What to harvest from the archive index
| Source | Rows/pages | Target |
|---|---|---|
| `bse-teardown/crawl.json` | 64 pages (url, sha256, title, desc, h1, viewport, ext_scripts, inline_bytes, imgs_no_alt, is_spa, canonical) | new `audio_lab.web_index` |
| `bse-teardown/billotech-scorecard.csv` | 50 products, 6 scores | `audio_lab.web_quality` |
| `bse-teardown/CHANGE-REGISTER.md` | rollback record | `audio_lab.decisions` |
| `studies/github-trending-study` | 16 agent teardowns | `audio_lab.decisions` |
| Netlify API | 200 sites | `audio_lab.deployments` |
| `mutants.media_index` | 18 indexed | `audio_lab.assets` |
| `mutants.drive_inventory` | 8,979 | canonical asset ID |

## First three jobs
1. Paperwork for the 3 unreleased Specials + top 10 songs.
2. Clear the 48 clearance blockers.
3. Transcribe 523 spoken files + 41 videos.
