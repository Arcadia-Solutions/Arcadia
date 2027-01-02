#!/usr/bin/env python3
"""Builds the API with the plugins listed in plugins.toml, see PLUGINS.md.

Usage: build_with_plugins.py [cargo command and arguments], `build --release` by default.

Generates a crate in target/with-plugins whose binary loads the plugins. It sees the repository and
every plugin as sibling directories, so a plugin depends on `../arcadia/backend/api`.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

REPOSITORY = Path(__file__).resolve().parent.parent
OUTPUT = REPOSITORY / "target" / "with-plugins"
PLUGINS_FILE = REPOSITORY / "plugins.toml"
PLUGINS_LOCK = REPOSITORY / "plugins.lock"
CARGO_LOCK = REPOSITORY / "Cargo.lock"


def run(*command, **options):
    subprocess.run([str(argument) for argument in command], check=True, **options)


def link(path, target):
    if path.is_symlink():
        path.unlink()
    elif path.exists():
        shutil.rmtree(path)  # the clone of a plugin that now comes from a path
    path.symlink_to(target, target_is_directory=True)


def clone(path, source):
    if path.is_symlink():
        path.unlink()
    if not path.exists():
        run("git", "clone", "--quiet", source["git"], path)
    run("git", "remote", "set-url", "origin", source["git"], cwd=path)
    run("git", "fetch", "--quiet", "--tags", "--force", "origin", cwd=path)
    if "branch" in source:
        revision = f"origin/{source['branch']}"
    else:
        revision = source.get("tag") or source.get("rev")
    if not revision:
        sys.exit(f"{path.name}: a git plugin needs a tag, a rev or a branch")
    run("git", "checkout", "--quiet", "--force", "--detach", revision, cwd=path)


def shared_tables():
    """The tables of the root Cargo.toml that cargo only reads from the crate being built."""
    tables = re.split(r"^(?=\[)", (REPOSITORY / "Cargo.toml").read_text(), flags=re.MULTILINE)
    shared = "".join(table for table in tables if re.match(r"\[(profile|patch)\b", table))
    return shared.replace('path = "', 'path = "arcadia/')


def main():
    if not PLUGINS_FILE.exists():
        sys.exit("plugins.toml not found at the root of the repository, see PLUGINS.md")
    plugins = tomllib.loads(PLUGINS_FILE.read_text())["plugins"]

    (OUTPUT / "src").mkdir(parents=True, exist_ok=True)
    link(OUTPUT / "arcadia", REPOSITORY)

    dependencies, loads = [], []
    for name, source in plugins.items():
        if not re.fullmatch(r"[a-z][a-z0-9_-]*", name) or name in ("arcadia", "src", "target"):
            sys.exit(f"{name}: invalid plugin name")
        path = OUTPUT / name
        if "git" in source:
            clone(path, source)
        else:
            link(path, (REPOSITORY / source["path"]).resolve(strict=True))
        package = tomllib.loads((path / "Cargo.toml").read_text())["package"]["name"]
        dependencies.append(f'{name} = {{ path = "{name}", package = "{package}" }}\n')
        loads.append(f'        loader.load::<{name.replace("-", "_")}::Plugin>("{name}");\n')

    (OUTPUT / "Cargo.toml").write_text(
        f"""[package]
name = "arcadia-api-with-plugins"
version = "0.0.0"
edition = "2024"

[[bin]]
name = "arcadia-api"
path = "src/main.rs"

[workspace]
exclude = {json.dumps(["arcadia", *plugins])}

[dependencies]
arcadia-api = {{ path = "arcadia/backend/api" }}
tokio = {{ version = "1", features = ["full"] }}
{"".join(dependencies)}
{shared_tables()}"""
    )
    (OUTPUT / "src" / "main.rs").write_text(
        f"""#[tokio::main]
async fn main() -> std::io::Result<()> {{
    arcadia_api::server::run(|loader| {{
{"".join(loads)}    }})
    .await
}}
"""
    )

    # Starts again from the versions of Arcadia each time they change
    lock_is_fresh = (
        PLUGINS_LOCK.exists() and PLUGINS_LOCK.stat().st_mtime >= CARGO_LOCK.stat().st_mtime
    )
    shutil.copyfile(PLUGINS_LOCK if lock_is_fresh else CARGO_LOCK, OUTPUT / "Cargo.lock")

    command = sys.argv[1:] or ["build", "--release"]
    result = subprocess.run(
        ["cargo", *command],
        cwd=OUTPUT,
        env={"SQLX_OFFLINE": "true", "CARGO_TARGET_DIR": str(OUTPUT / "target"), **os.environ},
    )
    if result.returncode == 0:
        shutil.copyfile(OUTPUT / "Cargo.lock", PLUGINS_LOCK)
        if command[0] == "build":
            print(f"Built in {OUTPUT / 'target'}")
    sys.exit(result.returncode)


main()
