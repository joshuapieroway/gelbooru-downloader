# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.3.3] - 2026-12-15

Patch release: one copy per post across output folders.

### Fixed

- `--sort`/`--order` (and `sort:` metatags) with `--limit 0`, or any sorted
  search that crosses the boards' deep-pagination cap, no longer silently
  truncates results. The continuation past the "Too deep!" cap used an
  `id:<min_id` cursor while the board was ordered by score or another key, so
  everything outside the first capped window was skipped (`rias_gremory`
  reported 1,050 posts instead of 4,080). Unlimited sorted searches now page
  in default id order and sort client-side; small limited sorted searches keep
  using server-side sort. This caused the apparent "only 1k detected" after
  new uploads; it was independent of the duplicate fix below.
- Updating a library organised into per-character `--output` folders no longer
  re-downloads posts that already exist in another folder. The duplicate check
  only accepted a history record in the exact target directory, so a newly
  uploaded post tagged with several characters was saved once per character
  folder during updates (350 of the last 1,050 downloads had multiple copies).
  The recorded file now skips the post wherever it lives; `--force` still
  downloads an explicit second copy.

### Tests

- Added capped fake-board coverage proving unlimited and limited score-sorted
  searches page past the deep cap, `sort:` metatags work the same way, and
  small sorted searches still use a single server-sorted page.
- Replaced the "different directory is not skipped" regression test with
  coverage for the library-wide skip and for `--force` copying to a new folder.

## [1.3.2] - 2026-12-13

Patch release: sorting actually reaches Gelbooru and Rule34.

### Fixed

- `--sort`/`--order` and the TUI `t`/`o` keys were sent as `sort`/`order`
  query parameters, which both boards ignore. They are now translated into
  the search metatags the boards honor (`sort:score`, `sort:score:asc`), so
  results are ordered by the whole result set instead of only the first
  fetched page. An explicit sort also replaces any `sort:` already typed in
  the query.
- `created`/`date`/`created_at` sorting uses post id order on the server and
  in client-side merges. The boards ignore `sort:created`, and Rule34 does not
  return `created_at` at all, so the previous string comparison was not
  chronological.

### Tests

- Added wiremock coverage proving the sort metatag is sent for descending,
  ascending, and Rule34 searches, that existing sort tags are replaced, and
  that a TUI search passes the active sort through to the request.

## [1.3.1] - 2026-12-12

Patch release: server-side sorting from the TUI search tab.

### Added

- `t` in the Search tab cycles the server-side sort through `score`, `id`,
  `width`, `height`, `created`, `rating`, and the board default. `o` toggles
  the direction between ascending and descending (the first press selects
  `score`). The results title shows the active sort, and changing it restarts
  the search on page 1.
- Sorting applies to plain and `|` OR queries on both Gelbooru and Rule34.

### Tests

- Added key-handling tests for the sort cycle, order toggle, and title label.

## [1.3.0] - 2026-12-11

Minor release: safe previews of search results and easier queue upkeep.

### Added

- `gelbooru download <target> --dry-run` resolves the search (or post id) and
  prints the posts that would be downloaded, including id, rating, dimensions,
  score, extension, and URL. `--json` prints the full post data. No media is
  transferred and the download directory is not created.
- `gelbooru queue prune --older-than-days N [--failed-only]` removes finished
  queue rows, and `queue list` now shows how long ago each row was updated.
  Rows still `queued` or `downloading` are always kept for `queue resume`.
- `repl search` and `repl download` accept `--sort` and `--order` with the same
  validation as the CLI. A leading `-tag` exclusion is still treated as a tag,
  not an option.

### Changed

- Filename templates whose placeholders all render empty fall back to the
  default (`<id>_<md5>.<ext>`) and log a warning instead of producing names
  such as `_.jpg`.
- Configuration is validated after CLI/env overrides. Zero concurrency, an
  empty download directory or filename template, and zero `search.page_size`
  now fail fast with a clear message.
- Removed six unused dependencies.

### Tests

- Resume coverage now proves both a truncated and a corrupted `.part` file
  finish with the hash of the exact bytes on disk.
- Added CLI tests for `download --dry-run`, queue prune/age tests, REPL
  argument parsing tests, template fallback tests, and config validation
  tests.

## [1.2.8] - 2026-11-28

Patch release: instant video previews and a responsive viewer.

### Fixed

- Videos are previewed with a still poster frame instead of downloading and
  decoding the video file. Opening a video post no longer waits on a large
  transfer or blocks the TUI while `kitty icat` decodes it.
- Poster images prefer the board's `sample_url`, then Gelbooru's `.jpg` frame
  next to the video, and finally the thumbnail; failed candidates fall through
  to the next one.
- Video previews are cached as `*_preview.video.jpg`, so legacy full-video
  cache entries are no longer reused and are removed after the first
  successful thumbnail fetch.
- Animated GIFs play one loop and return control to the viewer. kitty's
  default is to loop forever, which previously kept `icat` alive until the
  20-second timeout and froze the TUI.

### Tests

- Added wiremock coverage for poster selection and thumbnail fallback, and
  unit tests for the video preview cache name.

## [1.2.7] - 2026-11-23

Patch release: reliable `-` and `|` search operators on Gelbooru and Rule34.

### Fixed

- `-tag` exclusions are now sent to the board instead of being emulated
  client-side. Lone exclusions such as `-dog` work, and excluded results no
  longer consume the requested result limit.
- `|` (OR) queries fetch every branch with native `-` exclusions, interleave
  the results so both sides are visible, and support `n`/`p` paging.
- Grouped queries accept both `[a | b]` and `(a | b)`; tags containing
  parentheses such as `rem_(re:zero)` stay intact.
- Metatags (`sort:`, `rating:`, ...) are applied to every OR branch.

### Tests

- Added parser/compiler tests and wiremock coverage for Gelbooru and Rule34
  exclusion, OR merging, deduplication, metatags, and paging.

## [1.2.6] - 2026-11-21

Patch release: fewer images treated as comic strips.

### Fixed

- Only images at least three screenfuls tall at full width are made
  scrollable. Ordinary portrait photos and phone screenshots are fitted inside
  the preview frame again instead of being paged at full width.

## [1.2.5] - 2026-11-21

Patch release: finer tall-image scrolling.

### Changed

- `↑`/`↓` and the mouse wheel now move half a screen through a tall image;
  `PgUp`/`PgDn` still move a full screen, and `Home`/`End` jump to the ends.
- The footer shows the scroll position as a percentage (`↑/↓ scroll 38%`).
- Partial positions are rendered by stacking the overlapping parts of two
  cached screenfuls, so smaller steps do not create extra slices or temporary
  files.

## [1.2.4] - 2026-11-20

Patch release: responsive scrolling for large tall-image previews.

### Changed

- Screenfuls of tall images are now sent to the terminal through kitty's
  graphics protocol directly. The terminal reads each cached slice itself
  (`t=f`), so paging no longer spawns `kitty +kitten icat` twice per screenful
  or uploads the image through the pty.
- The current screenful is replaced in place using the same image and placement
  id, so no stale slices accumulate in the terminal.

### Fixed

- Scrolling a very large comic strip no longer stalls between screens.

## [1.2.3] - 2026-11-20

Patch release: accurate final screen for tall previews.

### Fixed

- The screen count now uses the same rounded pixel dimensions as the slice
  generator, avoiding an off-by-one final screen on some viewport sizes.
- If the calculated last screen is one past the files ImageMagick produced,
  the viewer shows the final available slice instead of the tiny fit-to-frame
  image.

## [1.2.2] - 2026-11-20

Patch release: safer tall-image slice reuse.

### Fixed

- A slice is only shown after its JPEG/PNG trailer has been written, so
  scrolling while slices are still being generated can no longer hand a
  truncated file to kitty.
- Cached slices from an interrupted generation are detected and regenerated
  instead of being displayed.

## [1.2.1] - 2026-11-20

Patch release: instant scrolling for tall-image previews.

### Changed

- Tall-image slices are now generated in one background ImageMagick pass
  instead of re-decoding the source for every scroll. The first screen appears
  as before and the remaining screenfuls are ready almost immediately, so
  scrolling no longer stalls on large comic strips.
- JPEG sources produce JPEG slices (much faster to encode than PNG); other
  sources keep PNG transparency.

## [1.2.0] - 2026-11-20

Feature release: scrollable previews for very tall images.

### Added

- Comic strips and webtoons are now previewed at the full width of the image
  frame instead of being shrunk to fit its height.
- Tall previews are paged vertically with `↑`/`↓`, `PgUp`/`PgDn`,
  `Home`/`End`, or the mouse wheel. The footer shows the current screen
  (`↑/↓ scroll Screen 3/17`).
- Slices are generated on demand with ImageMagick (`magick` or `convert`) and
  cached in the temporary directory. Without ImageMagick the viewer falls back
  to the previous fit-inside-the-frame preview.

## [1.1.1] - 2026-11-19

Patch release: recover from swapped Rule34 credentials.

### Fixed

- Rule34 user ID and API key are automatically swapped when pasted into the
  wrong fields (the user ID is numeric, the API key is a long hex string).
- Credentials are trimmed before use, and the authentication error now
  explains how to tell the two values apart.

## [1.1.0] - 2026-11-19

Feature release: Rule34 browsing in the TUI search tab.

### Added

- Rule34 search in the TUI search tab. Press `s` to switch between Gelbooru
  and Rule34; the active board is shown in the search box and results title.
- `[rule34]` config section with `base_url`, `user_id`, and `api_key`, plus
  `RULE34_BASE_URL`, `RULE34_USER_ID`, and `RULE34_API_KEY` environment
  overrides.
- `search.default_site` (`gelbooru` or `rule34`) selects the starting board.
- Rule34 credentials are editable in the TUI Settings tab alongside the
  Gelbooru ones.
- Rule34 autocomplete, paging, character/series tag categorisation, viewer
  support, and quick downloads.
- Helpful authentication errors when Rule34 credentials are missing or
  rejected.

### Fixed

- Character/Series search columns now actually read the tag types fetched for
  the current page instead of discarding them.

## [1.0.3] - 2026-11-15

Patch release: sort metatags applied to merged results.

### Fixed

- `sort:score` (and other `sort:` metatags) now correctly sort the final
  merged result set for boolean/bracketed queries instead of being
  overridden by the default id sort.

## [1.0.2] - 2026-11-15

Patch release: sort metatags work in complex queries.

### Fixed

- `sort:score`, `rating:`, `id:`, etc. metatags inside bracketed/boolean
  search expressions are now passed through to the API instead of being
  treated as content tags.

## [1.0.1] - 2026-11-15

Patch release: operator prefix preserved on autocomplete accept.

### Fixed

- Pressing Enter no longer auto-accepts a highlighted suggestion, so
  prefixed queries like `-tree` are not rewritten to `tree`.
- `Tab` now preserves a leading operator (`-`, `~`, `!`) when accepting a
  suggestion.

## [1.0.0] - 2026-11-15

First stable release. All major features are complete and tested.

### Added (cumulative)

- TUI with search, queue, history, stats, and settings tabs.
- Full-screen image viewer with tag selection, quick download, sidebar toggle.
- Search autocomplete ranked by post count, with controversial-tag fallback.
- AND/OR/NOT search with bracketed grouping.
- Persistent search history.
- Export command (JSON/CSV).
- Configurable search result columns.
- In-TUI settings editor.
- Video preview (first frame) in kitty.
- Quick download directory config.
- Character/series categorization in viewer.

### Changed

- Context-aware bottom hints.
- Centralized color palette.

## [0.7.0] - 2026-11-14

Major feature release: search expression language, configurable columns,
in-TUI settings, and performance improvements.

### Added

- Boolean search expressions with brackets, `|` (OR), `-` (NOT): e.g.
  `( aisha_greyrat | norn_greyrat ) & mushoku_tensei`.
- Configurable search result columns (`[search] columns`).
- In-TUI settings tab for editing configuration.
- Search history persistence across sessions.
- TUI tag autocomplete with post-count ranking.
- Export command (`gelbooru export`).
- Video preview in the viewer (first frame).
- Quick download directory config.

### Changed

- Search results columns: Rating, Score, Character, Series, Tags.
- Context-aware bottom hints.
- Parallelized autocomplete and tag-type fetching.

## [0.6.24] - 2026-11-14

Patch release: more speed improvements.

### Changed

- Tag type batches run concurrently (faster Character/Series columns).
- OR conjunctions are fetched in parallel.

## [0.6.23] - 2026-11-14

Patch release: speed improvements.

### Changed

- Tag autocomplete now runs its three lookups concurrently (~3x faster).
- Tag type fetching (Character/Series columns) uses larger batches
  (50 -> 100), halving the number of requests.

## [0.6.22] - 2026-11-14

Patch release: OR results sorted and verified.

### Changed

- OR-merged search results are now sorted (default id desc) so branches
  interleave properly instead of being appended.

## [0.6.21] - 2026-11-14

Patch release: complex queries in TUI.

### Fixed

- Complex queries (brackets, `|`, `-`) now work in the TUI search tab:
  they fetch up to 500 results and apply no default rating filter (matching
  the CLI behaviour).

## [0.6.20] - 2026-11-14

Patch release: in-TUI settings tab.

### Added

- New "Settings" tab (5) lets you view and edit configuration values
  (download dir, concurrency, templates, rating, page size, columns, API
  creds, quick download dir) and saves to the config file on Enter.

## [0.6.19] - 2026-11-13

Patch release: more results for complex queries.

### Changed

- Complex search queries (brackets, |, -) now fetch up to 500 results
  instead of one page (50), so the results list is larger.

## [0.6.18] - 2026-11-13

Patch release: parenthesized groups in search.

### Changed

- Grouping now uses space-padded parentheses `( ... )` instead of square
  brackets, so Gelbooru tags containing parentheses (e.g.
  `rem_(re:zero)`) are not mistaken for groups. Square brackets still work.

## [0.6.17] - 2026-11-13

Patch release: simplified search operators.

### Changed

- Removed `&` from advertised operators (a space already means AND). Kept
  `|` (OR) and `-` (NOT) and `[ ]` grouping.

## [0.6.16] - 2026-11-13

Patch release: bracketed boolean expressions in search.

### Added

- Search queries support bracketed grouping `[...]` (and `(...)` is treated
  as part of tag names), plus `&` (AND), `|` (OR), and `-` (NOT) in both
  the TUI search tab and the CLI. Expressions are evaluated client-side
  (DNF), e.g. `[aisha_greyrat | norn_greyrat] & mushoku_tensei`.

## [0.6.15] - 2026-11-13

Patch release: AND/OR filtering in search.

### Added

- Search queries support `&` (AND) and `|` (OR) operators in both the TUI
  search tab and the CLI (`search`, `download`, `export`). `&` is a
  separator (AND, Gelbooru's default); `|` unions results from each branch.
- Footer hint updated to mention `&`/`|`.

## [0.6.14] - 2026-11-12

Patch release: wrap search status messages.

### Fixed

- Search status messages (Searching..., Error, No results) now wrap within
  the full table area instead of being truncated by column widths.

## [0.6.13] - 2026-11-12

Patch release: fetch all results despite Gelbooru's deep-pagination cap.

### Fixed

- `search_all` now continues past Gelbooru's ~1000-result pagination cap by
  re-querying with an `id:<min>` filter, so `--limit 0` (unlimited)
  downloads fetch every available post instead of stopping at ~1000.
- Reduced inter-page delay to 200ms.

## [0.6.12] - 2026-11-12

Patch release: handle Gelbooru deep-pagination cap.

### Fixed

- Gelbooru caps paginated searches at ~1000 results ("Too deep! Pull it
  back some."). The client now treats that response as end-of-results
  instead of failing with a JSON parse error, so `--limit 0` (unlimited)
  downloads fetch the maximum available (~1000 posts) and stop cleanly.

## [0.6.11] - 2026-11-12

Patch release: robustness against rate-limited/empty API responses.

### Fixed

- `search_page` now retries the whole request (with backoff) when the
  response body is empty or not valid JSON, instead of failing immediately.
- Increased inter-page politeness delay in paginated searches (50ms -> 500ms)
  to avoid Gelbooru HTTP 429 rate limiting on large downloads.

## [0.6.10] - 2026-11-12

Patch release: configurable search result columns.

### Added

- `[search] columns` config option (list of column names) controls which
  columns appear in the TUI search results and in what order. Valid values:
  `id`, `rating`, `score`, `size`, `character`, `series`, `tags`, `date`.
  Defaults to `["rating", "score", "character", "series", "tags"]`.

## [0.6.9] - 2026-11-12

Patch release: single character/series per search row.

### Changed

- Search results Character and Series columns now show only the first
  matching tag instead of all of them.

## [0.6.8] - 2026-11-12

Patch release: wider columns, no spacing.

### Changed

- Search results table: removed column spacing and widened Rating column so
  full ratings (e.g. "questionable") are visible.

## [0.6.7] - 2026-11-12

Patch release: search results columns reordered.

### Changed

- Search results table now shows columns in order: Rating, Score,
  Character, Series, Tags (removed ID and Size).

## [0.6.6] - 2026-11-12

Patch release: configurable quick download directory.

### Added

- `[downloads] quick_download_directory` config option (and
  `GELBOORU_QUICK_DOWNLOAD_DIR` env var). Defaults to
  `<download_dir>/quick-downloads` when unset.

## [0.6.5] - 2026-11-12

Patch release: sidebar toggle now resizes the image immediately.

### Fixed

- Toggling the sidebar (`s`) in the viewer now clears and re-places the
  image at the new (larger) rect instead of keeping the old size until
  navigating to the next image.

## [0.6.4] - 2026-11-12

Patch release: toggleable sidebar in the image viewer.

### Added

- Press `s` in the viewer to toggle the details/tags sidebar; the image
  area expands to fill the freed space. Footer hint updated.

## [0.6.3] - 2026-11-12

Patch release: exact-match fallback for tags filtered from autocomplete.

### Fixed

- Tags that Gelbooru filters from autocomplete/prefix search (e.g. "loli",
  "gore") now appear in TUI suggestions when the full tag name is typed,
  via an exact-match DAPI lookup.

## [0.6.2] - 2026-11-12

Compare: [`v0.6.1...v0.6.2`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.6.1...v0.6.2)

Patch release: controversial tags now appear in TUI autocomplete.

### Fixed

- TUI tag autocomplete now merges the website's `autocomplete2` results with
  a DAPI prefix search, so tags filtered out of autocomplete (e.g. "loli",
  "gore") still surface, sorted by post count.

## [0.6.1] - 2026-11-11

Compare: [`v0.6.0...v0.6.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.6.0...v0.6.1)

Patch release: autocomplete now uses Gelbooru's `autocomplete2` endpoint so
suggestions are sorted by post count (most first), matching the website.

### Fixed

- TUI tag autocomplete switched from the tag DAPI (id order, capped at 200)
  to the `autocomplete2` endpoint, which returns the top matches sorted by
  post count. Typing "rem" now surfaces "remilia scarlet", "rem (re:zero)",
  etc. instead of missing high-count tags.
- Restored the `tags_by_names` client method (used for artist/character/
  series categorization in the viewer) that was accidentally removed.

## [0.6.0] - 2026-11-11

Compare: [`v0.5.1...v0.6.0`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.5.1...v0.6.0)

Major TUI and CLI feature release: search autocomplete, persisted search
history, export command, mp4 handling, context-aware hints, and a
centralized color palette.

### Added

- TUI search autocomplete: as you type, tag suggestions are fetched from
  Gelbooru and ranked by post count (most first). `↑`/`↓` (or `Ctrl+↑`/
  `Ctrl+↓`, `PageUp`/`PageDown`) navigate, `Tab` accepts, `Enter` searches.
- Search history persists between sessions in
  `search_history.txt` (capped at 100 entries); `↑`/`↓` recall previous
  queries when no suggestions are visible.
- `gelbooru export <tags> <json|csv> <file>` command to save search results.
- `--include` / `--exclude` tag filters for `search`, `download`, and
  `export`.
- Video (mp4/webm/...) previews in the TUI viewer (first frame via kitty).
- CLI help now includes usage examples (`after_help`).

### Changed

- TUI bottom hints are context-aware: search-specific binds only show on
  the Search tab.
- Search history is recorded per executed search (consecutive duplicates
  collapsed).
- Centralized TUI color palette constants for consistent theming.
- Highlighted text (tabs, suggestions, selected row) now uses readable
  contrast (reversed/bold or white-on-selection).

### Fixed

- `Ctrl+Backspace` deletes the previous word instead of inserting "H".
- mp4 posts are filtered out of TUI search results (still downloadable
  via CLI).
- Autocomplete fetches are invalidated on history recall / accept / cancel
  so stale suggestions cannot repopulate the panel.
- Queue status cell is color-coded (completed / downloading / errors).

## [0.5.1] - 2026-11-08

Compare: [`v0.5.0...v0.5.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.5.0...v0.5.1)

Revises the 0.5.0 tarball (rebuilt against the tagged `CHANGELOG.md`, adds
SHA-256 checksums, and standardises the tarball name across releases) and
fixes filename-prefix propagation for `batch`, `watch`, and `preset run`.
The `{character}` fallback is hardened against malformed tags.

### Fixed

- `batch`, `watch`, and `preset run` now propagate `--sort` / `--order` to
  the download engine, so `{sort_prefix}` is emitted there just like
  `download` instead of only ordering the API response.
- `--order` no longer defaults to `"desc"` at the CLI layer. Without
  `--sort`, no `order` parameter is sent to the API; when `--sort` is
  given, descending order still applies by default in sorting and
  `{sort_prefix}` generation.
- `{character}` fallback no longer stops at the first tag containing `_(`
  when that tag has no closing `)`. Malformed tags are skipped and the
  fallback uses a byte-accurate `find(')')` instead of a char-count index,
  so multi-byte tags cannot mis-slice or panic. Tags with an empty name
  (`_(arknights)`) or empty suffix (`tangtang_()`) are also skipped.
- Rebuilt the `v0.5.0` tarball against the tagged sources: the shipped
  `CHANGELOG.md` inside the archive now matches `v0.5.0`, the asset name
  keeps the `gelbooru-downloader-<version>-<target>.tar.gz` form, and a
  SHA-256 asset accompanies it. `v0.4.0` remains without a tarball; see
  below.

## [0.5.0] - 2026-11-08

Compare: [`v0.4.2...v0.5.0`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.4.2...v0.5.0)

Brings sort/order validation and parity across download, batch, watch, and
presets. The download command now properly wires sort/order to the filename
template. Enhanced `{character}` folder template now extracts character names
from tags like `tangtang_(arknights)` when `character:` namespace is not used.

### Added

- `download --sort`, `download --order` now properly apply to filename templates.
  Use `--sort score --order desc` to download higher-scored posts first.
- `batch --sort`, `batch --order`, `batch --rating` apply the same ordering to
  every tag in the file; `watch --sort`, `watch --order`, `watch --rating`,
  `watch --limit` control each poll.
- `preset create` stores `--sort`, `--order`, and `--rating`; `preset run`
  honours them and allows per-run overrides via `preset run --sort` / `--order`.
- `validate_sort_order` check: invalid `--sort` / `--order` values exit with
  a message listing allowed values (`score`, `id`, `width`, `height`, `created`,
  `date`, `created_at`, `rating` and `asc`/`desc`) instead of silently
  sorting by `id`.
- `{character}` folder template now extracts character names from non-namespaced
  tags matching the pattern `name_(series)`, e.g., `tangtang_(arknights)` → `tangtang (arknights)`.

### Changed

- `download` command now wires `sort` and `order` parameters to the download
  engine for proper filename prefix generation.
- `{character}` placeholder prefers `character:` namespace tags over pattern-style
  tags, and falls back to extracting from `name_(series)` patterns.
- Legacy presets without `sort`/`order` deserialize as `None` and behave as
  before.

## [0.4.2] - 2026-11-08

Compare: [`v0.4.1...v0.4.2`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.4.1...v0.4.2)

Restores `--sort` and `--order` flags to the `download` command, allowing users to
control API-side ordering when downloading multiple posts by tags.

### Added

- `download --sort` and `download --order` flags restore control over post ordering.
  Use `--sort score --order desc` to download higher-rated posts first, or other
  values like `id`, `width`, `height`, `created`, `rating` (default sort is `score`
  descending).

## [0.4.1] - 2026-11-07

Compare: [`v0.4.0...v0.4.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.4.0...v0.4.1)

Kept download progress clean and prevented duplicate sample downloads when a
filename template changes.

### Changed

- Routine retry messages, including hotlink 404s that fall back to the sample
  URL, are logged at debug level instead of warning. Use `--verbose` to see
  them.

### Fixed

- A post already recorded in history is skipped even when the filename template
  points at a new name, instead of downloading it again and possibly saving a
  duplicate sample. `--force` still overrides this check.

## [0.4.0] - 2026-11-06

Compare: [`v0.3.1...v0.4.0`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.3.1...v0.4.0)

Filename templates now sort by descending score without any extra flags.

### Added

- `{score_raw}` renders the literal post score.

### Changed

- `{score}` renders a fixed-width inverted score, so ascending filename order
  lists the highest score first. `{score_desc}` remains as an alias.
- Filename templates such as `{score}_{id}` now put the highest-scored posts at
  the top without `--sort` or `--order`.

### Removed

- `download --sort` and `download --order`; use the filename template to
  control ordering. `search --sort` and `search --order` are unchanged.

## [0.3.1] - 2026-11-06

Compare: [`v0.3.0...v0.3.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.3.0...v0.3.1)

Adds a filename placeholder that sorts posts by descending score.

### Added

- `{score_desc}` renders a fixed-width inverted score, so ascending filename
  order lists the highest score first. Combine it with `{score}` when the real
  score should stay visible, for example `{score_desc}_{score}_{id}.{ext}`.

## [0.3.0] - 2026-11-06

Compare: [`v0.2.7...v0.3.0`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.7...v0.3.0)

Downloads can now be organized with filename and folder templates, and
unfinished work is kept in a persistent queue that resumes after a restart.

### Added

- `[downloads]` supports `filename_template` and `folder_template`; placeholders
  include `{id}`, `{md5}`, `{ext}`, `{rating}`, `{artist}`, `{copyright}`,
  `{character}`, `{title}`, `{source}`, `{year}`, `{tag_count}`, and
  `{sort_prefix}`.
- `download` accepts `--filename-template` and `--folder-template`; presets can
  store both templates and `preset create` accepts `--tags`,
  `--filename-template`, and `--folder-template`.
- A SQLite-backed download queue stores pending posts, their destination, and
  templates before transfer. Failed rows keep their error message.
- `gelbooru queue list`, `queue resume`, `queue retry`, `queue clear`, and
  `queue remove` inspect and manage the persistent queue.
- The TUI resumes queued and interrupted downloads when it starts.

### Changed

- The default `{sort_prefix}{id}_{md5}.{ext}` template keeps existing filenames,
  including the empty-hash `_file` fallback.
- Folder template segments are sanitized and `.`/`..` segments are skipped, so
  a template cannot escape the configured download directory.

### Fixed

- Downloads stopped by a closed TUI or an interrupted CLI run no longer lose
  their remaining work.

## [0.2.7] - 2026-11-06

Compare: [`v0.2.6...v0.2.7`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.6...v0.2.7)

Quick downloads now report completion instead of leaving the queued message in
the viewer footer.

### Changed

- When a quick download finishes, the TUI viewer shows
  `Download complete: <file> (<size>) in <dir>`; a skipped duplicate shows
  `Download complete (already present): <path>`.

## [0.2.6] - 2026-11-06

Compare: [`v0.2.5...v0.2.6`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.5...v0.2.6)

Adds a visible cursor to the viewer's tag panel.

### Added

- The TUI viewer highlights the selected tag in bold with a contrasting
  background; `j`/`k`, `PageUp`/`PageDown`, `Home`/`End`, and the mouse wheel
  move the selection and keep it scrolled into view.

### Changed

- The viewer footer describes `j`/`k` as tag selection instead of tag scrolling.

## [0.2.5] - 2026-11-05

Compare: [`v0.2.4...v0.2.5`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.4...v0.2.5)

Fixes the viewer footer so a finished quick download no longer keeps showing
its queued message next to the saved result.

### Fixed

- The TUI viewer clears `Queued download for post #N...` and
  `Post #N is already downloading` once that post finishes.

## [0.2.4] - 2026-11-05

Compare: [`v0.2.3...v0.2.4`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.3...v0.2.4)

A correctness and polish release: search limits now count matching posts, batch
and watch errors stay visible, and downloads no longer corrupt or lose files in
several edge cases.

### Added

- `download`, `batch`, and `preset run` honour the global `--json` flag and
  print structured results.
- `--quiet` suppresses progress bars and the search result total.
- The REPL gains `download <id|tags>` and `presets`; `config` prints TOML.
- Batch searches run concurrently, report failures per tag, and exit non-zero
  when any tag group fails.
- Watch retries failed downloads on later polls instead of skipping them.
- The TUI quits with `Ctrl+C` and shows the result of a finished quick download
  next to the live queue.

### Changed

- `--limit` counts posts that pass the configured filters, and the API page
  size is capped at 100 so paging offsets stay correct.
- CLI `--limit` and `watch --interval` fall back to the configured defaults;
  the TUI cycles only through 25, 50, and 100 results per page.
- TUI page changes restart an active search on page 1.
- Download, history, and queue sizes use consistent binary units.
- The `safe` default rating is sent as `rating:general`; an explicit
  `rating:` tag or `--rating all` disables the default.

### Fixed

- Overlapping batch tags or repeated post ids no longer race on the same
  `.part` file.
- Falling back from a failed full-size download to a sample no longer resumes
  the sample against the wrong partial bytes.
- A hash duplicate no longer deletes the only remaining copy when the old
  history path is missing.
- Manual redirects are capped, and an unexpected `206` response no longer
  duplicates the start of a file.
- TUI tag truncation no longer panics on multibyte UTF-8, and slow search
  responses cannot overwrite newer results.
- History migration is transactional and recovers a stranded
  `downloads_legacy` table.
- History CSV export includes a header, escapes commas/quotes/newlines, and
  honours `--search`.
- `Post::extension()` reads only the URL path, not the hostname or query.
- `WatchConfig::default()` now uses the same 300-second interval as the config
  file default.

## [0.2.3] - 2026-11-04

Compare: [`v0.2.2...v0.2.3`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.2...v0.2.3)

A follow-up to the concurrent queue fix: live jobs stay in the Queue tab, and
each row reports its own speed and ETA.

### Added

- The TUI Queue tab shows per-job transfer speed and ETA, derived from the
  previous poll for that job's record.
- Active downloads refresh their progress record every two seconds, so a long
  transfer is no longer mistaken for an abandoned process and removed from the
  queue after the 10-second stale timeout.
- `ETA` values are formatted as `45s`, `1m 30s` or `2h 2m`.

### Fixed

- Queue tab statistics (`Live`, `Speed`, `Failed`, `Skipped`) update again
  after per-job progress tracking replaced the shared record.
- Finished jobs are dropped from the queue as soon as their progress record
  disappears, without leaving stale speed or ETA values behind.

## [0.2.2] - 2026-11-03

Compare: [`v0.2.1...v0.2.2`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.1...v0.2.2)

Concurrent CLI downloads with the same tag but different rating filters or output
directories now appear as separate rows in the TUI Queue tab instead of merging.

### Added

- Per-job progress tracking: each download writes its own JSON record to
  `data_dir()/progress/` instead of sharing a single `download_progress.json`,
  preventing concurrent processes from overwriting each other.
- `ProgressSnapshot::base_label()` now includes the rating filter, so identical
  search queries with different rating sets remain distinct.
- `ProgressSnapshot::output_name()` extracts the final path component for
  disambiguation when labels collide.

### Fixed

- TUI Queue tab now renders each concurrent job as a separate row, identified
  by tag, rating filter, and output directory.

## [0.2.1] - 2026-11-03

Compare: [`v0.2.0...v0.2.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.2.0...v0.2.1)

A follow-up fix for the TUI download queue: several posts can be queued at
once, the configured concurrency is enforced across all of them, and progress
stays visible while the viewer is idle.

### Fixed

- The TUI viewer now shares one download engine across queued posts, so
  concurrent downloads respect `downloads.concurrency` instead of each
  starting an independent engine and client.
- Download progress refreshes while the viewer is idle, so multiple active
  downloads remain visible without pressing a key.
- Posts stay marked as queued until a concurrency slot is available; only
  active transfers show as downloading.
- Pressing `d` on a post that is already queued or downloading no longer
  starts a duplicate download.
- Queue errors now always resolve to a terminal `failed` or `cancelled` state.

## [0.2.0] - 2026-11-03

Compare: [`v0.1.2...v0.2.0`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.1.2...v0.2.0)

A performance and responsiveness release. CLI downloads now report real byte
progress, the TUI viewer keeps working while downloads run in the background,
and previews load faster through connection reuse and neighbor prefetching.

### Added

- Byte-based progress bars for `gelbooru download <id>`,
  `gelbooru download <tags>` and `gelbooru preset run`, showing percentage,
  transferred/total bytes, transfer speed and completed-file count. When the
  API reports no sizes the bar falls back to file counts.
- TUI download queue: `d` queues a download and returns control to the viewer
  immediately. The status bar shows progress for up to three active posts and
  summarises any extra entries as `(+N more)`.
- GIF previews in kitty terminals, which were previously blocked with a
  "preview disabled" message.
- Background prefetching of the previous and next previews, bounded to three
  concurrent downloads and six tracked tasks. Navigating to a prefetched post
  displays it from the cache instead of waiting on the network.
- Sample/full-resolution reporting in the viewer, including a hint that `d`
  fetches the full image when a sample is shown.
- Tests for byte-based progress, preview cache validation, unique temporary
  paths, shared client reuse, prefetch reuse and atomic preview writes.

### Changed

- Preview downloads reuse one pooled HTTP client with keep-alive and four idle
  connections per host instead of creating a client per image.
- Preview cache writes use unique `<file>.<pid>.<seq>.part` temporary files
  followed by an atomic rename, so background and on-demand fetches cannot
  collide or expose partially written images.
- Default download concurrency raised from 8 to 16.
- Download HTTP pool tuned to the configured concurrency, with a 30-second idle
  timeout and 10-second TCP keepalive. The request timeout dropped from 300 to
  120 seconds.
- Retry backoff is now a capped 100 ms → 1 s → 10 s sequence instead of
  2 s → 4 s → 8 s, making transient failures recover faster.
- Resuming a partial download hashes the existing `.part` file in 8 KiB chunks
  instead of reading the entire file into memory.
- History records the URL that actually produced the file, including sample
  fallbacks.
- Viewer previews use the full image up to 1667 px and the sample above that,
  keeping large images fast to open.

### Fixed

- The TUI viewer no longer freezes while a quick download runs; navigation,
  tag scrolling and previews stay responsive.
- HTTP 404 and 500/503 download errors now include a plain-language explanation
  and a suggested next step instead of a bare status code.
- Completed, skipped, duplicate and failed downloads all update their queue
  entry, keeping the status bar accurate.
- Cancelled and failed downloads remove their `.part` files.

## [0.1.2] - 2026-11-03

Compare: [`v0.1.1...v0.1.2`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.1.1...v0.1.2)

### Added

- Unlimited backward and forward pagination in the full-screen viewer: moving
  past either end of the current page fetches the adjacent API page, so browsing
  is no longer limited to the search results already loaded.

### Fixed

- Search-list scrolling stays within the final result on a page.

## [0.1.1] - 2026-11-02

Compare: [`v0.1.0...v0.1.1`](https://github.com/joshuapieroway/gelbooru-downloader-rs/compare/v0.1.0...v0.1.1)

### Fixed

- Clamped search-list scrolling to the last result on the current page.

### Documentation

- Documented the simple one-branch maintenance and release workflow.

## [0.1.0] - 2026-11-02

Initial release.

### Added

- Async Gelbooru API client with search, pagination and post lookup.
- Concurrent downloader with resume support, atomic `.part` writes, file
  validation, blake3 hashing and duplicate detection.
- SQLite-backed download history and reusable presets.
- Watch mode, batch downloads, an interactive REPL and client-side filters.
- Full-screen ratatui TUI with a searchable post list and image viewer.
- TOML configuration with environment and CLI overrides using XDG directories.
