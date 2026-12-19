import XCTest

/// Line 1 from the tunnel at Seoul Station up into the open at Namyeong.
/// The app writes late frames to Documents/web.txt and native.txt: see
/// docs/metal-parity/ios-scene.md.
@MainActor
final class PortalTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
    }

    private func button(_ label: String) -> XCUIElement {
        let types = [XCUIElement.ElementType.button, .toggle].map { Int($0.rawValue) }
        return app.descendants(matching: .any)
            .matching(NSPredicate(format: "elementType IN %@ AND label CONTAINS %@", types, label)).firstMatch
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    private func drive(_ name: String) {
        app.launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        button("직접 운전").tap()
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 240))
        sleep(2)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
        button("문 닫기").tap()
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 60))
        sleep(8)
        for _ in 0..<4 { button("역행 쪽으로 한 단계").tap() }
        sleep(22)
        // Roll up to the portal.
        for _ in 0..<4 { button("제동 쪽으로 한 단계").tap() }
        for i in 1...8 {
            sleep(12)
            keep("\(name)-\(i)")
        }
    }

    func testWebPage() {
        app.launchArguments = ["-SceneWeb", "1", "-SceneWebLog", "5", "-SceneWebQuery", "route=K1&station=서울역&dir=1"]
        drive("web")
    }

    func testNative() {
        app.launchArguments = ["-NativeGame", "1", "-NativeElements", "1", "-NativeGameSeconds", "5",
                               "-NativeGameQuery", "route=K1&station=서울역&dir=1"]
        drive("native")
    }
}
