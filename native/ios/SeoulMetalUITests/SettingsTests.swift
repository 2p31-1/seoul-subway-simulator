import XCTest

/// 모바일 설정 (Settings.swift). Not a macOS key: it replaces launch flags
/// and adds rendering, power, touch layout and haptics options. Every row is
/// changed through the real sheet and checked against the probe, or against
/// the row's own spoken value where the probe has no key.
final class SettingsTests: SeoulUITestCase {
    func testEveryRowChangesState() throws {
        launch()
        openSettings()
        XCTAssertTrue(settingsRow(AXID.Settings.status) != nil, "현재 적용 상태 행 없음")
        // System Low Power Mode is read-only and shown apart from the app setting.
        XCTAssertTrue(settingsRow(AXID.Settings.powerStatus) != nil, "시스템 저전력 상태 행 없음")
        XCTAssertTrue(reports("systemLowPower"), "탐침 systemLowPower 없음")

        let choices: [(String, String)] = [
            (AXID.Settings.frameRate, "frameRate"), (AXID.Settings.quality, "quality"),
            (AXID.Settings.handedness, "handedness"), (AXID.Settings.controlSize, "controlSize"),
        ]
        for (id, key) in choices {
            let before = state[key]
            XCTAssertTrue(reports(key), "탐침 \(key) 없음")
            chooseSetting(id)
            waitFor("\(key) 변경") { $0[key] != before }
        }
        for (id, key) in [(AXID.Settings.lookSensitivity, "lookSensitivity"),
                          (AXID.Settings.renderScale, "renderScale")] {
            let before = state.double(key)!
            adjustSetting(id, to: before > 0.9 ? 0.05 : 0.95)
            waitFor("\(key) 변경") { abs(($0.double(key) ?? before) - before) > 0.01 }
        }
        // Haptics: the switch always exists. On hardware without a haptic
        // engine (simulator, most iPads) it is disabled, off and says why.
        guard let haptics = settingsRow(AXID.Settings.haptics) else {
            XCTFail("햅틱 스위치 없음"); return
        }
        var supported: Bool? = nil
        if let probe = state["hapticsSupported"], !probe.isEmpty { supported = probe == "1" }
        #if targetEnvironment(simulator)
        XCTAssertNotEqual(supported, true, "시뮬레이터가 햅틱 지원으로 보고됨")
        supported = false
        #endif
        if supported == nil { supported = haptics.isEnabled }
        XCTAssertEqual(haptics.isEnabled, supported, "햅틱 스위치 활성 상태가 기기 지원과 다름")
        if supported == true {
            let before = state["haptics"]
            flipSetting(AXID.Settings.haptics)
            waitFor("haptics 전환") { $0["haptics"] != before }
        } else {
            XCTAssertEqual(haptics.value as? String, "0", "미지원 기기의 햅틱은 꺼짐이어야 함")
            XCTAssertTrue(haptics.label.contains("사용할 수 없"), "미지원 이유가 이름에 없음: \(haptics.label)")
            let before = state["haptics"]
            haptics.tap()
            RunLoop.current.run(until: Date().addingTimeInterval(0.5))
            XCTAssertEqual(state["haptics"], before, "비활성 햅틱 스위치가 값을 바꿈")
        }
        for (id, key) in [(AXID.Settings.invertY, "invertY"), (AXID.Settings.lowPower, "lowPower")] {
            let before = state[key]
            XCTAssertTrue(flipSetting(id), "\(id) 행 없음")
            waitFor("\(key) 전환") { $0[key] != before }
        }
        // Rows without a probe key: the switch's own value must flip.
        XCTAssertTrue(flipSetting(AXID.Settings.thermal), "발열 시 자동 조절 행 없음")
        XCTAssertTrue(flipSetting(AXID.Settings.resume), "이어하기 행 없음")

        // Audio and HUD rows appear only when the engine bridge reports the
        // capability. Check the ones offered, then report the missing ones.
        var missing: [String] = []
        let mute = state["muted"]
        if flipSetting(AXID.Settings.mute) { waitFor("음소거") { $0["muted"] != mute } } else { missing.append("mute") }
        let hud = state["hud"]
        if flipSetting(AXID.Settings.hud) { waitFor("HUD") { $0["hud"] != hud } } else { missing.append("hud") }
        if let volume = settingsRow(AXID.Settings.volume) { XCTAssertTrue(volume.isHittable) } else { missing.append("volume") }

        dismissSettings()
        // The engine bridge now reports audio and HUD capabilities.
        XCTAssertTrue(missing.isEmpty, "엔진 브리지가 지원하는데 설정 행이 없음: \(missing.joined(separator: ", "))")
    }

    /// Accessibility text sizes turn rows with three or more options
    /// (frameRate, quality, controlSize) into cells that push a choice list;
    /// handedness keeps its two-segment control.
    func testLargestTextUsesChoiceListsAndStillChanges() {
        launch(extra: ["-UIPreferredContentSizeCategoryName", "UICTContentSizeCategoryAccessibilityXXXL"])
        openSettings()
        for (id, key) in [(AXID.Settings.frameRate, "frameRate"), (AXID.Settings.quality, "quality"),
                          (AXID.Settings.controlSize, "controlSize")] {
            let row = settingsRow(id)
            XCTAssertNotNil(row, "\(id) 행 없음")
            XCTAssertNotEqual(row?.elementType, .segmentedControl, "큰 글씨에서 \(id)는 선택 목록 셀이어야 함")
            let labels = segmentLabels(id)
            XCTAssertGreaterThanOrEqual(labels.count, 3, "\(id) 선택 목록: \(labels)")
            let before = state[key]
            chooseSetting(id)
            waitFor("큰 글씨에서 \(key) 변경") { $0[key] != before }
            assertTouchTarget(id, inside: safeFrame())
        }
        let hand = settingsRow(AXID.Settings.handedness)
        XCTAssertEqual(segmentLabels(AXID.Settings.handedness).count, 2)
        XCTAssertTrue(hand?.elementType == .segmentedControl || (hand?.buttons.count ?? 0) == 2,
                      "큰 글씨에서도 조작부 위치는 분할 버튼")
        dismissSettings()
    }

    func testSheetOpensFromDrivingMenuAndPause() {
        launch(start: .menu)
        tap(AXID.Menu.settings)
        waitFor("운행 선택에서 설정") { $0.flag("settings") }
        dismissSettings()
        waitFor("운행 선택 유지") { $0.flag("menu") }
        tap(AXID.Menu.start)
        waitFor("운행") { !$0.flag("menu") }
        openPause()
        tap(AXID.Pause.settings)
        waitFor("일시정지에서 설정") { $0.flag("settings") }
        dismissSettings()
        tap(AXID.Pause.resume)
        waitFor("재개") { !$0.flag("pause") }
        // Driving entry freezes the run behind the sheet.
        openSettings()
        XCTAssertTrue(state.flag("paused"), "설정 시트 뒤 운행이 멈춰야 함")
        closeSettingsAndResume()
    }

    func testFrameRateOffersOnlySupportedRates() {
        launch()
        openSettings()
        let labels = segmentLabels(AXID.Settings.frameRate)
        for rate in ["자동", "30Hz", "60Hz"] {
            XCTAssertTrue(labels.contains(rate), "\(rate) 선택지 필요: \(labels)")
        }
        let maxRate = state.int("maxFrameRate") ?? 0
        XCTAssertEqual(labels.contains("120Hz"), maxRate >= 120,
                       "120 선택지는 ProMotion(\(maxRate)Hz)에서만: \(labels)")
    }

    func testLeftHandedLayoutMirrorsDrivingControls() {
        launch()
        let right = element(AXID.Drive.emergency).frame
        openSettings()
        let labels = segmentLabels(AXID.Settings.handedness)
        let left = labels.firstIndex { $0.contains(AXID.Settings.left) }
        XCTAssertNotNil(left, "조작부 위치에 왼쪽 없음: \(labels)")
        chooseSetting(AXID.Settings.handedness, index: left ?? 1)
        waitFor("왼손 배치") { $0["handedness"] == "left" }
        closeSettingsAndResume()
        let safe = safeFrame()
        XCTAssertLessThan(element(AXID.Drive.emergency).frame.midX, safe.midX, "왼손 배치에서 비상제동이 왼쪽으로 가야 함")
        XCTAssertLessThan(element(AXID.Drive.power).frame.midX, safe.midX, "왼손 배치에서 마스콘도 왼쪽")
        XCTAssertGreaterThan(right.midX, safe.midX)
        assertTouchTarget(AXID.Drive.emergency, inside: safe)
    }

    func testLargerControlSizeGrowsTargetsInsideSafeArea() {
        launch()
        let small = element(AXID.Drive.neutral).frame
        openSettings()
        let labels = segmentLabels(AXID.Settings.controlSize)
        XCTAssertEqual(labels.count, 3, "보통·크게·아주 크게 3단계: \(labels)")
        chooseSetting(AXID.Settings.controlSize, index: 2)
        waitFor("아주 크게") { $0["controlSize"] == "xlarge" }
        closeSettingsAndResume()
        let big = element(AXID.Drive.neutral).frame
        XCTAssertGreaterThan(big.width * big.height, small.width * small.height, "버튼 크기 설정 무효")
        let safe = safeFrame()
        let ids = [AXID.Drive.power, AXID.Drive.brake, AXID.Drive.neutral, AXID.Drive.emergency,
                   AXID.Drive.doors, AXID.Drive.pause, AXID.Drive.cameraCycle]
        for id in ids { assertTouchTarget(id, inside: safe) }
        assertNoOverlap(ids)
    }

    func testInvertYFlipsVerticalLook() {
        launch(view: .cab)
        func pitchDelta() -> Double {
            let p0 = state.double("pitch")!
            let look = element(AXID.look)
            look.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.2))
                .press(forDuration: 0.05, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.35)))
            RunLoop.current.run(until: Date().addingTimeInterval(0.3))
            let d = state.double("pitch")! - p0
            tap(AXID.Drive.cameraReset)
            return d
        }
        let normal = pitchDelta()
        XCTAssertGreaterThan(abs(normal), Deg.turned, "세로 드래그가 시선을 바꾸지 않음")
        openSettings()
        flipSetting(AXID.Settings.invertY)
        waitFor("상하 반전 켬") { $0.flag("invertY") }
        closeSettingsAndResume()
        let inverted = pitchDelta()
        XCTAssertLessThan(normal * inverted, 0, "상하 반전 후 방향이 같음 (\(normal) → \(inverted))")
    }

    func testLookSensitivityScalesDrag() {
        launch(view: .cab)
        func yawDelta() -> Double {
            let y0 = state.double("yaw")!
            let look = element(AXID.look)
            look.coordinate(withNormalizedOffset: CGVector(dx: 0.45, dy: 0.25))
                .press(forDuration: 0.05, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.6, dy: 0.25)))
            RunLoop.current.run(until: Date().addingTimeInterval(0.3))
            let d = abs(state.double("yaw")! - y0)
            tap(AXID.Drive.cameraReset)
            return d
        }
        openSettings()
        adjustSetting(AXID.Settings.lookSensitivity, to: 0)
        closeSettingsAndResume()
        let low = yawDelta()
        openSettings()
        adjustSetting(AXID.Settings.lookSensitivity, to: 1)
        closeSettingsAndResume()
        let high = yawDelta()
        XCTAssertGreaterThan(high, low * 1.5, "터치 감도 최대가 최소보다 크게 돌아야 함 (\(low) → \(high))")
    }

    func testResetRowRestoresDefaults() {
        launch()
        openSettings()
        chooseSetting(AXID.Settings.handedness)
        waitFor("배치 변경") { $0["handedness"] == "left" }
        resetSettingsViaUI()
        waitFor("기본값 복원") { $0["handedness"] == "right" && $0["controlSize"] == "regular" && $0["invertY"] == "0" }
        dismissSettings()
    }

    func testSettingsPersistAcrossRelaunchAndResetArgumentClears() {
        launch()
        openSettings()
        let before = state["quality"]
        chooseSetting(AXID.Settings.quality)
        let after = waitFor("품질 변경") { $0["quality"] != before }["quality"]
        dismissSettings()
        app.terminate()
        launch(reset: false)
        XCTAssertEqual(state["quality"], after, "설정이 재실행 후 유지되어야 함")
        app.terminate()
        launch(reset: true)
        XCTAssertEqual(state["quality"], before, "-UITestReset 1이 설정을 기본값으로 돌려야 함")
    }
}
