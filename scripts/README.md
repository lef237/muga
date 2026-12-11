# Scripts

Repository helper scripts live here. Prefer these wrappers over ad hoc shell
commands when they exist, because they encode the repository's expected safety
checks.

## Release And Checks

- `scripts/release-gate.sh`: local quality gate, and the check that CI runs.
  It runs formatting, clippy, tests, a build, a `muga --version` smoke check,
  and offline packaging verification. With `--with-publish-dry-run` it also
  runs the crates.io publish dry run. The packaging steps build in
  `target/release-gate/`, so that they leave the build in `target/debug/` as
  it is.
- `scripts/clippy-check.sh`: clippy policy wrapper used by the release gate.

## Privacy Guard

- `scripts/privacy-guard.sh`: scans staged content before commit and outgoing
  commits before push for locally configured forbidden literal strings. It also
  checks commit messages and outgoing commit metadata.
- `scripts/install-privacy-hooks.sh`: configures this clone to use the tracked
  `.githooks/` directory.

Install the hooks for this clone:

```sh
scripts/install-privacy-hooks.sh
```

Add one forbidden literal per line to the local-only denylist printed by the
installer. Prefer `.git/info/privacy-denylist` so sensitive values never appear
in the worktree. A local `.privacy-denylist` file is also supported and ignored
by Git.
