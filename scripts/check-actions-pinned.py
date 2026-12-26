#!/usr/bin/env python3
"""Fail if a GitHub Actions workflow uses an action, or a file names a container image, that is not pinned.

A tag such as `@v4` can be moved to different code after it is reviewed; a 40-character commit
SHA cannot (WPM-R119, WPM-T194). Write `uses: owner/repo@<sha> # v4` so a person can still read
the version; Dependabot updates both. Local actions (`./...`) and `docker://` references with a
digest are fine.

Container images (service containers in workflows, `image:` in compose files, `FROM` and `COPY --from`
in a Containerfile, a registry name in a script) must carry `@sha256:<digest>` (WPM-T231): a tag moves.

A workflow's `cargo install <crate>` must name an exact `--version x.y.z` and `--locked` (AG-12): without them it takes
whatever was published last.

    python3 scripts/check-actions-pinned.py                  # actions and images
    python3 scripts/check-actions-pinned.py --actions-only   # actions only
    python3 scripts/check-actions-pinned.py --self-test      # plant unpinned installs and see them found
"""
import subprocess
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"^[\w.-]+/[\w./-]+@[0-9a-f]{40}$")


CARGO_INSTALL = re.compile(r"\bcargo\s+(?:[+-]\S+\s+)*(?:install|binstall)(?:\s+(.*))?$")
EXACT = re.compile(r"=?\d+\.\d+\.\d+")
# Options of `cargo install` that take a value, so the value is not read as a crate.
VALUED = {"--version", "--vers", "--root", "--features", "-F", "--profile", "--target", "--target-dir", "--bin", "-j", "--jobs", "--config"}


def unpinned_install(line: str) -> bool:
    """Whether a workflow line installs a crate without one exact version and `--locked` (a crate on the next line counts)."""
    for command in re.split(r"&&|\|\||[;|]", re.sub(r"(^|\s)#.*", "", line)):
        m = CARGO_INSTALL.search(command.strip().strip("\"'"))
        if not m:
            continue
        crates, versions, locked, words = [], [], False, iter((m.group(1) or "").split())
        for word in words:
            name, _, value = word.partition("=")
            if word == "--locked":
                locked = True
            elif name in {"--version", "--vers"}:
                versions.append(value or next(words, ""))
            elif word in VALUED:
                next(words, None)
            elif not word.startswith("-"):
                crate, at, version = word.partition("@")
                crates.append(crate)
                if at:
                    versions.append(version)
        if not locked or len(crates) != 1 or len(versions) != 1 or not EXACT.fullmatch(versions[0]):
            return True
        if any(w.split("=")[0] in {"--git", "--path"} for w in (m.group(1) or "").split()):
            return True
    return False


def self_test() -> None:
    good = ["- run: cargo install a --version 1.2.3 --locked", "cargo +nightly install a@1.2.3 --locked # why", "cargo install --locked --version=1.2.3 a", "# cargo install a"]
    bad = [
        "cargo install a --locked",
        "cargo install a --version 1.2 --locked",
        "cargo install a --version 1.2.3",
        "cargo install a --version 1.2.3 --locked && cargo install b",
        "cargo install a@1.2.3 b --locked",
        "cargo install a --locked # --version 1.2.3",
        "cargo --quiet install a",
        "cargo binstall a",
        "cargo install",
        "cargo install --git https://example.org/a --version 1.2.3 --locked a",
    ]
    assert not [x for x in good if unpinned_install(x)]
    assert not [x for x in bad if not unpinned_install(x)]
    print("self-test passed")


IMAGE_KEY = re.compile(r"^\s*(?:image:|-\s+&\w+)\s*[\"']?([^\s\"']+)")
FROM = re.compile(r"^FROM\s+(?:--platform=\S+\s+)?(\S+)(?:\s+AS\s+(\S+))?", re.IGNORECASE)
COPY_FROM = re.compile(r"--from=(\S+)")
REGISTRY = re.compile(r"\b((?:docker\.io|quay\.io|ghcr\.io|registry\.fedoraproject\.org)/[\w./:@-]+)")
DIGEST = "@sha256:"
GENERIC_IMAGE = re.compile(r'GenericImage::new\(\s*"([^"]+)"\s*,\s*"([^"]+)"')


def unpinned_images() -> list[str]:
    """Every container image reference in a tracked file that has no digest."""
    files = subprocess.run(
        ["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, text=True, check=True
    ).stdout.split("\0")
    bad = []
    for name in files:
        path = ROOT / name
        if not path.is_file() or path.suffix in {".md", ".json", ".lock", ".svg", ".png"}:
            continue
        try:
            lines = path.read_text().splitlines()
        except UnicodeDecodeError:
            continue
        stages: set[str] = set()
        full_text = "\n".join(lines)
        if path.suffix == ".rs":
            for m in GENERIC_IMAGE.finditer(full_text):
                ref = f"{m.group(1)}:{m.group(2)}"
                if DIGEST not in ref:
                    ln = full_text.count("\n", 0, m.start()) + 1
                    bad.append(f"{name}:{ln}: image {ref} has no @sha256 digest")
            continue
        for number, line in enumerate(lines, 1):
            refs = []
            if path.suffix in {".yml", ".yaml"} and (m := IMAGE_KEY.match(line)):
                refs.append(m.group(1))
            if path.name.startswith("Containerfile") or path.name.startswith("Dockerfile"):
                if m := FROM.match(line):
                    if m.group(1) not in stages and m.group(1).lower() != "scratch":
                        refs.append(m.group(1))
                    if m.group(2):
                        stages.add(m.group(2))
                if m := COPY_FROM.search(line):
                    if "/" in m.group(1) and m.group(1) not in stages:
                        refs.append(m.group(1))
            elif path.suffix == ".sh":
                refs += REGISTRY.findall(line)
            for ref in refs:
                # `$VAR` is resolved elsewhere, `*alias` points at an anchor checked where it is defined, and
                # `name:local` is an image the same compose file builds itself.
                if "$" in ref or ref.startswith("*") or ref.endswith(":local") or DIGEST in ref:
                    continue
                bad.append(f"{name}:{number}: image {ref} has no @sha256 digest")
    return bad


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    bad = []
    # The root's workflows, and the site's, which runs in the repository it is exported to.
    folders = (ROOT / ".github", ROOT / "project-portfolio-management.github.io" / ".github")
    for path in sorted(p for folder in folders for p in folder.rglob("*.y*ml")):
        for number, line in enumerate(path.read_text().splitlines(), 1):
            if unpinned_install(line):
                bad.append(f"{path.relative_to(ROOT)}:{number}: cargo install needs one crate, an exact --version and --locked")
            m = USES.match(line)
            if not m:
                continue
            ref = m.group(1)
            if ref.startswith("./") or re.search(r"^docker://.+@sha256:[0-9a-f]{64}$", ref):
                continue
            if not PINNED.match(ref):
                bad.append(f"{path.relative_to(ROOT)}:{number}: {ref} is not pinned to a commit SHA")
    actions_only = "--actions-only" in sys.argv[1:]
    if not actions_only:
        bad += unpinned_images()
    for line in bad:
        print(line)
    print(("all actions and tools are pinned" if actions_only else "all actions, tools and images are pinned") if not bad else f"{len(bad)} unpinned reference(s)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
