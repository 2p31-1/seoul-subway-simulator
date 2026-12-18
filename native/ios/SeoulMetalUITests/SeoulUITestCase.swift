import XCTest

/// Snapshot of `seoul.debug.state`. The Metal scene cannot be inspected by
/// XCUITest, so every behavioural assertion reads this probe instead of pixels.
///
/// Keys (all required in `-UITestMode 1`):
/// menu map pause help settings (0/1), view (cab front chase drone platform
/// saloon free flight), notch (Int, -9 = emergency), speed (km/h), dir (-1 0 1),
/// doors (open closed moving), doorMode (auto manual), ato paused hud lights
/// fog night muted traction follow flight (0/1), flightSpeed fov yaw pitch,
/// eye (x,y,z metres), mapZoom, route (code), dirIndex, stop (index),
/// stopName, time (HH:MM), scene (active inactive background),
/// safeArea (top,left,bottom,right points), quality frameRate renderScale
/// haptics handedness (right left) controlSize (regular large xlarge)
/// lookSensitivity invertY lowPower.
struct AppState: CustomStringConvertible {
    let raw: [String: String]

    init(_ text: String) {
        var pairs: [String: String] = [:]
        for item in text.split(separator: ";") {
            let parts = item.split(separator: "=", maxSplits: 1).map(String.init)
            if parts.count == 2 { pairs[parts[0]] = parts[1] }
        }
        raw = pairs
    }

    subscript(_ key: String) -> String? { raw[key] }
    func int(_ key: String) -> Int? { raw[key].flatMap { Int($0) } }
    func double(_ key: String) -> Double? { raw[key].flatMap { Double($0) } }
    func flag(_ key: String) -> Bool { raw[key] == "1" || raw[key] == "true" }
    func vector(_ key: String) -> [Double] {
        raw[key]?.split(separator: ",").compactMap { Double($0) } ?? []
    }
    var description: String {
        raw.keys.sorted().map { "\($0)=\(raw[$0]!)" }.joined(separator: ";")
    }
}

/// Probe yaw and pitch are in degrees (engine aim targets reach about
/// ±66° yaw and ±35.5° pitch). Thresholds leave room for smoothing tails.
enum Deg {
    /// A deliberate turn or drag has visibly moved the view.
    static let moved = 2.0
    /// A smaller but real change (pitch, relative drags).
    static let turned = 1.0
    /// No change, or back at the start.
    static let same = 0.5
    /// Two converged absolute aims at the same point.
    static let aimSame = 1.0
}

enum StartScreen: String {
    case menu, drive
}

@MainActor
class SeoulUITestCase: XCTestCase {
    var app: XCUIApplication!

    var isPad: Bool { UIDevice.current.userInterfaceIdiom == .pad }

    /// Orientation every test starts in. Driving is designed for landscape
    /// on iPhone; iPad layouts are covered in every orientation by
    /// SafeAreaLayoutTests.
    var startOrientation: UIDeviceOrientation { .landscapeLeft }

    /// True only while VoiceOver is on because a test in this run turned it
    /// on. VoiceOver that was already on (the user's setting) is never
    /// switched off by the tests.
    static var voiceOverEnabledByTests = false

    override func setUp() async throws {
        continueAfterFailure = false
        if #available(iOS 27.0, *) {
            let vo = XCUIDevice.shared.voiceOverService
            if vo.isEnabled {
                if Self.voiceOverEnabledByTests {
                    // Our own leftover (a test stopped before its teardown).
                    do {
                        try vo.disable()
                        Self.voiceOverEnabledByTests = false
                    } catch {
                        XCTFail("시험이 켠 VoiceOver를 끄지 못함: \(error). 이후 탭 결과를 신뢰할 수 없음")
                    }
                } else {
                    // Already on before the tests (or unknown origin): leave it
                    // as it is and stop touch tests, whose taps would only move
                    // the VoiceOver focus.
                    let note = XCTAttachment(string: "VoiceOver enabled before test; not changed by the suite")
                    note.name = "voiceover-preexisting"
                    note.lifetime = .keepAlways
                    add(note)
                    XCTFail("VoiceOver가 시험 전부터 켜져 있음. 사용자 설정이라 끄지 않음. 일반 터치 시험은 VoiceOver를 끈 뒤 다시 실행해야 함")
                    return
                }
            }
        }
        XCUIDevice.shared.orientation = startOrientation
    }

    override func tearDown() async throws {
        app?.terminate()
        app = nil
    }

    // MARK: Orientation sync

    /// Rotates and waits until the app's own layout has followed: window
    /// aspect matches and the probe reports new insets. A mismatch here means
    /// hit points will be wrong for every later tap, so fail with evidence
    /// instead of letting dozens of taps miss.
    func syncOrientation(_ o: UIDeviceOrientation, file: StaticString = #filePath, line: UInt = #line) {
        let changed = XCUIDevice.shared.orientation != o
        XCUIDevice.shared.orientation = o
        guard let app else { return }
        // Landscape Left ↔ Right (and the two portraits) keep the aspect, so
        // an aspect check alone passes before the 180° turn has started.
        // Build 7 then read the window mid-turn as (591,-317, 27.6×1449).
        // Give the turn time to start, then accept only a settled frame.
        if changed { RunLoop.current.run(until: Date().addingTimeInterval(0.6)) }
        let frame = settledWindowFrame(landscape: o.isLandscape)
        guard let frame else {
            attachDiagnostics("orientation-\(o.rawValue)")
            XCTFail("방향 \(o.rawValue) 설정 후 앱 창이 화면 안에서 멈춘 상태로 따라오지 않음: 창 \(app.windows.firstMatch.frame). 이후 탭 좌표가 어긋남",
                    file: file, line: line)
            return
        }
        // Insets arrive a frame after layout.
        var last = state["safeArea"]
        for _ in 0..<5 {
            RunLoop.current.run(until: Date().addingTimeInterval(0.2))
            let now = state["safeArea"]
            if now == last { break }
            last = now
        }
        XCTContext.runActivity(named: "방향 \(o.rawValue): 창 \(frame), safeArea \(last ?? "")") { _ in }
    }

    /// Longest screen side in points, from one screenshot (orientation-free).
    private static var screenLongSide: CGFloat = 0

    /// A window frame that is upright and still: inside the screen, in the
    /// requested aspect, and the same on three reads 0.2 s apart. Frames read
    /// during a rotation animation are rotated bounding boxes that fail one
    /// of these. Returns nil if none settles within the timeout.
    func settledWindowFrame(landscape: Bool, timeout: TimeInterval = 6) -> CGRect? {
        if Self.screenLongSide == 0 {
            let size = XCUIScreen.main.screenshot().image.size
            Self.screenLongSide = max(size.width, size.height)
        }
        let limit = Self.screenLongSide + 0.5
        func upright(_ f: CGRect) -> Bool {
            f.width > 0 && f.height > 0 && (f.width > f.height) == landscape
                && f.minX >= -0.5 && f.minY >= -0.5 && f.maxX <= limit && f.maxY <= limit
        }
        let deadline = Date().addingTimeInterval(timeout)
        var same = 0
        var previous = CGRect.null
        while Date() < deadline {
            let f = app.windows.firstMatch.frame
            same = upright(f) && f == previous ? same + 1 : 0
            if same >= 2 { return f }
            previous = f
            RunLoop.current.run(until: Date().addingTimeInterval(0.2))
        }
        return nil
    }

    /// Screenshot, probe and accessibility tree, kept in the result bundle.
    func attachDiagnostics(_ name: String) {
        guard let app else { return }
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = "\(name)-screen"
        shot.lifetime = .keepAlways
        add(shot)
        let text = XCTAttachment(string: """
            orientation device=\(XCUIDevice.shared.orientation.rawValue)
            window=\(app.windows.firstMatch.frame)
            probe=\(probe.exists ? state.description : "(없음)")
            \(app.debugDescription)
            """)
        text.name = "\(name)-tree"
        text.lifetime = .keepAlways
        add(text)
    }

    // MARK: Launch

    @discardableResult
    func launch(
        start: StartScreen = .drive,
        route: String = "K3",
        station: String? = nil,
        direction: Int? = nil,
        time: String? = nil,
        speed: Double? = nil,
        view: AXID.Camera? = nil,
        reset: Bool = true,
        extra: [String] = []
    ) -> XCUIApplication {
        let app = XCUIApplication()
        var args = ["-UITestMode", "1", "-UITestDisableAnimations", "1",
                    "-UITestStart", start.rawValue, "-UITestRoute", route]
        if reset { args += ["-UITestReset", "1"] }
        if let station { args += ["-UITestStation", station] }
        // 0 = the catalogue's default direction (engine --direction 1),
        // 1 = the opposite one (--direction -1).
        if let direction { args += ["-UITestDirection", String(direction)] }
        if let time { args += ["-UITestTime", time] }
        if let speed { args += ["-UITestSpeed", String(speed)] }
        if let view { args += ["-UITestView", view.rawValue] }
        app.launchArguments = args + extra
        app.launch()
        self.app = app
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 20), "앱이 전경으로 실행되지 않음")
        XCTAssertTrue(probe.waitForExistence(timeout: 20), "seoul.debug.state 탐침이 없음: -UITestMode 1 구현 필요")
        waitFor("시작 화면 \(start)") { s in
            start == .menu ? s.flag("menu") : (!s.flag("menu") && s["view"] != nil)
        }
        // A freshly launched scene may still be in the old orientation.
        syncOrientation(XCUIDevice.shared.orientation.isValidInterfaceOrientation
                        ? XCUIDevice.shared.orientation : startOrientation)
        if let speed, start == .drive { reachSpeed(speed, view: view) }
        return app
    }

    /// `-UITestSpeed` is applied by the engine only while the doors are
    /// closed. If the preset did not take, drive up to the speed with the
    /// real controls: close doors, full power, then neutral.
    func reachSpeed(_ target: Double, view: AXID.Camera?) {
        if (state.double("speed") ?? 0) >= target * 0.8 { return }
        XCTContext.runActivity(named: "-UITestSpeed 미적용: 실제 조작으로 \(target) km/h까지 가속") { _ in
            if state.flag("flight") || element(AXID.Drive.power).exists == false { select(.cab) }
            readyToDepart()
            leverPoint(AXID.Drive.power, 1).tap()
            waitFor("\(target) km/h 도달", timeout: 120) { ($0.double("speed") ?? 0) >= target }
            tap(AXID.Drive.neutral)
            waitFor("중립") { $0.int("notch") == 0 }
            if let view, view.rawValue != state["view"] { select(view) }
        }
    }

    // MARK: Coverage gaps

    /// The app does not provide the feature or automation target yet (see
    /// TESTING.md, "남은 커버리지 결함"). The manipulation that is possible has already
    /// run; the test stops here instead of failing on a fixed assertion.
    func gap(_ id: String, _ reason: String) throws -> Never {
        throw XCTSkip("커버리지 결함 \(id): \(reason)")
    }

    /// True when the probe reports a value for `key` (not merely an empty slot).
    func reports(_ key: String) -> Bool { !(state[key] ?? "").isEmpty }

    /// Pixels of an element. Used only when the probe exposes no number for a
    /// visual change (map zoom); never as a substitute for engine state.
    func pixels(_ id: String) -> Data { element(id).screenshot().pngRepresentation }

    /// Share of differing pixels between two screenshots of the same
    /// element, compared on a 64×64 grey thumbnail with a small tolerance.
    func difference(_ a: Data, _ b: Data) -> Double {
        func grey(_ data: Data) -> [UInt8]? {
            guard let image = UIImage(data: data)?.cgImage else { return nil }
            let side = 64
            var out = [UInt8](repeating: 0, count: side * side)
            let ok = out.withUnsafeMutableBytes { buffer -> Bool in
                guard let ctx = CGContext(data: buffer.baseAddress, width: side, height: side,
                                          bitsPerComponent: 8, bytesPerRow: side,
                                          space: CGColorSpaceCreateDeviceGray(),
                                          bitmapInfo: CGImageAlphaInfo.none.rawValue) else { return false }
                ctx.interpolationQuality = .medium
                ctx.draw(image, in: CGRect(x: 0, y: 0, width: side, height: side))
                return true
            }
            return ok ? out : nil
        }
        guard let x = grey(a), let y = grey(b) else { return 1 }
        let changed = zip(x, y).filter { abs(Int($0) - Int($1)) > 12 }.count
        return Double(changed) / Double(x.count)
    }

    // MARK: Elements

    var probe: XCUIElement { app.staticTexts[AXID.debugState] }

    func element(_ id: String) -> XCUIElement {
        app.descendants(matching: .any).matching(identifier: id).firstMatch
    }

    var state: AppState {
        let value = probe.value as? String
        return AppState(value?.isEmpty == false ? value! : probe.label)
    }

    /// Polls the probe. XCUITest snapshots are cross-process, so a closure
    /// predicate is evaluated here on each fresh snapshot.
    @discardableResult
    func waitFor(
        _ what: String,
        timeout: TimeInterval = 6,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ predicate: (AppState) -> Bool
    ) -> AppState {
        let deadline = Date().addingTimeInterval(timeout)
        var last = state
        while Date() < deadline {
            last = state
            if predicate(last) { return last }
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        attachDiagnostics("timeout-\(what)")
        XCTFail("\(what) 시간 초과. 마지막 상태: \(last)", file: file, line: line)
        return last
    }

    /// Finds a control, opening the secondary tray if a compact layout hid it.
    @discardableResult
    func reveal(_ id: String, file: StaticString = #filePath, line: UInt = #line) -> XCUIElement {
        let target = element(id)
        // waitForExistence polls about once a second even when the element
        // is already there (build 4 logs: ~1.05 s per tap), which let a 0.8 s
        // door cycle finish between two taps. Check the snapshot first.
        if target.exists && target.isHittable { return target }
        if target.waitForExistence(timeout: 1.5) && target.isHittable { return target }
        // Phone landscape folds secondary driving buttons behind "보조";
        // cameras, eye controls and toggles hide in the "더보기" drawer.
        let opener = element(AXID.Drive.assisted.contains(id) ? AXID.Drive.assist : AXID.Drive.more)
        if !(target.exists && target.isHittable), opener.exists && opener.isHittable && !opener.isSelected {
            opener.tap()
            _ = target.waitForExistence(timeout: 1)
        }
        // Selector, map, pause panels and the drawer scroll when they overflow.
        let scroller = app.scrollViews.containing(.any, identifier: id).firstMatch
        if target.exists && !target.isHittable,
           let panel = ([scroller] + [AXID.Menu.root, AXID.Map.root, AXID.Pause.root].map(element))
               .first(where: { $0.exists && $0.isHittable }) {
            for up in [true, false] {
                for _ in 0..<4 where !target.isHittable {
                    up ? panel.swipeUp() : panel.swipeDown()
                }
            }
        }
        XCTAssertTrue(target.waitForExistence(timeout: 3), "\(id) 없음", file: file, line: line)
        XCTAssertTrue(target.isHittable, "\(id) 터치 불가", file: file, line: line)
        return target
    }

    func tap(_ id: String, file: StaticString = #filePath, line: UInt = #line) {
        reveal(id, file: file, line: line).tap()
    }

    /// The drawer may cover primary controls. ControlButton marks an open
    /// drawer with the `selected` trait on its "more" button.
    func closeDrawer() {
        for id in [AXID.Drive.more, AXID.Drive.assist] {
            let opener = element(id)
            if opener.exists && opener.isHittable && opener.isSelected { opener.tap() }
        }
    }

    /// Opening settings while driving opens the pause menu behind the sheet.
    func openSettings() {
        tap(AXID.Drive.settings)
        waitFor("설정 열림") { $0.flag("settings") }
    }

    func closeSettingsAndResume() {
        dismissSettings()
        if state.flag("pause") {
            tap(AXID.Pause.resume)
            waitFor("운전 재개") { !$0.flag("pause") }
        }
    }

    // MARK: Settings sheet

    var settingsTable: XCUIElement { element(AXID.Settings.root) }

    /// A settings control, scrolling the sheet (medium detent on iPhone) if
    /// needed. Returns nil when the row is not offered (e.g. audio rows
    /// without the bridge capability).
    func settingsRow(_ id: String) -> XCUIElement? {
        let row = element(id)
        for direction in [true, false] {
            for _ in 0..<8 {
                if row.exists && row.isHittable { return row }
                direction ? settingsTable.swipeUp() : settingsTable.swipeDown()
            }
        }
        return row.exists ? row : nil
    }

    func dismissSettings() {
        tap(AXID.Settings.done)
        waitFor("설정 닫힘") { !$0.flag("settings") }
    }

    /// Flips a switch; returns false when the row is absent.
    @discardableResult
    func flipSetting(_ id: String, file: StaticString = #filePath, line: UInt = #line) -> Bool {
        guard let row = settingsRow(id) else { return false }
        let sw = row.elementType == .switch ? row : row.switches.firstMatch
        let before = sw.value as? String
        sw.tap()
        let deadline = Date().addingTimeInterval(3)
        while Date() < deadline, (sw.value as? String) == before {
            RunLoop.current.run(until: Date().addingTimeInterval(0.1))
        }
        XCTAssertNotEqual(sw.value as? String, before, "\(id) 스위치 값이 바뀌지 않음", file: file, line: line)
        return true
    }

    /// A choice row is either a segmented control (segments are buttons) or
    /// a value cell that pushes a list of `seoul.settings.choice.<i>` cells.
    private func choiceCells() -> [XCUIElement] {
        _ = element(AXID.Settings.choice(0)).waitForExistence(timeout: 3)
        var cells: [XCUIElement] = []
        while element(AXID.Settings.choice(cells.count)).exists {
            cells.append(element(AXID.Settings.choice(cells.count)))
        }
        return cells
    }

    private func isSegmented(_ row: XCUIElement) -> Bool {
        row.elementType == .segmentedControl || row.buttons.count > 1
    }

    /// Option titles of a choice row. A pushed list is closed again.
    func segmentLabels(_ id: String, file: StaticString = #filePath, line: UInt = #line) -> [String] {
        guard let row = settingsRow(id) else {
            XCTFail("설정 \(id) 없음", file: file, line: line); return []
        }
        if isSegmented(row) { return row.buttons.allElementsBoundByIndex.map(\.label) }
        row.tap()
        let labels = choiceCells().map(\.label)
        app.navigationBars.buttons.element(boundBy: 0).tap()
        XCTAssertTrue(settingsTable.waitForExistence(timeout: 3), "선택 목록에서 돌아오지 못함", file: file, line: line)
        return labels
    }

    /// Selects option `index`, or the first unselected one.
    func chooseSetting(_ id: String, index: Int? = nil, file: StaticString = #filePath, line: UInt = #line) {
        guard let row = settingsRow(id) else {
            XCTFail("설정 \(id) 없음", file: file, line: line); return
        }
        let options: [XCUIElement]
        if isSegmented(row) {
            options = row.buttons.allElementsBoundByIndex
        } else {
            row.tap()
            options = choiceCells()
        }
        XCTAssertGreaterThan(options.count, 1, "\(id) 선택지 부족", file: file, line: line)
        guard !options.isEmpty else { return }
        let i = index ?? options.firstIndex { !$0.isSelected } ?? 0
        options[min(i, options.count - 1)].tap()
        // A pushed list pops itself after a choice.
        XCTAssertTrue(element(id).waitForExistence(timeout: 3), "선택 후 설정 첫 화면 복귀 실패", file: file, line: line)
    }

    func adjustSetting(_ id: String, to position: CGFloat) {
        guard let row = settingsRow(id) else { XCTFail("설정 \(id) 없음"); return }
        let slider = row.elementType == .slider ? row : row.sliders.firstMatch
        slider.adjust(toNormalizedSliderPosition: position)
    }

    /// The real "기본값으로 되돌리기" row with its confirmation.
    func resetSettingsViaUI() {
        guard let row = settingsRow(AXID.Settings.reset) else { XCTFail("기본값 되돌리기 행 없음"); return }
        row.tap()
        let confirm = app.buttons[AXID.Settings.resetConfirm]
        XCTAssertTrue(confirm.waitForExistence(timeout: 3), "되돌리기 확인 없음")
        confirm.tap()
    }

    // MARK: Master controller levers

    /// A point along a lever: 0 = brake end, 1 = power end. A vertical lever
    /// has power at the top and brake at the bottom; a horizontal one
    /// (iPhone portrait) has brake on the left and power on the right.
    func leverPoint(_ id: String, _ fraction: CGFloat) -> XCUICoordinate {
        let lever = reveal(id)
        let f = min(max(fraction, 0), 1)
        let frame = lever.frame
        return frame.height >= frame.width
            ? lever.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 1 - f))
            : lever.coordinate(withNormalizedOffset: CGVector(dx: f, dy: 0.5))
    }

    /// Moves a lever to `target` notch. A touch jumps straight to the notch
    /// under the finger, and the number of notches differs per train, so the
    /// lever is calibrated with two touches and then corrected.
    @discardableResult
    func setLever(_ id: String, to target: Int,
                  file: StaticString = #filePath, line: UInt = #line) -> Bool {
        func touch(_ f: CGFloat) -> Int {
            leverPoint(id, f).tap()
            RunLoop.current.run(until: Date().addingTimeInterval(0.25))
            return state.int("notch") ?? 0
        }
        let a: CGFloat = 0.3, b: CGFloat = 0.7
        let na = touch(a), nb = touch(b)
        guard na != nb else {
            XCTFail("\(id) 레버 위치를 바꿔도 단이 그대로 (\(na))", file: file, line: line)
            return false
        }
        let perNotch = (b - a) / CGFloat(nb - na)
        var f = a + CGFloat(target - na) * perNotch
        for _ in 0..<4 {
            let n = touch(f)
            if n == target { return true }
            f += CGFloat(target - n) * perNotch
        }
        XCTFail("\(id) 레버를 \(target)단에 맞추지 못함: \(state)", file: file, line: line)
        return false
    }

    func hold(_ id: String, seconds: TimeInterval) {
        reveal(id).press(forDuration: seconds)
    }

    // MARK: Common state transitions

    /// Leaves the departure tone and puts the controller at neutral with the
    /// doors closed so that traction is accepted.
    func readyToDepart() {
        var s = state
        if s["doors"] == "open" {
            tap(AXID.Drive.doors)
            s = waitFor("출입문 닫힘", timeout: 10) { $0["doors"] == "closed" }
        }
        tap(AXID.Drive.neutral)
        waitFor("중립") { $0.int("notch") == 0 }
        if s.int("dir") != 1 {
            tap(AXID.Drive.reverserForward)
            waitFor("역전기 전진") { $0.int("dir") == 1 }
        }
        // A live start plays the departure tone first; traction pressed
        // before it ends is rejected (macOS Drive::traction_ready).
        if state["ready"] != nil {
            waitFor("출발 버저 종료 (ready=1)", timeout: 15) { $0.flag("ready") }
            return
        }
        // Older builds without a `ready` key: probe acceptance with the real lever.
        let deadline = Date().addingTimeInterval(15)
        while Date() < deadline {
            leverPoint(AXID.Drive.power, 0.85).tap()
            RunLoop.current.run(until: Date().addingTimeInterval(0.3))
            if (state.int("notch") ?? 0) > 0 {
                tap(AXID.Drive.neutral)
                waitFor("중립") { $0.int("notch") == 0 }
                return
            }
            RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        }
        XCTFail("문 닫힘·중립·전진에서 15초 안에 역행이 받아들여지지 않음: \(state)")
    }

    /// On narrow screens (< 640 pt) the camera buttons live in the drawer.
    func select(_ camera: AXID.Camera) {
        tap(camera.id)
        waitFor("시점 \(camera.rawValue)") { $0["view"] == camera.rawValue }
        closeDrawer()
    }

    /// Closing 운행 선택, 노선도 or 도움말 opened from the pause menu returns
    /// to the pause menu (build 4: pause=1 after seoul.menu.close), where
    /// the driving dock and its 메뉴 button are hidden. Only tap it when the
    /// menu is not already up.
    func openPause(file: StaticString = #filePath, line: UInt = #line) {
        if !(state.flag("pause") && state.flag("paused")) {
            tap(AXID.Drive.pause, file: file, line: line)
        }
        waitFor("일시정지 메뉴", file: file, line: line) { $0.flag("pause") && $0.flag("paused") }
        XCTAssertTrue(element(AXID.Pause.root).exists, "일시정지 메뉴 화면이 보이지 않음", file: file, line: line)
    }

    // MARK: Geometry

    /// The safe rectangle in screen points, from the app's own inset report.
    func safeFrame(file: StaticString = #filePath, line: UInt = #line) -> CGRect {
        // Measure against an upright, still window only (see syncOrientation).
        let current = app.windows.firstMatch.frame
        guard let window = settledWindowFrame(landscape: current.width > current.height) else {
            attachDiagnostics("safe-frame-unsettled")
            XCTFail("창 좌표가 화면 안에서 멈추지 않아 안전영역을 계산할 수 없음: 창 \(current)", file: file, line: line)
            return .null
        }
        let inset = state.vector("safeArea")
        XCTAssertEqual(inset.count, 4, "safeArea=top,left,bottom,right 필요", file: file, line: line)
        guard inset.count == 4 else { return window }
        return CGRect(
            x: window.minX + inset[1], y: window.minY + inset[0],
            width: window.width - inset[1] - inset[3],
            height: window.height - inset[0] - inset[2])
    }

    func assertTouchTarget(
        _ id: String, inside safe: CGRect, minimum: CGFloat = 44,
        file: StaticString = #filePath, line: UInt = #line
    ) {
        let e = reveal(id, file: file, line: line)
        // A row cut by the edge of a scrolling panel is already hittable:
        // bring it fully into the panel before measuring.
        let scroller = app.scrollViews.containing(.any, identifier: id).firstMatch
        if scroller.exists {
            for _ in 0..<4 where !scroller.frame.insetBy(dx: -0.5, dy: -0.5).contains(e.frame) {
                let up = e.frame.maxY > scroller.frame.maxY
                let from = scroller.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                let to = from.withOffset(CGVector(dx: 0, dy: up ? -70 : 70))
                from.press(forDuration: 0.05, thenDragTo: to, withVelocity: .slow, thenHoldForDuration: 0.1)
            }
        }
        let f = e.frame
        // Allow half a point of rounding at the safe-area boundary.
        XCTAssertTrue(safe.insetBy(dx: -0.5, dy: -0.5).contains(f),
                      "\(id) \(f)가 안전영역 \(safe) 밖", file: file, line: line)
        XCTAssertGreaterThanOrEqual(f.width, minimum, "\(id) 너비 \(f.width)pt", file: file, line: line)
        XCTAssertGreaterThanOrEqual(f.height, minimum, "\(id) 높이 \(f.height)pt", file: file, line: line)
    }

    func assertNoOverlap(_ ids: [String], file: StaticString = #filePath, line: UInt = #line) {
        let frames = ids.map { ($0, element($0).frame) }.filter { element($0.0).isHittable }
        for i in frames.indices {
            for j in frames.indices where j > i {
                let overlap = frames[i].1.intersection(frames[j].1)
                XCTAssertTrue(overlap.isNull || overlap.width * overlap.height < 1,
                              "\(frames[i].0)와 \(frames[j].0) 겹침 \(overlap)", file: file, line: line)
            }
        }
    }
}
