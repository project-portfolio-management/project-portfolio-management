#!/usr/bin/env python3
"""Check the mobile coverage readers with small reports and a disposable source tree."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path


class MobileCoverage(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.script = self.root / "scripts/mobile-coverage.py"
        self.script.parent.mkdir()
        shutil.copyfile(Path(__file__).with_name(self.script.name), self.script)

    def report(self, *args, error=None):
        result = subprocess.run([sys.executable, self.script, *args], capture_output=True, text=True)
        if error:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)
            self.assertEqual(result.stdout, "")
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_swift(self):
        package = self.root / "project-portfolio-management-mobile-app-with-swift/PortfolioKit"
        report = self.root / "PortfolioKit.json"
        files = []

        def add(path, covered, count):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
            files.append({"filename": str(path), "summary": {"lines": {"count": count, "covered": covered}}})

        def check(error=None):
            report.write_text(json.dumps({"data": [{"files": files}]}))
            return self.report("swift", report, error=error)

        for target in ("PortfolioAPI", "PortfolioAuth", "PortfolioStub"):
            add(package / "Sources" / target / "Model.swift", 1, 1)
        add(package / "Tests/PortfolioUI/Screen.swift", 100, 100)
        add(self.root / "vendor/Lily/Sources/PortfolioUI/View.swift", 100, 100)
        check("PortfolioUI has no executable lines")
        add(package / "Sources/PortfolioUI/Screen.swift", 1, 2)
        (package / "Sources/PortfolioUI/AppDelegate.swift").touch()
        add(package / "Sources/PortfolioUI/Unused.swift", 0, 5)
        self.assertIn("| Total | 4 | 10 | 40.00% |", check())
        unused = files.pop()
        check("missing coverage for")
        files.append(unused)
        files.append(files[-1])
        check("duplicate coverage")
        files.pop()
        files[-1]["summary"]["lines"]["covered"] = 8
        check("invalid line counts")

    def test_swift_symlinked_sources_excludes_app_delegate(self):
        real_sources = self.root / "real-swift-sources"
        package = self.root / "project-portfolio-management-mobile-app-with-swift/PortfolioKit"
        package.mkdir(parents=True, exist_ok=True)
        (package / "Sources").symlink_to(real_sources)
        report = self.root / "PortfolioKit-symlink.json"
        files = []

        for target in ("PortfolioAPI", "PortfolioAuth", "PortfolioStub", "PortfolioUI"):
            src = real_sources / target / "Model.swift"
            src.parent.mkdir(parents=True, exist_ok=True)
            src.touch()
            files.append({"filename": str(src), "summary": {"lines": {"count": 2, "covered": 2}}})
        (real_sources / "PortfolioUI/AppDelegate.swift").touch()

        report.write_text(json.dumps({"data": [{"files": files}]}))
        self.assertIn("| Total | 8 | 8 | 100.00% |", self.report("swift", report))

    def test_simulator(self):
        ios = self.root / "project-portfolio-management-mobile-app-with-swift"
        report = self.root / "ios-lines.json"
        files = []

        def add(path, covered, total):
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
            files.append({"path": str(path), "coveredLines": covered, "executableLines": total})

        def check(error=None):
            report.write_text(json.dumps({"targets": [{"name": "PortfolioMobile.app", "files": files}]}))
            return self.report("simulator", report, error=error)

        add(ios / "PortfolioKit/Sources/PortfolioUI/Library.swift", 1, 2)
        add(ios / "PortfolioKit/Sources/PortfolioAPI/Library.swift", 100, 100)
        add(ios / "PortfolioMobileUITests/Tests.swift", 100, 100)
        add(ios / "build/Generated.swift", 100, 100)
        check("PortfolioMobile has no executable lines")
        add(ios / "PortfolioMobile/PortfolioMobileApp.swift", 2, 2)
        delegate = ios / "PortfolioKit/Sources/PortfolioUI/AppDelegate.swift"
        delegate.touch()
        check("missing coverage for")
        add(delegate, 0, 2)
        table = check()
        self.assertIn("| PortfolioMobile | 2 | 2 | 100.00% |", table)
        self.assertIn("| Total | 3 | 6 | 50.00% |", table)

    def test_android(self):
        def write(module, covered, missed):
            project = self.root / "project-portfolio-management-mobile-app-with-kotlin" / module
            source = project / "src/main/kotlin/sample/View.kt"
            source.parent.mkdir(parents=True, exist_ok=True)
            source.touch()
            report = project / "build/reports/coverage/test/debug/report.xml"
            report.parent.mkdir(parents=True, exist_ok=True)
            report.write_text(f"""<report><package name="sample">
              <sourcefile name="View.kt"><counter type="INSTRUCTION" missed="0" covered="99"/>
                <counter type="LINE" missed="{missed}" covered="{covered}"/></sourcefile>
              <sourcefile name="Generated.kt"><counter type="LINE" missed="0" covered="100"/></sourcefile>
              </package><counter type="LINE" missed="0" covered="100"/></report>""")

        write("api", 1, 0)
        write("auth", 2, 1)
        self.report("android", error="report.xml")
        write("app", 0, 6)
        self.report("android", error="app has no covered lines")
        write("app", 2, 4)
        table = self.report("android")
        self.assertIn("| app | 2 | 6 | 33.33% |", table)
        self.assertIn("| Total | 5 | 10 | 50.00% |", table)
        write("app", 2, -1)
        self.report("android", error="invalid line counts")
        write("app", 2, 4)
        app = self.root / "project-portfolio-management-mobile-app-with-kotlin/app"
        (app / "src/main/kotlin/sample/Other.kt").touch()
        self.report("android", error="missing coverage for")


if __name__ == "__main__":
    unittest.main()
