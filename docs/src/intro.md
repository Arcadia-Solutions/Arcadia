# Introduction

Arcadia is a comprehensive torrent site framework designed to be:
- Easy to setup - Get running quickly with minimal configuration
- Highly configurable - Customize the platform to your needs
- Content agnostic - Support for movies, TV shows, music, books, software, and more
- Well organized - Clean, intuitive interface for both users and administrators

The backend is built with Rust for speed and safety. The frontend is built with Typescript and VueJS, rendered client-side.

Its API can also be used by scripts and other services, with the typed clients of the [Arcadia SDK](https://github.com/Arcadia-Solutions/arcadia-sdk), see [Using the API from other programs](architecture.md#using-the-api-from-other-programs).

## What Arcadia Supports

Arcadia supports a wide variety of content types including:

### Movies
- **Feature Film**: Full-length films.
- **Short Film**: Shorter cinematic works.
<div>
    <img src="media/movie.webp" alt="Movie entry">
    <p align="center"><em>Movie entry</em></p>
</div>

### TV Shows

<div>
    <img src="media/tvshow.webp" alt="TV Show - Season entry">
    <p align="center"><em>TV Show - Season entry</em></p>
</div>
<div>
    <img src="media/tvshow-series.webp" alt="TV Show - Series view">
    <p align="center"><em>TV Show - Series view</em></p>
</div>

### Music
- **Album**: Includes "live album" as an "edition."
- **EP**.
- **Single**.
- **Soundtrack**: Music from movies, TV shows, or games.
- **Anthology**: Collections of works by an artist or group.
- **Compilation**.
- **Remix**.
- **Bootleg**: Unofficial recordings.
- **Mixtape**: Curated playlists or unofficial releases.
- **Concert Recording**: Live performance recordings.
- **DJ Mix**: Continuous mixes by DJs.

<div>
    <img src="media/music.webp" alt="Music">
    <p align="center"><em>Music</em></p>
</div>

### Software
- **Game**: Video games.
- **Program**: Applications and utilities.

### Written Documents
- **Book**.
- **Illustrated**: Includes mangas, comics, and visual novels.
- **Periodical**: Newspapers, magazines, and journals.
- **Article**: Studies, theses, essays, and research papers.
- **Manual**: Guides, music sheets, and instructional documents.

<div>
    <img src="media/book.webp" alt="Book - Entry view">
    <p align="center"><em>Book - Entry view</em></p>
</div>

### Collections
Collections represent a "grouping" of content to avoid multiple uploads and reduce tracker load. Examples include site dumps, full/finished series, and monthly/yearly content groupings.

## Community

For contributions see [CONTRIBUTING.md](contributing.md)

Join our community:
- **Discord**: [Join our server](https://discord.gg/amYWVk7pS3)
