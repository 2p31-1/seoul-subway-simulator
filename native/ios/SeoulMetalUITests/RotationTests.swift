import XCTest

/// Turns the device on every kind of screen.
@MainActor
final class RotationTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        #if !DEBUG
        throw XCTSkip("그림의 크기는 Debug만 알려 준다")
        #endif
        continueAfterFailure = true
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
    }

    override func tearDown() async throws { XCUIDevice.shared.orientation = .portrait }

    private func button(_ label: String) -> XCUIElement {
        let types = [XCUIElement.ElementType.button, .toggle, .switch, .checkBox, .radioButton].map { Int($0.rawValue) }
        return app.descendants(matching: .any)
            .matching(NSPredicate(format: "elementType IN %@ AND label CONTAINS %@", types, label)).firstMatch
    }

    private func tap(_ label: String, wait: TimeInterval = 20) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: wait), label)
        target.tap()
    }

    private func wake() {
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    /// Both ways round and back.
    private func turn(_ name: String) {
        let ways: [(String, UIDeviceOrientation)] = [("left", .landscapeLeft), ("right", .landscapeRight), ("portrait", .portrait)]
        for (way, orientation) in ways {
            XCUIDevice.shared.orientation = orientation
            // Turning must not leave the old shape for longer than this.
            sleep(2)
            keep("\(name)-\(way)")
            let size = app.windows.firstMatch.frame.size
            XCTAssertEqual(size.width > size.height, way != "portrait", "\(name) \(way)")
            let picture = app.descendants(matching: .any)["seoul.picture"].firstMatch.value as? String ?? ""
            let pixels = picture.split(separator: "x").compactMap { Double($0) }
            XCTAssertEqual(pixels.count, 2, "\(name) \(way): \(picture)")
            guard pixels.count == 2 else { continue }
            XCTAssertEqual(pixels[0] / pixels[1] * size.height / size.width, 1, accuracy: 0.01, "\(name) \(way): \(picture)")
        }
    }

    private func tour(_ name: String) {
        app.launch()
        app.fillScreen()
        app.fillScreenTurned()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        turn("\(name)-select")
        tap("직접 운전")
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        sleep(2)
        turn("\(name)-trip")
        wake()
        tap("메뉴")
        tap("일시 정지")
        sleep(1)
        turn("\(name)-pause")
        tap("계속 운행")
        sleep(1)
        wake()
        tap("메뉴")
        tap("설정")
        sleep(1)
        turn("\(name)-settings")
    }

    func testNative() {
        app.launchArguments = ["-PictureProbe", "1", "-NativeElements", "1", "-NativeGameQuery", "route=K3&station=옥수&dir=1"]
        tour("native")
    }

    private func shape(_ wide: Bool, _ name: String) {
        sleep(2)
        keep("held-\(name)")
        let size = app.windows.firstMatch.frame.size
        XCTAssertEqual(size.width > size.height, wide, name)
    }

    /// Held one way the screen no longer follows the device, also after the
    /// app was away or was opened again. An iPad has to be turned by hand
    /// first: there no app can turn the screen itself.
    func testHeld() {
        let pad = UIDevice.current.userInterfaceIdiom == .pad
        // The player's hand, where only that turns the screen.
        func lie() { if pad { XCUIDevice.shared.orientation = .landscapeLeft } }
        app.launchArguments = ["-NativeElements", "1", "-NativeGameQuery", "route=K3&station=옥수&dir=1"]
        app.launch()
        app.fillScreen()
        tap("직접 운전", wait: 90)
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        wake()
        tap("메뉴")
        tap("가로 고정")
        lie()
        shape(true, "landscape")
        for way in [UIDeviceOrientation.landscapeLeft, .landscapeRight, .portrait] {
            XCUIDevice.shared.orientation = way
            shape(true, "landscape-\(way.rawValue)")
        }
        lie()
        XCUIDevice.shared.press(.home)
        sleep(1)
        app.activate()
        shape(true, "landscape-back")
        XCUIDevice.shared.orientation = .portrait
        shape(true, "landscape-back-upright")
        lie()
        app.terminate()
        app.launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        shape(true, "landscape-again")
        // Upright, with the device lying, and then as the device lies.
        for (choice, wide) in [("세로", false), ("자동", true)] {
            XCUIDevice.shared.orientation = pad && !wide ? .portrait : .landscapeLeft
            tap("설정")
            tap("화면 방향")
            tap(choice)
            tap("완료")
            XCUIDevice.shared.orientation = .landscapeLeft
            shape(wide, choice)
        }
    }
}
