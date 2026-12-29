#!/usr/bin/env python3
"""Print a Markdown line coverage table for one mobile test suite (MA-6, AU-156b).

    python3 scripts/mobile-coverage.py swift PATH/PortfolioKit.json
    python3 scripts/mobile-coverage.py simulator PATH/ios-lines.json
    python3 scripts/mobile-coverage.py android
"""

import argparse
import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IOS = ROOT / "project-portfolio-management-mobile-app-with-swift"
ANDROID = ROOT / "project-portfolio-management-mobile-app-with-kotlin"
SWIFT_TARGETS = ("PortfolioAPI", "PortfolioAuth", "PortfolioStub", "PortfolioUI")
ANDROID_MODULES = ("api", "auth", "app")


def swift_sources(simulator):
    """Xcode reports the app and its direct product, PortfolioUI, for the UI suite."""
    root = IOS / "PortfolioKit/Sources"
    if simulator:
        return {
            p.resolve(): directory.name
            for directory in (root / "PortfolioUI", IOS / "PortfolioMobile")
            for p in directory.rglob("*.swift")
        }
    sources = {p.resolve(): p.relative_to(root).parts[0] for p in root.rglob("*.swift")}
    # The entire file is guarded by canImport(UIKit).
    sources.pop((root / "PortfolioUI/AppDelegate.swift").resolve(), None)
    return sources


def android_sources():
    return {
        path: module
        for module in ANDROID_MODULES
        for path in (ANDROID / module / "src/main/kotlin").rglob("*.kt")
    }


def swift_counts(report):
    for section in json.loads(report.read_text())["data"]:
        for entry in section["files"]:
            lines = entry["summary"]["lines"]
            yield Path(entry["filename"]).resolve(), lines["covered"], lines["count"]


def simulator_counts(report):
    for target in json.loads(report.read_text())["targets"]:
        for entry in target["files"]:
            yield Path(entry["path"]).resolve(), entry["coveredLines"], entry["executableLines"]


def android_counts(sources):
    """Use source counters once, never the nested class, method or instruction totals."""
    for module in ANDROID_MODULES:
        project = ANDROID / module
        report = ET.parse(project / "build/reports/coverage/test/debug/report.xml")
        root = project / "src/main/kotlin"
        for package in report.findall("package"):
            for entry in package.findall("sourcefile"):
                path = root / package.attrib["name"] / entry.attrib["name"]
                if path not in sources:
                    continue
                counters = entry.findall("counter[@type='LINE']")
                if len(counters) != 1:
                    raise ValueError(f"expected one LINE counter for {path}")
                covered = int(counters[0].attrib["covered"])
                yield path, covered, covered + int(counters[0].attrib["missed"])


def summary(title, modules, sources, counts):
    totals = {name: (0, 0) for name in modules}
    seen = set()
    for path, covered, total in counts:
        if path not in sources:
            continue
        name = sources[path]
        if path in seen:
            raise ValueError(f"duplicate coverage for {path}")
        seen.add(path)
        if type(covered) is not int or type(total) is not int or not 0 <= covered <= total:
            raise ValueError(f"invalid line counts for {path}")
        hits, lines = totals[name]
        totals[name] = hits + covered, lines + total

    missing = sources.keys() - seen
    if missing:
        raise ValueError("missing coverage for " + ", ".join(str(p) for p in sorted(missing)))
    for name, (covered, total) in totals.items():
        if not total:
            raise ValueError(f"{name} has no executable lines in the report")
        if not covered:
            raise ValueError(f"{name} has no covered lines, check test instrumentation")
    totals["Total"] = tuple(map(sum, zip(*totals.values())))
    rows = [f"## Line coverage for {title}", "", "| Module | Covered | Executable | Coverage |", "|---|---:|---:|---:|"]
    for name, (covered, total) in totals.items():
        rows.append(f"| {name} | {covered} | {total} | {100 * covered / total:.2f}% |")
    return "\n".join(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="suite", required=True)
    modes.add_parser("swift").add_argument("report", type=Path)
    modes.add_parser("simulator").add_argument("report", type=Path)
    modes.add_parser("android")
    args = parser.parse_args()
    try:
        if args.suite == "swift":
            print(summary("Swift package tests on macOS", SWIFT_TARGETS, swift_sources(False), swift_counts(args.report)))
        elif args.suite == "simulator":
            modules = ("PortfolioUI", "PortfolioMobile")
            print(summary("iOS UI tests on the simulator", modules, swift_sources(True), simulator_counts(args.report)))
        else:
            sources = android_sources()
            print(summary("Android debug unit tests", ANDROID_MODULES, sources, android_counts(sources)))
    except (OSError, ValueError, KeyError, TypeError, ET.ParseError) as error:
        sys.exit(f"mobile coverage: {error}")


if __name__ == "__main__":
    main()
