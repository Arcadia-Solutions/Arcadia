# Image Hosting (Elysia)

Arcadia uses [Elysia](https://github.com/Arcadia-Solutions/Elysia) to host images on your site.

The service is optional and runs in dedicated containers enabled via the `images` or `full` Docker Compose profiles (see the Elysia services in `compose.yml`).

Uploaded images are attributed to the Arcadia user who uploaded them: Arcadia uploads on their behalf, so in Elysia each image belongs to the same account the user gets when logging in to Elysia with Arcadia.

## Setup Guide

### 1. Get Elysia and Start Containers

Elysia has no published image: it is built from the `elysia` git submodule of the Arcadia repository.

```bash
git submodule update --init elysia
cp elysia/config.example.yml elysia/config.yml
```

After pulling a new Arcadia version, run `git submodule update elysia` again so Elysia follows it.

In `.env`, define a secure password for Elysia's database:

```bash
ELYSIA_DB_PASSWORD=your_secure_elysia_password
```

In `elysia/config.yml`:

- Set `server.public_url` to where users reach Elysia. Arcadia's frontend serves it under `/elysia`, e.g. `https://arcadia.example.com/elysia` (or `http://localhost:5173/elysia` locally).
- Set it before the first upload: links already stored in Arcadia keep the old value.
- Set `auth.jwt_secret` to a long random value (e.g. `openssl rand -hex 32`).

### 2. Connect Elysia and Arcadia

Arcadia is Elysia's login provider, and uploads to Elysia with the same client credentials. Generate a client secret (e.g. `openssl rand -hex 32`) and set it on both sides.

In `elysia/config.yml`, uncomment `auth.sso`:

```yaml
auth:
  sso:
    name: "Arcadia"
    issuer: "https://arcadia.example.com/api/oauth"
    client_id: "elysia"
    client_secret: "the_client_secret"
    redirect_uri: "https://arcadia.example.com/elysia/auth/sso/callback"
    status_endpoint: "https://arcadia.example.com/api/oauth/users/{sub}/status"
```

The issuer must be reachable from the `elysia_backend` container.

In Arcadia's `config.yml`, configure the `oidc` section with the same values, and point `image_host` at Elysia's backend:

```yaml
oidc:
  issuer: https://arcadia.example.com/api/oauth
  client_id: elysia
  client_secret: the_client_secret
  redirect_uri: https://arcadia.example.com/elysia/auth/sso/callback

image_host:
  elysia_url: http://elysia_backend:8090
  # Automatically rehost posters, covers and screenshots retrieved by scrapers (TMDB, MusicBrainz, IGDB)
  rehost_external_images: true
```

Uploads need both `image_host.elysia_url` and `oidc`.

Launch the image hosting services and restart the backend to apply the configuration:

```bash
docker compose --profile images up -d --build
docker compose restart backend
```

### 3. Enable Image Uploader in Staff Dashboard

By default, the frontend drag-and-drop uploader is disabled. To activate it:

1. Log in with an account having administrator permissions.
2. In the top navbar, navigate to **Staff Dashboard** &rarr; **Arcadia Settings**.
3. Enable **Display image upload drag and drop** and save changes.

The image upload widget will now appear when creating or editing torrents, editions, and artists. If you enforce an **Approved Image Hosts** whitelist in site settings, add Arcadia's own domain (e.g. `arcadia.example.com`) to the list, since Elysia is served under it.

## Production Reverse Proxy & HTTPS

Elysia is served under `/elysia` of Arcadia's domain by the main block of [`Caddyfile.example`](https://github.com/Arcadia-Solutions/arcadia/blob/main/Caddyfile.example), so it needs no domain or port of its own.
