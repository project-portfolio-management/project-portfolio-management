#!/usr/bin/env bash
# Tests for scripts/ci-changes.sh, including an external-file-read census across
# service, matcher, UI and site tests so cross-project/doc inputs stay mapped.
# Usage: bash scripts/test-ci-changes.sh
set -euo pipefail
# Git tells a hook which repository it serves (GIT_DIR and the like), and from a linked worktree always does. Left set, the
# "throwaway repository" below would be the real one.
unset $(git rev-parse --local-env-vars)

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
cd "$root"

fail() { echo "FAIL: $*" >&2; exit 1; }
assert_eq() {
  local label="$1" got="$2" want="$3"
  if [ "$got" != "$want" ]; then
    fail "$label: got '$got', want '$want'"
  fi
}
assert_has() {
  local label="$1" hay="$2" needle="$3"
  case " $hay " in
    *" $needle "*) ;;
    *) fail "$label: expected '$needle' in '$hay'" ;;
  esac
}
assert_lacks() {
  local label="$1" hay="$2" needle="$3"
  case " $hay " in
    *" $needle "*) fail "$label: did not expect '$needle' in '$hay'" ;;
    *) ;;
  esac
}

# 1. Empty input
assert_eq "empty projects" "$(printf '' | sh scripts/ci-changes.sh --local-projects --stdin)" ""
assert_eq "empty scripts" "$(printf '' | sh scripts/ci-changes.sh --needs-script-tests --stdin)" "false"

# 2. Docs-only changes never pull in Rust/UI/mobile
got="$(printf 'spec/local-ci-cd.md\ntasks.md\nCHANGELOG.md\n' | sh scripts/ci-changes.sh --local-projects --stdin)"
assert_eq "docs-only smoke" "$got" "docs"
assert_eq "docs-only script-tests" "$(printf 'spec/local-ci-cd.md\n' | sh scripts/ci-changes.sh --needs-script-tests --stdin)" "false"

# 3. UI-only in smoke mode does not trigger service; fast mode does (outbound_hosts.rs)
got="$(printf 'project-portfolio-management-ui-with-svelte/src/routes/+page.svelte\n' | sh scripts/ci-changes.sh --local-projects --mode smoke --stdin)"
assert_eq "ui-only smoke" "$got" "ui docs"
got_fast="$(printf 'project-portfolio-management-ui-with-svelte/src/routes/+page.svelte\n' | sh scripts/ci-changes.sh --local-projects --mode fast --stdin)"
assert_has "ui src fast triggers service" "$got_fast" "service"
assert_has "ui src fast triggers ui" "$got_fast" "ui"

# 4. Matcher-only, service-only, scripts, mobile
assert_eq "matcher-only" "$(printf 'project-portfolio-management-matcher-with-rust/src/matcher.rs\n' | sh scripts/ci-changes.sh --local-projects --stdin)" "matcher docs"
assert_eq "service-only" "$(printf 'project-portfolio-management-service-with-rust/src/lib.rs\n' | sh scripts/ci-changes.sh --local-projects --stdin)" "service docs"
assert_eq "scripts trigger tests" "$(printf 'scripts/ci-local.sh\n' | sh scripts/ci-changes.sh --needs-script-tests --stdin)" "true"
assert_eq "fetch-lily triggers mobile" "$(printf 'scripts/fetch-lily.sh\n' | sh scripts/ci-changes.sh --local-projects --stdin)" "swift kotlin docs"
assert_eq "rust-toolchain triggers both rust" "$(printf 'rust-toolchain.toml\n' | sh scripts/ci-changes.sh --local-projects --stdin)" "service matcher docs"

# 5. Git range + new-branch zero-SHA handling in a throwaway repo
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ppm-ci-changes-test.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
(
  cd "$tmp"
  git init --quiet -b main repo && cd repo
  git config user.email test@example.invalid && git config user.name test
  mkdir -p scripts project-portfolio-management-ui-with-svelte/src
  cp "$root/scripts/ci-changes.sh" scripts/ci-changes.sh
  echo "init" > README.md
  git add README.md scripts/ci-changes.sh && git commit --quiet -m init
  base="$(git rev-parse HEAD)"

  git checkout --quiet -b feat/ui-only
  echo "export const x = 1;" > project-portfolio-management-ui-with-svelte/src/x.ts
  git add project-portfolio-management-ui-with-svelte/src/x.ts && git commit --quiet -m ui
  head_sha="$(git rev-parse HEAD)"

  zero="0000000000000000000000000000000000000000"
  range_out="$(sh scripts/ci-changes.sh --local-projects --range "${base}..${head_sha}")"
  assert_eq "git range ui" "$range_out" "ui docs"
  new_branch_out="$(sh scripts/ci-changes.sh --local-projects --range "${zero}..${head_sha}")"
  assert_eq "new branch zero sha" "$new_branch_out" "ui docs"

  # A name that is not ASCII counts like another (AU-153).
  mkdir -p locales/cy-001 && echo "x" > "locales/cy-001/tŷ.md"
  git add locales && git commit --quiet -m locales
  assert_eq "a name that is not ASCII" "$(sh scripts/ci-changes.sh --local-projects --range "$head_sha..HEAD")" "site docs"

  # Dirty working tree auto-detection
  echo "doc" > notes.md
  auto_out="$(sh scripts/ci-changes.sh --local-projects)"
  assert_eq "dirty working tree auto" "$auto_out" "docs"
)

# 6. External-file-read census over service, matcher, UI, and site tests/scripts
python3 - "$root" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])

def classify(path: str, mode: str) -> list[str]:
    out = subprocess.run(
        ["sh", str(root / "scripts" / "ci-changes.sh"), "--local-projects", "--mode", mode, "--stdin"],
        cwd=root,
        input=path + "\n",
        text=True,
        capture_output=True,
        check=True,
    ).stdout.strip()
    return out.split() if out else []

missing = []

def require(target: str, path: str, mode: str, source: str) -> None:
    targets = classify(path, mode)
    if target not in targets:
        missing.append(f"{source}: {path} ({mode}) -> {targets}, expected {target}")

# Service external reads (actual include_str!/include_bytes! and fs reads in non-comment Rust code)
service_dir = root / "project-portfolio-management-service-with-rust"
for p in service_dir.rglob("*.rs"):
    if "target" in p.parts:
        continue
    raw_lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
    code = "\n".join(l for l in raw_lines if not l.lstrip().startswith("//"))
    rel_src = str(p.relative_to(root))
    for m in re.finditer(r'include_(?:str|bytes)!\s*\(\s*"([^"]+)"', code):
        resolved = (p.parent / m.group(1)).resolve()
        try:
            rel = resolved.relative_to(root.resolve())
        except ValueError:
            continue
        if rel.parts[0] != "project-portfolio-management-service-with-rust" and resolved.exists():
            require("service", str(rel), "smoke", rel_src)
            require("service", str(rel), "fast", rel_src)
    for m in re.finditer(r'"((?:operations|spec|governance|LICENSES|project-portfolio-management-[^/\n]+)/[^"\n]+)"', code):
        ref = m.group(1)
        candidate = root / ref
        if candidate.exists():
            target = str(rel_file) if (rel_file := Path(ref)) and candidate.is_file() else f"{ref}/sample"
            mode = "fast" if ref.startswith("project-portfolio-management-ui-with-svelte/src") else "smoke"
            require("service", target, mode, rel_src)

# Specific service test inputs verified in licence_files.rs and public_files.rs
for ref in [
    "LICENSES/mit/index.md",
    "LICENSE.md",
    "project-portfolio-management-matcher-with-rust/Cargo.toml",
    "project-portfolio-management-matcher-with-rust/Cargo.lock",
    "project-portfolio-management-ui-with-svelte/package.json",
]:
    require("service", ref, "smoke", "service/tests/{licence_files,crypto_inventory}.rs")

for ref in [
    "README.md",
    "CITATION.cff",
    "CHANGELOG.md",
    "SECURITY.md",
]:
    require("service", ref, "fast", "service/tests/public_files.rs")

# Matcher external reads (fail if any unexpected ../ exists in tests/src)
matcher_dir = root / "project-portfolio-management-matcher-with-rust"
for p in matcher_dir.rglob("*.rs"):
    if "target" in p.parts:
        continue
    text = p.read_text(encoding="utf-8", errors="replace")
    if 'join("..")' in text or "../../" in text:
        missing.append(f"unexpected external read in matcher: {p.relative_to(root)}")

# UI unit tests external reads
ui_tests = root / "project-portfolio-management-ui-with-svelte" / "tests"
ui_dir = ui_tests.parent.resolve()
unnamed_reads = set()
for p in sorted([*ui_tests.rglob("*.ts"), *ui_tests.rglob("*.mjs")]):
    text = p.read_text(encoding="utf-8", errors="replace")
    rel_src = str(p.relative_to(root))
    # A path starts at the test's own folder or, as the tests run there, at the UI directory (AU-197).
    for m in re.finditer(r'["\'`]((?:\./)?(?:\.\./)+[^"\'`\s]+)["\'`]', text):
        raw = m.group(1)
        if "etc/passwd" in raw:
            continue
        fixed = raw.split("${")[0]
        places = [(base / fixed).resolve() for base in (p.parent, ui_dir)]
        places = [f for f in places if f.is_relative_to(root.resolve())]
        # The root itself, or a path that names nothing from either place (the rest is added in the code): list it by hand.
        if root.resolve() in places or (places and "${" not in raw and not any(f.exists() or [*f.parent.glob(f.stem + ".*")] for f in places)):
            unnamed_reads.add((p.name, ".."))
        for found in places:
            if found == root.resolve() or found.is_relative_to(ui_dir):
                continue
            rel = str(found.relative_to(root.resolve()))
            if "${" in raw and not found.is_dir():
                rel = str(Path(rel).parent)  # "…/report_${n}.rs": the folder it reads from
            if "${" in raw or found.is_dir():
                unnamed_reads.add((p.name, rel))
            elif found.is_file():
                require("ui", rel, "smoke", rel_src)
    # A path that climbs in steps, join(process.cwd(), "..", …): three steps from the test's folder, one from anywhere else.
    for m in re.finditer(r'(dirname\s*,\s*)?((?:["\'`]\.\./?["\'`]\s*,?\s*)+)', text):
        if len(re.findall(r'\.\.', m.group(2))) >= (3 if m.group(1) else 1):
            unnamed_reads.add((p.name, ".."))
    # A path that climbs right after the working directory or the test's folder, or that takes the working directory's parent.
    climbs = re.findall(r'(cwd\(\)|dirname)\}?(?:\s*\+\s*["\'`])?((?:/\.\.)+)', text)
    if any(steps.count("..") >= (1 if start == "cwd()" else 3) for start, steps in climbs) or re.search(r'dirname\(\s*process\.cwd\(\)', text):
        unnamed_reads.add((p.name, ".."))
    # Any other way to reach a sibling project names it: a name in the code that is not in a path of the first kind.
    code = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith(("//", "*", "/*")))
    rest = re.sub(r'["\'`](?:\./)?(?:\.\./)+[^"\'`\s]+["\'`]', "", code)
    if re.search(r'project-portfolio-management(?:-(?:service|matcher|mobile-app)-with-\w+|\.github\.io)\b', rest):
        unnamed_reads.add((p.name, ".."))

# What a pattern cannot find, a path built from a name, a whole folder or a path that climbs in steps, is named here by hand. A new
# test that does one of these fails until it is listed. Not noticed: a file added to a test that is listed, a root that is imported
# from another file, and any other way of writing a path: this reads the text of a test and does not run it.
service = "project-portfolio-management-service-with-rust"
named_reads = {
    ("list-stops.test.ts", f"{service}/src"): [
        f"{service}/src/controllers/{n}.rs"
        for n in ("approvals", "bulk", "email_deliveries", "issues", "mod", "paging", "strategy")
    ],
    ("option-values.test.ts", f"{service}/domain/src"): [f"{service}/domain/src/{n}.rs" for n in ("governance", "strategy")],
    ("review-records.test.ts", ".."): ["governance/welsh-translation-review.md", "governance/translation-reviews/de-001.csv"],
    ("dependabot-groups.test.ts", ".."): [".github/dependabot.yml", "project-portfolio-management.github.io/package.json"],
    # These two read every file under the service's src, for the words of the audit trail and of a notification. Not mapped: that would run the web tests before a
    # push for almost every change of the service. GitHub's CI runs them for each pull request and each push to main.
    ("audit-view.test.ts", f"{service}/src"): [],
    ("notification-kinds.test.ts", f"{service}/src"): [],
}
for source, folder in sorted(unnamed_reads ^ set(named_reads)):
    missing.append(f"{source}: reads under '{folder}'; name its files in named_reads (an empty list if it reads none), or remove the entry")
for (source, _), files in named_reads.items():
    for ref in files:
        if not (root / ref).is_file():
            missing.append(f"{source}: {ref} does not exist")
        require("ui", ref, "smoke", source)

# Site sync-content.mjs and site.spec.ts external reads
sync_js = (root / "project-portfolio-management.github.io" / "scripts" / "sync-content.mjs").read_text()
m_docs = re.search(r"const DOCS = \[(.*?)\];", sync_js, re.S)
assert m_docs, "DOCS array not found in sync-content.mjs"
for doc in re.findall(r'"([^"]+)"', m_docs.group(1)):
    require("site", doc, "smoke", "site/scripts/sync-content.mjs")
require("site", "locales/en-001/index.md", "smoke", "site/scripts/sync-content.mjs")
require("site", "SECURITY.md", "smoke", "site/tests/e2e/site.spec.ts")

if missing:
    print("External-file-read census mismatches:")
    for item in missing:
        print(" -", item)
    sys.exit(1)

print("ci-changes census: all external-file-read dependencies verified")
PY

echo "ci-changes: all tests passed"
