<h1 align="center">
  <img alt="Arcadia's logo" src="./frontend/src/assets/logo.example.svg" width="120px"/><br/>
  Arcadia
</h1>

</br>

<p align="center">
  <a href="https://github.com/Arcadia-Solutions/Arcadia/actions/workflows/backend.yml">
    <img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FArcadia-Solutions%2FArcadia%2Fbadges%2Fbackend.json" alt="Backend coverage">
  </a>
  <a href="https://github.com/Arcadia-Solutions/Arcadia/actions/workflows/backend.yml">
    <img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FArcadia-Solutions%2FArcadia%2Fbadges%2Ftracker.json" alt="Tracker coverage">
  </a>
</p>

<p align="center">
  <a href="https://discord.gg/amYWVk7pS3">
    <img src="https://img.shields.io/badge/Discord-Chat-5865F2?logo=discord&logoColor=white" alt="Join Our Discord">
  </a>
  <a href="https://matrix.to/#/%23Arcadia-Solutions%3Amatrix.org?via=matrix.org">
    <img src="https://img.shields.io/badge/Matrix-Chat-000?logo=matrix&logoColor=fff" alt="Join Our Matrix">
  </a>
</p>

</br>

Arcadia is a torrent site and tracker, aiming at providing an **easy to setup** and **configurable**, **highly organized** and **content agnostic** platform.

The backend is built with Rust for speed and safety. The frontend is built with Typescript and VueJS, rendered client-side.

For setting up arcadia and/or contributing, have a look at [the docs](https://arcadia-solutions.github.io/Arcadia/)!

## Highlighted features

- **Structured catalog**: torrents are organized into titles, editions and series, with affiliated artists, tags, collages, bookmarks, ratings and comments
- **Metadata scraping**: upload forms can be filled from various integrated sources, and from any other through [plugins](https://arcadia-solutions.github.io/Arcadia/plugins.html), which can also collect ratings
- **Community**: forum with per-class access, wiki, torrent requests with bounties, DMs, staff PMs, notifications and subscriptions
- **Economy**: bonus points, a shop, gifts, upload/download factors, snatch costs (buy torrents with bonus points), badges and donations
- **User management**: user classes with fine grained permissions, invitations, applications, user edit history and IP checks against [configurable providers](https://arcadia-solutions.github.io/Arcadia/ip-check-providers.html)
- **API**: documented with OpenAPI, usable with scoped API keys, and fully-typed clients are provided by the [Arcadia SDK](https://github.com/Arcadia-Solutions/arcadia-sdk)
- **Single sign-on**: Arcadia can act as an OAuth/OpenID Connect provider for other services
- **Customization**: in-depth customization of the arcadia's features, custom landing page, branding, icons, user stylesheets
- **Optional integrations**: IRC server with embedded web client, [Elysia](https://github.com/Arcadia-Solutions/Elysia) image host, monitoring with OpenTelemetry and pre-built Grafana dashboards
- **Operations**: Docker Compose or bare-metal deployment, backups and maintenance tools

## Screenshots

Here are some examples of what type of content can be hosted with Arcadia, and how it can look like.

### Movies

![](media/movie.webp)

### TV Shows

#### Season entry

![](media/tvshow.webp)

#### Series view

![](media/tvshow-series.webp)

### Music

![](media/music.webp)

### Books (ebooks and audiobooks)

![](media/book.webp)

## Demo

A demo instance is available so you can see Arcadia in action and provide feedback. Please note:

- **DO NOT** enter any personal or sensitive data (including at registration), the admin account is open for everyone to see
- The data is reset every 24h at midnight UTC
- The tracker (announce) is disabled, you cannot use it to actually transfer files (but you can try the upload process, and anything else on the site)
- None of the files shown are actually downloadable, they are just for illustration purposes
- Signups are open at [/register](https://arcadia-vault.xyz/register) (emails are disabled, you can enter fake addresses)
- Some of the demo data has been created with AI, some mistakes might be there, feel free to report them in a [github issue](https://github.com/Arcadia-Solutions/Arcadia/issues)
- Be respectful of this demo; do not post harmful/hate/nsfw/etc. content
- Arcadia is in active development, any feedback is **greatly appreciated**!

### Links:

- Site: [https://arcadia-vault.xyz](https://arcadia-vault.xyz) (**admin account** username: picolo | password: test)
- Grafana (monitoring): [https://graph.arcadia-vault.xyz](https://graph.arcadia-vault.xyz/d/arcadia-and-host-metrics/arcadia-and-host-metrics?from=now-2d&to=now&timezone=browser&var-tracker_log=$__all&refresh=30s) (read-only, no account needed). Other services are running on this machine, so the graphs are for illustration purposes and might not reflect actual performance data.

## FAQ

- Are there any pre-built docker images?
> No, for 2 reasons: the build process uses your custom configuration, and you are responsible of what you do with Arcadia thus you should be able to build it yourself.

- I want to do xyz with arcadia and it's not possible, should I just fork it and have my custom version of it?
> This is highly advised against. Arcadia is built from the ground up to be highly customizable, especially to avoid having to fork it (and having issues staying up to date with upstream, having private features that don't benefit others, etc.). Instead, see the next question.

- Can you add feature xyz?
> Maybe! Open a [github issue](https://github.com/Arcadia-Solutions/Arcadia/issues) explaining what you want and let's discuss it.

## Acknlowedgements

Thanks to:

- [UNIT3D-Announce](https://github.com/Roardom/UNIT3D-Announce) for their amazing tracker and help explaining its details
- [GazellePW](https://github.com/Mosasauroidea/GazellePW/) for their mediainfo and bdinfo parsers written in js
- [BBcode renderer plugin](https://github.com/JiLiZART/BBob/issues/125#issuecomment-1774257527) for line breaks

## Notes

This tool (Arcadia) is intended for legal use only. Users (both the ones hosting Arcadia and the ones using it) are solely responsible for the content they download and share through it. Downloading or distributing copyrighted material without proper authorization is illegal in most jurisdictions. By hosting and/or using Arcadia, you agree to abide by all applicable laws and respect intellectual property rights. The developers of Arcadia assume no responsibility for any illegal activities conducted by its hosters and users.
