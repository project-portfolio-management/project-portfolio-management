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
for p in ui_tests.rglob("*.ts"):
    text = p.read_text(encoding="utf-8", errors="replace")
    rel_src = str(p.relative_to(root))
    for m in re.finditer(r'["\']((?:\.\./)+[^"\']+)["\']', text):
        raw = m.group(1)
        # Skip internal ui paths and deliberate path-traversal test payloads
        if "etc/passwd" in raw or raw.startswith("../../src/") or raw.startswith("../tests/"):
            continue
        resolved = (p.parent / raw).resolve()
        try:
            rel = resolved.relative_to(root.resolve())
        except ValueError:
            continue
        if rel.parts[0] != "project-portfolio-management-ui-with-svelte" and (resolved.is_file() or resolved.is_dir()):
            sample = str(rel)
            if resolved.is_dir():
                sample = str(rel / "sample")
            require("ui", sample, "smoke", rel_src)
    if 'resolve(process.cwd(), "../compose.yaml")' in text:
        require("ui", "compose.yaml", "smoke", rel_src)
    if 'join(process.cwd(), "..", "governance")' in text:
        require("ui", "governance/welsh-translation-review.md", "smoke", rel_src)
        require("ui", "governance/translation-reviews/de-001.csv", "smoke", rel_src)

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
