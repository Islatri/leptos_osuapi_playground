#!/usr/bin/env python3
"""Validate repository Markdown, issue forms, workflows and locale key parity."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import unquote

try:
    import yaml
except ImportError:  # pragma: no cover - gives a clear local error
    print("ERROR: PyYAML is required (python -m pip install pyyaml)", file=sys.stderr)
    raise SystemExit(2)

ROOT = Path(__file__).resolve().parents[1]
IGNORED_PARTS = {".git", "target", "dist", "node_modules"}
EMOJI = re.compile(r"[\U0001F300-\U0001FAFF\u2600-\u27BF]")
FORBIDDEN_HTML = re.compile(r"<(?:p|div|h[1-6]|hr|img)\b", re.IGNORECASE)
FORBIDDEN_CLAIMS = re.compile(
    r"é«˜æ€§èƒ½|ç”Ÿäº§å°±ç»ª|å®Œæ•´æ”¯æŒ|å®Œå…¨å…¼å®¹|é›¶é…ç½®|high performance|production-ready|"
    r"fully compatible|zero-config|100%",
    re.IGNORECASE,
)
LINK = re.compile(r"!?\[[^\]\n]*\]\(([^)\n]+)\)")
LOCALE_KEY = re.compile(r"^([A-Za-z0-9_-]+)\s*=", re.MULTILINE)


def visible_text(text: str) -> str:
    """Remove fenced blocks and inline code before content checks."""
    body = re.sub(r"(?ms)^[ \t]*```.*?^[ \t]*```[ \t]*$", "", text)
    return re.sub(r"`[^`\n]*`", "", body)


def inspect_markdown(path: Path, errors: list[str]) -> None:
    text = path.read_text(encoding="utf-8")
    relative = path.relative_to(ROOT)
    body = visible_text(text)

    if "\ufffd" in text:
        errors.append(f"{relative}: replacement character found")
    if EMOJI.search(body):
        errors.append(f"{relative}: decorative emoji found")
    if FORBIDDEN_HTML.search(body):
        errors.append(f"{relative}: presentational HTML found")
    if FORBIDDEN_CLAIMS.search(body):
        errors.append(f"{relative}: unsupported performance/compatibility claim found")

    for match in LINK.finditer(body):
        target = match.group(1).strip().split(" ")[0].strip("<>")
        if not target or target.startswith("#"):
            continue
        if re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
            continue
        local = unquote(target.split("#")[0].split("?")[0])
        if not local:
            continue
        resolved = (path.parent / local).resolve()
        try:
            resolved.relative_to(ROOT)
        except ValueError:
            errors.append(f"{relative}: local link escapes repository: {target}")
            continue
        if not resolved.exists():
            errors.append(f"{relative}: broken local link: {target}")


def readme_shape(path: Path) -> tuple[int, list[str], list[int], int]:
    text = path.read_text(encoding="utf-8")
    lines = text.splitlines()
    h1_count = sum(1 for line in lines if line.startswith("# "))
    headings = [line for line in lines if line.startswith("## ")]
    table_rows = [
        line for line in lines if line.strip().startswith("|") and not line.startswith("| ---")
    ]
    table_shape = [line.count("|") for line in table_rows]
    code_fences = sum(1 for line in lines if re.match(r"^[ \t]*```", line))
    return h1_count, headings, table_shape, code_fences


def check_readmes(errors: list[str]) -> None:
    chinese = readme_shape(ROOT / "README.md")
    english = readme_shape(ROOT / "README_EN.md")
    if chinese[0] != 1 or english[0] != 1:
        errors.append("README.md and README_EN.md must each have exactly one H1")
    if len(chinese[1]) != len(english[1]):
        errors.append(
            f"README section count differs: zh={len(chinese[1])}, en={len(english[1])}"
        )
    if chinese[2] != english[2]:
        errors.append("README table shapes differ between Chinese and English")
    if chinese[3] != english[3]:
        errors.append(
            f"README code fence count differs: zh={chinese[3]}, en={english[3]}"
        )


def check_yaml(errors: list[str]) -> int:
    files = sorted(
        path
        for pattern in ("*.yml", "*.yaml")
        for path in (ROOT / ".github").rglob(pattern)
    )
    parsed = 0
    for path in files:
        relative = path.relative_to(ROOT)
        try:
            data = yaml.safe_load(path.read_text(encoding="utf-8"))
        except Exception as exc:  # PyYAML exposes several parser exception types
            errors.append(f"{relative}: invalid YAML: {exc}")
            continue
        parsed += 1
        if not isinstance(data, dict):
            errors.append(f"{relative}: top-level YAML value must be a mapping")
            continue

        if path.parent.name == "ISSUE_TEMPLATE" and path.name in {
            "bug_report.yml",
            "feature_request.yml",
        }:
            for key in ("name", "description", "title", "labels", "body"):
                if key not in data:
                    errors.append(f"{relative}: missing issue-form key {key}")
            ids: set[str] = set()
            for item in data.get("body", []):
                if not isinstance(item, dict) or "type" not in item:
                    errors.append(f"{relative}: malformed issue-form item")
                    continue
                item_id = item.get("id")
                if item_id:
                    if item_id in ids:
                        errors.append(f"{relative}: duplicate issue-form id {item_id}")
                    ids.add(item_id)
                attributes = item.get("attributes", {})
                if item["type"] in {"checkboxes", "dropdown"}:
                    options = attributes.get("options", [])
                    if not options:
                        errors.append(f"{relative}: {item['type']} without options")
                validations = item.get("validations", {})
                if "required" in validations and not isinstance(
                    validations["required"], bool
                ):
                    errors.append(f"{relative}: required must be boolean")
        elif path.name == "config.yml" and path.parent.name == "ISSUE_TEMPLATE":
            if data.get("blank_issues_enabled") is not False:
                errors.append(f"{relative}: blank_issues_enabled must be false")
            links = data.get("contact_links") or []
            if not links:
                errors.append(f"{relative}: contact_links must not be empty")
            for link in links:
                if not str(link.get("url", "")).startswith("https://"):
                    errors.append(f"{relative}: contact link must use https")
        elif path.parent.name == "workflows":
            if not isinstance(data.get("permissions"), dict):
                errors.append(f"{relative}: workflow must declare top-level permissions")
            if "deployctl" in path.read_text(encoding="utf-8"):
                errors.append(f"{relative}: legacy deployctl reference found")
    return parsed


def check_locales(errors: list[str]) -> int:
    locale_files = sorted((ROOT / "locales").glob("*/main.ftl"))
    key_sets: dict[str, set[str]] = {}
    for path in locale_files:
        key_sets[str(path.relative_to(ROOT))] = set(
            LOCALE_KEY.findall(path.read_text(encoding="utf-8"))
        )
    if not key_sets:
        errors.append("no locale files found")
        return 0
    baseline_name, baseline = next(iter(key_sets.items()))
    for name, keys in key_sets.items():
        missing = sorted(baseline - keys)
        extra = sorted(keys - baseline)
        if missing:
            errors.append(f"{name}: missing locale keys compared with {baseline_name}: {missing}")
        if extra:
            errors.append(f"{name}: extra locale keys compared with {baseline_name}: {extra}")
    if "api-demo-key-security" not in baseline:
        errors.append("locales: api-demo-key-security key is missing")
    return len(locale_files)


def main() -> int:
    errors: list[str] = []
    markdown_files = sorted(
        path
        for path in ROOT.rglob("*.md")
        if not any(part in IGNORED_PARTS for part in path.parts)
    )
    for path in markdown_files:
        inspect_markdown(path, errors)
    check_readmes(errors)
    yaml_count = check_yaml(errors)
    locale_count = check_locales(errors)

    if errors:
        for error in errors:
            print(f"ERROR: {error}")
        return 1
    print(
        f"OK: checked {len(markdown_files)} Markdown files, {yaml_count} YAML files, "
        f"{locale_count} locales"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
