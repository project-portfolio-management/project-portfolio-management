#!/usr/bin/env python3
"""Fail if a mobile app's specification states a minimum operating-system version or device class that its build
settings do not have (MD-7).

Each app's `spec/index.md` has one line starting `**Minimum version and devices.**`. This script reads the figures in
that line and compares them with the build:

* Android: `API level N` against `minSdk = N` in `app/build.gradle.kts`.
* iOS and iPadOS: `iOS and iPadOS N.M` against every `IPHONEOS_DEPLOYMENT_TARGET` in the Xcode project and the
  package's `.iOS(.vN)`; `iPhone and iPad` against `TARGETED_DEVICE_FAMILY = "1,2"`.

    python3 scripts/check-mobile-minimums.py              # check both apps
    python3 scripts/check-mobile-minimums.py --self-test  # plant a wrong figure in each and see it found
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ANDROID = ROOT / "project-portfolio-management-mobile-app-with-kotlin"
IOS = ROOT / "project-portfolio-management-mobile-app-with-swift"
MARK = "**Minimum version and devices.**"


# Android's version for each API level the apps might name as a minimum.
ANDROID_VERSIONS = {
    21: "5.0", 22: "5.1", 23: "6.0", 24: "7.0", 25: "7.1", 26: "8.0", 27: "8.1", 28: "9", 29: "10", 30: "11",
    31: "12", 32: "12L", 33: "13", 34: "14", 35: "15", 36: "16",
}


def stated(spec: str) -> str | None:
    """The specification's line of minimums, or None when it has none."""
    return next((line for line in spec.split("\n") if line.lstrip("- ").startswith(MARK)), None)


def android_problems(spec: str, gradle: str) -> list[str]:
    line = stated(spec)
    if line is None:
        return [f"the Android spec has no line starting {MARK}"]
    said = re.search(r"API level (\d+)", line)
    built = re.search(r"^\s*minSdk\s*=\s*(\d+)", gradle, re.M)
    if not said:
        return ["the Android spec's line names no `API level N`"]
    if not built:
        return ["app/build.gradle.kts has no `minSdk = N`"]
    if said.group(1) != built.group(1):
        return [f"the Android spec says API level {said.group(1)}; the build's minSdk is {built.group(1)}"]
    # The version named beside the level must be that level's (review of MD-7: "Android 8.0 (API level 24)" passed).
    version = re.search(r"Android (\d+(?:L|\.\d+)?)", line)
    expected = ANDROID_VERSIONS.get(int(said.group(1)))
    # "Android 7" names 7.0 as well.
    if version and expected and version.group(1).removesuffix(".0") != expected.removesuffix(".0"):
        return [f"the Android spec says Android {version.group(1)}; API level {said.group(1)} is Android {expected}"]
    return []


def ios_problems(spec: str, pbxproj: str, package: str) -> list[str]:
    line = stated(spec)
    if line is None:
        return [f"the iOS spec has no line starting {MARK}"]
    said = re.search(r"iOS and iPadOS (\d+)\.(\d+)", line)
    if not said:
        return ["the iOS spec's line names no `iOS and iPadOS N.M`"]
    version = f"{said.group(1)}.{said.group(2)}"
    out = []
    targets = set(re.findall(r"IPHONEOS_DEPLOYMENT_TARGET = ([0-9.]+);", pbxproj))
    if not targets:
        out.append("the Xcode project has no IPHONEOS_DEPLOYMENT_TARGET")
    for target in sorted(targets - {version}):
        out.append(f"the iOS spec says {version}; the Xcode project has a deployment target of {target}")
    pkg = re.search(r"\.iOS\(\.v(\d+)(?:_(\d+))?\)", package)
    if not pkg:
        out.append("Package.swift names no `.iOS(.vN)`")
    elif f"{pkg.group(1)}.{pkg.group(2) or 0}" != version:
        out.append(f"the iOS spec says {version}; Package.swift says {pkg.group(1)}.{pkg.group(2) or 0}")
    families = set(re.findall(r'TARGETED_DEVICE_FAMILY = "?([0-9,]+)"?;', pbxproj))
    both = "iPhone and iPad" in line
    if both and families != {"1,2"}:
        out.append(f"the iOS spec says iPhone and iPad; the Xcode project's device families are {sorted(families)}")
    if not both:
        out.append("the iOS spec's line does not say `iPhone and iPad`")
    return out


def self_test() -> int:
    a_spec = f"- {MARK} Android 7.0 (API level 24) or later.\n"
    assert android_problems(a_spec, "    minSdk = 24\n") == []
    assert android_problems(a_spec, "    minSdk = 26\n"), "a different minSdk was not reported"
    assert android_problems("no such line\n", "    minSdk = 24\n"), "a spec with no line was not reported"
    wrong = a_spec.replace("Android 7.0", "Android 8.0")
    assert wrong != a_spec, "the self-test's spec names Android 7.0"
    assert android_problems(wrong, "    minSdk = 24\n"), "a version that is not the level's was not reported"
    assert android_problems(a_spec.replace("Android 7.0", "Android 7"), "    minSdk = 24\n") == [], "Android 7 is 7.0"
    ten = a_spec.replace("Android 7.0", "Android 10.0").replace("API level 24", "API level 29")
    assert android_problems(ten, "    minSdk = 29\n") == [], "Android 10.0 is 10"
    twelve_l = a_spec.replace("Android 7.0", "Android 12L").replace("API level 24", "API level 32")
    assert android_problems(twelve_l, "    minSdk = 32\n") == [], "Android 12L is API level 32"
    i_spec = f"- {MARK} iOS and iPadOS 18.0 or later, iPhone and iPad.\n"
    proj = 'IPHONEOS_DEPLOYMENT_TARGET = 18.0;\nTARGETED_DEVICE_FAMILY = "1,2";\n'
    assert ios_problems(i_spec, proj, ".iOS(.v18)") == []
    assert ios_problems(i_spec, proj.replace("18.0", "17.0"), ".iOS(.v18)"), "a different target was not reported"
    assert ios_problems(i_spec, proj, ".iOS(.v17)"), "a different package platform was not reported"
    assert ios_problems(i_spec, proj.replace("1,2", "1"), ".iOS(.v18)"), "a phone-only project was not reported"
    print("self-test: ok (planted a wrong minSdk, deployment target, package platform and device family; each was found)")
    return 0


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    problems = android_problems(
        (ANDROID / "spec" / "index.md").read_text(), (ANDROID / "app" / "build.gradle.kts").read_text()
    ) + ios_problems(
        (IOS / "spec" / "index.md").read_text(),
        (IOS / "PortfolioMobile.xcodeproj" / "project.pbxproj").read_text(),
        (IOS / "PortfolioKit" / "Package.swift").read_text(),
    )
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("each mobile app's stated minimum version and devices equal its build settings")
    return 0


if __name__ == "__main__":
    sys.exit(main())
