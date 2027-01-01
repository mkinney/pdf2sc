# Measured before the wave of refactoring (December 2026)

Part 1 of [#328](https://github.com/mkinney/pdf2sc/issues/328): what the tests cover, whether they notice a fault, where the time of the tests goes, and where the time of one file goes. Nothing of the reader or the builder was changed. The lists are in [measured-2026-12-lists.md](measured-2026-12-lists.md), the scripts in `tools/measure/`, and [the last section](#how-to-run-each-again) says how to run each again.

**Measured:** `main` at `cd47cfaf`, on one Linux computer (x86-64, 16 processors, 61 GiB), Rust 1.99.1 as in `ci.yml`, SolidCraft's command line 0.77.0 (0.76.0, the one of the CI, where it is said). Each time was taken three times, and the middle one is given. **The computer was not alone:** other builds and other runs of SolidCraft, none of this work, ran all the time. The load was 2 to 15 while the times below were taken; what was taken at a higher load was taken again. Where "seconds of processor" are given, they hardly depend on that.

## In short

- **Coverage is high, and says little.** The Rust tests alone run 94.5 % of the lines and 85.6 % of the branches. The charts add half a point, the made-up sheets a tenth, the real drawings another 0.4.
- **The Rust tests miss a third of the faults.** Of 158 faults put in on purpose, 58 turned no test red. The weakest are the slices 3, 6 and 7 (two of three missed), the best is slice 5 (none missed). On 71 made-up sheets none of the 58 was seen to give a wrong part, but two of them drop "check this" marks in silence.
- **A pull request waits 17 minutes** (middle of ten runs, longest 28). The way is always `pack`, then `plugin`. Up to 11 of those minutes were waiting for a free runner.
- **SolidCraft's command line compiles the importer again at each start.** With the compiled importer kept (`solidcraft-cli plugin precompile`), one drawing opens in 0.8 s instead of 1.9 s (real drawings, middle), and the slowest in 7 s instead of 19 s. The limit is 30 s.
- **Most of the time of one file is the picture of the sheet**, not the reading: painting it and packing it as PNG. On the slow real drawings it is slice 5 (views): two functions that go over all lines for each line.
- **Fuel and the memory of the importer could not be measured:** SolidCraft does not tell them, and a limit of 1 MiB, 1000 units of fuel or 50 ms in the manifest did not stop an import. See [what could not be measured](#what-could-not-be-measured).

## What has changed since

This page is about `cd47cfaf`, and nothing was measured again. Up to `a70badb6`, `main` has taken up some of it:

- **The wait for the CI** ([table](#what-would-shorten-the-wait)): 1, 2 and 5 are done ([#333](https://github.com/mkinney/pdf2sc/pull/333), which has its own times before and after), and 3 came with [#275](https://github.com/mkinney/pdf2sc/pull/275). So "today" in part C is the CI before them. The check of the page (`pages.yml`), which was not measured here, is faster by [#334](https://github.com/mkinney/pdf2sc/pull/334).
- **The picture as PNG** ([place 2](#d-the-time-of-one-file-from-opening-to-the-part)): a sheet without colour is packed with a palette ([#336](https://github.com/mkinney/pdf2sc/pull/336), [its numbers](picture-packing.md)).
- **The uses of a later slice** are counted in CI ([#343](https://github.com/mkinney/pdf2sc/pull/343)). `pattern.rs` and `num.rs` belong to the shared road since then, and 23 files that stood in no slice have one, so the rows by slice would be cut a little differently today.
- **New code is not in the numbers:** above all the reading of pictures (`reader/src/scan`). The crate `sheet/`, which the reader uses now, is not counted by `cover_report.py`.

## A. What the tests cover

Lines and branches that ran, in four stages that add up. "Lines" are lines with code, without tests: 41,738 in 359 files. Branches are counted by `-Z coverage-options=branch`, which the stable toolchain takes only with `RUSTC_BOOTSTRAP=1`.

1. **tests:** `cargo test`, both workspaces, as the jobs `rust` and `pack` run it.
2. **+ charts:** what the jobs `charts` and `compare` run through the native programs `read`, `sizes` and the probes. The signs (`tests/signs`) and the comparisons with the page need Node 22, which this computer does not have; the same drawings went to `read` and `sizes` directly, and the signs are missing.
3. **+ sheets:** the made-up sheets of a pull request (28 of `tests/sheets`, 19 whole parts, 24 of the hunt). CI opens them in SolidCraft, where nothing can be counted. Here they went through the importer as a native program (`tools/measure/open`), with SolidCraft's command line building each part.
4. **+ real:** 72 private drawings the same way. Only counts are given.

| Slice | Files | Lines | 1 tests: lines % | branches % | 2 + charts: lines % | branches % | 3 + sheets: lines % | branches % | 4 + real: lines % | branches % |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 Page | 15 | 1729 | 95.1 | 90.6 | 95.1 | 90.8 | 95.1 | 90.8 | 96.9 | 92.5 |
| 2 Letters | 16 | 1793 | 95.5 | 80.0 | 98.3 | 86.6 | 98.3 | 86.8 | 98.4 | 87.0 |
| 3 Texts | 23 | 3002 | 96.3 | 82.5 | 97.4 | 86.2 | 97.4 | 86.3 | 97.5 | 87.0 |
| 4 Statements | 32 | 3405 | 95.7 | 83.1 | 96.2 | 86.2 | 96.2 | 86.2 | 96.7 | 87.9 |
| 5 Views | 33 | 3911 | 98.4 | 90.8 | 98.4 | 90.8 | 98.4 | 91.4 | 99.1 | 93.8 |
| 6 Places | 11 | 1558 | 94.0 | 76.8 | 95.4 | 82.6 | 95.7 | 83.4 | 96.5 | 87.2 |
| 7 Ties | 11 | 1649 | 97.8 | 90.2 | 99.2 | 92.5 | 99.2 | 92.5 | 99.2 | 92.7 |
| 8 Settle | 14 | 1320 | 98.9 | 90.9 | 98.9 | 91.2 | 98.9 | 91.2 | 98.9 | 91.9 |
| 9 Outline | 13 | 2364 | 94.3 | 88.7 | 94.3 | 88.7 | 94.3 | 88.7 | 94.3 | 89.5 |
| 10 Features | 42 | 5229 | 97.7 | 88.3 | 97.7 | 88.3 | 97.8 | 88.4 | 97.8 | 89.0 |
| 10b Depth | 9 | 1105 | 98.1 | 91.4 | 98.1 | 91.4 | 98.1 | 91.4 | 98.2 | 91.9 |
| 11 Check | 20 | 2391 | 93.8 | 88.3 | 93.8 | 88.3 | 94.8 | 88.6 | 96.0 | 90.1 |
| 12 Report | 22 | 2014 | 94.3 | 91.3 | 94.3 | 91.3 | 94.6 | 92.1 | 95.4 | 92.8 |
| the road | 19 | 2337 | 94.6 | 83.3 | 94.9 | 84.2 | 95.6 | 84.2 | 95.8 | 84.9 |
| in no slice | 79 | 7931 | 87.5 | 79.8 | 88.0 | 80.9 | 88.0 | 80.9 | 88.0 | 81.3 |
| **all** | 359 | 41738 | **94.5** | **85.6** | 95.0 | 87.3 | 95.1 | 87.4 | 95.5 | 88.5 |

"In no slice" is what `slices/today.tsv` does not name: the plugin's window and file (`plugin/src/*.rs`), `plugin/save`, `plugin/page`, `reader/page` and seven files of `reader/src`. Files by file: `python3 tools/measure/cover_report.py --json`.

**What no test reaches** (stages 1 to 3), in the slices and the road: 1,086 lines of 33,807. A machine sorted them; the first three kinds were then looked at by hand, the last one was not.

| Kind | Lines | What it is |
|---|---|---|
| Dead: a function whose name stands nowhere else | 0 | none in the slices (14 lines in `plugin/save`) |
| A whole function that never ran | 254 | Two kinds. **Only SolidCraft runs it** (about 60 lines): `look_ask::questions` and `Made::take`, `filled` in `steps.rs` are called by `assemble.rs`, which only the WebAssembly build has; the job `plugin` runs them, and nothing counts there. **A rule without a test** (the rest): the function is called from a line that no test reaches, such as `places_along` (`windows.rs`), `two_rounds` (`corners.rs`), `others`, `mark` and `stands` (`limits.rs`), `chained` (`levels.rs`), `Path::changes` (`path.rs`) |
| A guard: a piece that gives up (`return`, `None`, `Err`, `continue`) | 184 | mostly the way out for a broken file or an odd shape; a few are the last line of a rule |
| A rule: every other piece | 648 | a branch of a rule that no test drawing takes. The longest: `notes.rs:185` (23 lines), `upright.rs:171` (15), `meet.rs:146` (15), `limits.rs:194` (13), `shapes.rs:194` (12), `strip.rs:205` (12) and the questions for 40 kinds of doubt in `ask.rs` |

**The real drawings reach 142 lines that no test reaches,** in 12 of the 14 rows above. Those are rules that real sheets use and no test holds: the largest are in slice 1 (a turned page, `upright.rs:171`, 15 lines; ASCII-85, `unpack.rs:99`), slice 11 (`meet.rs:146`, `surfaces.rs:220`, 25 lines together), slice 4 (`limits.rs:115`, 11 lines) and slice 6 (`leaders.rs:105`, 8 lines). Each wants a made-up sheet of its kind. The lists: [what no test reaches](measured-2026-12-lists.md#what-no-test-reaches), [what only real drawings reach](measured-2026-12-lists.md#what-only-the-real-drawings-reach).

## B. Do the tests notice a fault?

**168 faults, twelve in each slice and in the road,** drawn by chance with a fixed seed from the 28,970 that `cargo-mutants` 27.1.0 names there (at most two in one function, four in one file). Each was put in alone, and the Rust tests that can see it were run: those of the reader, the plugin and the importer.

| Slice | Tried | Do not build | A test is red | Nobody notices | Noticed, of those that build |
|---|---|---|---|---|---|
| 1 Page | 12 | 0 | 7 | 5 | 58 % |
| 2 Letters | 12 | 1 | 6 | 5 | 55 % |
| 3 Texts | 12 | 0 | 4 | 8 | 33 % |
| 4 Statements | 12 | 1 | 7 | 4 | 64 % |
| 5 Views | 12 | 0 | 12 | 0 | 100 % |
| 6 Places | 12 | 0 | 4 | 8 | 33 % |
| 7 Ties | 12 | 0 | 4 | 8 | 33 % |
| 8 Settle | 12 | 2 | 7 | 3 | 70 % |
| 9 Outline | 12 | 0 | 10 | 2 | 83 % |
| 10 Features | 12 | 1 | 7 | 4 | 64 % |
| 10b Depth | 12 | 3 | 6 | 3 | 67 % |
| 11 Check | 12 | 0 | 7 | 5 | 58 % |
| 12 Report | 12 | 1 | 10 | 1 | 91 % |
| the road | 12 | 1 | 9 | 2 | 82 % |
| **all** | 168 | 10 | 100 | 58 | 63 % |

- **58 of 158 faults turn no Rust test red (37 %),** in code of which the same tests run 96 % of the lines. That is what coverage does not say.
- **The holes are in the reader's middle:** texts (3), places (6) and ties (7) notice a third of the faults. Views (5) noticed all twelve, the report (12) ten of eleven. Twelve faults are few: a slice can easily be 25 points better or worse than its row, so only the large differences count.
- **Ten of the 58 only move an edge** (`<` against `<=`), and most of those are no real fault. Without the edges, 48 of 147 are unnoticed (33 %).
- **The made-up sheets help little.** Each of the 58 was then shown to 71 made-up sheets (28, 19 and 24, as in A), through the importer as a native program. 54 change nothing at all, not one letter of a design or a report.
- **No wrong part was seen on these sheets.** The designs of the other four were compared one by one. Two (both `shapes.rs:173`) change only sketches, and one of them the report of one part. The two others, `assign.rs:62` and `pairs.rs:277`, build the same right part, but **sizes lose their "check this"** on three sheets with a part, and nobody is told. That breaks the rule that a doubt is never dropped, and no Rust test holds it.
- **The most dangerous of the 54 that change nothing on these sheets,** by reading the code: `one_plate.rs:22` (an inch size divided by 25.4 instead of multiplied), `floors.rs:99` and `walls.rs:99` (the depth of a hole from a section), `bites.rs:196` and `places.rs:360` (the place of a cut and of a gap), and the checks that should catch such a thing: `lost.rs` (three of three faults unnoticed), `sane.rs:94`, `over.rs:42`. That one of them gives a wrong part without a mark on some drawing is not shown.

**What this does not say.** The jobs `charts`, `compare`, `plugin` and `open` were not run against the faults, so the CI as a whole may notice more, above all in slices 2 to 4. `main` has since got many more tests of signs and texts (#311), so those slices may be better today; that was not measured. The whole list, the dangerous ones first: [the faults that no Rust test noticed](measured-2026-12-lists.md#the-faults-that-no-rust-test-noticed).

## C. The time of the tests

### In the CI

The last ten runs of `ci.yml` that ran all jobs (2026-12-29 and 30, four of a push to `main`, six of a pull request), from GitHub's API. Minutes, the middle of the ten. Two of the ten have the job `charts`, which is new.

| Job | Work | Longest | Done after the push | Its longest steps |
|---|---|---|---|---|
| `plugin` | 10.3 | 13.2 | 17.2 | 42 parts through the page and the plugin 3.0; the whole way of a part 1.7; saved files 1.3; Build the part 0.9; bars 0.8 |
| `open` | 8.4 | 10.8 | 9.6 | `test_import.py` 6.2; `package.sh` 1.3 |
| `rust` | 7.9 | 8.6 | 8.7 | `cargo test` 6.2 (1.8 of it the build, 2.7 the tests inside the importer, 0.6 `tests/open.rs`); clippy 1.4 |
| `charts` | 3.9 | 4.1 | 10.5 | signs 1.3; build of `read` and `sizes` 1.1; units 0.7; cases 0.6 |
| `pack` | 3.1 | 3.9 | 4.1 | rules and reader for the page 1.0; `cargo test` 0.7; `package.sh` 0.5; clippy 0.4 |
| `compare` | 3.0 | 3.7 | 3.6 | page, `read`, `sizes` and the first comparison 2.3 |
| Windows, macOS | 1.1, 0.9 | 1.2 | 5.5 | |
| `rules`, `send` | 0.7, 0.6 | 1.9 | 1.0 | |

- **From push to green: 17.4 minutes** in the middle, 11.8 the shortest, 28.0 the longest. All jobs of one run together are 37 minutes of runner.
- **The longest way is the same in all ten runs:** `changes`, `pack` (done after 4.1), `plugin` (starts at 4.5, done at 17.2), `tested`. All other jobs are done after 10.2 minutes in the middle of the ten.
- **Waiting for a runner:** in four of the ten runs `pack` started 2 to 11 minutes after the push, because other runs held the runners. In the two runs with `charts` that job waited 4 minutes.

### Here

| | Build, cold | The same with the dependencies built before | Tests, one program after the other | Programs, tests |
|---|---|---|---|---|
| Workspace above (reader, importer) | 54 s, 419 s of processor | 40 s | 161 s, 663 s of processor | 48, 543 |
| `plugin/` | 23 s | 25 s | 13 s | 83, 713 |

This table is the exception to "three times". The workspace above was measured twice, with the build 49 and 54 s and the tests 129 and 161 s; the second is given, because only it has the seconds of processor. The list of the slowest tests is of the first. `plugin/` and the builds with the dependencies there were measured once.

- **Build against run:** above, the tests take three times as long as the build; in `plugin/` the build is longer than the tests.
- **The 30 slowest tests** take 375 of the 560 seconds that all tests above take when they are added up. 26 of them are in the importer: `sane::` (four tests, 114 s), `said_tests::` (ten, 110 s), `unit_tests::`, `tests::`, `several_tests::`, `work_tests::` and four more. The others are `tests/open.rs` (20 s), `own_letters` (10 s), `sizes` (9 s) and `frame_signs` in the reader (9 s). [The list](measured-2026-12-lists.md#the-30-slowest-tests).
- **Why they are slow:** each of them opens PDFs, and the crates that read and paint a PDF (hayro, png, deflate) are built without optimization for the tests. With them at `opt-level = 1` the same tests take 188 s of processor instead of 663 (see below).
- **Built or run in more than one job:** nothing is kept between jobs but the packed plugin, so each job compiles what it needs from nothing. The reader is compiled in `rust` (clippy, tests), `compare` and `charts` (release, for `read` and `sizes`: the same build twice, 1.1 minutes each), `open`, `pack`, `compare` and `charts` (as WebAssembly). The page is built three times: `pack` builds its reader and rules, `compare` and `charts` build both again (`plugin` takes those of `pack`). `pdf2sc-plugin` is compiled in `pack`, `rust`, `open` and `charts`. Clippy for WebAssembly runs in `rust` and `pack`, on different packages. No test runs twice.
- **The WebAssembly steps here** (middle of three, cold): the importer's package 45 s, the plugin's package 40 s, the rules for the page 21 s, its reader 30 s, the page with both built again 49 s, the page with both given 0.8 s. In the CI: `package.sh` 1.3 minutes in `open` and 0.5 in `pack`, rules and reader 1.0 in `pack`, and the page is inside the first step of `compare` (2.3) and the signs of `charts` (1.3).

### What would shorten the wait

No test is dropped by any of these. "Measured" was measured here; minutes of the CI are reckoned from it, because a runner has 4 processors and this computer 16.

| What | Measured here | For the CI, reckoned | Shortens the wait? |
|---|---|---|---|
| **1. Compile the plugin once in a job:** `solidcraft-cli plugin precompile` after the tools are installed, in `plugin`, `open` and the two other systems. Today each start of the command line compiles it again, and each test step starts it many times | `test_import.py`: 338 s to 160 s, and 1870 to 515 s of processor (two pairs, CI's 0.76.0). One pair each: `builds.py` 143 to 51 s of processor, `clicks.py` 38 to 10, `test_styles.py --small` 92 to 26 | `open` 8.4 to about 5 minutes. `plugin` 10.3 to about 6 or 7: its steps in SolidCraft are about 8 of the 10 minutes, and they lose a half to two thirds | **Yes: about 4 minutes**, `plugin` is the way |
| **2. Part `plugin` into two jobs** after `pack`, the round trips with the page in one and the rest in the other | not measured | The longer half is done about 4 minutes earlier. Costs half a minute of runner for the second start | **Yes: about 4 minutes** more after 1; then `open` and `rust` are the way, at about 9 minutes |
| **3. Build what we use with `opt-level = 1` for the tests** (`[profile.test.package."*"]` above; hayro, png and deflate are what is slow) | the tests 663 to 188 s of processor (161 to 43 s), the build 419 to 791 s of processor (54 to 96 s). The reader alone at `opt-level = 1` gains nothing in sum: the tests 663 to 570, the build 419 to 519 | `rust`: tests 4.4 to about 1.3 minutes, build 1.8 to about 3.3: 7.9 to about 6.3 | Only after 1 and 2: 1.6 minutes |
| **4. `compare` and `charts` take `read`, `sizes` and the page from one build**, as `plugin` takes the page's parts from `pack` | the page with its parts given: 0.8 s instead of 49 s; `read` and `sizes` are built twice | about 2 minutes of runner less in a run | No |
| **5. Fewer runs side by side:** stop the run of a pull request when a newer push to it comes (`concurrency`, `cancel-in-progress`); `ci.yml` has none | not measured | In four of ten runs the first job waited 2 to 11 minutes for a runner | Yes, by what the queue is: not reckoned |
| 6. Keep the build folder between runs | the build above 54 s to 40 s with the dependencies there, in `plugin/` nothing: our own crates are the build | under half a minute in `rust` | No. Not worth it |

**Together, 1 to 3:** from 17 minutes to about 9, reckoned. 1 is one line in four jobs and was measured.

## D. The time of one file, from opening to the part

**Natively** is the importer as a program of this computer (`tools/measure/open`, built as the package is: `opt-level = "s"`, `lto`), without the time that SolidCraft needs to build the part. **In SolidCraft** is the packaged importer, opened as CI opens a drawing (`file.import`, a new start of the command line for each file): the whole time of the program, with the part built. Made-up: 185 sheets (28 of `tests/sheets`, 19 whole parts, all 138 of the hunt). Real: 72 private drawings.

| Drawings | How | Part, sheet alone, refused | Seconds: middle | Slowest tenth | Slowest | Most memory, MiB: middle | Slowest tenth | Most |
|---|---|---|---|---|---|---|---|---|
| made-up | natively | 101, 80, 4 | 0.04 | 0.11 | 0.17 | 21 | 41 | 43 |
| made-up | in SolidCraft, compiled at each start | 101, 80, 4 | 0.67 | 1.23 | 1.90 | 366 | 386 | 396 |
| made-up | in SolidCraft, compiled once | 101, 80, 4 | 0.27 | 0.54 | 0.90 | 171 | 190 | 199 |
| real | natively | 10, 54, 8 | 0.17 | 0.54 | 1.41 | 55 | 99 | 313 |
| real | in SolidCraft, compiled at each start | 10, 54, 8 | 1.87 | 7.18 | 18.76 | 333 | 402 | 675 |
| real | in SolidCraft, compiled once | 10, 54, 8 | 0.79 | 3.41 | 7.13 | 127 | 206 | 484 |

- **Against the limits.** 30 s: the slowest real drawing takes 18.8 s when the importer is compiled at that start, as in the CI, and 7.1 s when it was compiled before. No drawing was stopped. 128 MiB: not measured. The memory in the table is that of the whole program: natively our code with the picture, in SolidCraft all of SolidCraft. One real drawing with a large picture needs 313 MiB natively and opens in SolidCraft all the same, so the native number is no measure for the limit.
- **"Compiled at each start"** is what SolidCraft's command line does when its compile cache is empty: it compiles the importer quickly at each start, and the code is slower. `solidcraft-cli plugin precompile` compiles it once with the optimizing compiler. In SolidCraft the importer then runs 5 times as long as natively (middle; 3 to 10 times), without it 13 times. What the window of SolidCraft does was not measured.
- **The same answers.** The native program and SolidCraft gave a part, the sheet alone or a refusal for the same drawings, in all 257 files.

**By slice**, natively, from a profile of 997 samples a second (three passes over each set). A sample belongs to the innermost function of ours, so the time that a function spends in a library is its own.

| Slice | Made-up, % | Real, % | Real, the 8 slowest without a large picture, % |
|---|---|---|---|
| 1 Page (with painting the picture) | 24.0 | 24.1 | 7.1 |
| 2 to 4 Letters, texts, statements | 5.2 | 4.4 | 1.9 |
| 5 Views | 5.8 | 38.6 | 69.0 |
| 6 to 10b | 0.6 | 0.6 | 0.2 |
| 11 Check | 24.6 | 3.4 | 0.0 |
| 12 Report, design (with packing the picture) | 36.4 | 21.3 | 12.2 |
| the road | 3.0 | 6.3 | 7.1 |

**Which function.** Made-up sheets: `mark::stacked` 47 % with what it calls (the picture of the sheet and the line above it, packed as PNG; 31 % of all time is the deflate of `miniz_oxide`), `Painted::rows` 13 %, `Drawing::paint_turned` 10 %, and the volume of the part by crossings (`Solid::volume` 22 %: `each_crossing`, `Shape::along`, `joined`). Real drawings: `mark::stacked` 18 %, `paint_turned` 16 %, then slice 5: `pictures::front_corner` 17 %, `in_pieces::whole_sides` 10 %, `page::dist` 4 %, and `design::design` with `sketch` 7 %.

**How it grows.** With the number of lines, arcs and texts on a page the whole time hardly grows: twice as many things, 1.2 times the time (real drawings, 8 to 36,274 lines on a page). A page with 36,000 lines takes 0.55 s, and pages with 1,400 to 2,700 lines take up to 0.83 s. No slice grows faster than the page: the steepest are the check (twice the lines, 1.5 times the time) and the road (1.4 times). What makes a drawing slow is one view with many short pieces. Two loops there go over all lines for each line: `front_corner` asks for each end of each line whether it lies on the rim, and which lines meet there; `whole_sides` looks through all lines for each step along a side. The slowest real drawing without a large picture has 1,775 lines and takes 0.83 s, and slice 5 is most of that. A drawing with a large picture is slow for another reason: painting took 1.39 s of 1.41 s.

**The five best places to make it faster**

1. **Keep the compiled importer** (SolidCraft's side, not our code): 2.4 times faster for each drawing, and the slowest real one goes from 19 s to 7 s. In the CI it is one line, `solidcraft-cli plugin precompile`.
2. **The picture as PNG** (`mark.rs`, `stacked`, with `Painted::rows`): 47 % of the time of a made-up sheet, 18 % of a real one. A drawing is black on white, and it is packed as three bytes of colour for each pixel, a new `Vec` for each row. Grey or a palette is a third of the bytes to pack.
3. **`pictures::front_corner` and `in_pieces::whole_sides`** (slice 5): together 20 % of the time of all real drawings, 50 % of the slow ones (the first partly calls the second, so their shares above do not add up). Both ask "which lines are near this place" by going through all lines; the cells of `meets.rs` and `Near` of the reader answer that without it.
4. **Painting the sheet** (`Drawing::paint_turned`, hayro): 16 % on real drawings, and all of the time when the sheet holds a large picture. It is painted at 2 pixels for a point whatever the size of the sheet.
5. **The volume of the part** (`solid.rs`: `each_crossing`, `Shape::along`, `joined`): 22 % on made-up sheets that give a part, 3 % on real drawings, of which few give one.

## E. What follows for the wave

The ten to take first. "Unnoticed" is of the faults tried in that file: one to four, so "0 of 1" says little. "Time" is the file's own share of the time natively, the mean of made-up and real drawings. "Changes" are commits in the two weeks before.

| | File, function | Slice | Lines: file, function | Reached by the tests, % | Unnoticed | Time, % | Changes | What to do |
|---|---|---|---|---|---|---|---|---|
| 1 | `plan.rs` `made`; `mod.rs` | road | 384, 179; 361, 23 | 99; 100 | none tried; 0 of 2 | 0; 0 | 67; 73 | Part them first: most conflicts come from here, and the tests reach nearly all of it |
| 2 | `join.rs` `candidates`; `assign.rs` `assign` | 7 | 366, 109; 231, 98 | 98; 97 | 3 of 4; 1 of 1 | 0; 0 | 2; 3 | Tests first, above all of the marks. Then part |
| 3 | `lost.rs` `stops` | 11 | 208, 35 | 99 | 3 of 3 | 0 | 3 | Only tests: it is one of the last checks before a wrong part |
| 4 | `limits.rs` `look` | 4 | 304, 64 | 70 | 1 of 3 | 0 | 2 | Tests first: 65 lines that no Rust test reaches, and real drawings use some that no made-up sheet does |
| 5 | `turned.rs` `turned` | 9 | 398, 240 | 93 | 0 of 2 | 0 | 22 | The longest function. Tests for 22 lines, then part |
| 6 | `mark.rs` `stacked`; `picture.rs` `paint_turned` | 12; 1 | 68; 123, 34 | 97; 92 | none tried; 0 of 2 | 25; 21 | 4; 5 | Faster, not shorter: grey instead of colour |
| 7 | `pictures.rs` `front_corner`; `in_pieces.rs` `whole_sides` | 5 | 168, 35; 66, 36 | 97; 98 | none tried | 4; 5 | 6; 1 | Faster: look only at the lines near a place. With what they call, 20 % on real drawings |
| 8 | `prism.rs` `prism` | 9 | 396, 145 | 98 | 0 of 1 | 0 | 41 | Part: long, and changed often |
| 9 | `beside.rs` `beside` (reader) | 7 | 364, 130 | 93 | 1 of 1 | 0 | 5 | Tests for 17 lines and for REF, then part |
| 10 | `lib.rs` `open`; `sizes.rs` `read_in` (importer) | road | 334, 109; 378, 128 | 95; 94 | 0 of 1; none tried | 1; 0 | 45; 27 | Part: long, and changed often |

The order is a judgement from these numbers. `wave.py` gives a sum of ranks, which is a second opinion and puts other files first. Three things follow:

- **Slices 3, 6 and 7: tests before the wave.** "The same output before and after" protects only what a drawing reaches, and 54 of the 58 unnoticed faults changed no letter on 71 sheets. That rule alone does not make a refactoring safe there.
- **The marks need a test of their own:** which sizes of a made-up sheet say "check this", so that no change can lose one.
- **The two for speed (6 and 7) are small and stand apart,** and can go in before the wave.

`main` has moved since `cd47cfaf`. `read_page` (182 lines, 25 changes) would have been in this table and is already parted (#324). Of the files above, `plan.rs`, `mod.rs`, `join.rs`, `mark.rs`, `picture.rs`, `prism.rs`, `beside.rs`, `lib.rs` and `sizes.rs` have changed up to `a70badb6`. All 26 functions of more than 100 lines: [the list](measured-2026-12-lists.md#functions-of-more-than-100-lines).

## What could not be measured

- **Fuel.** SolidCraft's command line (0.77.0) tells no fuel, with `--timings` and `--profile` neither, and `--profile-out` wrote no file for an import. Lowering the ceiling (`--plugin-limits`) refuses the importer before it runs, because its manifest asks for more.
- **The memory of the importer inside SolidCraft, and whether the limits hold.** A copy of the package with `fuel: 1000`, `memory_mib: 1` or `deadline_ms: 50` in its `plugin.json` was installed and opened a drawing as before, in 1.1 s, with a part. So either these limits do not hold for an importer in the command line, or they have a floor that is not written down. **This needs the owner or SolidCraft:** the project counts on 30 s and 128 MiB.
- **The window of SolidCraft.** All times are of the command line. No desktop program was started.
- **Coverage inside SolidCraft.** What only the WebAssembly build has (`component.rs`, `assemble.rs` and what only they call) is counted as not reached, though the jobs `plugin` and `open` run it.
- **The signs and the page's comparisons** in the coverage: they need Node 22.
- **More real drawings.** The 72 are one of two private sets; the other one held no drawing on this computer. One folder was left out on purpose and not opened.
- **A quiet computer.** See the top. The minutes of the CI are GitHub's and do not depend on it.

## How to run each again

Each script says at its top what it needs. `solidcraft-cli` and `wasm-tools` are on the PATH, the Rust toolchain is 1.99.1 with the component `llvm-tools` and the target `wasm32-unknown-unknown`.

| What | How |
|---|---|
| A, coverage | `rm -rf target plugin/target`, then `BRANCHES=1 sh tools/measure/cover.sh tests`, `... natives [page]`, `... files sheets <folders>`, `... files real <folders>`, `... report <name> <stages>` for each sum of stages, and `python3 tools/measure/cover_report.py --unreached a.md --of sheets --new b.md --least 3 tests=target/cover/tests.lcov ...`. The sheets: `python3 -I tools/measure/sheets.py <folder>` and the folder that `tests/hunt/run.py` leaves |
| B, faults | `cargo install --locked cargo-mutants@27.1.0`, then `python3 tools/measure/mutants.py choose chosen.json`, `... run chosen.json results.jsonl <work folder> --first 12 --workers 2` (about two hours and 12 GB with 5 processors), `... table chosen.json results.jsonl --first 12`; for the unnoticed ones `python3 tools/measure/mutants_sheets.py chosen.json results.jsonl sheets.jsonl <work folder> <folders with PDFs>` |
| C, the CI | `python3 tools/measure/ci_times.py --runs 10` |
| C, here | `python3 tools/measure/test_times.py . <new folder> out.json --workspace --all-features`, the same in `plugin` with `--workspace`; `sh tools/measure/wasm_steps.sh <new folder>`; `python3 tools/measure/compiled_once.py <package> -- <a test of the CI>` |
| D, one file | `cargo build --release --features profile --manifest-path tools/measure/open/Cargo.toml`, then `measure-open --host cli --repeat 3 [--profile out.folded] <files>`; `python3 tools/measure/in_solidcraft.py <package> out.jsonl [--precompile] <folders>`; the tables: `file_times.py`, `profile_report.py`, `growth.py` |
| E | `python3 tools/measure/wave.py --cover cover.json --faults chosen.json results.jsonl --time made.json --time real.json` |
| What else ran | `sh tools/measure/load.sh` before and after |

`cargo-llvm-cov` 0.9.4 was installed and not used: the tests of two workspaces, the probes and the measuring program had to be counted together, which `cover.sh` does with `-C instrument-coverage` and the llvm tools of rustup.
