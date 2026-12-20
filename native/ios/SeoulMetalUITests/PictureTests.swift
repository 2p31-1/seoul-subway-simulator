import XCTest

/// Pictures of the screens that scripts/parity/phone.mjs takes of the web
/// edition at the same size, under the same names. Only the steps are
/// checked; scripts/parity/phone.py compares the pictures.
@MainActor
final class PictureTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        app.launchArguments = ["-NativeElements", "1"]
    }

    override func tearDown() async throws { XCUIDevice.shared.orientation = .portrait }

    private func launch(_ query: String) {
        app.launchArguments += ["-NativeGameQuery", query]
        app.launch()
        app.fillScreen()
        app.fillScreenTurned()
    }

    private func button(_ label: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
    }

    private func tap(_ label: String, wait: TimeInterval = 20) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: wait), label)
        target.tap()
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    /// The same screen upright and on its side, with the names of the buttons
    /// if asked: they fade four seconds after the last touch.
    private func both(_ name: String, names: Bool = false) {
        if names { wake() }
        sleep(1)
        keep(name)
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(1)
        if names { wake() }
        sleep(1)
        keep("\(name)-wide")
        XCUIDevice.shared.orientation = .portrait
        sleep(2)
    }

    /// A tap on the scene.
    private func wake() {
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
    }

    func testSelection() {
        launch("route=K3&station=옥수&dir=1")
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        sleep(2)
        both("select")
    }

    func testDriving() {
        launch("route=K3&station=옥수&dir=1")
        tap("직접 운전", wait: 90)
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        sleep(2)
        both("stop", names: true)
        for (name, steps) in [("menu", ["메뉴"]), ("views", ["시점"]), ("pause", ["메뉴", "일시 정지"])] {
            wake()
            steps.forEach { tap($0) }
            both(name)
            if name == "pause" { tap("계속 운행") } else { wake() }
            sleep(1)
        }
        wake()
        tap("메뉴")
        tap("설정")
        both("settings")
    }

    /// Every button of the menu does something: an app has no full screen to
    /// turn on.
    func testMenuHasNoFullScreen() {
        launch("route=K2&station=강남&dir=1")
        tap("탑승하기", wait: 90)
        XCTAssertTrue(button("메뉴").waitForExistence(timeout: 180))
        sleep(1)
        wake()
        tap("메뉴")
        XCTAssertTrue(button("계기 숨김").waitForExistence(timeout: 10))
        XCTAssertFalse(button("전체 화면").exists)
    }

    func testRiding() {
        launch("route=K2&station=강남&dir=1")
        tap("탑승하기", wait: 90)
        XCTAssertTrue(button("메뉴").waitForExistence(timeout: 180))
        sleep(2)
        both("saloon", names: true)
    }
}
