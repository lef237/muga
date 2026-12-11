#!/usr/bin/env bash
set -euo pipefail

run_publish_dry_run=0

for arg in "$@"; do
  case "$arg" in
    --with-publish-dry-run)
      run_publish_dry_run=1
      ;;
    *)
      echo "unknown argument: $arg" >&2
      echo "usage: scripts/release-gate.sh [--with-publish-dry-run]" >&2
      exit 2
      ;;
  esac
done

cargo fmt --check
scripts/clippy-check.sh
cargo test --locked
cargo build --locked

target/debug/muga --version

# Packaging builds the packaged copy of the crate to verify it. In the
# target directory of the workspace, that build replaces the build record of
# the `muga` binary, and later builds there then miss changes to the sources.
# So the verification builds in a directory of its own.
package_target_dir="target/release-gate"

cargo package --locked --allow-dirty --offline --list
cargo package --locked --allow-dirty --offline --target-dir "$package_target_dir"

if [[ "$run_publish_dry_run" == "1" ]]; then
  cargo publish --dry-run --locked --target-dir "$package_target_dir"
fi
