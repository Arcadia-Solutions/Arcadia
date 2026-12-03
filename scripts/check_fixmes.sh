#!/usr/bin/env bash
# Every FIXME must reference a tracking issue as FIXME(#123).
# FIXME(PR) marks something to fix before merging, so it always fails, as does a bare FIXME.

cd "$(git rev-parse --show-toplevel)" || exit 1

RESULT=$(git grep -nE 'FIXME' -- ':!scripts/check_fixmes.sh' ':!**/vendored/**' | grep -vE 'FIXME\(#[0-9]+\)')
if [ -n "$RESULT" ]; then
	echo "FIXMEs must be FIXME(#issue), FIXME(PR) must be fixed before merging:"
	echo "$RESULT"
	exit 1
fi
echo "All FIXMEs reference an issue"
