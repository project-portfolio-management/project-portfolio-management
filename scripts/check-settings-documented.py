#!/usr/bin/env python3
"""Fail if a setting cannot be found or cannot be given (AU-186).

1. Every setting that the service's code reads is named in operations/deployment.md.
2. No document names a setting that nothing reads.
3. The Compose stack passes them on: the containers of the service read `.env.service`, and whatever PPM_ setting the database's entrypoint
   reads is in compose.yaml.

    python3 scripts/check-settings-documented.py              # check the repository
    python3 scripts/check-settings-documented.py --self-test  # plant each fault and see it found
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SERVICE = "project-portfolio-management-service-with-rust"
PREFIX = "PROJECT_PORTFOLIO_MANAGEMENT_"
NAME = re.compile(r"\b(?:PROJECT_PORTFOLIO_MANAGEMENT|PORTFOLIO_INTEGRITY)_[A-Z0-9_]*[A-Z0-9]\b")
CODE = re.compile(r"\.(rs|ts|svelte|mjs|js|sh|ya?ml|py|swift|kt)$")
# Records of what was done or found, not descriptions of the service.
HISTORY = re.compile(r"(^|/)(CHANGELOG|tasks|plan)\.md$|^docs/audits/")
# This file validates values: it lists names, and reads none that another file does not read too.
VALIDATOR = f"{SERVICE}/src/settings.rs"
NOT_LITERAL = {
    # Put together in the code from KEYCLOAK_ and the rest (src/auth/keycloak_verifier.rs).
    PREFIX + "KEYCLOAK_AUDIENCES", PREFIX + "KEYCLOAK_REALM", PREFIX + "KEYCLOAK_ROLE_MAP",
    # Named to say that it is not read.
    PREFIX + "OTLP_ENDPOINT", PREFIX + "PORT",
}


def named(setting: str, guide: str) -> bool:
    """Whether the guide names the setting: in full, without the common prefix, or after an ellipsis."""
    short = setting.removeprefix(PREFIX)
    if m := re.fullmatch(r"RETENTION_(\w+)_DAYS", short):  # one row holds the pattern and the rules
        return "`RETENTION_<RULE>_DAYS`" in guide and f"`{m.group(1)}`" in guide
    return re.search(rf"(?:(?<![A-Z0-9_])|(?<=…_))(?:{PREFIX})?{short}(?![A-Z0-9_])", guide) is not None


def undocumented(read: dict[str, str], guide: str) -> list[str]:
    """The settings in `read` (name to file) that the guide does not name."""
    return [f"{path}: reads {name}, which operations/deployment.md does not name" for name, path in sorted(read.items()) if not named(name, guide)]


def unread(documents: dict[str, str], code: set[str]) -> list[str]:
    """The settings that a document names and nothing reads."""
    return [f"{path}: names {name}, which nothing reads"
            for path, text in sorted(documents.items()) for name in sorted(set(NAME.findall(text)) - code - NOT_LITERAL)]


def not_passed(compose: str, entrypoint: str) -> list[str]:
    """What the Compose stack keeps from its containers."""
    found = []
    services = dict(re.findall(r"^  ([a-z-]+):\n((?:(?:    .*|\s*#.*)?\n)+)", compose.split("\nservices:\n", 1)[-1], re.M))
    for name in ("migrate", "api", "api-dev-insecure"):
        if "env_file: *service-settings" not in services.get(name, ""):
            found.append(f"compose.yaml: `{name}` does not read .env.service")
    for name in sorted(set(re.findall(r"\$\{(PPM_[A-Z0-9_]+)", entrypoint))):
        if f"{name}: ${{{name}:-" not in services.get("postgres", ""):
            found.append(f"compose.yaml: `postgres` does not pass {name}, which its entrypoint reads")
    return found


def self_test() -> int:
    read = {PREFIX + "WIP_LIMIT": "a.rs"}
    assert undocumented(read, "`WIP_LIMITS` and `MY_WIP_LIMIT`"), "another setting's name counted"
    for guide in ("`WIP_LIMIT`", "`PROJECT_PORTFOLIO_MANAGEMENT_WIP_LIMIT=2`", "`…_WIP_LIMIT`"):
        assert not undocumented(read, guide), guide
    assert undocumented({PREFIX + "RETENTION_X_DAYS": "a.rs"}, "`RETENTION_<RULE>_DAYS` (`Y` 90)")
    assert unread({"a.md": PREFIX + "BULK_DIR"}, {PREFIX + "ARTIFACT_DIR"})
    assert not unread({"a.md": PREFIX + "ARTIFACT_DIR"}, {PREFIX + "ARTIFACT_DIR"})
    good = "\nservices:\n  postgres:\n    environment:\n      PPM_X: ${PPM_X:-}\n\n" + "".join(
        f"  {n}:\n    env_file: *service-settings\n\n" for n in ("migrate", "api", "api-dev-insecure"))
    assert not not_passed(good, "${PPM_X:-}"), not_passed(good, "${PPM_X:-}")
    assert len(not_passed(good.replace("*service-settings", "x", 1), "${PPM_X:-}")) == 1
    assert len(not_passed(good, "${PPM_Y:-}")) == 1
    print("self-test ok")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()
    files = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\n")
    text = lambda f: (ROOT / f).read_text(encoding="utf-8", errors="replace")
    read: dict[str, str] = {}
    code: set[str] = set()
    documents: dict[str, str] = {}
    for f in files:
        if not (ROOT / f).is_file():
            continue
        if CODE.search(f) and f != "scripts/check-settings-documented.py":
            names = set(NAME.findall(text(f)))
            code |= names
            if f.startswith((f"{SERVICE}/src/", f"{SERVICE}/domain/src/")) and f != VALIDATOR:
                # A quoted literal is a setting that is read; a comment or a message only mentions one.
                for name in names:
                    if f'"{name}"' in text(f):
                        read.setdefault(name, f)
        elif f.endswith(".md") and not HISTORY.search(f):
            documents[f] = text(f)
    if len(read) < 50:
        print(f"only {len(read)} settings found in the service: has the code moved?")
        return 1
    found = (undocumented(read, documents["operations/deployment.md"]) + unread(documents, code)
             + not_passed(text("compose.yaml"), text("ci/postgres-tls/tls-entrypoint.sh")))
    for line in found:
        print(line)
    if found:
        return 1
    print(f"the deployment guide names the {len(read)} settings the service reads, and the Compose stack passes them on")
    return 0


if __name__ == "__main__":
    sys.exit(main())
