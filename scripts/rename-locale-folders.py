#!/usr/bin/env python3
"""Rename a locale's folders to names in its own language and script, and keep every link and listing right (LOC-3).

A folder's name differs by locale (`locales/<locale>/…`), and the folders are matched across locales by their `.locale-peer-id`,
not by name. This renames the folders of one locale, in one step:

  1. renames each folder named in the names file (the `.locale-peer-id` files move with them);
  2. rewrites every relative link in the locale's Markdown so it still reaches the same page (a link to a renamed folder, and a link
     from a renamed folder, both change; a link to another locale is kept pointing at the same file);
  3. rewrites the locale's paths in `llms.json` (`python3 scripts/generate-llms.py` then rewrites `llms.txt`).

The names file is JSON: `{"<en-001 folder>": "<this locale's name for it>"}`, keys such as `for`, `for/chief-executive-officer`,
`topics`, `compare`, `compare/asana`, `path-to-production`; the value is the folder's own name (one segment), not a path. A name may
not contain "/" or be one that another folder at the same level already has. Re-running with the same names changes nothing.

    python3 scripts/rename-locale-folders.py zh-cn names.json
    python3 scripts/rename-locale-folders.py --self-test
"""
import json
import os
import re
import sys
import tempfile
from pathlib import Path
from urllib.parse import quote, unquote

ROOT = Path(__file__).resolve().parent.parent
PEER = ".locale-peer-id"
LINK = re.compile(r"(\]\()([^)\s]+)(\))")


def folders(locale_dir: Path) -> dict[str, str]:
    """{peer id: folder, relative to the locale} for every folder that has a peer id."""
    out = {}
    for root, dirs, files in os.walk(locale_dir):
        dirs.sort()
        if PEER in files and Path(root) != locale_dir:
            out[Path(root, PEER).read_text().strip()] = os.path.relpath(root, locale_dir)
    return out


def plan(locales: Path, locale: str, names: dict[str, str]) -> dict[str, str]:
    """{old folder: new folder} (relative to the locale), parents before children, from the names file's en-001 keys."""
    english = {rel: pid for pid, rel in folders(locales / "en-001").items()}
    mine = folders(locales / locale)
    old_of = {key: mine.get(english.get(key, ""), None) for key in names}
    missing = [k for k, v in old_of.items() if v is None]
    if missing:
        raise SystemExit(f"{locale} has no folder for: {', '.join(missing)}")
    mapping: dict[str, str] = {}
    for key in sorted(names, key=lambda k: k.count("/")):
        if "/" in names[key] or not names[key]:
            raise SystemExit(f"the name for {key} must be one segment: {names[key]!r}")
        old = old_of[key]
        parent_old = old.rsplit("/", 1)[0] if "/" in old else ""
        parent_new = apply(mapping, parent_old)
        new = f"{parent_new}/{names[key]}" if parent_new else names[key]
        mapping[old] = new
    # no two folders may end up with the same path
    seen: dict[str, str] = {}
    for old in mine.values():
        new = apply(mapping, old)
        if new in seen and seen[new] != old:
            raise SystemExit(f"{seen[new]} and {old} would both be called {new}")
        seen[new] = old
    return {o: n for o, n in mapping.items() if o != n}


def apply(mapping: dict[str, str], rel: str) -> str:
    """The new relative path of `rel` (a folder or a file below one): the longest renamed folder prefix is replaced."""
    best = ""
    for old in mapping:
        if (rel == old or rel.startswith(old + "/")) and len(old) > len(best):
            best = old
    return mapping[best] + rel[len(best):] if best else rel


def rewrite_links(repo: Path, locale: str, mapping: dict[str, str]) -> int:
    """Rewrite the relative links in the locale's Markdown. Returns how many links changed."""
    base = repo / "locales" / locale
    changed = 0
    for md in sorted(base.rglob("*.md")):
        if md.is_symlink():
            continue
        old_file = md.relative_to(repo).as_posix()                     # locales/<locale>/old/…/index.md
        rel_file = md.relative_to(base).as_posix()
        new_file = f"locales/{locale}/{apply(mapping, rel_file)}"
        text = md.read_text(encoding="utf-8")

        def fix(m: re.Match) -> str:
            nonlocal changed
            url = m.group(2)
            if url.startswith("#") or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", url) or url.startswith("//"):
                return m.group(0)
            path, hash_, frag = url.partition("#")
            if path == "":
                return m.group(0)
            target = os.path.normpath(os.path.join(os.path.dirname(old_file), unquote(path))).replace(os.sep, "/")
            prefix = f"locales/{locale}/"
            if target.startswith(prefix):
                target = prefix + apply(mapping, target[len(prefix):])
            new_rel = os.path.relpath(target, os.path.dirname(new_file)).replace(os.sep, "/")
            if path.endswith("/") and not new_rel.endswith("/"):
                new_rel += "/"
            new_rel = "/".join(quote(s, safe="@:+,;=&$~!*'()%-._") if re.search(r"[^\x00-\x7f]", s) is None else s for s in new_rel.split("/"))
            new_url = new_rel + (hash_ + frag if hash_ else "")
            if new_url != url:
                changed += 1
            return m.group(1) + new_url + m.group(3)

        new_text = LINK.sub(fix, text)
        if new_text != text:
            md.write_text(new_text, encoding="utf-8")
    return changed


def rename(repo: Path, locale: str, mapping: dict[str, str]) -> None:
    base = repo / "locales" / locale
    # shortest paths first: a parent moves with its children, then each child takes its new last segment
    for old in sorted(mapping, key=lambda p: p.count("/")):
        parent_old = old.rsplit("/", 1)[0] if "/" in old else ""
        current = apply({k: v for k, v in mapping.items() if k.count("/") < old.count("/")}, old)
        target = base / (apply({k: v for k, v in mapping.items() if k.count("/") < old.count("/")}, parent_old) + "/" if parent_old else "") / Path(mapping[old]).name
        if (base / current) != target:
            os.rename(base / current, target)


def update_llms(repo: Path, locale: str, mapping: dict[str, str]) -> int:
    p = repo / "llms.json"
    if not p.exists():
        return 0
    text = p.read_text(encoding="utf-8")
    n = 0
    prefix = f"locales/{locale}/"

    def fix(m: re.Match) -> str:
        nonlocal n
        path = m.group(1)
        new = prefix + apply(mapping, path[len(prefix):])
        n += new != path
        return f'"path": "{new}"'

    text = re.sub(r'"path": "(' + re.escape(prefix) + r'[^"]*)"', fix, text)
    p.write_text(text, encoding="utf-8")
    return n


def run(repo: Path, locale: str, names: dict[str, str]) -> tuple[int, int, int]:
    mapping = plan(repo / "locales", locale, names)
    if not mapping:
        return 0, 0, 0
    links = rewrite_links(repo, locale, mapping)
    rename(repo, locale, mapping)
    listed = update_llms(repo, locale, mapping)
    return len(mapping), links, listed


def self_test() -> int:
    with tempfile.TemporaryDirectory() as d:
        repo = Path(d)
        for loc in ("en-001", "xx-001"):
            b = repo / "locales" / loc
            for rel, pid in (("for", "a" * 32), ("for/boss", "b" * 32), ("path", "c" * 32), ("topics", "d" * 32), ("topics/t1", "e" * 32)):
                (b / rel).mkdir(parents=True, exist_ok=True)
                (b / rel / PEER).write_text(pid + "\n")
        b = repo / "locales" / "xx-001"
        (b / "path" / "index.md").write_text("# Path\n")
        (b / "for" / "boss" / "index.md").write_text("[the path](../../path/index.md) and [t1](../../topics/t1/index.md#frag) and [other](../../../en-001/for/boss/index.md)\n")
        (b / "topics" / "t1" / "index.md").write_text("[boss](../../for/boss/index.md)\n")
        (repo / "llms.json").write_text('{"x": [{"path": "locales/xx-001/for/boss/index.md"}, {"path": "locales/en-001/for/boss/index.md"}]}')
        names = {"for": "FOR", "for/boss": "BOSS", "path": "PATH", "topics": "T"}
        counts = run(repo, "xx-001", names)
        assert counts[0] == 4, counts
        assert (b / "FOR" / "BOSS" / "index.md").exists() and (b / "PATH" / "index.md").exists() and (b / "T" / "t1" / "index.md").exists()
        got = (b / "FOR" / "BOSS" / "index.md").read_text()
        assert got == "[the path](../../PATH/index.md) and [t1](../../T/t1/index.md#frag) and [other](../../../en-001/for/boss/index.md)\n", got
        assert (b / "T" / "t1" / "index.md").read_text() == "[boss](../../FOR/BOSS/index.md)\n"
        assert "locales/xx-001/FOR/BOSS/index.md" in (repo / "llms.json").read_text() and "locales/en-001/for/boss/index.md" in (repo / "llms.json").read_text()
        assert (b / "FOR" / PEER).read_text().strip() == "a" * 32
        assert run(repo, "xx-001", names) == (0, 0, 0), "re-running should change nothing"
        try:
            run(repo, "xx-001", {"for": "a/b"})
        except SystemExit:
            pass
        else:
            raise AssertionError("a name with a slash was accepted")
        try:
            run(repo, "xx-001", {"nope": "x"})
        except SystemExit:
            pass
        else:
            raise AssertionError("an unknown key was accepted")
    print("self-test: ok (4 folders renamed, their links and the llms.json paths followed, a link to another locale kept, a re-run changed nothing)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    locale, names_file = sys.argv[1], sys.argv[2]
    folders_renamed, links, listed = run(ROOT, locale, json.loads(Path(names_file).read_text(encoding="utf-8")))
    print(f"{locale}: {folders_renamed} folder(s) renamed, {links} link(s) rewritten, {listed} llms.json path(s) updated")
    return 0


if __name__ == "__main__":
    sys.exit(main())
