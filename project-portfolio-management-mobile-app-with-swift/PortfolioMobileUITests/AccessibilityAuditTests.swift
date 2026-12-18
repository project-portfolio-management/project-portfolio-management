// MA-4: the platform's accessibility audit (XCUIApplication.performAccessibilityAudit) over every screen of the first
// slice, at the default text size and the largest accessibility size. An ignored issue is listed in `isIgnored` with its
// reason; the list may only shrink.

import XCTest

final class AccessibilityAuditTests: XCTestCase {
    static let sizes: [String?] = [nil, "UICTContentSizeCategoryAccessibilityXXXL"]

    override func setUp() {
        continueAfterFailure = true
    }

    /// Issues the audit reports that are not the app's, each with its reason.
    @MainActor static func isIgnored(_ issue: XCUIAccessibilityAuditIssue, in app: XCUIApplication) -> Bool {
        guard issue.auditType == .contrast else { return false }
        // A contrast issue with no element: rows fading under the system bars' scroll-edge effect (as in Lily's own
        // examples). The app's colour pairs are Lily's, checked at 4.5:1 by LilyThemes' token tests.
        guard let element = issue.element else { return true }
        // The system search field's own placeholder, drawn by iOS in its own grey.
        if element.elementType == .searchField { return true }
        return false
    }

    /// Runs the audit and fails once per issue not ignored, naming the element, so a failure says where to look.
    @MainActor private func audit(_ app: XCUIApplication, _ screen: String, file: StaticString = #filePath, line: UInt = #line) {
        var found: [String] = []
        var underTheBar: [(type: XCUIElement.ElementType, label: String)] = []
        let bar = barBottom(app)
        // Every check, in two runs. One of them changes the app's text size and back; a contrast measured meanwhile reads the
        // pixels where the text no longer is, which failed on CI's slow runner (AG-30). So contrast goes first, on its own.
        for checks in [XCUIAccessibilityAuditType.contrast, .all.subtracting(.contrast)] {
            do {
                try app.performAccessibilityAudit(for: checks) { issue in
                    if Self.isIgnored(issue, in: app) { return true }
                    if issue.auditType == .contrast, let element = issue.element, element.frame.minY < bar,
                        element.frame.height <= self.screenBottom(app) - bar {
                        underTheBar.append((element.elementType, element.label))
                        return true
                    }
                    let element = issue.element.map {
                        "\($0.elementType.rawValue) '\($0.label)' id '\($0.identifier)' at \($0.frame)"
                    } ?? "no element"
                    found.append("\(issue.compactDescription): \(element). \(issue.detailedDescription)")
                    return true
                }
            } catch {
                found.append("the audit did not run: \(error)")
            }
        }
        for element in underTheBar {
            found += contrast(of: element.label, element.type, clearOfTheBarIn: app)
        }
        for issue in found { XCTFail("\(screen): \(issue)", file: file, line: line) }
    }

    @MainActor private func barBottom(_ app: XCUIApplication) -> CGFloat {
        app.navigationBars.allElementsBoundByIndex.map(\.frame.maxY).max() ?? 0
    }

    /// Above the home indicator.
    @MainActor private func screenBottom(_ app: XCUIApplication) -> CGFloat { app.frame.maxY - 34 }

    /// iOS blurs what is scrolled under the navigation bar, so a contrast measured there says nothing of the app's colours. It is
    /// not ignored: the element is scrolled clear of the bar and measured again, and it fails if it cannot be.
    @MainActor private func contrast(of label: String, _ type: XCUIElement.ElementType, clearOfTheBarIn app: XCUIApplication) -> [String] {
        let element = app.descendants(matching: type).matching(NSPredicate(format: "label == %@", label)).firstMatch
        let bar = barBottom(app)
        let bottom = screenBottom(app)
        // Wholly on the screen: what is off it is not measured.
        func isClear() -> Bool {
            guard element.exists else { return false }
            let frame = element.frame
            return frame.minY >= bar && frame.maxY <= bottom
        }
        // A list makes its rows as they come into view, and the audit's change of text size leaves it at its top: one that is
        // not there yet is further down.
        for _ in 0..<12 where !isClear() {
            let down = element.exists ? bar + 5 - element.frame.minY : -250
            let start = app.coordinate(withNormalizedOffset: CGVector(dx: 0.97, dy: down > 0 ? 0.4 : 0.7))
            let end = start.withOffset(CGVector(dx: 0, dy: max(-300, min(down, 300))))
            start.press(forDuration: 0.05, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.3)
        }
        guard isClear() else { return ["'\(label)' could not be scrolled clear of the bar, so its contrast is not known"] }
        var found: [String] = []
        do {
            try app.performAccessibilityAudit(for: .contrast) { issue in
                if issue.element?.label == label {
                    found.append("\(issue.compactDescription), clear of the bar: '\(label)' at \(element.frame). \(issue.detailedDescription)")
                }
                return true
            }
        } catch {
            found.append("the audit of '\(label)' did not run: \(error)")
        }
        return found
    }

    @MainActor func testThePlansList() {
        for size in Self.sizes {
            let app = launchStub(textSize: size)
            XCTAssertTrue(app.buttons["plan-row-\(Fixture.harbour)"].waitForExistence(timeout: 10))
            audit(app, "plans at \(size ?? "default")")
            app.terminate()
        }
    }

    @MainActor func testThePlanScreenAndTheMoveSheet() {
        for size in Self.sizes {
            let app = launchStub(textSize: size)
            let row = app.buttons["plan-row-\(Fixture.harbour)"]
            XCTAssertTrue(row.waitForExistence(timeout: 10))
            row.tap()
            XCTAssertTrue(app.staticTexts["HRB-2026"].waitForExistence(timeout: 10))
            audit(app, "plan at \(size ?? "default")")
            let task = app.buttons["task-row-\(Fixture.tenderTask)"]
            reveal(task, in: app)
            audit(app, "plan, scrolled, at \(size ?? "default")")
            reveal(task, in: app)
            task.tap()
            XCTAssertTrue(app.buttons["move-done"].waitForExistence(timeout: 10))
            audit(app, "move sheet at \(size ?? "default")")
            app.terminate()
        }
    }

    @MainActor func testTheNewPlanFormWithItsErrors() {
        for size in Self.sizes {
            let app = launchStub(textSize: size)
            let new = app.buttons["new-plan"]
            XCTAssertTrue(new.waitForExistence(timeout: 10))
            new.tap()
            XCTAssertTrue(app.navigationBars["New plan"].waitForExistence(timeout: 10))
            audit(app, "new plan at \(size ?? "default")")
            let save = app.buttons["new-plan-save"]
            reveal(save, in: app)
            audit(app, "new plan, scrolled, at \(size ?? "default")")
            reveal(save, in: app)
            save.tap()
            // The form scrolls the summary into view itself (a swipe down here would close the sheet).
            let shown = app.labelled(containing: "There is a problem").firstMatch.waitForExistence(timeout: 10)
            XCTAssertTrue(shown)
            audit(app, "new plan with errors at \(size ?? "default")")
            app.terminate()
        }
    }

    @MainActor func testTheServerAndSignInScreens() {
        for size in Self.sizes {
            let app = launchStub(start: "-stub-server-screen", textSize: size)
            XCTAssertTrue(app.navigationBars["Server"].waitForExistence(timeout: 10))
            audit(app, "server at \(size ?? "default")")
            let save = app.buttons["server-save"]
            reveal(save, in: app)
            audit(app, "server, scrolled, at \(size ?? "default")")
            app.terminate()

            let signIn = launchStub(start: "-stub-sign-in-screen", textSize: size)
            XCTAssertTrue(signIn.navigationBars["Sign in"].waitForExistence(timeout: 10))
            audit(signIn, "sign in at \(size ?? "default")")
            let change = signIn.buttons["change-server"]
            reveal(change, in: signIn)
            audit(signIn, "sign in, scrolled, at \(size ?? "default")")
            signIn.terminate()
        }
    }
}
