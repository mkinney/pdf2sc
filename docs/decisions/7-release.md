## #7 - How the plugin is released

**Proposed** in the pull request that adds this file. Nothing is released with it.

**The way of a release**, the same as for the plugins of [CamCraftLabs](https://github.com/mkinney/CamCraftLabs/blob/main/docs/make-parametric-plugin.md), but from this repository itself:

1. A pull request raises `version` in `plugin/Cargo.toml` (for 0.1.0 it is there), writes the date in [CHANGELOG.md](../../plugin/CHANGELOG.md) in the place of "not released", and corrects "There is no release yet" in [plugin.md](../plugin.md) and the README. `python3 -I plugin/ci/workshop.py write <package folder>` takes the version over into [solidcraft-workshop.json](../../solidcraft-workshop.json); without that CI refuses.
2. A person tags the merged commit `v0.1.0`.
3. A person starts [plugin-release.yml](../../.github/workflows/plugin-release.yml) by hand **on that tag**. It refuses a branch, a tag that is not on `main`, a version that differs from `Cargo.toml` or is not newer than the released ones, and a changelog without a date.
4. It runs all of [ci.yml](../../.github/workflows/ci.yml) on the tagged commit. The file is packed once, and every test after that runs on what it holds, on Linux, Windows and macOS. It also runs all tests of the page ([page-tests.yml](../../.github/workflows/page-tests.yml)). Without all of them there is no draft (#130).
5. A person approves the environment `release`. Then the same file, its checksum and the notes become a **draft**.
6. A person reads the draft and publishes it, as the latest release.

**The environment `release` exists** in the settings of the repository since 2026-12-27, with a required reviewer and only for tags `v*`. GitHub makes a missing environment by itself and without a gate, so the workflow looks first and refuses when no reviewer is there.

**Each system is tested only with the newest stable SolidCraft**, and `min_host_version` in `plugin.json` is that version: 0.75.0 for the release 0.1.0. [install-tools.sh](../../plugin/ci/install-tools.sh) (Linux) and [solidcraft_cli.py](../../plugin/ci/solidcraft_cli.py) (Windows and macOS) take only that one, checked by the sums of its release. The price: who has an older SolidCraft updates it first. Numbers that were measured with an older one keep its version beside them.

**What others depend on from the first release on.**
- **The name of the file**, `pdf2sc-<version>.zip`, and the tag `v<version>`: SolidCraft finds updates by them ([its rules](https://github.com/tangency-labs/solidcraft/blob/v0.68.0/docs/plugins.md#updates)). There must be no second `.zip` in a release.
- **`updates.github` in `plugin.json` is `mkinney/pdf2sc`.** SolidCraft asks GitHub there for the latest release, at its start and once a day; the person can turn that off in SolidCraft. The plugin itself still has no network.
- **The release `page`** holds the built web page and is a pre-release, so SolidCraft never takes it for a version. The workflow of the plugin does not touch it.

**The entry for the SolidCraft Workshop** (#144) is [solidcraft-workshop.json](../../solidcraft-workshop.json), with [workshop.md](../workshop.md) and its pictures. Nothing is listed yet.
- **It stands in the repository, and no release fills it in.** The Workshop reads it from `main`, and there it must already say the version when the tag comes ([its rules](https://github.com/tangency-labs/workshop-docs/blob/main/docs/manifest.md)). The pictures and the text are read at the tag.
- **Nothing in it is written by hand twice.** [workshop.py](../../plugin/ci/workshop.py) takes the id, the name, the version, `min_app_version` and the name of the `.zip` from the built `plugin.json`, and the licence from `Cargo.toml`. CI compares them with each packed file, also with the one of a release, and checks the Workshop's rules: fields, lengths, tags, each picture, at most 20 files, the sum of the package.
- **`permissions` is empty,** because the plugin asks for none when it is installed. The right to read one folder is given in the form, for one run, and the text says so. If `plugin.json` ever asks for a permission, the check stops until a person has decided what stands here.
- **After the first listing the Workshop takes up each new release by itself,** in about 30 minutes. A version that is not for everybody has to be a pre-release.
- **The pictures** are made by [tools/workshop](../../tools/workshop/pictures.mjs) from our own sheet, without a window. A person looks at them and commits them.

**Licences.** The `.zip` holds our LICENSE and [THIRD-PARTY.txt](../../plugin/THIRD-PARTY.txt): seven crates that are used, one that is only linked (`bitflags`), Rust's own library with its parts, and SolidCraft's interface. They are used under the MIT License, with two exceptions in Rust's library: its Unicode tables are under the Unicode License V3, whose text is in the file too, and the newer parts of `compiler-builtins` are under the Apache License 2.0 with the LLVM exception. [notices.py](../../plugin/ci/notices.py) compares the crates and the version of Rust with what is built, so a new one without a notice fails. It also fails without the notice of the Unicode tables. The parts of Rust's library were read by hand at 1.99.1, from its `REUSE.toml`, `Cargo.lock`, licence files and source files. **No program sees a new part or another licence inside of Rust's library:** with each new version of Rust a person reads them again.

**Dropped.**
- A repository of its own for the release, as the Labs plugins have: the code, its issues and the page are here.
- A start by pushing a tag: a tag that was pushed by mistake would start it.
- Publishing by the workflow: nobody has seen the plugin in SolidCraft's window yet.
- `0.1.0-dev` as the version of the file from CI: SolidCraft's update takes only `1.2.3`, and a released file must be the tested one. The price: who tried that file has to install 0.1.0 by hand.

**Known gaps.** The workflow itself could not run before it is on `main`; only its rules and the part that it shares with CI are tested. Nobody has tried the steps in the window.

**Cost to change.** The name of the plugin or of the repository: each person installs it again. The rest: small.
