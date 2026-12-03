#!/usr/bin/env python3
"""Check the shape of `locales/` (LOC-1; spec/locales.md; the owner's locale standard, 2026-12-03).

Fails on:
  1. a folder under `locales/<locale>/` with no `.locale-peer-id` (the file that tells the site which folder in another locale is
     the same page, so a folder can have a different name in each language);
  2. a `README.md` below a locale's top that is not a symlink to `index.md`;
  3. a peer id that is not 32 lowercase hex digits or appears twice in one locale;
  4. a locale with no `sitemap.xml`.
It *reports*, without failing, the folders of `en-001` that a locale lacks (the nine `compare/` pages, until LOC-4 is done) and a folder
a locale has that `en-001` does not (`en-us/communications`);
`--strict` fails on those too.

    python3 scripts/check-locale-peers.py             # check
    python3 scripts/check-locale-peers.py --strict    # also fail on a folder a locale lacks
    python3 scripts/check-locale-peers.py --self-test
"""
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PEER = ".locale-peer-id"
HEX = re.compile(r"^[0-9a-f]{32}$")


def peers(locale_dir: Path) -> tuple[dict[str, str], list[str]]:
    """{peer id: folder, relative} for a locale, and the folders that have no peer-id file."""
    found, missing = {}, []
    for root, dirs, files in os.walk(locale_dir):
        dirs.sort()
        rel = os.path.relpath(root, locale_dir)
        if PEER in files:
            found.setdefault(Path(root, PEER).read_text().strip(), []).append(rel)
        else:
            missing.append(rel)
    return found, missing


def check(locales: Path, strict: bool = False) -> tuple[list[str], list[str]]:
    errors, notes = [], []
    base = locales / "en-001"
    base_peers, _ = peers(base)
    for locale_dir in sorted(p for p in locales.iterdir() if p.is_dir()):
        name = locale_dir.name
        found, missing = peers(locale_dir)
        for rel in missing:
            errors.append(f"{name}/{rel}: no {PEER}")
        for pid, folders in found.items():
            if not HEX.match(pid):
                errors.append(f"{name}/{folders[0]}: {PEER} is not 32 lowercase hex digits")
            if len(folders) > 1:
                errors.append(f"{name}: the same peer id is in {', '.join(folders)}")
            if pid not in base_peers:
                notes.append(f"{name}/{folders[0]}: a folder with no peer in en-001 (a page only this locale has)")
        for root, _, files in os.walk(locale_dir):
            if "README.md" in files and Path(root) != locale_dir:
                readme = Path(root, "README.md")
                if not (readme.is_symlink() and os.readlink(readme) == "index.md"):
                    errors.append(f"{os.path.relpath(readme, locales)}: not a symlink to index.md")
        if not (locale_dir / "sitemap.xml").exists():
            errors.append(f"{name}: no sitemap.xml")
        lacking = sorted(folders[0] for pid, folders in base_peers.items() if pid not in found)
        if lacking:
            line = f"{name}: lacks {len(lacking)} folder(s) of en-001: {', '.join(lacking)}"
            (errors if strict else notes).append(line)
    return errors, notes


def self_test() -> int:
    with tempfile.TemporaryDirectory() as d:
        loc = Path(d)
        for name in ("en-001", "xx-001"):
            (loc / name / "a").mkdir(parents=True)
            (loc / name / "sitemap.xml").write_text("<urlset/>")
            (loc / name / PEER).write_text("0" * 32 + "\n")
            (loc / name / "a" / PEER).write_text("1" * 32 + "\n")
            (loc / name / "a" / "index.md").write_text("x")
            os.symlink("index.md", loc / name / "a" / "README.md")
        errors, notes = check(loc)
        assert errors == [] and notes == [], (errors, notes)
        (loc / "xx-001" / "b").mkdir()  # a folder with no peer-id file
        assert any("xx-001/b: no" in e for e in check(loc)[0]), "a folder with no peer id was not found"
        (loc / "xx-001" / "b" / PEER).write_text("2" * 32 + "\n")
        assert check(loc)[0] == [] and any("no peer in en-001" in n for n in check(loc)[1]), "an extra folder should be a note"
        (loc / "xx-001" / "b" / PEER).write_text("3" * 32 + "\n")
        (loc / "xx-001" / "c").mkdir()
        (loc / "xx-001" / "c" / PEER).write_text("3" * 32 + "\n")
        assert any("the same peer id" in e for e in check(loc)[0]), "a peer id used twice was not found"
        os.remove(loc / "xx-001" / "c" / PEER)
        (loc / "xx-001" / "c").rmdir()
        os.remove(loc / "xx-001" / "b" / PEER)
        (loc / "xx-001" / "b").rmdir()
        os.remove(loc / "xx-001" / "a" / "README.md")
        (loc / "xx-001" / "a" / "README.md").write_text("copy")
        assert any("not a symlink" in e for e in check(loc)[0]), "a README that is not a symlink was not found"
        os.remove(loc / "xx-001" / "a" / "README.md")
        os.symlink("index.md", loc / "xx-001" / "a" / "README.md")
        os.remove(loc / "xx-001" / "sitemap.xml")
        assert any("no sitemap.xml" in e for e in check(loc)[0]), "a missing sitemap was not found"
        (loc / "xx-001" / "sitemap.xml").write_text("<urlset/>")
        import shutil
        shutil.rmtree(loc / "xx-001" / "a")
        assert check(loc)[0] == [] and check(loc)[1], "a folder a locale lacks should be a note"
        assert check(loc, strict=True)[0], "--strict should fail on a folder a locale lacks"
    print("self-test: ok (a missing peer id, a repeated id, a README that is not a link, a missing sitemap and a missing folder were found)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    errors, notes = check(ROOT / "locales", strict="--strict" in sys.argv)
    for n in notes:
        print("note: " + n)
    if errors:
        print("locales/ is not in shape:")
        for e in errors:
            print("  " + e)
        return 1
    print(f"locales/ is in shape ({len(notes)} note(s): folders a locale lacks, or has that en-001 does not)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
