#!/usr/bin/env python3
"""Check or propose SHA-256 digest updates for pinned external OCI images across the repository.

Uses only Python stdlib urllib against OCI Distribution v2 endpoints (anonymous token exchange).
Never invokes Docker or any Google service.

Usage:
    python3 scripts/update-image-digests.py --dry-run
    python3 scripts/update-image-digests.py --apply
    python3 scripts/update-image-digests.py --self-test
"""
from __future__ import annotations

import hashlib
import json
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PINNED_IMAGE_RE = re.compile(
    r"\b((?:registry\.fedoraproject\.org|quay\.io|ghcr\.io)/[a-z0-9._/-]+):([a-zA-Z0-9._-]+)@sha256:([0-9a-f]{64})\b"
)
ACCEPT_HEADERS = ", ".join([
    "application/vnd.oci.image.index.v1+json",
    "application/vnd.docker.distribution.manifest.list.v2+json",
    "application/vnd.oci.image.manifest.v1+json",
    "application/vnd.docker.distribution.manifest.v2+json",
])


def fetch_remote_digest(image: str, tag: str) -> str:
    registry, repo = image.split("/", 1)
    url = f"https://{registry}/v2/{repo}/manifests/{tag}"
    req = urllib.request.Request(url, headers={"Accept": ACCEPT_HEADERS, "User-Agent": "ppm-digest-check/1.0"})
    try:
        with urllib.request.urlopen(req, timeout=20) as resp:
            body = resp.read()
            digest = resp.headers.get("Docker-Content-Digest")
    except urllib.error.HTTPError as err:
        if err.code != 401:
            raise
        challenge = err.headers.get("WWW-Authenticate", "")
        params = dict(re.findall(r'(\w+)="([^"]+)"', challenge))
        token_url = (
            f"{params['realm']}?service={urllib.parse.quote(params.get('service', ''))}"
            f"&scope={urllib.parse.quote(params.get('scope', ''))}"
        )
        with urllib.request.urlopen(token_url, timeout=20) as tresp:
            tok_data = json.loads(tresp.read())
        token = tok_data.get("token") or tok_data.get("access_token")
        req2 = urllib.request.Request(
            url,
            headers={"Accept": ACCEPT_HEADERS, "Authorization": f"Bearer {token}", "User-Agent": "ppm-digest-check/1.0"},
        )
        with urllib.request.urlopen(req2, timeout=20) as resp:
            body = resp.read()
            digest = resp.headers.get("Docker-Content-Digest")
    if not digest:
        digest = "sha256:" + hashlib.sha256(body).hexdigest()
    return digest.removeprefix("sha256:")


def collect_refs(paths: list[Path]) -> list[tuple[Path, str, str, str]]:
    found: list[tuple[Path, str, str, str]] = []
    for p in paths:
        if not p.is_file():
            continue
        try:
            text = p.read_text(encoding="utf-8")
        except UnicodeDecodeError:
            continue
        for m in PINNED_IMAGE_RE.finditer(text):
            found.append((p, m.group(1), m.group(2), m.group(3)))
    return found


def replace_digest(text: str, image: str, tag: str, old: str, new: str) -> str:
    return text.replace(f"{image}:{tag}@sha256:{old}", f"{image}:{tag}@sha256:{new}")


def self_test() -> int:
    old = "a" * 64
    new = "b" * 64
    sample = f"FROM registry.fedoraproject.org/fedora:43@sha256:{old} AS b\n"
    matches = list(PINNED_IMAGE_RE.finditer(sample))
    assert len(matches) == 1
    assert matches[0].group(1) == "registry.fedoraproject.org/fedora"
    assert matches[0].group(2) == "43"
    assert matches[0].group(3) == old
    updated = replace_digest(sample, "registry.fedoraproject.org/fedora", "43", old, new)
    assert f":43@sha256:{new}" in updated and old not in updated
    print("self-test passed: image reference matching and digest replacement verified")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()
    apply_changes = "--apply" in sys.argv[1:]
    tracked = [
        ROOT / f
        for f in subprocess.run(
            ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, text=True, check=True
        ).stdout.split("\0")
        if f and (
            Path(f).name.startswith("Containerfile")
            or f.endswith((".yaml", ".yml"))
            or f.startswith("tests/")
            or f.startswith("project-portfolio-management-service-with-rust/tests/")
        )
    ]
    refs = collect_refs(tracked)
    cache: dict[tuple[str, str], str] = {}
    updates = 0
    for path, image, tag, current in refs:
        key = (image, tag)
        if key not in cache:
            try:
                cache[key] = fetch_remote_digest(image, tag)
            except Exception as err:
                print(f"WARN: failed to query {image}:{tag}: {err}", file=sys.stderr)
                continue
        latest = cache[key]
        if latest != current:
            updates += 1
            rel = path.relative_to(ROOT)
            print(f"UPDATE {rel}: {image}:{tag} sha256:{current[:12]} -> sha256:{latest[:12]}")
            if apply_changes:
                text = path.read_text(encoding="utf-8")
                path.write_text(replace_digest(text, image, tag, current, latest), encoding="utf-8")
    if updates == 0:
        print(f"all {len(refs)} pinned image reference(s) match upstream digests")
    elif not apply_changes:
        print(f"{updates} digest update(s) available (re-run with --apply to write them)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
