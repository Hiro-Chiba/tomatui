# Releasing

Tomatui releases use a Git tag, crates.io Trusted Publishing, and a matching GitHub Release. Each GitHub Release includes prebuilt binaries for macOS on Apple Silicon and Intel, Linux on x86-64, and Windows on x86-64, plus SHA256 checksums. GitHub Packages is not part of the release process.

## One-time setup

Create a GitHub environment named `release` and require maintainer approval.

In the `tomatui` settings on crates.io, add a GitHub trusted publisher with these values.

- Repository owner `Hiro-Chiba`
- Repository name `tomatui`
- Workflow filename `release.yml`
- Environment name `release`

This setup gives the workflow a short-lived publishing token and avoids storing a crates.io token in GitHub Secrets.

The workflows keep to these rules.

- Code of dependencies, such as build scripts, never runs in a job that can publish or write. The package is built and checked in `verify`, and `publish-crate` only uploads it.
- Actions are pinned to a commit, because a tag can be moved. Dependabot updates the commit and the version beside it.
- The token of the checkout is not left on disk for later steps.

## Choosing the version

Tomatui follows [Semantic Versioning](https://semver.org/). While the version starts with `0.`, Cargo treats the middle number as the breaking one, so a change that breaks existing use bumps `0.Y.0` and everything else bumps the patch.

- **Patch** (`x.y.Z`) fixes bugs and updates dependencies, including security fixes. A fix that changes visible behavior is still a patch when the old behavior was a bug, such as the timer stopping while the computer sleeps.
- **Minor** (`x.Y.0`) adds features or raises the minimum supported Rust version in `Cargo.toml`.
- **Major** (`X.0.0`) removes or changes flags, keys, settings, or saved data that worked before. The changelog explains how to upgrade.

Updating the development toolchain in `rust-toolchain.toml` does not affect users and does not need a release on its own. Move it only to a stable Rust release that came out at least seven days earlier, so that point releases fixing early regressions have time to appear.

Dependabot follows the same seven-day rule. Each month it proposes crate, GitHub Actions, and toolchain updates that are at least seven days old, as described in `.github/dependabot.yml`. Security updates for crates are not delayed and arrive as soon as an advisory is published.

## Release process

README and documentation edits alone do not warrant a release. Merge those changes to main and include them in the next release with runtime fixes or improvements. Run the checks in [Testing](testing.md), including terminal E2E, before tagging. Both CI and the release workflow run the terminal suite on Linux and macOS.

Update the version in `Cargo.toml` and `Cargo.lock`, then add the release notes and date to `CHANGELOG.md`. Commit the changes to `main` and wait for CI to pass.

Add the `dependencies` label to dependency-only pull requests created by maintainers. Dependabot pull requests are excluded automatically. Their version changes are listed by `whats-changed`, so the generated pull request list does not repeat them.

Create and push an annotated tag that matches the Cargo version.

```bash
git tag -a vX.Y.Z -m "Release vX.Y.Z"
git push origin vX.Y.Z
```

Wait for the checks and all four binary builds to pass, then approve the `release` environment deployment. The workflow verifies the tag and version, packages and publishes the crate, and creates the GitHub Release with the archives and checksums attached. The release includes the Cargo install command, direct dependency upgrades and removals since the previous tag, and GitHub's generated list of non-dependency pull requests.

Archive names omit the version so that the README links through `releases/latest/download/` keep working for future releases. Each archive contains just `tomatui` or `tomatui.exe`. Keep the archive names in the workflow and both READMEs in sync.
