// AU-61: the label of a prominent button can be read, in light and dark. The platform's audit does not report this, so
// the button's own pixels are measured: its fill is the commonest colour, its label the colour furthest from the fill
// that more than a few pixels have.

import XCTest

final class ProminentButtonTests: XCTestCase {
    override func setUp() {
        continueAfterFailure = true
    }

    @MainActor func testProminentButtonLabelsInLight() {
        checkFlow(dark: false)
    }

    @MainActor func testProminentButtonLabelsInDark() {
        checkFlow(dark: true)
    }

    @MainActor private func checkFlow(dark: Bool) {
        // CI has failed to terminate the app between screenshots (AG-28). Follow the stub's loopback
        // sign-in flow in one launch and let XCTest manage the app between independent tests.
        let name = dark ? "dark" : "light"
        let app = launchStub(start: "-stub-sign-in-screen", scheme: "-stub-\(name)")
        let change = app.buttons["change-server"]
        XCTAssertTrue(change.waitForExistence(timeout: 10))
        reveal(change, in: app)
        change.tap()

        let save = app.buttons["server-save"]
        reveal(save, in: app)
        check(save, "server save, \(name)", dark: dark)
        save.tap()

        let go = app.buttons["sign-in"]
        XCTAssertTrue(go.waitForExistence(timeout: 10))
        reveal(go, in: app)
        check(go, "sign in, \(name)", dark: dark)
        let proceed = app.buttons["continue-without-sign-in"]
        reveal(proceed, in: app)
        proceed.tap()

        let new = app.buttons["new-plan"]
        XCTAssertTrue(new.waitForExistence(timeout: 10))
        new.tap()
        let create = app.buttons["new-plan-save"]
        reveal(create, in: app)
        check(create, "new plan save, \(name)", dark: dark)
    }

    /// The element is the whole form row, with the button's capsule at its leading end. The capsule's fill is the
    /// commonest colour that is not the row's; the label is measured inside the capsule's straight part.
    @MainActor private func check(_ button: XCUIElement, _ what: String, dark: Bool) {
        guard let image = button.screenshot().image.cgImage else { return XCTFail("\(what): no picture") }
        let width = image.width, height = image.height
        var bytes = [UInt8](repeating: 0, count: width * height * 4)
        let context = CGContext(
            data: &bytes, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
            space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
        context?.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
        func colour(_ x: Int, _ y: Int) -> UInt32 {
            let at = (y * width + x) * 4
            return UInt32(bytes[at]) << 16 | UInt32(bytes[at + 1]) << 8 | UInt32(bytes[at + 2])
        }
        // Past the capsule's trailing end, and clear of the row's rounded corner.
        let row = colour(width * 9 / 10, height / 2)
        // The appearance asked for is the one on screen, or a "dark" pass would only repeat the light one.
        XCTAssertEqual(contrast(row, 0x000000) < 4.5, dark, "\(what): the screen is not in the appearance asked for")
        // Clear of the row's corners and of what is behind them.
        let xs = width / 40..<width * 39 / 40, ys = height / 5..<height * 4 / 5
        var counts: [UInt32: Int] = [:]
        for y in ys {
            for x in xs where colour(x, y) != row { counts[colour(x, y), default: 0] += 1 }
        }
        guard let fill = counts.max(by: { $0.value < $1.value })?.key else { return XCTFail("\(what): no button") }
        var left = width, right = 0, top = height, bottom = 0
        for y in ys {
            for x in xs where colour(x, y) == fill {
                (left, right, top, bottom) = (min(left, x), max(right, x), min(top, y), max(bottom, y))
            }
        }
        let end = (bottom - top) / 2
        guard right - left > end * 2 else { return XCTFail("\(what): no button") }
        // A filled capsule, not just a label's own colour: the fill covers much of its box.
        let box = (right - left + 1) * (bottom - top + 1)
        XCTAssertGreaterThan(counts[fill, default: 0] * 2, box, "\(what): the button is not filled")
        var inside: [UInt32: Int] = [:]
        for y in top...bottom {
            for x in (left + end)...(right - end) { inside[colour(x, y), default: 0] += 1 }
        }
        let enough = inside.values.reduce(0, +) / 200
        let best = inside.filter { $0.value >= enough }.keys.map { contrast($0, fill) }.max() ?? 1
        XCTAssertGreaterThanOrEqual(best, 4.5, "\(what): the label is \(best):1 against the button")
    }

    private func contrast(_ a: UInt32, _ b: UInt32) -> Double {
        func luminance(_ colour: UInt32) -> Double {
            func channel(_ shift: UInt32) -> Double {
                let value = Double((colour >> shift) & 0xFF) / 255
                return value <= 0.04045 ? value / 12.92 : pow((value + 0.055) / 1.055, 2.4)
            }
            return 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        }
        let (one, two) = (luminance(a), luminance(b))
        return (max(one, two) + 0.05) / (min(one, two) + 0.05)
    }
}
