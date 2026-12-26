#!/usr/bin/env python3
"""Scan OCI images and lockfiles with Anchore Grype and Syft (no Google / OSV-Scanner dependency).

Checks:
- Downloads pinned Grype and Syft binaries (verified by SHA-256) into PPM_TOOL_CACHE if not on PATH.
- Before interpreting any report (especially zero findings), verifies scanner coverage:
    * For images: confirms OS package count (deb) > 0 AND expected app package type count > 0.
    * For lockfiles: confirms total cataloged packages > 0 per lockfile.
- Validates every exception in governance/vulnerability-exceptions.toml has id, reason, owner,
  mitigation, and a non-expired expires date (YYYY-MM-DD).
- Blocks (exit 1) on:
    * Any unexcepted fixable High or Critical finding.
    * Any Known Exploited Vulnerability (knownExploited non-empty) at any severity.
    * With --release: any unexcepted remaining (unfixed) High or Critical finding.

Usage:
    python3 scripts/scan-vulnerabilities.py image <target> --expect-app-type rust-crate|npm [--config ...] [--release]
    python3 scripts/scan-vulnerabilities.py lockfiles --config ... --lockfile=... [--lockfile=...]
    python3 scripts/scan-vulnerabilities.py --self-test
"""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.request
from pathlib import Path
from typing import Any

GRYPE_VERSION = "0.124.0"
GRYPE_SHA256 = {
    ("linux", "amd64"): "eac3d7bfde660dcf286c32da3e470e1dd957fe5fe31bf4b32967587b35fb28fe",
    ("linux", "arm64"): "aa47fcf12b17facbb55c7d620ce2eb819e2bc4a2fd3f1b5a67c416532cb5f145",
    ("darwin", "amd64"): "99d9e657523dd7299c7ec382ce1ee42749bbd8a1dce9f04dc4fcd4d35b83422e",
    ("darwin", "arm64"): "0b7a3ebc5060c8b5d45c3f888c8d51c7d07b722326618c4bd3b1cfcffc5ed2e8",
}

SYFT_VERSION = "1.58.0"
SYFT_SHA256 = {
    ("linux", "amd64"): "8bf6b1b9f1cd0b9eaca595f8f4b45f5d2815850a5b0f78d31fac0023772d24e8",
    ("linux", "arm64"): "3d9c44f7ce58599d3bd81461dfec1db79d0df5590485376831b079896448b1e2",
    ("darwin", "amd64"): "2c9a9b71cc4437e3cf32a4f1ff05867cb4afc8a8f7fa93ee1dc4dcd6de632cc4",
    ("darwin", "arm64"): "24818be31c9473ad791e80802412e0942da8a2747facb53432b0c3053a699053",
}

DEFAULT_CONFIG = Path("governance/vulnerability-exceptions.toml")


def host_key() -> tuple[str, str]:
    sysname = platform.system().lower()
    machine = platform.machine().lower()
    arch = "arm64" if machine in {"arm64", "aarch64"} else "amd64"
    return sysname, arch


def ensure_tool(name: str, version: str, checksums: dict[tuple[str, str], str]) -> str:
    if found := shutil.which(name):
        return found
    os_name, arch = host_key()
    expected = checksums.get((os_name, arch))
    if not expected:
        raise RuntimeError(f"no pinned {name} checksum for {os_name}/{arch}")
    cache_dir = Path(os.environ.get("PPM_TOOL_CACHE", Path.home() / ".cache" / "ppm-tools")) / f"{name}-{version}"
    binary = cache_dir / name
    if binary.is_file() and os.access(binary, os.X_OK):
        return str(binary)
    cache_dir.mkdir(parents=True, exist_ok=True)
    archive_name = f"{name}_{version}_{os_name}_{arch}.tar.gz"
    url = f"https://github.com/anchore/{name}/releases/download/v{version}/{archive_name}"
    print(f"Downloading {name} v{version} from {url} ...", file=sys.stderr)
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp) / archive_name
        urllib.request.urlretrieve(url, archive)
        digest = hashlib.sha256(archive.read_bytes()).hexdigest()
        if digest != expected:
            raise RuntimeError(f"{archive_name} sha256 mismatch: got {digest}, expected {expected}")
        with tarfile.open(archive, "r:gz") as tf:
            tf.extract(name, path=cache_dir, filter="data")
        binary.chmod(0o755)
    return str(binary)


def load_exceptions(path: Path, *, today: dt.date | None = None) -> tuple[dict[str, dict[str, str]], list[str]]:
    today = today or dt.date.today()
    errors: list[str] = []
    if not path.is_file():
        return {}, [f"exceptions file not found: {path}"]
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    entries: dict[str, dict[str, str]] = {}
    for idx, item in enumerate(data.get("exceptions", []), 1):
        missing = [k for k in ("id", "reason", "owner", "mitigation", "expires") if not str(item.get(k, "")).strip()]
        if missing:
            errors.append(f"{path}: exception #{idx} missing required field(s): {', '.join(missing)}")
            continue
        exc_id = str(item["id"]).strip()
        try:
            exp = dt.date.fromisoformat(str(item["expires"]).strip())
        except ValueError:
            errors.append(f"{path}: exception {exc_id} has invalid expires date: {item['expires']}")
            continue
        if exp < today:
            errors.append(f"{path}: exception {exc_id} expired on {exp.isoformat()}")
            continue
        entries[exc_id] = {k: str(item[k]).strip() for k in ("id", "reason", "owner", "mitigation", "expires")}
    return entries, errors


def check_coverage(
    artifacts: list[dict[str, Any]],
    *,
    required_types: set[str],
    label: str,
) -> list[str]:
    counts: dict[str, int] = {}
    for art in artifacts:
        t = str(art.get("type", "")).lower()
        counts[t] = counts.get(t, 0) + 1
    errors: list[str] = []
    if not artifacts:
        errors.append(f"coverage check failed for {label}: scanner cataloged 0 packages")
        return errors
    for req in sorted(required_types):
        if counts.get(req, 0) == 0:
            errors.append(f"coverage check failed for {label}: 0 packages of required type `{req}` (saw {counts})")
    return errors


def match_ids(vuln: dict[str, Any]) -> set[str]:
    ids = {str(vuln.get("id", "")).strip()}
    for related in vuln.get("relatedVulnerabilities", []) or []:
        if rid := str(related.get("id", "")).strip():
            ids.add(rid)
    ids.discard("")
    return ids


def evaluate_matches(
    matches: list[dict[str, Any]],
    exceptions: dict[str, dict[str, str]],
    *,
    release_mode: bool,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    blocking: list[dict[str, Any]] = []
    review: list[dict[str, Any]] = []
    for m in matches:
        vuln = m.get("vulnerability", {}) or {}
        severity = str(vuln.get("severity", "Unknown")).capitalize()
        fix_state = str((vuln.get("fix") or {}).get("state", "")).lower()
        is_fixed = fix_state == "fixed"
        kev = bool(vuln.get("knownExploited"))
        ids = match_ids(vuln)
        excepted = any(i in exceptions for i in ids)
        record = {
            "id": str(vuln.get("id", "unknown")),
            "severity": severity,
            "fixed": is_fixed,
            "kev": kev,
            "package": str((m.get("artifact") or {}).get("name", "unknown")),
            "version": str((m.get("artifact") or {}).get("version", "unknown")),
            "fix_versions": ",".join((vuln.get("fix") or {}).get("versions") or []),
            "excepted": excepted,
        }
        if excepted:
            continue
        if kev or (severity in {"High", "Critical"} and is_fixed):
            blocking.append(record)
        elif severity in {"High", "Critical"}:
            review.append(record)
            if release_mode:
                blocking.append(record)
    return blocking, review


def print_table(title: str, rows: list[dict[str, Any]]) -> None:
    if not rows:
        return
    print(f"\n{title} ({len(rows)}):")
    print(f"  {'ID':<22} {'SEV':<9} {'FIXED':<6} {'KEV':<4} {'PACKAGE':<32} {'VERSION':<14} {'FIX'}")
    for r in rows:
        print(
            f"  {r['id']:<22} {r['severity']:<9} {str(r['fixed']):<6} {str(r['kev']):<4} "
            f"{r['package']:<32} {r['version']:<14} {r['fix_versions']}"
        )


def run_json(cmd: list[str]) -> dict[str, Any]:
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"command failed ({proc.returncode}): {' '.join(cmd)}\n{proc.stderr.strip()}")
    return json.loads(proc.stdout)


def scan_image(args: argparse.Namespace) -> int:
    exceptions, exc_errs = load_exceptions(Path(args.config))
    if exc_errs:
        for e in exc_errs:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    syft = ensure_tool("syft", SYFT_VERSION, SYFT_SHA256)
    grype = ensure_tool("grype", GRYPE_VERSION, GRYPE_SHA256)
    target = args.target
    if Path(target).is_file() and not target.startswith(("oci-archive:", "dir:", "registry:")):
        target = f"oci-archive:{target}"

    sbom_data = run_json([syft, target, "--select-catalogers", "+sbom-cataloger", "-o", "syft-json"])
    artifacts = sbom_data.get("artifacts", []) or []
    required = {"deb", args.expect_app_type}
    cov_errs = check_coverage(artifacts, required_types=required, label=target)
    if cov_errs:
        for e in cov_errs:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    print(f"Coverage OK for {target}: {len(artifacts)} packages cataloged (required types present: {', '.join(sorted(required))})")

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as tf:
        json.dump(sbom_data, tf)
        sbom_file = Path(tf.name)
    try:
        report = run_json([grype, f"sbom:{sbom_file}", "-o", "json"])
    finally:
        sbom_file.unlink(missing_ok=True)

    blocking, review = evaluate_matches(report.get("matches", []) or [], exceptions, release_mode=args.release)
    print_table("Unfixed High/Critical findings for review", review)
    print_table("Blocking findings", blocking)
    if blocking:
        print(f"\nFAIL: {len(blocking)} blocking vulnerability finding(s) in {target}", file=sys.stderr)
        return 1
    print(f"PASS: no blocking vulnerability findings in {target}")
    return 0


def scan_lockfiles(args: argparse.Namespace) -> int:
    exceptions, exc_errs = load_exceptions(Path(args.config))
    if exc_errs:
        for e in exc_errs:
            print(f"ERROR: {e}", file=sys.stderr)
        return 1
    syft = ensure_tool("syft", SYFT_VERSION, SYFT_SHA256)
    grype = ensure_tool("grype", GRYPE_VERSION, GRYPE_SHA256)
    failed = 0
    for lockfile in args.lockfile:
        p = Path(lockfile)
        if not p.is_file():
            print(f"ERROR: lockfile not found: {lockfile}", file=sys.stderr)
            failed += 1
            continue
        sbom_data = run_json([syft, f"file:{p}", "-o", "syft-json"])
        artifacts = sbom_data.get("artifacts", []) or []
        req_type = "rust-crate" if p.name == "Cargo.lock" else "npm"
        cov_errs = check_coverage(artifacts, required_types={req_type}, label=str(p))
        if cov_errs:
            for e in cov_errs:
                print(f"ERROR: {e}", file=sys.stderr)
            failed += 1
            continue
        print(f"Coverage OK for {p}: {len(artifacts)} {req_type} package(s)")
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as tf:
            json.dump(sbom_data, tf)
            sbom_file = Path(tf.name)
        try:
            report = run_json([grype, f"sbom:{sbom_file}", "-o", "json"])
        finally:
            sbom_file.unlink(missing_ok=True)
        blocking, review = evaluate_matches(report.get("matches", []) or [], exceptions, release_mode=args.release)
        print_table(f"Unfixed High/Critical findings in {p}", review)
        print_table(f"Blocking findings in {p}", blocking)
        if blocking:
            failed += len(blocking)
    if failed:
        print(f"\nFAIL: {failed} lockfile error(s) or blocking finding(s)", file=sys.stderr)
        return 1
    print("PASS: all lockfiles passed coverage and vulnerability gates")
    return 0


def self_test() -> int:
    # 1. Coverage check refuses 0 packages or missing required type.
    assert check_coverage([], required_types={"deb", "rust-crate"}, label="empty")
    assert check_coverage([{"type": "deb"}], required_types={"deb", "rust-crate"}, label="no-rust")
    assert check_coverage([{"type": "deb"}, {"type": "rust-crate"}], required_types={"deb", "rust-crate"}, label="ok") == []

    # 2. Exception validation catches missing fields and expiry.
    with tempfile.TemporaryDirectory() as tmp:
        bad = Path(tmp) / "bad.toml"
        bad.write_text('[[exceptions]]\nid = "CVE-1"\nreason = "r"\n', encoding="utf-8")
        _, errs = load_exceptions(bad, today=dt.date(2026, 12, 25))
        assert errs, "missing exception fields should fail"

        expired = Path(tmp) / "expired.toml"
        expired.write_text(
            '[[exceptions]]\nid = "CVE-1"\nreason = "r"\nowner = "m"\nmitigation = "x"\nexpires = "2026-01-01"\n',
            encoding="utf-8",
        )
        _, errs = load_exceptions(expired, today=dt.date(2026, 12, 25))
        assert errs and "expired" in errs[0], errs

        good = Path(tmp) / "good.toml"
        good.write_text(
            '[[exceptions]]\nid = "CVE-EX"\nreason = "r"\nowner = "m"\nmitigation = "x"\nexpires = "2027-12-31"\n',
            encoding="utf-8",
        )
        exc, errs = load_exceptions(good, today=dt.date(2026, 12, 25))
        assert not errs and "CVE-EX" in exc

    # 3. Blocking logic: fixable High/Critical blocks, any KEV blocks, unfixed High reviews (and blocks in --release), exception allows.
    matches = [
        {"vulnerability": {"id": "CVE-FIX", "severity": "High", "fix": {"state": "fixed", "versions": ["2.0"]}}},
        {"vulnerability": {"id": "CVE-KEV", "severity": "Low", "fix": {"state": "not-fixed"}, "knownExploited": [{"cve": "CVE-KEV"}]}},
        {"vulnerability": {"id": "CVE-UNFIX", "severity": "Critical", "fix": {"state": "not-fixed"}}},
        {"vulnerability": {"id": "CVE-EX", "severity": "Critical", "fix": {"state": "fixed", "versions": ["9.0"]}}},
    ]
    blocking, review = evaluate_matches(matches, exc, release_mode=False)
    assert {r["id"] for r in blocking} == {"CVE-FIX", "CVE-KEV"}, blocking
    assert {r["id"] for r in review} == {"CVE-UNFIX"}, review
    blocking_rel, _ = evaluate_matches(matches, exc, release_mode=True)
    assert {r["id"] for r in blocking_rel} == {"CVE-FIX", "CVE-KEV", "CVE-UNFIX"}, blocking_rel
    print("self-test passed: coverage, exception expiry/fields, fixable High/Critical, KEV, and release gating verified")
    return 0


def main() -> int:
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        return self_test()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_img = sub.add_parser("image")
    p_img.add_argument("target")
    p_img.add_argument("--expect-app-type", required=True, choices=("rust-crate", "npm"))
    p_img.add_argument("--config", default=str(DEFAULT_CONFIG))
    p_img.add_argument("--release", action="store_true")
    p_img.set_defaults(func=scan_image)

    p_lock = sub.add_parser("lockfiles")
    p_lock.add_argument("--config", default=str(DEFAULT_CONFIG))
    p_lock.add_argument("--lockfile", action="append", required=True)
    p_lock.add_argument("--release", action="store_true")
    p_lock.set_defaults(func=scan_lockfiles)

    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
