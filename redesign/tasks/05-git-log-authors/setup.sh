#!/bin/sh
# Creates the fixture repository for task 05 in the directory given as $1.
# The directory must not exist yet, or must be empty.
set -eu

if [ "$#" -ne 1 ]; then
  echo "usage: setup.sh <directory>" >&2
  exit 2
fi

mkdir -p "$1"
cd "$1"
git init -q

# Each commit fixes its author, committer, and date, so the repository does
# not depend on the configuration of the machine that runs this script.
commit() {
  GIT_AUTHOR_NAME="$1" GIT_AUTHOR_EMAIL="$2" \
    GIT_COMMITTER_NAME="$1" GIT_COMMITTER_EMAIL="$2" \
    GIT_AUTHOR_DATE="$3" GIT_COMMITTER_DATE="$3" \
    git -c commit.gpgsign=false -c core.hooksPath=/dev/null \
    commit -q --allow-empty -m "$4"
}

commit "Carol" "carol@example.com" "2026-01-01T09:00:00Z" "Start the project"
commit "Alice" "alice@example.com" "2026-01-02T09:00:00Z" "Add the parser"
commit "Bob" "bob@example.com" "2026-01-03T09:00:00Z" "Add the tests"
commit "Alice" "alice@example.com" "2026-01-04T09:00:00Z" "Fix the parser"
commit "Carol" "carol@example.com" "2026-01-05T09:00:00Z" "Update the notes"
commit "Bob" "bob@example.com" "2026-01-06T09:00:00Z" "Fix a test"
commit "Alice" "alice@example.com" "2026-01-07T09:00:00Z" "Add the checker"
