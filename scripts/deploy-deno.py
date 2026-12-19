#!/usr/bin/env python3
"""Build the static site and deploy the prebuilt dist to Deno Deploy.

Deno Deploy's build environment does not include Rust, Cargo, or Trunk, so the
site is built locally and uploaded as a static directory. The CLI ignores files
matched by this repository's .gitignore (including dist/), so the upload runs
from a temporary directory outside the checkout.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONFIG_PATH = ROOT / "deno.jsonc"
DIST = ROOT / "dist"
EXPECTED_TARGET = ("hakochest", "osynic-osuapi")


def read_deploy_config() -> tuple[str, str]:
    config = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
    deploy = config.get("deploy", {})
    org = deploy.get("org")
    app = deploy.get("app")
    if not isinstance(org, str) or not org or not isinstance(app, str) or not app:
        raise SystemExit(f"{CONFIG_PATH.name}: deploy.org and deploy.app are required")
    return org, app


def run_checked(command: list[str], *, cwd: Path, env: dict[str, str]) -> str:
    print("+", " ".join(command), flush=True)
    result = subprocess.run(
        command,
        cwd=cwd,
        env=env,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=True,
    )
    if result.returncode != 0:
        if result.stdout:
            print(result.stdout, end="")
        if result.stderr:
            print(result.stderr, end="", file=sys.stderr)
        raise SystemExit(result.returncode)
    return result.stdout


def verify_url(url: str) -> None:
    request = urllib.request.Request(url, headers={"User-Agent": "leptos-osuapi-deploy-check"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            body = response.read(2048)
            if response.status != 200 or b"<!doctype html>" not in body.lower():
                raise SystemExit(f"production URL check failed: {url} returned {response.status}")
    except urllib.error.URLError as exc:
        raise SystemExit(f"production URL check failed: {url}: {exc}") from exc


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--skip-build",
        action="store_true",
        help="upload the existing dist/ directory without running Trunk",
    )
    parser.add_argument(
        "--skip-verify",
        action="store_true",
        help="do not request the production URL after a successful upload",
    )
    args = parser.parse_args()

    org, app = read_deploy_config()
    if (org, app) != EXPECTED_TARGET:
        raise SystemExit(
            f"deno.jsonc points at {org}/{app}, expected {EXPECTED_TARGET[0]}/{EXPECTED_TARGET[1]}; "
            "restore the committed site target before deploying"
        )
    config_snapshot = CONFIG_PATH.read_text(encoding="utf-8")
    env = os.environ.copy()
    # Trunk 0.21.14 treats NO_COLOR=1 as an invalid boolean; normalize it.
    env["NO_COLOR"] = "true"

    if not args.skip_build:
        run_checked(["trunk", "build", "--release", "--locked"], cwd=ROOT, env=env)
    if not (DIST / "index.html").is_file():
        raise SystemExit("dist/index.html is missing; run without --skip-build first")

    try:
        with tempfile.TemporaryDirectory(prefix="leptos-osuapi-static-") as temp_dir:
            staging = Path(temp_dir)
            shutil.copytree(DIST, staging, dirs_exist_ok=True)
            deploy_env = env.copy()
            deploy_env["PWD"] = str(staging)
            stdout = run_checked(
                [
                    "deno",
                    "deploy",
                    ".",
                    "--org",
                    org,
                    "--app",
                    app,
                    "--prod",
                    "--json",
                    "--non-interactive",
                ],
                cwd=staging,
                env=deploy_env,
            )
    finally:
        # The Deno CLI rewrites the nearest/known deno.jsonc when deploying.
        # Keep the repository's explicit site target stable.
        CONFIG_PATH.write_text(config_snapshot, encoding="utf-8")

    try:
        result = json.loads(stdout.strip())
    except json.JSONDecodeError as exc:
        print(stdout, file=sys.stderr)
        raise SystemExit("deno deploy did not return a JSON result") from exc

    production_url = result.get("productionUrl")
    status = result.get("status")
    revision = result.get("revisionId")
    print(f"Deployed {org}/{app}: revision={revision} status={status} url={production_url}")
    if status != "routed" or not production_url:
        raise SystemExit("deployment did not reach routed status with a production URL")
    if not args.skip_verify:
        verify_url(production_url)
        print(f"Verified {production_url} returns the site HTML")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
