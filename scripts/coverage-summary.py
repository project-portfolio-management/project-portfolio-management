#!/usr/bin/env python3
"""Summarize a cargo-llvm-cov JSON report by crate, and name the least-covered files.

    python3 scripts/coverage-summary.py [REPORT] [--least N] [--min-lines M] [--crate NAME] [--markdown] [--check-floors]
    python3 scripts/coverage-summary.py --self-test

REPORT defaults to project-portfolio-management-service-with-rust/target/coverage/llvm-cov-report.json, which
`make coverage` (llvm-cov.sh) and CI's `coverage` job (llvm-cov.sh --db) write. The crates are told apart by
directory: `domain/src` (the domain crate), `datetime/src`, `migration/src`, and the service's own `src`.
`--least N` lists the N files with the lowest line coverage (of those with at least M coverable lines, default 20),
for every crate or for `--crate`. `--markdown` writes tables instead of plain text (CI appends them to the job
summary). `--check-floors` enforces the per-crate floors (OQ-28, AU-156) toward the 99% aim, comparing each crate's
line coverage rounded to two decimal places against `FLOORS`.
"""

import argparse
import json
import sys
import tempfile
from pathlib import Path

SERVICE = "project-portfolio-management-service-with-rust"
CRATES = [
    ("domain", "domain/src/"),
    ("datetime", "datetime/src/"),
    ("migration", "migration/src/"),
    ("service", "src/"),
]
# OQ-28 / AU-156 (2026-12-26): 99% is the aim; no Rust crate may fall below its last measured CI figure
# (CI run 51865435902 on af72bb8b, 2026-12-26). Floors can only rise.
AIM_PCT = 99.0
FLOORS = {
    "domain": 99.48,
    "datetime": 99.21,
    "migration": 99.71,
    "service": 97.56,
}


def relative(path):
    """The file's path relative to the service directory (llvm-cov writes absolute paths)."""
    text = "/".join(path) if isinstance(path, list) else str(path)
    text = text.replace("//", "/")
    marker = SERVICE + "/"
    return text.split(marker, 1)[1] if marker in text else text


def crate_of(rel):
    for name, prefix in CRATES:
        if rel.startswith(prefix):
            return name
    return "other"


def pct(covered, coverable):
    return 100.0 * covered / coverable if coverable else 0.0


def check_floors(totals):
    """Return error messages for any crate in FLOORS that is missing or below its rounded floor."""
    problems = []
    for crate, floor in FLOORS.items():
        if crate not in totals:
            problems.append(f"{crate}: missing from coverage report (floor {floor:.2f}%)")
            continue
        cov, able, _ = totals[crate]
        measured = round(pct(cov, able), 2)
        if measured < floor:
            problems.append(
                f"{crate}: {measured:.2f}% ({cov} / {able}) is below floor {floor:.2f}% (aim {AIM_PCT:.1f}%)"
            )
    return problems


def self_test():
    """Verify floor checks on the baseline (including rounding), a regression, and a missing crate."""
    baseline = {
        "domain": (36496, 36687, 122),
        "datetime": (2374, 2393, 10),  # 99.2060% rounds to 99.21%
        "migration": (347, 348, 1),
        "service": (75152, 77030, 237),
    }
    assert check_floors(baseline) == [], f"baseline failed: {check_floors(baseline)}"

    regressed = dict(baseline)
    regressed["service"] = (75140, 77030, 237)
    errors = check_floors(regressed)
    assert len(errors) == 1 and errors[0].startswith("service:"), f"unexpected: {errors}"

    missing = dict(baseline)
    del missing["migration"]
    errors = check_floors(missing)
    assert len(errors) == 1 and "migration: missing" in errors[0], f"unexpected: {errors}"

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as tf:
        json.dump(
            {
                "data": [
                    {
                        "files": [
                            {
                                "filename": f"/repo/{SERVICE}/{prefix}lib.rs",
                                "summary": {"lines": {"covered": c, "count": a}},
                            }
                            for name, prefix in CRATES
                            for c, a, _ in [baseline[name]]
                        ]
                    }
                ]
            },
            tf,
        )
        tmp_path = Path(tf.name)
    try:
        loaded = json.loads(tmp_path.read_text())
        assert len(loaded["data"][0]["files"]) == len(CRATES)
    finally:
        tmp_path.unlink(missing_ok=True)
    print("coverage-summary self-test passed")
    return 0


def main():
    default = Path(__file__).resolve().parent.parent / SERVICE / "target/coverage/llvm-cov-report.json"
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("report", nargs="?", default=str(default))
    ap.add_argument("--least", type=int, default=0)
    ap.add_argument("--min-lines", type=int, default=20)
    ap.add_argument("--crate", choices=[c for c, _ in CRATES] + ["other"])
    ap.add_argument("--markdown", action="store_true")
    ap.add_argument("--check-floors", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        report = json.loads(Path(args.report).read_text())
    except (OSError, ValueError) as e:
        print(f"coverage-summary: cannot read {args.report}: {e}", file=sys.stderr)
        return 2

    files = []
    for f in (report.get("data") or [{}])[0].get("files", []):
        rel = relative(f["filename"])
        lines = f.get("summary", {}).get("lines", {})
        files.append((rel, crate_of(rel), int(lines.get("covered", 0)), int(lines.get("count", 0))))

    totals = {}
    for _, crate, cov, able in files:
        c, a, n = totals.get(crate, (0, 0, 0))
        totals[crate] = (c + cov, a + able, n + 1)
    all_cov = sum(c for c, _, _ in totals.values())
    all_able = sum(a for _, a, _ in totals.values())

    order = [c for c, _ in CRATES] + ["other"]
    if args.markdown:
        print("| Crate | Files | Lines covered | Coverable | Coverage | Floor | Aim |")
        print("|---|---|---|---|---|---|---|")
        for crate in order:
            if crate in totals:
                c, a, n = totals[crate]
                floor_str = f"{FLOORS[crate]:.2f}%" if crate in FLOORS else "—"
                aim_str = f"{AIM_PCT:.1f}%" if crate in FLOORS else "—"
                print(f"| {crate} | {n} | {c} | {a} | {pct(c, a):.2f}% | {floor_str} | {aim_str} |")
        print(f"| **all** | {len(files)} | {all_cov} | {all_able} | **{pct(all_cov, all_able):.2f}%** | — | {AIM_PCT:.1f}% |")
    else:
        for crate in order:
            if crate in totals:
                c, a, n = totals[crate]
                floor_note = f"  (floor {FLOORS[crate]:.2f}%, aim {AIM_PCT:.1f}%)" if crate in FLOORS else ""
                print(f"{crate:<10} {pct(c, a):6.2f}%  {c:>6} / {a:<6} lines in {n} files{floor_note}")
        print(f"{'all':<10} {pct(all_cov, all_able):6.2f}%  {all_cov:>6} / {all_able:<6} lines in {len(files)} files")

    if args.least:
        chosen = [f for f in files if f[3] >= args.min_lines and (args.crate is None or f[1] == args.crate)]
        chosen.sort(key=lambda f: (pct(f[2], f[3]), -f[3], f[0]))
        print()
        if args.markdown:
            print(f"Least covered ({args.least}, at least {args.min_lines} coverable lines):")
            print()
            print("| File | Covered | Coverable | Coverage |")
            print("|---|---|---|---|")
            for rel, _, c, a in chosen[: args.least]:
                print(f"| `{rel}` | {c} | {a} | {pct(c, a):.1f}% |")
        else:
            for rel, _, c, a in chosen[: args.least]:
                print(f"{pct(c, a):6.2f}%  {c:>5} / {a:<5}  {rel}")

    if args.check_floors:
        problems = check_floors(totals)
        if problems:
            for problem in problems:
                print(f"coverage-summary: FAIL: {problem}", file=sys.stderr)
            return 1
        print(f"coverage-summary: all crate floors met (aim {AIM_PCT:.1f}%)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
