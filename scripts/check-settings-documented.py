#!/usr/bin/env python3
"""Fail if a setting cannot be found or cannot be given (AU-186).

1. Every setting that the service's code reads is named in operations/deployment.md.
   A setting counts as read where the code names it in full, or where BUILT below says that the code puts the name together. The file that
   checks values at start (src/settings.rs) reads nothing, so it does not count: five rate limits stood there under names nobody read. The web
   framework's settings (AXA) and the few without a prefix are listed by hand, for the versions in LISTED_FOR.
2. No document names a setting that nothing reads, and src/settings.rs checks none.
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
# Checks values, and reads none itself.
VALIDATOR = f"{SERVICE}/src/settings.rs"
# Names put together in the code: the file, what shows that it still does, and the names.
BUILT = [
    (f"{SERVICE}/src/rate_limit.rs", f'env_u32(&format!("{{pm}}_{n}")', [f"{PREFIX}RATE_LIMIT_{n}"])
    for n in ("GENERAL_PER_MINUTE", "GENERAL_BURST", "EXPENSIVE_PER_MINUTE", "EXPENSIVE_BURST", "FAILURES_PER_MINUTE")
] + [
    # Read by the crate authentication-verifier (0.10.0, src/keycloak.rs).
    (f"{SERVICE}/src/auth/verifier.rs", 'KeycloakSettings::from_env("PROJECT_PORTFOLIO_MANAGEMENT")',
     [f"{PREFIX}KEYCLOAK_{n}" for n in ("URL", "REALM", "AUDIENCES", "ROLE_MAP", "ROLE_MAP_FILE", "REQUIRE_VERIFIED_EMAIL")]),
]
RETENTION = f"{SERVICE}/src/retention.rs"
# axa's settings (0.26.1, `Config::settings` and what `Config::from_lookup` reads beside them), and the service's own without a prefix.
# LISTED_FOR holds the versions that these lists were made for; the check fails when Cargo.lock has another, until somebody has looked again.
AXA = """APP_ENV PORT BINDING HOST HTTP_REQUEST_HEADER_READ_TIMEOUT_SECONDS INTERNAL_PORT PROXY_PROTOCOL_FROM KEEP_ALIVE_TIMEOUT_SECONDS
    SEND_STALL_TIMEOUT_SECONDS MAX_CONNECTIONS SHUTDOWN_TIMEOUT_SECONDS SHUTDOWN_DRAIN_SECONDS LOG_ENABLE LOG_LEVEL LOG_FORMAT LOG_FILTER DB_URL
    DB_URL_FILE DB_MIN_CONNECTIONS DB_MAX_CONNECTIONS DB_CONNECT_TIMEOUT DB_IDLE_TIMEOUT DB_LOGGING DB_AUTO_MIGRATE DB_STATEMENT_TIMEOUT_MS
    DB_APPLICATION_NAME DB_READ_ONLY DB_ALLOW_INSECURE HTTP_REQUEST_BODY_LIMIT_BYTE_COUNT HTTP_COMPRESSION REQUEST_TIMEOUT_SECONDS
    CORS_ALLOWED_ORIGINS TRUSTED_PROXIES HTTP_HSTS HSTS_MAX_AGE_SECONDS HTTP_CONTENT_SECURITY_POLICY HTTP_PERMISSIONS_POLICY HTTP_LOG_TENANT
    WORKER_MODE""".split()
OWN = "OTLP_ENDPOINT OTLP_SERVICE_NAME RUST_LOG SMTP_HOST SMTP_PORT SMTP_USER SMTP_PASSWORD LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT".split()
LISTED_FOR = {"axa": "0.26.1", "authentication-verifier": "0.10.0"}
# Checked at start under names that nothing reads: being put right in src/settings.rs (AU-186). The check asks for each to go from here once it is.
KNOWN = {PREFIX + n for n in ("GENERAL_PER_MINUTE", "GENERAL_BURST", "EXPENSIVE_PER_MINUTE", "EXPENSIVE_BURST", "FAILURES_PER_MINUTE")}
# Named in a document to say that it is not read.
NOT_READ = {PREFIX + "OTLP_ENDPOINT", PREFIX + "PORT"}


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
            for path, text in sorted(documents.items()) for name in sorted(set(NAME.findall(text)) - code - NOT_READ)]


def built(source: str, shows: str, path: str, names: list[str]) -> tuple[dict[str, str], list[str]]:
    """The names that `path` puts together, or a fault if it no longer does."""
    return (dict.fromkeys(names, path), []) if shows in source else ({}, [f"{path}: no longer builds {', '.join(names)}: mend BUILT in this script"])


def retention(source: str) -> list[str]:
    """The setting of each retention rule."""
    return [f"{PREFIX}RETENTION_{name.upper()}_DAYS" for name in re.findall(r'\n        name: "(\w+)",\n        class: ', source)]


def checked_unread(validator: str, read: dict[str, str]) -> list[str]:
    """The settings whose value is checked at start and that nothing reads."""
    return [f"{VALIDATOR}: checks {name}, which nothing reads"
            for name in sorted(set(re.findall(r'\n        name: "([A-Z_]+)"', validator)) - set(read) - KNOWN)]


def known_outdated(validator: str, known: set[str]) -> list[str]:
    """The names that are excused and need no excuse any more."""
    checked = set(re.findall(r'\n        name: "([A-Z_]+)"', validator))
    return [f"{VALIDATOR}: no longer checks {name}: delete it from KNOWN in this script" for name in sorted(known - checked)]


def other_version(lock: str, listed_for: dict[str, str]) -> list[str]:
    """The crates whose settings are listed by hand, for a version that is not the one in Cargo.lock."""
    found = []
    for crate, version in listed_for.items():
        now = re.findall(rf'\nname = "{re.escape(crate)}"\nversion = "([^"]+)"', lock)
        if now != [version]:
            found.append(f"{SERVICE}/Cargo.lock: has {crate} {', '.join(now) or '(none)'}, and this script lists the settings of {version}: "
                         "look at its settings again, then mend the list and LISTED_FOR")
    return found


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
    assert built('f("{x}_A")', '"{x}_A"', "a.rs", ["A"]) == ({"A": "a.rs"}, [])
    assert built("", '"{x}_A"', "a.rs", ["A"])[1], "a name that is no longer built was not found"
    assert retention('    Rule {\n        name: "sink_log",\n        class: "EVT",\n') == [PREFIX + "RETENTION_SINK_LOG_DAYS"]
    validator = f'    Setting {{\n        name: "{PREFIX}WIP_LIMT",\n        min: 1,\n'
    assert checked_unread(validator, read), "a name that is checked and never read was not found"
    assert not checked_unread(validator.replace("LIMT", "LIMIT"), read)
    assert known_outdated(validator, {PREFIX + "WIP_LIMT"}) == []
    assert len(known_outdated(validator, {PREFIX + "WIP_LIMT", PREFIX + "GONE"})) == 1, "a name that is excused and no longer checked was not found"
    lock = '[[package]]\nname = "axa"\nversion = "1.2.3"\n\n[[package]]\nname = "axa-problem"\nversion = "9.9.9"\n'
    assert other_version(lock, {"axa": "1.2.3"}) == []
    assert len(other_version(lock, {"axa": "1.2.4"})) == 1, "another version of a crate was not found"
    assert len(other_version(lock, {"gone": "1.2.3"})) == 1, "a crate that is gone was not found"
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
            if f != VALIDATOR:
                code |= names
            if f.startswith((f"{SERVICE}/src/", f"{SERVICE}/domain/src/")) and f != VALIDATOR:
                # A quoted literal is a setting that is read; a comment or a message only mentions one.
                for name in names:
                    if f'"{name}"' in text(f):
                        read.setdefault(name, f)
        elif f.endswith(".md") and not HISTORY.search(f):
            documents[f] = text(f)
    found = []
    for path, shows, names in BUILT:
        more, faults = built(text(path), shows, path, names)
        read |= more
        found += faults
    rules = retention(text(RETENTION))
    if len(rules) < 5:
        found.append(f"{RETENTION}: only {len(rules)} rules found: mend this script")
    read |= dict.fromkeys(rules, RETENTION)
    code |= set(read)
    found += checked_unread(text(VALIDATOR), read) + known_outdated(text(VALIDATOR), KNOWN) + other_version(text(f"{SERVICE}/Cargo.lock"), LISTED_FOR)
    read |= dict.fromkeys(AXA + OWN, f"{SERVICE} (settings without a prefix)")
    if len(read) < 100:
        print(f"only {len(read)} settings found in the service: has the code moved?")
        return 1
    found += (undocumented(read, documents["operations/deployment.md"]) + unread(documents, code)
             + not_passed(text("compose.yaml"), text("ci/postgres-tls/tls-entrypoint.sh")))
    for line in found:
        print(line)
    if found:
        return 1
    print(f"the deployment guide names the {len(read)} settings the service reads, and the Compose stack passes them on")
    return 0


if __name__ == "__main__":
    sys.exit(main())
