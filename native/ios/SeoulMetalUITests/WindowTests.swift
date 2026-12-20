import XCTest

/// The game in a window on an iPad, resized at its corner. "Windowed Apps"
/// is what iPadOS 26 and later start with (Settings > Multitasking & Gestures).
@MainActor
final class WindowTests: XCTestCase {
    private var app: XCUIApplication!
    private let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")

    override func setUp() async throws {
        try XCTSkipUnless(UIDevice.current.userInterfaceIdiom == .pad, "iPad에서만 창 크기를 바꿀 수 있다")
        continueAfterFailure = true
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        app.launchArguments = ["-NativeElements", "1", "-NativeGameQuery", "route=K3&station=옥수&dir=1"]
        app.launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
    }

    override func tearDown() async throws {
        guard let app, app.state == .runningForeground else { return }
        XCUIDevice.shared.orientation = .portrait
        sleep(2)
        app.fillScreen()
    }

    private func button(_ label: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
    }

    private func tap(_ label: String, wait: TimeInterval = 20) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: wait), label)
        target.tap()
    }

    private func wake() {
        app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    /// The system may choose another size.
    private func resize(_ width: CGFloat, _ height: CGFloat) { app.resize(width, height) }

    /// Nothing to press lies under the system's buttons or outside. Some
    /// iPads give an app that is `turned` the whole screen, which has no
    /// such buttons.
    private func check(_ name: String, turned: Bool = false) {
        keep(name)
        let window = app.windows.firstMatch.frame
        if window.size == system.windows.firstMatch.frame.size {
            XCTAssertTrue(turned, "\(name): no window")
            return
        }
        // Where they are in a window; the system lists them only at times.
        let taken = CGRect(origin: window.origin, size: CGSize(width: 64, height: 42))
        for e in app.buttons.allElementsBoundByIndex where e.isHittable {
            XCTAssertFalse(e.frame.intersects(taken), "\(name): \(e.label) \(e.frame) under \(taken)")
            XCTAssertTrue(window.insetBy(dx: -1, dy: -1).contains(CGPoint(x: e.frame.midX, y: e.frame.midY)),
                          "\(name): \(e.label) \(e.frame) outside \(window)")
        }
    }

    func testResizes() {
        resize(500, 800)
        check("window-select")
        resize(760, 480)
        check("window-select-low")
        tap("직접 운전")
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        sleep(3)
        wake()
        check("window-trip-low")
        resize(420, 800)
        wake()
        check("window-trip")
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(3)
        wake()
        check("window-trip-turned", turned: true)
        XCUIDevice.shared.orientation = .portrait
        sleep(3)
        wake()
        tap("메뉴")
        tap("설정")
        sleep(1)
        check("window-settings")
    }

    /// The system keyboard covers the lower part of a window too.
    func testSearches() {
        resize(500, 1100)
        tap("역 이름")
        sleep(2)
        let field = app.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.typeText("산")
        sleep(1)
        keep("window-search")
        let edge = app.keyboards.firstMatch.frame.minY
        XCTAssertGreaterThan(edge, 0)
        XCTAssertLessThanOrEqual(field.frame.maxY, edge)
        XCTAssertLessThanOrEqual(button("산").frame.maxY, edge)
        tap("도봉산")
        let chosen = app.buttons.matching(NSPredicate(format: "label == %@ AND value CONTAINS %@", "출발역", "도봉산"))
        XCTAssertTrue(chosen.firstMatch.waitForExistence(timeout: 10))
    }
}

extension XCUIApplication {
    private static let system = XCUIApplication(bundleIdentifier: "com.apple.springboard")

    /// Pulls the lower right corner of the app's window.
    @MainActor func resize(_ width: CGFloat, _ height: CGFloat) {
        let frame = windows.firstMatch.frame
        func point(_ x: CGFloat, _ y: CGFloat) -> XCUICoordinate {
            Self.system.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: x, dy: y))
        }
        point(frame.maxX - 4, frame.maxY - 4).press(
            forDuration: 0.3, thenDragTo: point(frame.minX + width, frame.minY + height),
            withVelocity: .slow, thenHoldForDuration: 0.3)
        sleep(2)
    }

    /// The same in both directions: the system may go back to a small window
    /// when the device is turned.
    @MainActor func fillScreenTurned() {
        guard UIDevice.current.userInterfaceIdiom == .pad else { return }
        for way in [UIDeviceOrientation.landscapeLeft, .portrait] {
            XCUIDevice.shared.orientation = way
            sleep(2)
            fillScreen()
        }
    }

    /// iPadOS remembers the size of a window, even over a restart. Most
    /// tests want the whole screen.
    @MainActor func fillScreen() {
        guard UIDevice.current.userInterfaceIdiom == .pad, windows.firstMatch.waitForExistence(timeout: 30) else { return }
        let screen = Self.system.windows.firstMatch.frame.size
        for _ in 0..<3 where windows.firstMatch.frame.size != screen { resize(screen.width, screen.height) }
        XCTAssertEqual(windows.firstMatch.frame.size, screen)
    }
}
