#!/usr/bin/env bash
# Fails if non-test code calls the sqlx::query* functions instead of the compile-time checked macros.
# Dynamic SQL wrapped in AssertSqlSafe is only tolerated in the files listed in ALLOWED_DYNAMIC_SQL.

cd "$(git rev-parse --show-toplevel)" || exit 1

ALLOWED_DYNAMIC_SQL='^(backend/storage/src/repositories/(artist|bonus_points_log|torrent)_repository\.rs|backend/periodic-tasks/src/periodic_tasks/bonus_points\.rs):[0-9]+:.*AssertSqlSafe'

RESULT=$(git ls-files '*.rs' ':!**/tests/**' |
	xargs grep -nE 'sqlx::query[a-z_]*(::<[^>]*>)?\(' |
	grep -vE "$ALLOWED_DYNAMIC_SQL")

if [ -n "$RESULT" ]; then
	echo "Use the sqlx::query*! macros instead of the unchecked functions:"
	echo "$RESULT"
	exit 1
fi
echo "All sqlx queries are checked at compile time"
