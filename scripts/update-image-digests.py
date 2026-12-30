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


def _strip_yaml_comments(text: str) -> str:
    lines: list[str] = []
    for line in text.splitlines():
        if line.lstrip().startswith("#"):
            continue
        lines.append(re.sub(r"\s+#.*$", "", line))
    return "\n".join(lines) + "\n"


def check_dependabot_registries(root: Path = ROOT) -> list[str]:
    """Verify every docker update entry whose Containerfiles reference registry.fedoraproject.org
    declares and links a docker-registry pointing at it."""
    dep_path = root / ".github/dependabot.yml"
    if not dep_path.is_file():
        return []
    text = _strip_yaml_comments(dep_path.read_text(encoding="utf-8"))
    fedora_reg_names: set[str] = set()
    reg_match = re.search(r"^registries:\n((?:(?: {2}.*|[ \t]*)\n)+)", text, re.M)
    if reg_match:
        for block in re.split(r"(?m)^(?= {2}[a-z0-9_-]+:)", reg_match.group(1)):
            name_m = re.match(r"^ {2}([a-z0-9_-]+):", block)
            if not name_m:
                continue
            has_type = re.search(r'^ {4}type:\s*["\']?docker-registry["\']?\s*$', block, re.M)
            has_url = re.search(r'^ {4}url:\s*["\']?(?:https?://)?registry\.fedoraproject\.org/?["\']?\s*$', block, re.M)
            if has_type and has_url:
                fedora_reg_names.add(name_m.group(1))
    problems: list[str] = []
    for entry in re.split(r"(?m)^ {2}- package-ecosystem:\s*", text)[1:]:
        eco_line = entry.splitlines()[0].strip().strip("\"'")
        if eco_line != "docker":
            continue
        dirs: list[str] = []
        dir_m = re.search(r'^ {4}directory:\s*["\']?([^"\'\n]+)["\']?\s*$', entry, re.M)
        if dir_m:
            dirs.append(dir_m.group(1).strip())
        dirs_block = re.search(r"^ {4}directories:\n((?: {6}-\s*.*\n)+)", entry, re.M)
        if dirs_block:
            for item in re.findall(r'^ {6}-\s*["\']?([^"\'\n]+)["\']?\s*$', dirs_block.group(1), re.M):
                dirs.append(item.strip())
        linked: set[str] = set()
        reg_inline = re.search(r"^ {4}registries:\s*(\S.*)$", entry, re.M)
        if reg_inline:
            val = reg_inline.group(1).strip()
            if val.startswith("[") and val.endswith("]"):
                for tok in val[1:-1].split(","):
                    t = tok.strip().strip("\"'")
                    if t:
                        linked.add(t)
            else:
                linked.add(val.strip("\"'"))
        reg_list = re.search(r"^ {4}registries:\s*\n((?: {6}-\s*.*\n)+)", entry, re.M)
        if reg_list:
            for item in re.findall(r'^ {6}-\s*["\']?([^"\'\n]+)["\']?\s*$', reg_list.group(1), re.M):
                linked.add(item.strip())
        for raw_dir in dirs:
            rel_dir = raw_dir.lstrip("/")
            dir_path = root / rel_dir
            uses_fedora = any(
                "registry.fedoraproject.org" in cf.read_text(encoding="utf-8")
                for cf in dir_path.glob("Containerfile*")
                if cf.is_file()
            )
            if not uses_fedora:
                continue
            if not (linked & fedora_reg_names) and not ("*" in linked and fedora_reg_names):
                problems.append(
                    f".github/dependabot.yml: docker entry `/{rel_dir}` references registry.fedoraproject.org "
                    f"without linking a declared docker-registry"
                )
    return problems


def run_check(refs: list[tuple[Path, str, str, str]], *, apply_changes: bool, fetcher=fetch_remote_digest) -> int:
    cache: dict[tuple[str, str], str | None] = {}
    updates = 0
    errors = 0
    for path, image, tag, current in refs:
        key = (image, tag)
        if key not in cache:
            try:
                cache[key] = fetcher(image, tag)
            except Exception as err:
                cache[key] = None
                errors += 1
                print(f"ERROR: failed to query {image}:{tag}: {err}", file=sys.stderr)
                continue
        latest = cache[key]
        if latest is None:
            continue
        if latest != current:
            updates += 1
            rel = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
            print(f"UPDATE {rel}: {image}:{tag} sha256:{current[:12]} -> sha256:{latest[:12]}")
            if apply_changes:
                text = path.read_text(encoding="utf-8")
                path.write_text(replace_digest(text, image, tag, current, latest), encoding="utf-8")
    if errors > 0:
        print(f"{errors} registry lookup(s) failed; digest currency was not established", file=sys.stderr)
        return 1
    if updates == 0:
        print(f"all {len(refs)} pinned image reference(s) match upstream digests")
    elif not apply_changes:
        print(f"{updates} digest update(s) available (re-run with --apply to write them)")
    return 0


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
    dep_problems = check_dependabot_registries(ROOT)
    assert not dep_problems, dep_problems
    import tempfile
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        (tmp / ".github").mkdir()
        (tmp / "ci" / "redis").mkdir(parents=True)
        (tmp / "ci" / "redis" / "Containerfile").write_text(sample, encoding="utf-8")
        # Declared registry not linked to docker entry (and unrelated labels list must not fool check).
        (tmp / ".github" / "dependabot.yml").write_text(
            "version: 2\nregistries:\n  fedora-registry:\n    type: docker-registry\n"
            "    url: https://registry.fedoraproject.org\n"
            "updates:\n  - package-ecosystem: docker\n    directory: /ci/redis\n"
            "    labels:\n      - fedora-registry\n",
            encoding="utf-8",
        )
        planted = check_dependabot_registries(tmp)
        assert len(planted) == 1 and "ci/redis" in planted[0], planted
        # Flow list `registries: [fedora-registry]` must pass.
        (tmp / ".github" / "dependabot.yml").write_text(
            "version: 2\nregistries:\n  fedora-registry:\n    type: docker-registry\n"
            "    url: https://registry.fedoraproject.org\n"
            "updates:\n  - package-ecosystem: docker\n    directory: /ci/redis\n"
            "    registries: [fedora-registry]\n",
            encoding="utf-8",
        )
        assert check_dependabot_registries(tmp) == []
    # A failing registry lookup must be cached (queried once across repeated refs) and return exit code 1.
    calls = 0
    def failing_fetcher(_img: str, _tag: str) -> str:
        nonlocal calls
        calls += 1
        raise urllib.error.URLError("simulated outage")
    fake_refs = [
        (Path("a/Containerfile"), "registry.fedoraproject.org/fedora", "43", old),
        (Path("b/Containerfile"), "registry.fedoraproject.org/fedora", "43", old),
    ]
    assert run_check(fake_refs, apply_changes=False, fetcher=failing_fetcher) == 1
    assert calls == 1, f"expected 1 cached lookup, got {calls}"
    print("self-test passed: image reference matching, digest replacement, error handling, and dependabot registries verified")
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
    return run_check(collect_refs(tracked), apply_changes=apply_changes)


if __name__ == "__main__":
    sys.exit(main())
