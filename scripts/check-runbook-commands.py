#!/usr/bin/env python3
"""Fail if a guide's Compose commands do something else than they say.

1. A command in the `api` container of the Compose stack without `--no-deps` (AU-184).

`api` depends on the one-shot `migrate` job, so `podman compose run --rm api ...` applies every pending migration before the
command itself starts, even when the command only looks (`db status`, `check`, a dry run). With `--no-deps` it does not. Where the
migrations are wanted, a document says so by name: `podman compose run --rm migrate`.

2. A code block that checks out a version and starts the stack without building or pulling in between (AU-131). A local image has the
same name for every version, so the one that starts would be the one that was there. The version is written `vX.Y.Z`: a real number goes
out of date, and is then copied over a newer database.

3. A command that the service does not have (AU-186): the guides told readers to run `doctor` and `version`, which it refuses.

4. A `cargo test --test NAME` whose target does not exist (AU-187): each Rust project has one integration-test binary, and a former binary is a
module of it (`--test main NAME::`).

    python3 scripts/check-runbook-commands.py              # check every document in the repository
    python3 scripts/check-runbook-commands.py --self-test  # plant such a command and see it found
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Records of what was done or found, not instructions.
HISTORY = re.compile(r"(^|/)(CHANGELOG|tasks|plan)\.md$|^docs/audits/")
# `compose run`, its options (some take a value; a line may end in a backslash or simply wrap), then the service.
VALUE = r"(?:-[evuwp]|--(?:env|volume|user|workdir|publish|entrypoint|name|label))"
RUN = re.compile(rf"compose\s+(?:(?:-f|--profile|-p|--env-file)\s+\S+\s+)*run((?:\s+(?:{VALUE}\s+\S+|-\S+|\\))*)\s+(api(?:-[a-z-]+)?)(?=[\s`]|$)")


def problems(text: str) -> list[int]:
    """The line numbers of the commands that would run the migrations first."""
    return [text.count("\n", 0, m.start()) + 1 for m in RUN.finditer(text) if "--no-deps" not in m.group(1).split()]


BLOCK = re.compile(r"^```sh\n(.*?)^```", re.M | re.S)
CHECKOUT = re.compile(r"\bgit checkout v(\S+)")


def checkout_problems(text: str) -> list[tuple[int, str]]:
    """The line numbers of the version checkouts that lead to the wrong version, each with what is wrong."""
    found = []
    for block in BLOCK.finditer(text):
        for m in CHECKOUT.finditer(block.group(1)):
            line = text.count("\n", 0, block.start(1) + m.start()) + 1
            if m.group(1) != "X.Y.Z":
                found.append((line, f"names v{m.group(1)}: write vX.Y.Z"))
            after = "\n".join(l.split("#")[0] for l in block.group(1)[m.end():].split("\n"))
            start = re.search(r"\bcompose\s[^\n]*\b(?:up|run)\b", after)
            fresh = re.search(r"\bcompose\s[^\n]*(?:\b(?:build|pull)\b|--build\b)", after)
            if start and (not fresh or fresh.start() > start.start()):
                found.append((line, "starts the stack without building or pulling the version checked out"))
    return found


# The subcommands of the binary (axa's, src/bin/main.rs), called through the container or as `<service>`.
COMMANDS = {"start", "db", "task", "check", "health", "help"}
COMMAND = re.compile(r"(?:<service>|/app/project-portfolio-management)(?:\s+\\)?\s+([a-z][a-z-]*)\b")


def unknown_commands(text: str) -> list[tuple[int, str]]:
    """The line numbers and names of the commands that the service does not have."""
    return [(text.count("\n", 0, m.start()) + 1, m.group(1)) for m in COMMAND.finditer(text) if m.group(1) not in COMMANDS]


TEST = re.compile(r"\bcargo (?:nextest run|test|llvm-cov)\b[^`\n]*?--test[ =]([a-z_0-9]+)")
# The service specification's record of a run in August 2026, when these were binaries.
RECORDED = {("project-portfolio-management-service-with-rust/spec/index.md", "otlp_export")}


def test_targets() -> set[str]:
    """The integration-test targets that the Rust projects declare (`autotests` is off in each)."""
    return {name for manifest in ROOT.glob("project-portfolio-management-*/Cargo.toml")
            for name in re.findall(r'^\[\[test\]\]\nname = "([^"]+)"', manifest.read_text(encoding="utf-8"), re.M)}


def unknown_tests(text: str, targets: set[str]) -> list[tuple[int, str]]:
    """The line numbers and names of the test targets that do not exist."""
    return [(text.count("\n", 0, m.start()) + 1, m.group(1)) for m in TEST.finditer(text) if m.group(1) not in targets]


def self_test() -> int:
    assert "main" in test_targets(), "the manifests declare no test target"
    assert unknown_tests("a\n`cargo test --features x --test old -- --ignored`", {"main"}) == [(2, "old")], "a missing test target was not found"
    assert unknown_tests("`cargo test --test main old::` and `node --test tests/unit/`", {"main"}) == []
    assert unknown_commands("a\n`<service> doctor --config`") == [(2, "doctor")], "an unknown command was not found"
    assert unknown_commands("```sh\npodman compose exec api /app/project-portfolio-management version   # x\n```\n") == [(2, "version")]
    assert unknown_commands("`<service> --version` and `<service> db status`; `<service>` is the binary") == []
    for bad in (
        "podman compose run --rm api /app/x db status",
        "in the image, `podman compose run --rm api\n/app/x task retention_purge`",
        "docker compose -f compose.yaml run --rm -v \"$PWD:/exports\" \\\n  api /app/x",
        "podman compose run --rm migrate\npodman compose run --rm api-dev-insecure /app/x",
    ):
        assert len(problems(bad)) == 1, f"not found: {bad!r}"
    for good in (
        "podman compose run --rm --no-deps api /app/x db status",
        "podman compose run --rm --no-deps -v \"$PWD:/exports\" api /app/x",
        "podman compose run --rm migrate   # then start the api",
        "podman compose up -d --wait api",
    ):
        assert problems(good) == [], f"wrongly found: {good!r}"
    assert problems("one\ntwo\npodman compose run --rm api x") == [3], "the line number is wrong"
    plant = "```sh\ngit checkout {}\n{}podman compose up -d --wait api\n```\n"
    assert checkout_problems(plant.format("vX.Y.Z", "podman compose build\n")) == [], "a build was not seen"
    assert checkout_problems(plant.format("vX.Y.Z", "")) == [
        (2, "starts the stack without building or pulling the version checked out")
    ], "a start without a build was not found"
    assert len(checkout_problems(plant.format("vX.Y.Z", "# podman compose build\n"))) == 1, "a comment was taken for a build"
    assert checkout_problems(plant.format("v1.2.3", "podman compose build\n")) == [(2, "names v1.2.3: write vX.Y.Z")]
    print("self-test: ok (planted commands without --no-deps, and checkouts without a build, and they were found)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    listed = subprocess.run(["git", "ls-files", "-z", "*.md"], cwd=ROOT, check=True, capture_output=True, text=True).stdout
    bad, targets = 0, test_targets()
    for name in filter(None, listed.split("\0")):
        if HISTORY.search(name) or not (ROOT / name).is_file():
            continue
        text = (ROOT / name).read_text(encoding="utf-8")
        for line in problems(text):
            print(f"{name}:{line}: `compose run` of the api service without --no-deps applies the migrations first")
            bad += 1
        for line, what in checkout_problems(text):
            print(f"{name}:{line}: {what}")
            bad += 1
        for line, target in unknown_tests(text, targets):
            if (name, target) not in RECORDED:
                print(f"{name}:{line}: there is no test target `{target}`: `--test main {target}::`")
                bad += 1
        for line, command in unknown_commands(text):
            print(f"{name}:{line}: the service has no command `{command}`")
            bad += 1
    if bad:
        return 1
    print("no document runs the migrations by looking, starts another version than it checks out, or names a command or test that is not there")
    return 0


if __name__ == "__main__":
    sys.exit(main())
