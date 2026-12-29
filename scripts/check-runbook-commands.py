#!/usr/bin/env python3
"""Fail if a guide's Compose commands do something else than they say.

1. A command in the `api` container of the Compose stack without `--no-deps` (AU-184).

`api` depends on the one-shot `migrate` job, so `podman compose run --rm api ...` applies every pending migration before the
command itself starts, even when the command only looks (`db status`, `check`, a dry run). With `--no-deps` it does not. Where the
migrations are wanted, a document says so by name: `podman compose run --rm migrate`.

2. A code block that checks out a version and starts the stack without building or pulling, in between, every image that it starts (AU-131). A
local image has the same name for every version, so the one that starts would be the one that was there; `start` and `restart` even start the
containers that were there. A service that the check does not know, or cannot read (`$SERVICE`), counts as all of them. The version is written `vX.Y.Z`: a real number goes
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
# One word of a command: quoted parts may hold spaces. A backtick ends inline code; a backslash at a line's end joins the next line.
WORD = re.compile(r"""(?:[ \t]|\\\n[ \t]*)*((?:"(?:[^"\\]|\\.)*"|'[^']*'|\\[^\n]|[^\s"'`\\|;&])+)""")
REDIRECT = re.compile(r"\d*[<>]")
# The options that take a value, for `compose` itself and for its subcommands. Any may be written `--name=value`.
GLOBAL = {"-f", "--file", "-p", "--project-name", "--profile", "--env-file", "--project-directory", "--parallel", "--ansi", "--progress"}
TAKES = {
    "run": {"-e", "--env", "--env-from-file", "-v", "--volume", "-u", "--user", "-w", "--workdir", "-p", "--publish", "--entrypoint", "--name", "-l", "--label",
            "--pull", "--cap-add", "--cap-drop"},
    "up": {"--scale", "-t", "--timeout", "--wait-timeout", "--attach", "--no-attach", "--exit-code-from", "--pull"},
    "create": {"--scale", "--pull"},
    "build": {"--build-arg", "-m", "--memory", "--ssh", "--builder", "--progress"},
    "pull": {"--policy"},
    "start": {"--wait-timeout"},
    "restart": {"-t", "--timeout"},
}
FENCE = re.compile(r"^([ \t]*)(```+|~~~+)[^\n]*\n(.*?)^[ \t]*\2[ \t]*$", re.M | re.S)


def compose_commands(text: str) -> list[tuple[int, set[str], str, list[str], list[str]]]:
    """Each `compose` command: its place, its profiles, the subcommand, and the subcommand's options and other words."""
    fences = [(m.start(3), m.end(3)) for m in FENCE.finditer(text)]
    found = []
    for m in re.finditer(r"\bcompose\b(?=[ \t\n\\])", text):
        words, at = [], m.end()
        fenced = any(a <= m.start() < b for a, b in fences)
        while w := WORD.match(text, at):
            if w.group(1).startswith("#") or REDIRECT.match(w.group(1)):
                break
            words.append(re.sub(r"""^(["'])(.*)\1$""", r"\2", w.group(1), flags=re.S))
            at = w.end()
            # Inline code may simply wrap; in a block the line's end is the command's.
            if not fenced and re.match(r"[ \t]*\n[ \t]*[^\s]", text[at:]):
                at += re.match(r"\s*", text[at:]).end()
        profiles, options, plain, command = set(), [], [], ""
        rest = iter(words)
        for w in rest:
            takes = TAKES.get(command, set()) if command else GLOBAL
            value = next(rest, "") if w in takes else w.partition("=")[2]
            if w.startswith("-") and not (command == "run" and plain):
                options.append(w)
                if w.partition("=")[0] == "--profile":
                    profiles.add(value.strip("\"'"))
            elif not command:
                command = w
            else:
                plain.append(w)
        found.append((m.start(), profiles, command, options, plain))
    return found


def line_of(text: str, at: int) -> int:
    return text.count("\n", 0, at) + 1


def problems(text: str) -> list[int]:
    """The line numbers of the commands that would run the migrations first."""
    return [line_of(text, at) for at, _, command, options, plain in compose_commands(text)
            if command == "run" and plain and re.fullmatch(r"api(-[a-z-]+)?", plain[0]) and "--no-deps" not in options]


CHECKOUT = re.compile(r"\bgit\s+(?:-C\s+\S+\s+)?(?:checkout|switch)\b(?=[ \t\\])")
VERSION = re.compile(r"(?:refs/)?(?:tags/)?(?:v([0-9X].*)|\$.+)")
# The images that Compose builds from the checkout (the service's may be pulled), and what a service cannot start without.
IMAGE = {"postgres": "postgres", "redis": "redis", "migrate": "api", "api": "api", "api-dev-insecure": "api", "ui": "ui", "seed": "ui"}
DATA = {"postgres", "redis"}
CORE = DATA | {"api"}
NEEDS = {"migrate": DATA, "api": CORE, "api-dev-insecure": CORE, "ui": CORE, "seed": CORE}
# The services whose image is not built here.
FOREIGN = {"mail"}


def images(names: list[str], profiles: set[str], unknown: set[str]) -> set[str]:
    """The images of the services named, or of all that the profiles start. A name that is not known counts as `unknown`."""
    if not names:
        return CORE | ({"ui"} if profiles & {"ui", "demo"} else set())
    return set().union(*({IMAGE[n]} if n in IMAGE else set() if n in FOREIGN else unknown for n in names))


def checkouts(body: str) -> list[tuple[int, int, str]]:
    """The checkouts of a version: where each begins and ends, and the version (without its v; X.Y.Z if a variable holds it)."""
    found = []
    for m in CHECKOUT.finditer(body):
        words, at = [], m.end()
        while (w := WORD.match(body, at)) and not REDIRECT.match(w.group(1)):
            words.append(w.group(1).strip("\"'"))
            at = w.end()
        if "--" in words[:-1]:  # files out of a version, not the version
            continue
        rest = iter(words)
        for w in rest:
            if w in ("-b", "-B", "-c", "-C", "--orphan"):
                next(rest, "")  # the name of a new branch
            elif v := VERSION.fullmatch(w):
                found.append((m.start(), at, v.group(1) or "X.Y.Z"))
                break
    return found


def checkout_problems(text: str) -> list[tuple[int, str]]:
    """The line numbers of the version checkouts that lead to the wrong version, each with what is wrong."""
    found = []
    everything = set(IMAGE.values())
    for block in FENCE.finditer(text):
        # A comment keeps its length, so that the places stay right.
        body = re.sub(r"(?:(?<=\s)|^)#[^\n]*", lambda m: " " * len(m.group()), block.group(3), flags=re.M)
        for start, end, version in checkouts(body):
            line = line_of(text, block.start(3) + start)
            if version != "X.Y.Z":
                found.append((line, f"names v{version}: write vX.Y.Z"))
            fresh: set[str] = set()  # the images of this version, and those whose containers are
            made: set[str] = set()
            for _, profiles, command, options, plain in compose_commands("```\n" + body[end:] + "\n```"):
                plain = [n.removesuffix("-demo") for n in plain]
                if command == "build":
                    fresh |= images(plain, profiles, set())
                elif command == "pull":
                    fresh |= images(plain, profiles, set()) & {"api"}
                elif command in ("start", "restart"):
                    if images(plain, profiles, everything) - made:
                        found.append((line, f"`{command}` starts the containers of the version before: use `up`"))
                        break
                elif command in ("up", "run", "create"):
                    names = plain[:1] if command == "run" else plain
                    started = images(names, profiles, everything)
                    if names and "--no-deps" not in options:
                        started |= set().union(*(NEEDS.get(n, set()) for n in names))
                    if "--build" in options:
                        fresh |= started
                    if stale := sorted(started - fresh):
                        found.append((line, f"starts the stack without building or pulling the version checked out ({', '.join(stale)})"))
                        break
                    if command != "run":
                        made |= started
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
        "podman compose --profile=ui run --rm api /app/x",
        "podman compose --env-file=x --file=compose.yaml run --rm api /app/x",
        "podman compose --env-file x run -T --env=A=b api /app/x",
        "```sh\npodman compose run --rm -v \"$PWD/my exports:/exports\" api /app/x\n```",
        "```bash\npodman compose run --rm -e A='b c' api /app/x --no-deps\n```",
        "1. Step:\n\n   ```sh\n   podman compose run --rm \\\n     api /app/x\n   ```",
        'podman compose run --rm "api" /app/x',
        "podman compose run --rm 'api' /app/x > out.txt",
    ):
        assert len(problems(bad)) == 1, f"not found: {bad!r}"
    for good in (
        "podman compose run --rm --no-deps api /app/x db status",
        "podman compose run --rm --no-deps -v \"$PWD:/exports\" api /app/x",
        "podman compose run --rm migrate   # then start the api",
        "podman compose up -d --wait api",
        "podman compose --profile=ui run --rm --no-deps -v '/a b:/c' api /app/x",
        "```sh\npodman compose run --rm migrate\napi is up\n```",
        "the compose file; run the api",
        'podman compose run --rm --no-deps "api" /app/x > api',
    ):
        assert problems(good) == [], f"wrongly found: {good!r}"
    assert problems("one\ntwo\npodman compose run --rm api x") == [3], "the line number is wrong"
    plant = "```sh\ngit checkout {}\n{}podman compose up -d --wait api\n```\n"
    what = "starts the stack without building or pulling the version checked out"
    for good in (
        "podman compose build\n",
        "podman compose build postgres redis migrate api\n",
        "podman compose pull api\npodman compose build postgres redis\n",
        "podman compose pull api\npodman compose --profile ui build postgres redis ui\npodman compose --profile ui up -d\n",
        "podman compose --profile ui build\npodman compose --profile ui up -d --wait\n",
        "podman compose up -d --build --wait\n",
        "podman compose build postgres\npodman compose up -d --wait postgres\npodman compose build\n",
    ):
        assert checkout_problems(plant.format("vX.Y.Z", good)) == [], f"a build was not seen: {good!r}"
    for bad, stale in (
        ("", "api, postgres, redis"),
        ("# podman compose build\n", "api, postgres, redis"),
        ("podman compose build postgres\n", "api, redis"),
        ("podman compose build postgres\npodman compose up -d --wait postgres\n", "api, redis"),
        ("podman compose pull api\npodman compose build postgres\n", "redis"),
        ("podman compose build\npodman compose --profile demo run --rm seed-demo\n", "ui"),
        ("podman compose pull\n", "postgres, redis"),
        ("podman compose --profile ui pull api ui\npodman compose build postgres redis\npodman compose --profile ui up -d\n", "ui"),
        ("podman compose build\npodman compose --profile ui up -d --wait\n", "ui"),
        ("podman compose build api\npodman compose run --rm --no-deps migrate\n", "postgres, redis"),
        ("podman compose build --build-arg api ui\n", "api, postgres, redis"),
        ("podman compose build $SERVICE\n", "api, postgres, redis"),
    ):
        assert checkout_problems(plant.format("vX.Y.Z", bad)) == [(2, f"{what} ({stale})")], f"not found: {bad!r}"
    built_all = "podman compose build --build-arg X=1\n"
    for up in ("up -d --wait --wait-timeout 120", "up -d > up.log", "up -d >up.log", "up -d 2>&1 | tee log", "up -d --scale api=2", "up -d -t 5", "up -d --pull never",
               "up -d $SERVICES", "up -d \"$SERVICES\"", "up -d something-new", "create --scale api=2"):
        assert checkout_problems(f"```sh\ngit checkout vX.Y.Z\npodman compose {up}\n```\n"), f"a start without a build was not found: {up}"
        ready = built_all if "$" not in up and "new" not in up else "podman compose --profile ui build\n"
        assert checkout_problems(f"```sh\ngit checkout vX.Y.Z\n{ready}podman compose {up}\n```\n") == [], f"a build was not seen: {up}"
    for start in ("up -d redis", "run --rm migrate", "--profile demo up -d seed-demo"):
        body = f"```sh\ngit checkout vX.Y.Z\npodman compose --profile ui build postgres api ui\npodman compose {start}\n```\n"
        assert checkout_problems(body) == [(2, f"{what} (redis)")], f"a stale Redis image was not found: {start}"
    for other in ("up -d --wait mail", "stop api", "exec api x", "logs api > up.log"):
        assert checkout_problems(f"```sh\ngit checkout vX.Y.Z\npodman compose {other}\n```\n") == [], f"wrongly found: {other}"
    assert checkout_problems("```sh\ngit checkout vX.Y.Z\npodman compose --profile demo build\npodman compose --profile demo up -d api-demo ui-demo\n```\n") == []
    for start in ("start api", "restart", "restart -t 5 ui", 'start "$SERVICE"', "start --wait-timeout 9 api"):
        assert checkout_problems(plant.format("vX.Y.Z", built_all + f"podman compose {start}\n")), f"the old containers were not seen: {start}"
        assert checkout_problems(f"```sh\ngit checkout vX.Y.Z\npodman compose --profile ui build\npodman compose --profile ui up -d\npodman compose {start}\n```\n") == [], f"wrongly found: {start}"
    for how in ('git checkout "vX.Y.Z"', "git checkout -b x vX.Y.Z", "git switch -c 'x' 'vX.Y.Z'", "git checkout refs/tags/vX.Y.Z", 'git checkout "$TAG"', "git checkout $TAG"):
        assert len(checkout_problems(f"```sh\n{how}\npodman compose up -d\n```\n")) == 1, f"not found: {how}"
    for how in ('git checkout "v1.2.3"', "git checkout -b x v1.2.3"):
        assert checkout_problems(f"```sh\n{how}\n```\n") == [(2, "names v1.2.3: write vX.Y.Z")], f"not found: {how}"
    for how in ("git checkout main", "git checkout -b v1.2.3-mended main", "git checkout vX.Y.Z -- compose.yaml", "git switch -"):
        assert checkout_problems(f"```sh\n{how}\npodman compose up -d\n```\n") == [], f"wrongly found: {how}"
    for how in ("git switch --detach vX.Y.Z", "git checkout -q tags/vX.Y.Z", "git fetch --tags && git checkout vX.Y.Z"):
        for fence in ("```sh\n{}\n```", "```bash\n{}\n```", "```\n{}\n```", "1. Step:\n\n   ```sh\n   {}\n   ```"):
            assert len(checkout_problems(fence.format(how + "\npodman compose up -d --wait api"))) == 1, f"not found: {how} in {fence!r}"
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
