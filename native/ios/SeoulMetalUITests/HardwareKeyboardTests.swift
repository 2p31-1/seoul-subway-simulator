import XCTest

/// iPad (and iPhone) hardware keyboard parity with the macOS bindings.
/// `typeKey` sends press+release, so held-key repeat is covered by the touch
/// hold tests instead. Needs "I/O > Keyboard > Connect Hardware Keyboard"
/// on the simulator, or a keyboard attached to the device.
final class HardwareKeyboardTests: SeoulUITestCase {
    @discardableResult
    override func launch(
        start: StartScreen = .drive, route: String = "K3", station: String? = nil,
        direction: Int? = nil, time: String? = nil, speed: Double? = nil,
        view: AXID.Camera? = nil, reset: Bool = true, extra: [String] = []
    ) -> XCUIApplication {
        let app = super.launch(start: start, route: route, station: station, direction: direction,
                               time: time, speed: speed, view: view, reset: reset, extra: extra)
        // The app reports whether a GCKeyboard is attached. Without one the
        // simulator drops typeKey events; this is a runner setting, not a
        // product failure.
        if state["keyboard"] != "1" {
            XCTFail("하드웨어 키보드 미연결(keyboard=\(state["keyboard"] ?? "없음")): 시뮬레이터 I/O > Keyboard > Connect Hardware Keyboard 필요")
        }
        // In UI test mode the touch overlay stays even with a keyboard.
        XCTAssertEqual(state["touch"], "1", "UITestMode에서는 키보드 연결 시에도 터치 조작부 유지")
        XCTAssertEqual(state["engineTouch"], "1", "키보드가 연결돼도 엔진 터치 HUD 유지")
        return app
    }

    func key(_ k: String, _ flags: XCUIElement.KeyModifierFlags = []) {
        element(AXID.metalView).typeKey(k, modifierFlags: flags)
    }

    func testDrivingKeys() {
        launch()
        key("n"); waitFor("N 중립") { $0.int("notch") == 0 }
        key("]"); waitFor("] 후진") { $0.int("dir") == -1 }
        key("\\"); waitFor("\\ 중립") { $0.int("dir") == 0 }
        key("["); waitFor("[ 전진") { $0.int("dir") == 1 }
        key("/"); waitFor("/ 비상") { $0.int("notch") == -9 }
        key("n"); key("b"); waitFor("B 비상") { $0.int("notch") == -9 }
        key("n"); key("1"); waitFor("1 비상") { $0.int("notch") == -9 }
        for (k, field) in [("u", "lights"), ("o", "fog"), ("l", "night"), ("m", "muted"),
                           ("t", "traction"), ("h", "hud"), ("x", "doorMode")] {
            let before = state[field]
            key(k)
            waitFor("\(k) → \(field)") { $0[field] != before }
        }
        let doors = state["doors"]
        key(XCUIKeyboardKey.space.rawValue)
        waitFor("Space 출입문") { $0["doors"] != doors }
    }

    func testCameraDigitsAndCycle() {
        launch()
        let digits: [(String, AXID.Camera)] = [("2", .cab), ("3", .front), ("4", .chase), ("8", .drone),
                                               ("6", .platform), ("7", .saloon), ("9", .free), ("0", .flight)]
        for (k, camera) in digits {
            key(k)
            waitFor("\(k) → \(camera.rawValue)") { $0["view"] == camera.rawValue }
        }
        key("c")
        waitFor("C 순환") { $0["view"] == AXID.Camera.cab.rawValue }
    }

    /// P, G, Tab and the selector arrows. Each key must change real state.
    func testOverlayKeys() {
        launch()
        key("p"); waitFor("P 정지") { $0.flag("paused") }
        key("p"); waitFor("P 재개") { !$0.flag("paused") }
        key("g"); waitFor("G 노선도") { $0.flag("map") }
        key("g"); waitFor("G 닫기") { !$0.flag("map") }
        key(XCUIKeyboardKey.tab.rawValue); waitFor("Tab 운행 선택") { $0.flag("menu") }
        let route = state["route"]
        key(XCUIKeyboardKey.rightArrow.rawValue)
        waitFor("→ 다음 계통") { $0["route"] != route }
        let stop = state["stop"]
        key(XCUIKeyboardKey.downArrow.rawValue)
        waitFor("↓ 다음 정차역") { $0["stop"] != stop }
    }

    /// Return starts the trip from the selector (macOS Enter). Uses Return
    /// (HID 0x28): XCUIKeyboardKey.enter is the keypad ⌤, which the simulator
    /// delivers as Control+C (measured 2026-12-17). Not delivered to apps on
    /// the iPad Native Test simulator (TESTING.md); exclude only with
    /// -skip-testing and then run manual check K-RET.
    func testReturnKeyStartsTrip() {
        launch(start: .menu)
        waitFor("운행 선택") { $0.flag("menu") }
        key(XCUIKeyboardKey.return.rawValue)
        waitFor("Return 운행 시작") { !$0.flag("menu") }
    }

    /// Esc opens and closes the pause menu (macOS Esc). Manual: K-ESC.
    func testEscapeKeyPausesAndResumes() {
        launch()
        key(XCUIKeyboardKey.escape.rawValue)
        waitFor("Esc 일시정지") { $0.flag("pause") }
        key(XCUIKeyboardKey.escape.rawValue)
        waitFor("Esc 재개") { !$0.flag("pause") && !$0.flag("paused") }
    }

    /// F1 opens and closes help (macOS F1). Manual: K-F1.
    func testF1KeyTogglesHelp() {
        launch()
        key(XCUIKeyboardKey.F1.rawValue); waitFor("F1 도움말") { $0.flag("help") }
        key(XCUIKeyboardKey.F1.rawValue); waitFor("F1 닫기") { !$0.flag("help") }
    }

    func testFlightKeys() {
        launch(view: .flight)
        let v = state.double("flightSpeed")!
        key("=")
        waitFor("= 속도") { ($0.double("flightSpeed") ?? 0) > v }
        let y = state.vector("eye")[1]
        key("e")
        waitFor("E 상승") { $0.vector("eye").count == 3 && $0.vector("eye")[1] > y }
    }
}
