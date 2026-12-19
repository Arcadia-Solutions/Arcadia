# Changelog

All notable changes to Arcadia are documented here. Versions follow [Semantic Versioning](https://semver.org/): breaking changes only come with a new major version, and are listed under **Breaking** with what has to be done when upgrading.

## [1.0.0] - Unreleased

First release.

From this version on, existing database migrations are never modified: every schema change comes as a new migration, applied by the backend on startup. Installations set up before this release keep their current schema, see [Upgrading](https://arcadia-solutions.github.io/Arcadia/upgrade.html).
