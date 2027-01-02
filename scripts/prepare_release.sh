#!/usr/bin/env bash
# Bumps the version of the backend, the tracker and the frontend, and adds the commits since the last tag
# to CHANGELOG.md, e.g. `scripts/prepare_release.sh 1.2.0`. Nothing is committed nor tagged.

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

VERSION=${1:-}
if ! [[ $VERSION =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
	echo "Usage: $0 X.Y.Z" >&2
	exit 1
fi
if ! command -v git-cliff > /dev/null; then
	echo "git-cliff is missing, install it with: cargo install git-cliff --locked" >&2
	exit 1
fi
# git-cliff would add a second section for the same version
if grep -qF "## [$VERSION]" CHANGELOG.md; then
	echo "CHANGELOG.md already has a section for $VERSION, delete it first to generate it again" >&2
	exit 1
fi

sed -i "/^\[workspace\.package\]/,/^version = / s/^version = .*/version = \"$VERSION\"/" Cargo.toml
# only updates the versions of the workspace members in Cargo.lock
cargo update --workspace --offline
(cd frontend && npm version "$VERSION" --no-git-tag-version --allow-same-version)
# the headers of the generated api client hold the version, CI checks that they are up to date
sed -i "s/^\( \* The version of the OpenAPI document: \).*/\1$VERSION/" frontend/src/services/api-schema/*.ts
git cliff --unreleased --tag "v$VERSION" --prepend CHANGELOG.md

echo "Prepared $VERSION, now edit its section of CHANGELOG.md"
