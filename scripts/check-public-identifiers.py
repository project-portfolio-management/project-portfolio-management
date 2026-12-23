#!/usr/bin/env python3
"""Fail if a tracked file holds a private identifier (RE-30; spec/07 NFR-5, "A public repository holds no private identifiers").

This repository is public. gitleaks finds credentials; this finds the identifiers it does not look for: a cloud project number,
an organisation, folder or billing-account id, a hosting address before launch (`run.app`), an OAuth client id or secret, a
Workspace customer id, and the email address of a person. It reads every tracked text file, whatever its name (a change cannot
add what the scan would not see), and the names themselves; it says how many files of which kind it left out, and fails on any
other that it cannot read. It cannot read a commit message or a pull request body: the search before each commit stays a person's.

Allowed without a word: an address at a reserved name (`example.com`, `example.org`, `example.net`, any `*.example`, `*.test`,
`*.invalid`, `*.localhost`), a `noreply@` address, and `git@` as the SSH user of github.com, gitlab.com, codeberg.org and
codefloe.com. Anything else is a finding unless `governance/public-identifiers-allow.txt` lists it, one entry a line:

    path | text | reason          (a reason is required; `*` for a path means any file; an entry that matches nothing is an error,
                                   so the list stays honest)

    python3 scripts/check-public-identifiers.py              # scan the tracked files
    python3 scripts/check-public-identifiers.py --self-test  # plant one of each identifier and see it found
"""
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ALLOW_FILE = ROOT / "governance" / "public-identifiers-allow.txt"
# Not scanned: this script (its self-test plants one of each identifier) and the allow-list (each entry quotes what it allows).
SELF = {"scripts/check-public-identifiers.py", "governance/public-identifiers-allow.txt"}
SKIP_SUFFIXES = {
    ".png", ".jpg", ".jpeg", ".gif", ".webp", ".ico", ".woff", ".woff2", ".ttf", ".pdf", ".zip", ".gz", ".jar",
    ".sqlite", ".db", ".wasm", ".mp4", ".mov", ".p12", ".der",
}

PATTERNS = {
    "hosting address (run.app)": re.compile(r"\.run\.app\b"),
    "organisation, folder or billing-account id": re.compile(r"\b(?:organizations|folders|billingAccounts)/[0-9A-Za-z-]{6,}"),
    "OAuth client secret": re.compile(r"GOCSPX-[A-Za-z0-9_-]{10,}"),
    "OAuth client id": re.compile(r"\b[0-9]{8,}-[a-z0-9]{20,}\.apps\.googleusercontent\.com"),
    "billing-account shape": re.compile(r"\b[0-9A-F]{6}-[0-9A-F]{6}-[0-9A-F]{6}\b"),
    "Workspace customer id": re.compile(r"\bC0[0-9a-z]{7}\b"),
    "cloud project id or number": re.compile(r"(?i)\bproject[_ -]?(?:id|number)\b[\"']?\s*[:=]\s*[\"']?[a-z0-9-]*[0-9]{6,}"),
}
EMAIL = re.compile(r"\b([A-Za-z0-9._%+-]+)@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})\b")
RESERVED = re.compile(r"(?:^|\.)(?:example\.(?:com|org|net)|example|test|invalid|localhost)$", re.IGNORECASE)
SSH_HOSTS = {"github.com", "gitlab.com", "codeberg.org", "codefloe.com"}


def email_is_allowed(local: str, domain: str) -> bool:
    domain = domain.lower()
    if RESERVED.search(domain):
        return True
    if local.lower() == "noreply" or domain.endswith("noreply.github.com"):
        return True
    if local == "git" and domain in SSH_HOSTS:
        return True
    return False


def findings_in(text: str) -> list[tuple[int, str, str]]:
    """(line number, kind, matched text) for every identifier in `text` that is not allowed by rule."""
    found = []
    for n, line in enumerate(text.split("\n"), 1):
        for kind, pattern in PATTERNS.items():
            for m in pattern.finditer(line):
                found.append((n, kind, m.group(0)))
        for m in EMAIL.finditer(line):
            if not email_is_allowed(m.group(1), m.group(2)):
                found.append((n, "email address", m.group(0)))
    return found


def read_allow_list() -> tuple[list[tuple[str, str, str]], list[str]]:
    entries, errors = [], []
    if not ALLOW_FILE.exists():
        return entries, errors
    for n, raw in enumerate(ALLOW_FILE.read_text().split("\n"), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = [p.strip() for p in line.split("|")]
        if len(parts) != 3 or not all(parts):
            errors.append(f"{ALLOW_FILE.relative_to(ROOT)}:{n}: an entry is `path | text | reason`, and all three are required")
            continue
        entries.append((parts[0], parts[1], parts[2]))
    return entries, errors


def tracked_files(root: Path, env: dict[str, str] | None = None) -> list[str]:
    """Every tracked name as it is on the disk. Without `-z` git writes a name that is not ASCII in quotes, with escapes, and no
    file has that name: 2,500 files went unread until 2026-12-23 (AU-153)."""
    out = subprocess.run(["git", "ls-files", "-z"], cwd=root, env=env, capture_output=True, check=True).stdout
    return [os.fsdecode(name) for name in out.split(b"\0") if name]


def read_tracked(root: Path, env: dict[str, str] | None = None) -> tuple[list[tuple[str, str]], Counter, list[str]]:
    """(name, text) of each file read; the files left out on purpose, counted by kind; and those that could not be read as text."""
    texts, by_kind, unread = [], Counter(), []
    for name in tracked_files(root, env):
        path = root / name
        if name in SELF:
            by_kind["the scan's own"] += 1
        elif path.is_symlink():
            texts.append((name, os.readlink(path)))
        elif path.is_dir():
            by_kind["submodule"] += 1
        elif path.suffix.lower() in SKIP_SUFFIXES:
            by_kind[path.suffix.lower()] += 1
        else:
            try:
                text = path.read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError) as error:
                unread.append(f"{name} ({type(error).__name__})")
                continue
            # UTF-16 without a mark reads as UTF-8 with a NUL beside each letter, and no pattern would match it.
            if "\0" in text:
                unread.append(f"{name} (NUL bytes)")
            else:
                texts.append((name, text))
    return texts, by_kind, unread


def in_names(names: list[str]) -> list[str]:
    """The findings in the files' names, whatever the file's kind."""
    return [f"{name}: {kind} in the file's name: {matched}" for name in names for _, kind, matched in findings_in(name)]


def scan() -> tuple[list[str], str]:
    entries, errors = read_allow_list()
    used = set()
    problems = errors + in_names(tracked_files(ROOT))
    texts, by_kind, unread = read_tracked(ROOT)
    for rel, text in texts:
        for n, kind, matched in findings_in(text):
            hit = next((i for i, (p, t, _) in enumerate(entries) if p in (rel, "*") and t == matched), None)
            if hit is not None:
                used.add(hit)
                continue
            problems.append(f"{rel}:{n}: {kind}: {matched}")
    for i, (p, t, _) in enumerate(entries):
        if i not in used:
            problems.append(f"{ALLOW_FILE.relative_to(ROOT)}: the entry `{p} | {t}` matches nothing; remove it")
    kinds = ", ".join(f"{count} {kind}" for kind, count in sorted(by_kind.items()))
    problems += [f"{name}: cannot be read as UTF-8 text; convert it, or add its kind to SKIP_SUFFIXES" for name in unread]
    return problems, f"read {len(texts)} files; not read by kind: {kinds or 'none'}"


def self_test() -> int:
    planted = {
        "hosting address (run.app)": "see https://roadmaps-abc.a.run.app/x",
        "organisation, folder or billing-account id": "gcloud --organization organizations/123456789012",
        "OAuth client secret": "secret GOCSPX-abcdefghijklmnop12",
        "OAuth client id": "id 123456789012-abcdefghijklmnopqrstuv.apps.googleusercontent.com",
        "billing-account shape": "billing 01A2B3-C4D5E6-F7A8B9",
        "Workspace customer id": "customer C03abcd12",
        "cloud project id or number": 'project_id = "my-proj-1234567"',
        "email address": "approver: someone@dhcw.example.org.uk",
    }
    for kind, line in planted.items():
        kinds = {k for _, k, _ in findings_in(line)}
        assert kind in kinds, f"not found: {kind} in {line!r} (found {kinds})"
    allowed = ["a@example.com", "b@host.example", "c@x.test", "d@y.invalid", "e@localhost.localhost", "noreply@anthropic.com",
               "git@github.com:org/repo.git", "1234567@users.noreply.github.com"]
    for line in allowed:
        assert not findings_in(line), f"wrongly found: {line!r} -> {findings_in(line)}"
    assert not findings_in("rust-toolchain@1.120.0 and @types/node@26.0.0"), "a version was taken for an address"
    assert len(in_names(["cv/someone@dhcw.example.org.uk.pdf", "cv/one.pdf"])) == 1, "a name is not read"
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        # A hook's GIT_DIR would lead these commands to the real repository (0a07ad92).
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        name = "cyfieithiad-tŷ-日本.md"
        (root / name).write_text(planted["email address"], encoding="utf-8")
        (root / "latin-1.txt").write_bytes("tŷ, café".replace("ŷ", "y").encode("latin-1"))
        (root / "utf-16.txt").write_bytes(planted["email address"].encode("utf-16-le"))
        (root / "a.png").write_bytes(b"\x89PNG")
        subprocess.run(["git", "init", "--quiet"], cwd=root, env=env, check=True)
        subprocess.run(["git", "add", "."], cwd=root, env=env, check=True)
        texts, by_kind, unread = read_tracked(root, env)
        read = {os.path.normpath(n): t for n, t in texts}
        assert len(read) == 1 and findings_in(next(iter(read.values()))), f"a name that is not ASCII was not read: {read}"
        assert by_kind == {".png": 1}, by_kind
        assert [u.split()[0] for u in sorted(unread)] == ["latin-1.txt", "utf-16.txt"], unread
    print(f"self-test: ok ({len(planted)} planted identifiers found, {len(allowed)} allowed forms passed)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    problems, read = scan()
    print(read)
    if problems:
        print("private identifiers in a public repository (RE-30); move each to the private store, or list it with a reason:")
        for p in problems:
            print("  " + p)
        return 1
    print("no private identifiers in the tracked files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
