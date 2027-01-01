## #7 - How the plugin is released

**Proposed** in the pull request that adds this file. Nothing is released with it.

**The way of a release**, the same as for the plugins of [CamCraftLabs](https://github.com/mkinney/CamCraftLabs/blob/main/docs/make-parametric-plugin.md), but from this repository itself:

1. A pull request raises `version` in `plugin/Cargo.toml` (for 0.1.0 it is there), runs `python3 -I plugin/ci/release.py gather <version> <date>`, which writes the rows of all files in `plugin/changes/` into [CHANGELOG.md](../../plugin/CHANGELOG.md) under that version and removes the files ([#600](https://github.com/mkinney/pdf2sc/issues/600)), sets `WHICH_VIEWS_SINCE` in [here.rs](../../plugin/page/src/here.rs) when this version is the first with that field (a test asks for it), and corrects "There is no release yet" in [plugin.md](../plugin.md) and the README.
2. A person tags the merged commit `v0.1.0`.
3. A person starts [plugin-release.yml](../../.github/workflows/plugin-release.yml) by hand **on that tag**. It refuses a branch, a tag that is not on `main`, a version that differs from `Cargo.toml` or is not newer than the released ones, a changelog without a date, and a file that is still in `plugin/changes/`: then the same command runs once more. It also refuses a commit without a green full run of the tests: start [made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml) on the tag first and wait for it ([#458](458-merge-and-daily.md#a-release)).
4. It runs all of [ci.yml](../../.github/workflows/ci.yml) on the tagged commit. The file is packed once, and every test after that runs on what it holds, on Linux, Windows and macOS. It also runs all tests of the page ([page-tests.yml](../../.github/workflows/page-tests.yml)). Without all of them there is no draft (#130).
5. A person approves the environment `release`. Then the same file, its checksum and the notes become a **draft**.
6. A person reads the draft and publishes it, as the latest release.

**The environment `release` exists** in the settings of the repository since 2026-12-27, with a required reviewer and only for tags `v*`. GitHub makes a missing environment by itself and without a gate, so the workflow looks first and refuses when no reviewer is there.

**Each system is tested only with the newest stable SolidCraft**, and `min_host_version` in `plugin.json` is that version: 0.75.0 for the release 0.1.0, 0.76.0 on `main`. [install-tools.sh](../../plugin/ci/install-tools.sh) (Linux) and [solidcraft_cli.py](../../plugin/ci/solidcraft_cli.py) (Windows and macOS) take only that one, checked by the sums of its release. The price: who has an older SolidCraft updates it first. Numbers that were measured with an older one keep its version beside them.

**What others depend on from the first release on.**
- **The name of the file**, `pdf2sc-<version>.zip`, and the tag `v<version>`: SolidCraft finds updates by them ([its rules](https://github.com/tangency-labs/solidcraft/blob/v0.68.0/docs/plugins.md#updates)). There must be no second `.zip` in a release.
- **`updates.github` in `plugin.json` is `mkinney/pdf2sc`.** SolidCraft asks GitHub there for the latest release, at its start and once a day; the person can turn that off in SolidCraft. The plugin itself still has no network.
- **The release `page`** holds the built web page and is a pre-release, so SolidCraft never takes it for a version. The workflow of the plugin does not touch it.

**Licences.** The `.zip` holds our LICENSE and [THIRD-PARTY.txt](../../plugin/THIRD-PARTY.txt): seven crates that are used, one that is only linked (`bitflags`), Rust's own library with its parts, and SolidCraft's interface. They are used under the MIT License, with two exceptions in Rust's library: its Unicode tables are under the Unicode License V3, whose text is in the file too, and the newer parts of `compiler-builtins` are under the Apache License 2.0 with the LLVM exception. [notices.py](../../plugin/ci/notices.py) compares the crates and the version of Rust with what is built, so a new one without a notice fails. It also fails without the notice of the Unicode tables. The parts of Rust's library were read by hand at 1.99.1, from its `REUSE.toml`, `Cargo.lock`, licence files and source files. **No program sees a new part or another licence inside of Rust's library:** with each new version of Rust a person reads them again.

**Dropped.**
- A repository of its own for the release, as the Labs plugins have: the code, its issues and the page are here.
- A start by pushing a tag: a tag that was pushed by mistake would start it.
- Publishing by the workflow: nobody has seen the plugin in SolidCraft's window yet.
- `0.1.0-dev` as the version of the file from CI: SolidCraft's update takes only `1.2.3`, and a released file must be the tested one. The price: who tried that file has to install 0.1.0 by hand.

**Known gaps.** The workflow itself could not run before it is on `main`; only its rules and the part that it shares with CI are tested. Nobody has tried the steps in the window.

**Cost to change.** The name of the plugin or of the repository: each person installs it again. The rest: small.
