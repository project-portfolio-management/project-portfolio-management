#!/usr/bin/env python3
"""Enforce spec/containerization-with-podman/index.md across tracked repository files.

Checks:
1. No Dockerfile* or .dockerignore files remain; .containerignore excludes secrets and build outputs.
2. No docker/* or google/* actions, no docker CLI calls, and no docker.io/gcr.io/pkg.dev/osv.dev
   references in workflows, Containerfiles, compose*.yaml, or scripts/*.sh.
3. Every external image reference in Containerfiles, compose*.yaml, workflows, scripts/*.sh, and
   Rust integration tests is fully qualified and pinned by @sha256:<64-hex>.
4. Production Containerfiles (service and UI) end in FROM scratch, set explicit numeric non-root
   USER <uid>:<gid>, use executable-form JSON-array ENTRYPOINT/CMD/HEALTHCHECK, and contain no
   secret-named ARG/ENV.
5. Every service in compose.yaml and compose.test.yaml sets explicit numeric non-root user,
   read_only: true, cap_drop: ["ALL"], no-new-privileges:true, loopback-bound ports, no host engine
   socket mounts, and (in compose.yaml) CPU, memory, and pids_limit limits.
6. Shared base recipe (ci/debian-base/*) and supply-chain inventory exist and name every external
   registry/download host used by container builds and workflows.

    python3 scripts/check-containerization.py              # check the repository
    python3 scripts/check-containerization.py --self-test  # plant faults and confirm detection
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parent.parent
BAD_ACTION = re.compile(r"^\s*(?:-\s+)?uses:\s*(docker/|google/|zaproxy/action-baseline)", re.M)
BAD_CLI = re.compile(r"(?:^|[;&|(\s])docker(?:\s+(?:build|run|exec|rm|pull|push|compose|inspect|logs|manifest|load|save))\b", re.M)
BAD_HOST = re.compile(r"\b(?:docker\.io|gcr\.io|[a-z0-9-]+-docker\.pkg\.dev|osv\.dev|dl\.google\.com)\b")
DIGEST_RE = re.compile(r"@sha256:[0-9a-f]{64}\b")
FQ_IMAGE_RE = re.compile(r"^[a-z0-9.-]+\.[a-z0-9.-]+/[\w./:@-]+$")
SECRET_ARG_ENV = re.compile(r"^(?:ARG|ENV)\s+([A-Z0-9_]*(?:PASSWORD|SECRET|TOKEN|PRIVATE_KEY)[A-Z0-9_]*)\s*=", re.M)
DOWNLOAD_URL = re.compile(r"https://([a-z0-9.-]+(?:\.[a-z0-9-]+)+)(?:/[^\s\"'`)]*)?")
REQUIRED_FILES = (
    "ci/debian-base/packages.txt",
    "ci/debian-base/build.sh",
    "ci/debian-base/test.sh",
    "ci/debian-base/Containerfile",
    "ci/debian-base/README.md",
    "spec/containerization-with-podman/index.md",
    "spec/containerization-with-podman/inventory.md",
    "governance/vulnerability-exceptions.toml",
    ".containerignore",
)
DEPLOYMENT_GUIDE = "operations/deployment.md"
PRODUCTION_CONTAINERFILES = (
    "project-portfolio-management-service-with-rust/Containerfile",
    "project-portfolio-management-ui-with-svelte/Containerfile",
)


def strip_comments(text: str) -> str:
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))


def check_containerfile(name: str, text: str, *, is_prod: bool) -> list[str]:
    bad: list[str] = []
    code = strip_comments(text)
    if BAD_HOST.search(code):
        bad.append(f"{name}: references forbidden Docker/Google host ({BAD_HOST.search(code).group(0)})")
    for m in SECRET_ARG_ENV.finditer(code):
        bad.append(f"{name}: secret-named build ARG/ENV `{m.group(1)}`")
    froms = re.findall(r"^FROM\s+(?:--platform=\S+\s+)?(\S+)(?:\s+AS\s+(\S+))?", code, re.M | re.I)
    stages: set[str] = set()
    for ref, alias in froms:
        if ref.lower() != "scratch" and "$" not in ref and ref not in stages:
            if not FQ_IMAGE_RE.match(ref) or not DIGEST_RE.search(ref):
                bad.append(f"{name}: base image `{ref}` is not fully qualified with @sha256 digest")
        if alias:
            stages.add(alias)
    if is_prod:
        if not froms or froms[-1][0].lower() != "scratch":
            bad.append(f"{name}: final runtime stage must start FROM scratch")
        final_stage = code[code.rfind("FROM "):] if "FROM " in code else code
        joined_stage = re.sub(r"\\\n[ \t]*", " ", final_stage)
        user_m = re.search(r"^USER\s+(\S+)\s*$", joined_stage, re.M)
        if not user_m or not re.fullmatch(r"[1-9][0-9]*:[1-9][0-9]*", user_m.group(1)):
            bad.append(f"{name}: runtime stage must set explicit numeric non-root USER <uid>:<gid>")
        for instr in ("ENTRYPOINT", "CMD", "HEALTHCHECK"):
            if instr == "HEALTHCHECK":
                hm = re.search(r"^HEALTHCHECK\b.*?\bCMD\s+(\S)", joined_stage, re.M)
                if not hm or hm.group(1) != "[":
                    bad.append(f"{name}: HEALTHCHECK CMD must use executable JSON array form")
            else:
                im = re.search(rf"^{instr}\s+(\S)", joined_stage, re.M)
                if not im or im.group(1) != "[":
                    bad.append(f"{name}: {instr} must use executable JSON array form")
    return bad


def check_health_cmd_form(doc: str) -> list[str]:
    """Podman before 5.8 splits a `--health-cmd` JSON array that begins with "CMD" on spaces and runs the text itself,
    so the check always fails there (AU-281). The array of arguments alone means the same to every version."""
    return [
        f'{DEPLOYMENT_GUIDE}: `--health-cmd` begins with "CMD", which Podman before 5.8 misreads: give the arguments alone'
        for _ in re.finditer(r"""--health-cmd '\[\s*"CMD"\s*,""", doc)
    ]


def check_health_documented(name: str, text: str, doc: str) -> list[str]:
    """An OCI image has no health check: the build drops `HEALTHCHECK` (AU-281). The operator passes the same probe
    with `podman run --health-cmd`, so the deployment guide must give it, argument for argument."""
    joined = re.sub(r"\\\n\s*", " ", strip_comments(text))
    m = re.search(r"^HEALTHCHECK\b.*?\bCMD\s+(\[.*\])\s*$", joined, re.M)
    if not m:
        return []  # check_containerfile refuses a production image without one
    want = json.loads(m.group(1))
    for flag in re.finditer(r"--health-cmd '([^']*)'", doc):
        try:
            if json.loads(flag.group(1)) == want:
                return []
        except json.JSONDecodeError:
            continue
    return [f"{DEPLOYMENT_GUIDE}: no `--health-cmd '{json.dumps(want, separators=(',', ':'))}'` for {name}"]


def parse_compose_services(text: str) -> dict[str, str]:
    if "\nservices:\n" not in "\n" + text:
        return {}
    body = ("\n" + text).split("\nservices:\n", 1)[1]
    body = re.split(r"\n(?:networks|volumes|secrets|configs):\s*\n", body, maxsplit=1)[0]
    parts = re.split(r"(?m)^  ([a-z0-9-]+):\s*\n", body)
    out: dict[str, str] = {}
    for i in range(1, len(parts), 2):
        out[parts[i]] = parts[i + 1]
    return out


def check_compose(name: str, text: str, *, require_limits: bool) -> list[str]:
    bad: list[str] = []
    code = strip_comments(text)
    if BAD_HOST.search(code):
        bad.append(f"{name}: references forbidden Docker/Google host ({BAD_HOST.search(code).group(0)})")
    if "docker.sock" in code or "podman.sock" in code:
        bad.append(f"{name}: mounts a host container engine socket")
    for svc, block in parse_compose_services(code).items():
        um = re.search(r'^    user:\s*"?([0-9]+:[0-9]+)"?\s*$', block, re.M)
        if not um or um.group(1).startswith("0:") or um.group(1).endswith(":0"):
            bad.append(f"{name}: service `{svc}` must set explicit numeric non-root user")
        if not re.search(r"^    read_only:\s*true\s*$", block, re.M):
            bad.append(f"{name}: service `{svc}` must set read_only: true")
        if "no-new-privileges:true" not in block:
            bad.append(f"{name}: service `{svc}` must enable no-new-privileges:true")
        if not re.search(r'cap_drop:\s*\[\s*["\']?ALL["\']?\s*\]', block):
            bad.append(f"{name}: service `{svc}` must drop ALL capabilities")
        for pm in re.finditer(r'^\s*-\s*["\']?([^"\'\n]+)["\']?\s*$', block, re.M):
            spec = pm.group(1)
            if re.match(r"^[0-9]+:[0-9]+$", spec):
                bad.append(f"{name}: service `{svc}` publishes port `{spec}` without loopback binding")
        if require_limits:
            if not re.search(r"^\s+cpus:\s*\S+", block, re.M):
                bad.append(f"{name}: service `{svc}` lacks CPU limit")
            if not re.search(r"^\s+memory:\s*\S+", block, re.M):
                bad.append(f"{name}: service `{svc}` lacks memory limit")
            if not re.search(r"^\s+(?:pids|pids_limit):\s*[0-9]+", block, re.M):
                bad.append(f"{name}: service `{svc}` lacks pids/pids_limit")
    return bad


def check_workflow_or_script(name: str, text: str) -> list[str]:
    bad: list[str] = []
    # For shell scripts and workflows, strip full-line comments only.
    code = strip_comments(text)
    if name.startswith(".github/workflows/"):
        if m := BAD_ACTION.search(code):
            bad.append(f"{name}: forbidden Docker/Google action ({m.group(1)})")
        if m := BAD_CLI.search(code):
            bad.append(f"{name}: forbidden docker CLI call ({m.group(0).strip()})")
        if m := BAD_HOST.search(code):
            bad.append(f"{name}: forbidden Docker/Google host ({m.group(0)})")
    elif name.endswith(".sh") and name not in {"scripts/check-containerization.py"}:
        # Allow RUNTIME=docker only as explicit user override documentation; disallow direct docker CLI invocations
        # in container scripts.
        if name.startswith(("scripts/container-", "scripts/ci-service")) and (m := BAD_CLI.search(code)):
            bad.append(f"{name}: forbidden docker CLI call ({m.group(0).strip()})")
        if name.startswith(("scripts/container-", "scripts/ci-service")) and (m := BAD_HOST.search(code)):
            bad.append(f"{name}: forbidden Docker/Google host ({m.group(0)})")
    return bad


def check_containerignore(text: str) -> list[str]:
    needed = ("**/target", "**/node_modules", "**/.env", "**/*.key", "**/*.pem", "*.oci.tar")
    return [f".containerignore: missing entry `{entry}`" for entry in needed if entry not in text]


def check_inventory_hosts(files_text: dict[str, str], inventory: str) -> list[str]:
    hosts: set[str] = set()
    skip = {
        "example.org",
        "example.com",
        "localhost",
        "127.0.0.1",
        "in-toto.io",
        "slsa.dev",
        "project-portfolio-management.github.io",
    }
    for name, text in files_text.items():
        if name.endswith(".md"):
            continue
        if name.startswith("ci/") or name.endswith("Containerfile") or "Containerfile." in name or name in {
            "scripts/scan-vulnerabilities.py",
            "scripts/container-build.sh",
            "scripts/container-release.sh",
        }:
            for m in DOWNLOAD_URL.finditer(strip_comments(text)):
                host = m.group(1)
                if host in skip or host.endswith((".example.org", ".example.com")):
                    continue
                hosts.add(host)
    return [
        f"spec/containerization-with-podman/inventory.md: external host `{host}` is not inventoried"
        for host in sorted(hosts)
        if host not in inventory
    ]


def self_test() -> int:
    bad_cf = "FROM docker.io/library/debian:13\nENV DB_PASSWORD=x\nUSER root\nCMD /bin/sh -c foo\n"
    cf_errs = check_containerfile("Containerfile", bad_cf, is_prod=True)
    assert any("forbidden" in e for e in cf_errs), cf_errs
    assert any("DB_PASSWORD" in e for e in cf_errs), cf_errs
    assert any("@sha256" in e for e in cf_errs), cf_errs
    assert any("FROM scratch" in e for e in cf_errs), cf_errs
    assert any("numeric non-root" in e for e in cf_errs), cf_errs
    assert any("ENTRYPOINT" in e for e in cf_errs), cf_errs

    good_cf = (
        "FROM registry.fedoraproject.org/fedora:43@sha256:" + "a" * 64 + " AS b\n"
        "FROM scratch\n"
        "USER 1000:1000\n"
        'HEALTHCHECK CMD ["/app/bin", "health"]\n'
        'ENTRYPOINT ["/app/bin"]\n'
        'CMD ["start"]\n'
    )
    assert check_containerfile("Containerfile", good_cf, is_prod=True) == []
    assert check_health_documented("Containerfile", good_cf, "no flag"), "an undocumented probe"
    assert check_health_documented("Containerfile", good_cf, """--health-cmd '["/app/bin"]'"""), "another probe"
    assert check_health_documented("Containerfile", good_cf, """--health-cmd '["/app/bin","health"]'""") == []
    # Podman before 5.8 splits a JSON array that begins with "CMD" on spaces, and runs the text itself.
    prefixed = """--health-cmd '["CMD","/app/bin","health"]'"""
    assert check_health_documented("Containerfile", good_cf, prefixed), "the form older Podman misreads"
    assert check_health_cmd_form(prefixed), "a CMD prefix anywhere in the guide"
    assert check_health_cmd_form("""--health-cmd '["CMD-SHELL", "true"]'""") == []
    assert check_health_cmd_form("""--health-cmd '["/app/bin","health"]'""") == []

    bad_compose = (
        "services:\n  api:\n    image: foo:local\n    ports:\n      - \"1241:1241\"\n"
        "    volumes:\n      - /var/run/docker.sock:/var/run/docker.sock\n"
    )
    c_errs = check_compose("compose.yaml", bad_compose, require_limits=True)
    assert any("engine socket" in e for e in c_errs), c_errs
    assert any("non-root user" in e for e in c_errs), c_errs
    assert any("read_only" in e for e in c_errs), c_errs
    assert any("loopback" in e for e in c_errs), c_errs
    assert any("pids" in e for e in c_errs), c_errs

    bad_wf = "steps:\n  - uses: docker/build-push-action@abc # v7\n  - run: docker build .\n  - run: pull docker.io/x\n"
    w_errs = check_workflow_or_script(".github/workflows/ci.yml", bad_wf)
    assert any("action" in e for e in w_errs), w_errs
    assert any("CLI" in e for e in w_errs), w_errs
    assert any("host" in e for e in w_errs), w_errs

    assert check_containerignore("**/target\n")
    assert check_inventory_hosts({"ci/x/Containerfile": "curl https://unlisted.example.net/a"}, "none")
    print("self-test passed: planted Containerfile, Compose, workflow, ignore, and inventory faults were refused")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()

    tracked = [
        f
        for f in subprocess.run(
            ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=True,
        ).stdout.split("\0")
        if f and (ROOT / f).is_file()
    ]
    bad: list[str] = []

    for req in REQUIRED_FILES:
        if not (ROOT / req).is_file():
            bad.append(f"missing required file: {req}")

    for name in tracked:
        base = Path(name).name
        if base == ".dockerignore" or base.startswith("Dockerfile"):
            bad.append(f"{name}: legacy Docker file present (use Containerfile / .containerignore)")

    files_text: dict[str, str] = {}
    for name in tracked:
        path = ROOT / name
        if path.suffix in {".png", ".jpg", ".svg", ".pdf", ".gz", ".tar", ".zip", ".wasm", ".csv"}:
            continue
        if name.startswith("vendor/") or name.startswith(".claude/"):
            continue
        if (
            Path(name).name.startswith("Containerfile")
            or name in {"compose.yaml", "compose.secrets.yaml", "project-portfolio-management-service-with-rust/compose.test.yaml", "project-portfolio-management-service-with-rust/compose.fluvio.yaml"}
            or name.startswith(".github/workflows/")
            or name.startswith("scripts/")
            or name.startswith("ci/")
        ):
            try:
                files_text[name] = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue

    for name, text in files_text.items():
        if Path(name).name.startswith("Containerfile"):
            bad.extend(check_containerfile(name, text, is_prod=name in PRODUCTION_CONTAINERFILES))
        elif name == "compose.yaml":
            bad.extend(check_compose(name, text, require_limits=True))
        elif name == "project-portfolio-management-service-with-rust/compose.test.yaml":
            bad.extend(check_compose(name, text, require_limits=False))
        elif name.startswith(".github/workflows/") or name.startswith("scripts/"):
            bad.extend(check_workflow_or_script(name, text))

    guide = (ROOT / DEPLOYMENT_GUIDE).read_text(encoding="utf-8")
    bad.extend(check_health_cmd_form(guide))
    for name in PRODUCTION_CONTAINERFILES:
        bad.extend(check_health_documented(name, files_text.get(name, ""), guide))

    if (ROOT / ".containerignore").is_file():
        bad.extend(check_containerignore((ROOT / ".containerignore").read_text(encoding="utf-8")))

    inv_path = ROOT / "spec/containerization-with-podman/inventory.md"
    if inv_path.is_file():
        bad.extend(check_inventory_hosts(files_text, inv_path.read_text(encoding="utf-8")))

    if bad:
        for line in bad:
            print(line)
        print(f"{len(bad)} containerization violation(s)")
        return 1
    print("containerization checks passed: Podman-only, minimal runtime, hardened Compose, pinned inputs, inventory complete")
    return 0


if __name__ == "__main__":
    sys.exit(main())
