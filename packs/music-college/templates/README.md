# Templates (not part of the site)

Files here are not read by the build, `pack-lint`, `pack-watch` or `pack-review` (they read `knowledge/` only).

## `music_round_N_2571.md`: one admission round of AY 2571
When the College publishes the AY 2571 schedule (`site_watch.md` lists the new dates; the AY 2570 rounds were on
/admission-schedule/ by Aug 2026):
1. Copy it once per round: `cp templates/music_round_N_2571.md knowledge/music_round_1_2571.md` (2, 3, 4 ...).
2. Replace every `N`, `__ ___ 25__` (Thai short month, Buddhist year, as on the page: `7 พ.ย. 2570`), the read date in
   `source_name`, and `valid_to` (the last registration day, `YYYY-MM-DD`).
3. Check: `cargo run -q -p pack-tools --bin pack-lint -- packs/music-college` (0 warnings), then the build and the golden
   (`packs/music-college/README.md`, "Build and check"). An unfilled `valid_to` stops the build, so a half-filled copy cannot ship.
4. The AY 2570 entries stay until their `valid_to` passes; the chat then tags them as possibly out of date (see `KICKOFF_TH.md`).
