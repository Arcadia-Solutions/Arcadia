# Upgrading Arcadia

This guide covers updating an existing Arcadia deployment for both **Docker Compose** and **Bare-Metal** installations.

Before upgrading, read the [changelog](https://github.com/Arcadia-Solutions/arcadia/blob/main/CHANGELOG.md) entries of every version between yours and the new one: breaking changes are listed there, with what has to be done. Make a [backup](backup.md) first.

The backend applies the new database migrations on startup, so there is nothing to run by hand. The tracker has to be started after it. Bare-metal builds use `SQLX_OFFLINE=true` so that the queries are checked against the committed `.sqlx` cache, not against the database, which does not have the new schema yet.

## Docker

```bash
git fetch --tags && git checkout vX.Y.Z
docker compose up -d --build
```

The tracker waits for the backend to be healthy, after the migrations are applied.

An instance with compiled plugins (a `plugins` directory) first has to upgrade them, and to run `cp Cargo.lock plugins/` to use the dependencies of the new version, see [PLUGINS.md](https://github.com/Arcadia-Solutions/arcadia/blob/main/PLUGINS.md). Bare-metal builds then run `cargo build --release` in `plugins` instead of building `arcadia-api`.

## Bare-Metal

```bash
git fetch --tags && git checkout vX.Y.Z
SQLX_OFFLINE=true cargo build -p arcadia-api --release
SQLX_OFFLINE=true cargo build -p arcadia_tracker --release
cd frontend && npm install && npm run build && cd ..
```

Restart the backend (`arcadia-api`), then the tracker (`arcadia_tracker`).

## Installations Set Up Before 1.0.0

Before the first release, schema changes were made by editing the initial migration (`backend/storage/migrations/20250312215600_initdb.sql`) in place. On a database created from an earlier version of it, the backend logs a warning on startup, keeps the current schema and only applies the migrations that came after it.

If that schema lags behind the one of 1.0.0, queries using the missing columns or tables fail. Bring the database to the 1.0.0 schema once with the procedure below, which recreates it and restores the data in it.

> [!NOTE]
> In the commands below, replace `arcadia` with your configured database username or database name if you modified defaults in `.env` (Docker) or `config.yml` (bare-metal).

### Step 0: Drop Removed Columns

The dump lists every column explicitly, so a column that the new schema no longer has makes the restore fail. Drop the removed columns and tables from the current database before dumping (`IF EXISTS` makes this safe to run on any version):

- `forum_sub_categories.forbidden_classes`: never enforced
- `forum_category_forbidden_classes` and `forum_sub_category_forbidden_classes` tables: replaced by the `minimum_user_class_name` of each forum category and sub category, which has to be set again on the restricted items after the upgrade

**Docker:**
```bash
docker compose exec -T db psql -U arcadia -d arcadia -c "ALTER TABLE forum_sub_categories DROP COLUMN IF EXISTS forbidden_classes; DROP TABLE IF EXISTS forum_category_forbidden_classes, forum_sub_category_forbidden_classes;"
```

**Bare-Metal:**
```bash
psql -U arcadia -d arcadia -c "ALTER TABLE forum_sub_categories DROP COLUMN IF EXISTS forbidden_classes; DROP TABLE IF EXISTS forum_category_forbidden_classes, forum_sub_category_forbidden_classes;"
```

### Step 1: Dump Existing Data

Create a data-only SQL dump with explicit column inserts, excluding the `_sqlx_migrations` table:

**Docker:**
```bash
docker compose exec -T db pg_dump -U arcadia -d arcadia --data-only --column-inserts -T _sqlx_migrations > arcadia-data.sql
```

**Bare-Metal:**
```bash
pg_dump -U arcadia -d arcadia --data-only --column-inserts -T _sqlx_migrations > arcadia-data.sql
```

> [!IMPORTANT]
> Verify that `arcadia-data.sql` exists, is non-empty, and is stored in a safe backup location before proceeding.

### Step 2: Check Out 1.0.0

```bash
git fetch --tags && git checkout v1.0.0
```

### Step 3: Recreate the Database and Apply the Schema

Drop and recreate the database, then start the backend once so that it applies the migrations, and stop it again before restoring the data. Until the restore is done, the new database holds the seeded administrator account (`admin` / `arcadia`), so the frontend and any reverse proxy in front of the backend stay stopped until step 6:

**Docker:**
```bash
docker compose stop frontend backend tracker
docker compose exec -T db dropdb -U arcadia arcadia
docker compose exec -T db createdb -U arcadia arcadia
docker compose up -d --build --wait backend
docker compose stop backend
```

**Bare-Metal:**
Stop the reverse proxy serving the frontend and the API, the backend and the tracker, then:
```bash
dropdb -U arcadia arcadia
createdb -U arcadia arcadia
SQLX_OFFLINE=true cargo build -p arcadia-api --release
```
Start the backend, wait for it to log that the server is running, and stop it.

### Step 4: Clear Pre-seeded Default Rows

The initial migration seeds default rows (`arcadia_settings`, system `users`, default `user_classes`, `css_sheets`, and initial `forum_*` entries). Truncate these seeded tables before restoring your dump to prevent primary key conflicts:

**Docker:**
```bash
docker compose exec -T db psql -U arcadia -d arcadia -c "
TRUNCATE users, user_classes, css_sheets, arcadia_settings, 
         forum_categories, forum_sub_categories, forum_threads, forum_posts CASCADE;
"
```

**Bare-Metal:**
```bash
psql -U arcadia -d arcadia -c "
TRUNCATE users, user_classes, css_sheets, arcadia_settings, 
         forum_categories, forum_sub_categories, forum_threads, forum_posts CASCADE;
"
```

### Step 5: Restore Data

Restore the dump while temporarily disabling foreign-key triggers (`session_replication_role = 'replica'`). This allows foreign-keyed tables (such as hierarchical `user_classes` or forum relationships) to restore regardless of insert ordering:

**Docker:**
```bash
(echo "SET session_replication_role = 'replica';"; cat arcadia-data.sql; echo "SET session_replication_role = 'default';") | docker compose exec -T db psql -U arcadia -d arcadia -v ON_ERROR_STOP=1
```

**Bare-Metal:**
```bash
(echo "SET session_replication_role = 'replica';"; cat arcadia-data.sql; echo "SET session_replication_role = 'default';") | psql -U arcadia -d arcadia -v ON_ERROR_STOP=1
```

### Step 6: Start Arcadia

**Docker:**
```bash
docker compose up -d --build
```

**Bare-Metal:**
```bash
SQLX_OFFLINE=true cargo build -p arcadia_tracker --release
cd frontend && npm install && npm run build && cd ..
```
Start the backend, then the tracker and the reverse proxy.
