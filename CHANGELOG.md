# Changelog

All notable changes to Arcadia are documented here. Versions follow [Semantic Versioning](https://semver.org/): breaking changes are listed under **Breaking** with what has to be done when upgrading.

<!-- git-cliff: end of header -->

## [1.1.0] - 2027-01-02

### Breaking

- **All users are logged out** by the upgrade and have to log in again.
- **Grafana is served under `/grafana`** instead of its own subdomain. If you use the `telemetry` profile and changed some default values or are running arcadia bare-metal, replace the Grafana block of your `Caddyfile` with the one in `Caddyfile.example`, and set `GF_SERVER_ROOT_URL` in `.env`.
- **The tags of series are deleted**, an aggregation of the tags of their title groups are displayed instead.

### Notes

- **Redis is no longer used.** With Docker, upgrade with `docker compose up -d --build --remove-orphans` to remove its container, and remove `redis_data` from `backup.volumes` in `config.yml`. The `redis` section of `config.yml` and `ARCADIA_REDIS__PASSWORD` in `.env` can be deleted.
- **Email confirmation**: when `smtp` is configured, new users have to confirm their email before their first login. Existing users are only affected if they have never logged in.
- **New keys in `config.yml`**, all optional:
  - `api.top_cache_seconds` (default: `900`): how long the top titles and artists are cached.
  - `periodic_tasks.hit_and_runs_update_seconds` (default: `1800`): how often hit and runs are created, cancelled and confirmed.
  - `frontend.password_reset_enabled` (default: `false`): offers to reset a password by email on the login page. Requires `smtp`, and the frontend to be rebuilt.

### Security

- Tell the tracker to refuse the passkey of banned users, it was accepted until the tracker restarted
- *(tracker)* Free and double charged snatches, stats of all the users lost on huge counters, client ip spoofable with a second proxy header
- *(frontend)* Css and forms injected through bbcode and mediainfo, logout on downloads with an expired token, user kept after logout, torrent form validation; remove playwright
- *(backend)* Invalidate the tokens of a banned user after the ban is saved
- *(backend)* Never serialize the password hash of users

### Features

- Format all file containers to uppercase
- Put extras at the bottom of their edition when grouping torrents by edition
- Add some responsiveness for mobile usage
- Allow staff with the `edit_user` permission to edit other users, resolves #488
- Allow users who can see foreign invites to search the invitations by inviter notes
- Show the invite info above the staff notes on profiles to users who can see foreign invites
- Reload the info hashes of the tracker after torrents are rehashed, resolves #576
- Send a message to the user when a login to their account fails, resolves #567
- Keep sessions without "remember me" open until a few hours of inactivity, resolves #558
- Hit and runs
- Required average seed time option in user classes, resolves #542
- *(backend)* Validate the title group, edition group and torrent forms with the same rules as the frontend, resolves #495
- Option to hide banned users in the user search and the mass pm, and to send a gift to all the users matching a search
- Soft delete conversations, resolves #566
- Mark the selected conversations as read or unread
- Tv show fetching for TMDB
- Request a password reset link by email from the login page (#691)
- Top torrents and artists (#699)
- Serve grafana under /grafana instead of a dedicated subdomain
- Require new users to confirm their email when emails are enabled (#701)

### Bug Fixes

- Use the `series_id` provided at title group creation, resolves #586
- *(frontend)* Show the loading spinner in autocompletes again, primevue 4.5 only draws it with a loading icon set
- *(frontend)* Prevent 1-day timezone offset on edition group and release date pickers (#686)
- *(tracker)* Check the peer and daily snatch limits before charging the snatch cost, refused announces were charged on every retry
- Musicbrainz lookups failing over https, incomplete dates, lost tmdb titles and languages, statuses of the external database errors
- *(backend)* Snatch limits and permissions kept after a user class deletion, unsaved edits logged, refusals not recorded and wrong error statuses
- Flag the openlibrary dates without a day or a month as only having their year known
- *(tracker)* Split the snatch cost between the seeders instead of their clients, and keep the stats being flushed on shutdown
- Send the mass pm in a single query, so that it does not time out and is sent to all the users or none
- *(frontend)* Show empty uploads and snatches messages (#694)
- *(backend)* Refuse to fill a torrent request with a deleted torrent
- Refuse the images of series and collages hosted on unapproved hosts
- *(backend)* Keep the highlights, related threads, similar title groups and collage notifications of a merged title group
- *(backend)* Refuse to delete a title group with unfilled torrent requests
- *(backend)* Refuse user classes promoted from themselves, directly or through other classes
- *(frontend)* Keep the session and offer to retry when the site fails to load
- *(frontend)* Skip the empty rows when creating the artists of a title group
- *(frontend)* Keep the BBCode drafts until the content is saved
- Retry the seedtime and bonus points update after a deadlock (#696)
- Charge a class promotion bought in the shop only once (#695)
- *(frontend)* Make every page of the forum and collage searches reachable
- *(frontend)* Go back to the first page when searching users, invitations, wiki articles, artists and conversations
- *(frontend)* Stop the loading state of the dialogs when their request fails
- *(backend)* Return a 400 for invalid usernames and shop purchase amounts, and list the errors returning a 500
- *(backend)* Return the errors of the queries run in the transactions of torrent uploads and downloads
- *(backend)* Require the permission to edit forum posts to make them sticky or locked
- *(backend)* Keep the amounts of the artists in sync when their affiliations change
- Accept database credentials with characters reserved in urls
- *(backend)* Refresh the home page after changes to the listed torrents and a reset of the demo
- *(tracker)* Flush and reap on two intervals instead of waking up every millisecond
- *(backend)* Authenticate the requests to /unauthorized-access only once
- *(backend)* Log the client errors as warnings instead of errors
- *(backend)* Hash and verify the passwords on the blocking threads

### Documentation

- Add FAQ question
- Class permission changes also apply to existing users of the class and the classes above
- Show the code coverage of the backend and of the tracker on the readme, measured by the CI
- Fix the numwant variable and the secrets of the environment variable examples

### Performance

- *(docker)* Reuse the compiled dependencies in the CI, build the backend and the tracker in parallel and pin the rust toolchain

### Refactor

- Move refresh tokens and token invalidations to postgres, keep the home cache and oauth tokens in memory
- Remove redis from the backend, the deployment, the backups and the documentation
- *(tracker)* Remove the unused torrent activity updates and announce warnings
- *(backend)* Move the form checks of the handlers and repositories to the validation module

### Other

- Remove the build-time packages from the runtime images of the backend and tracker

## [1.0.0] - 2026-12-19

First release.

From this version on, existing database migrations are never modified: every schema change comes as a new migration, applied by the backend on startup. Installations set up before this release keep their current schema, see [Upgrading](https://arcadia-solutions.github.io/Arcadia/upgrade.html).
