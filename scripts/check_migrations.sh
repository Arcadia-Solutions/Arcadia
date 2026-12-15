#!/usr/bin/env bash
# Applied migrations are checksummed by sqlx, so changing one breaks every existing database:
# a schema change always goes in a new migration file.
# Usage: check_migrations.sh [base], base defaults to origin/main (also used when base is not a commit).

cd "$(git rev-parse --show-toplevel)" || exit 1

BASE=${1:-origin/main}
git rev-parse -q --verify "$BASE^{commit}" > /dev/null || BASE=origin/main

# lowercase a excludes the added files, the glob pathspec keeps fixtures/ out
RESULT=$(git diff --name-status --diff-filter=a "$BASE"...HEAD -- ':(glob)backend/storage/migrations/*.sql') || exit 1
if [ -n "$RESULT" ]; then
	echo "Existing migrations must not be modified, renamed or deleted, add a new migration instead:"
	echo "$RESULT"
	exit 1
fi
echo "No existing migration was changed"
