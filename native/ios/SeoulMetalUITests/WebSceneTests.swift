import XCTest

/// The web page with its scene in Metal, driven by real touches. The page is
/// inspected through its own labels. Pictures are kept as attachments.
@MainActor
final class WebSceneTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        #if !DEBUG
        throw XCTSkip("이전 화면은 Debug에만 있다")
        #endif
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        // Silent in the simulator: AudioSession.silenced.
        app.launchArguments = ["-SceneWeb", "1", "-SceneWebQuery", "route=K3&station=옥수&dir=1"]
        app.launch()
    }

    override func tearDown() async throws { XCUIDevice.shared.orientation = .portrait }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    /// Buttons with a pressed state are toggles here.
    private func button(_ label: String) -> XCUIElement {
        let types = [XCUIElement.ElementType.button, .toggle, .switch, .checkBox, .radioButton].map { Int($0.rawValue) }
        return app.webViews.descendants(matching: .any)
            .matching(NSPredicate(format: "elementType IN %@ AND label CONTAINS %@", types, label)).firstMatch
    }

    private func tap(_ label: String) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: 10), label)
        target.tap()
    }

    private func text(_ part: String) -> XCUIElement {
        app.webViews.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@", part)).firstMatch
    }

    private func wake() {
        app.webViews.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
    }

    private func depart() {
        let drive = button("직접 운전")
        XCTAssertTrue(drive.waitForExistence(timeout: 60))
        keep("select")
        drive.tap()
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 120))
        sleep(3)
    }

    func testDrivesWithTouches() {
        depart()
        keep("stop")
        wake()
        tap("문 닫기")
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 20))
        // The trip runs slower than the clock on a busy machine, and power is
        // refused until the doors are locked.
        XCTAssertTrue(text("가속해 출발").waitForExistence(timeout: 60), "doors not closed")
        for _ in 0..<5 { button("역행 쪽으로 한 단계").tap() }
        // The lever is hidden from accessibility; the distance shows that it moved.
        XCTAssertTrue(text("2.00 km").waitForNonExistence(timeout: 60), "still at the stop")
        keep("run")
        wake()
        tap("시점")
        tap("외부")
        sleep(3)
        keep("exterior")
        wake()
        tap("메뉴")
        tap("일시 정지")
        sleep(1)
        keep("pause")
        tap("계속 운행")
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(4)
        keep("landscape")
        // Away and back: the trip pauses and is still there.
        XCUIDevice.shared.press(.home)
        sleep(3)
        app.activate()
        sleep(2)
        keep("back")
        XCTAssertTrue(button("계속 운행").exists)
    }
}
