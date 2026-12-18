import XCTest

/// Phone landscape (compact height) driving layout: what is reachable with
/// one touch, what needs "보조" (assist) or "더보기" (more), and that the
/// folded panels behave.
final class CompactLandscapeTests: SeoulUITestCase {
    /// Visible with no panel open.
    let direct = [
        AXID.Drive.power, AXID.Drive.emergency, AXID.Drive.neutral, AXID.Drive.brake,
        AXID.Drive.doors, AXID.Drive.ato, AXID.Drive.assist,
        AXID.Drive.pause, AXID.Drive.freeze, AXID.Drive.cameraCycle, AXID.Drive.more,
        AXID.Drive.controlsToggle,
    ]

    override func setUp() async throws {
        try await super.setUp()
        // iPad and every portrait layout keep regular height.
        if isPad { throw XCTSkip("iPad는 regular height 배치라 소형 가로 배치 대상이 아님") }
    }

    func visible(_ id: String) -> Bool { element(id).exists && element(id).isHittable }

    func testDirectControlsNeedNoPanel() {
        launch()
        let safe = safeFrame()
        XCTAssertFalse(element(AXID.Drive.assist).isSelected, "시작 시 보조는 접혀 있어야 함")
        XCTAssertFalse(element(AXID.Drive.more).isSelected, "시작 시 서랍은 닫혀 있어야 함")
        for id in direct {
            XCTAssertTrue(visible(id), "소형 가로에서 \(id)는 바로 보여야 함")
            assertTouchTarget(id, inside: safe)
        }
        assertNoOverlap(direct)
        // The lever is vertical here.
        let lever = element(AXID.Drive.power).frame
        XCTAssertGreaterThan(lever.height, lever.width, "소형 가로 마스콘은 세로 레버")
        for id in AXID.Drive.assisted {
            XCTAssertFalse(visible(id), "\(id)는 보조를 열기 전 접혀 있어야 함")
        }
        // Wide phones fit every view button in the top bar; narrow ones show
        // one picker there and keep the eight views in the drawer.
        let cameras = AXID.Camera.allCases.map(\.id)
        if visible(AXID.Drive.viewPicker) {
            for id in cameras { XCTAssertFalse(visible(id), "\(id) 시점은 서랍 안") }
        } else {
            for id in cameras {
                XCTAssertTrue(visible(id), "시점 선택 버튼이 없으면 \(id)가 상단 막대에 있어야 함")
                assertTouchTarget(id, inside: safe)
            }
            assertNoOverlap(direct + cameras)
        }
        for id in [AXID.Drive.eyeUp, AXID.Drive.eyeDown, AXID.Drive.eyeHeight, AXID.Drive.cameraReset] {
            XCTAssertFalse(visible(id), "\(id)는 소형 가로에서 서랍 안")
        }
    }

    func testAssistPanelUnfoldsAndOperates() {
        launch()
        tap(AXID.Drive.neutral)
        waitFor("중립") { $0.int("notch") == 0 }
        let assist = element(AXID.Drive.assist)
        assist.tap()
        XCTAssertTrue(assist.isSelected, "보조가 켜짐 상태를 보여야 함")
        let safe = safeFrame()
        for id in AXID.Drive.assisted {
            XCTAssertTrue(visible(id), "보조 패널에 \(id) 없음")
            assertTouchTarget(id, inside: safe)
        }
        assertNoOverlap(AXID.Drive.assisted + direct)
        XCTAssertTrue(visible(AXID.Drive.emergency), "보조 패널이 비상을 가리면 안 됨")

        let e = element(AXID.Drive.reverserReverse); e.tap()
        waitFor("후진") { $0.int("dir") == -1 }
        element(AXID.Drive.reverserNeutral).tap()
        waitFor("역전기 중립") { $0.int("dir") == 0 }
        element(AXID.Drive.reverserForward).tap()
        waitFor("전진") { $0.int("dir") == 1 }
        let mode = state["doorMode"]
        element(AXID.Drive.doorMode).tap()
        waitFor("문 방식") { $0["doorMode"] != mode }
        element(AXID.Drive.brakeStep).tap()
        let braked = waitFor("제동 투입") { ($0.int("notch") ?? 0) < 0 }.int("notch")!
        element(AXID.Drive.release).tap()
        waitFor("완해") { ($0.int("notch") ?? -9) > braked }
        // Several taps in the panel must not fold it.
        XCTAssertTrue(assist.isSelected, "보조 조작 중 패널이 접힘")
        assist.tap()
        for id in AXID.Drive.assisted {
            XCTAssertFalse(visible(id), "보조를 다시 누르면 \(id) 접혀야 함")
        }
    }

    func testAssistFoldsOnRotationAndViewChange() {
        launch()
        tap(AXID.Drive.assist)
        XCTAssertTrue(visible(AXID.Drive.reverserForward))
        XCUIDevice.shared.orientation = .landscapeRight
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertFalse(element(AXID.Drive.assist).isSelected, "회전 후 보조가 접혀야 함")
        XCTAssertFalse(visible(AXID.Drive.reverserForward))

        tap(AXID.Drive.assist)
        let view = state["view"]
        tap(AXID.Drive.cameraCycle)
        waitFor("시점 변경") { $0["view"] != view }
        XCTAssertFalse(element(AXID.Drive.assist).isSelected, "시점 변경 후 보조가 접혀야 함")
        XCTAssertFalse(visible(AXID.Drive.reverserForward))
    }

    func testCamerasAndEyeControlsThroughDrawer() {
        launch(view: .cab)
        tap(AXID.Drive.more)
        XCTAssertTrue(element(AXID.Drive.more).isSelected)
        let safe = safeFrame()
        for camera in AXID.Camera.allCases {
            assertTouchTarget(camera.id, inside: safe)
        }
        for id in [AXID.Drive.eyeUp, AXID.Drive.eyeDown, AXID.Drive.eyeHeight, AXID.Drive.cameraReset] {
            assertTouchTarget(id, inside: safe)
        }
        let y0 = state.vector("eye")[1]
        tap(AXID.Drive.eyeHeight)
        tap(AXID.Drive.eyeUp)
        waitFor("서랍에서 눈높이") { $0.vector("eye").count == 3 && $0.vector("eye")[1] != y0 }
        closeDrawer()
        XCTAssertTrue(visible(AXID.Drive.emergency), "서랍을 닫으면 비상이 보여야 함")
        select(.chase)
        select(.flight)
        XCTAssertTrue(visible(AXID.Drive.emergency), "비행에서도 비상")
        XCTAssertTrue(visible(AXID.Flight.speedUp) && visible(AXID.Flight.speedDown), "비행 속도 ± 필수")
    }

    /// Opening the drawer must not hide the emergency button or the lever.
    func testDrawerKeepsEmergencyReachable() {
        launch(speed: 30)
        tap(AXID.Drive.neutral)
        tap(AXID.Drive.more)
        XCTAssertTrue(visible(AXID.Drive.emergency), "서랍이 비상을 가림")
        element(AXID.Drive.emergency).tap()
        waitFor("서랍 열린 채 비상") { $0.int("notch") == -9 }
    }

    let dock = [AXID.Drive.pause, AXID.Drive.freeze, AXID.Drive.cameraCycle,
                AXID.Drive.more, AXID.Drive.controlsToggle]
    var drawer: [String] {
        [AXID.Drive.headlight, AXID.Drive.foglight, AXID.Drive.lighting, AXID.Drive.mute,
         AXID.Drive.traction, AXID.Drive.hudToggle, AXID.Drive.fps, AXID.Drive.follow,
         AXID.Drive.map, AXID.Drive.menu, AXID.Drive.help, AXID.Drive.settings]
            + AXID.Camera.allCases.map(\.id)
            + [AXID.Drive.eyeUp, AXID.Drive.eyeDown, AXID.Drive.eyeHeight, AXID.Drive.cameraReset]
    }

    func setControlSize(_ index: Int, handedness left: Bool = false) {
        openSettings()
        chooseSetting(AXID.Settings.controlSize, index: index)
        if left {
            let labels = segmentLabels(AXID.Settings.handedness)
            chooseSetting(AXID.Settings.handedness, index: labels.firstIndex { $0.contains(AXID.Settings.left) } ?? 1)
        }
        closeSettingsAndResume()
    }

    /// iPhone SE landscape (667×375) with the largest buttons: every drawer
    /// item down to the last row (eye height, R reset) must be reachable.
    func testLargestButtonsReachDrawerEndInCab() {
        launch(view: .cab)
        setControlSize(2)
        waitFor("아주 크게") { $0["controlSize"] == "xlarge" }
        select(.cab)
        tap(AXID.Drive.more)
        let safe = safeFrame()
        for id in drawer {
            // reveal() scrolls the drawer if it overflows.
            assertTouchTarget(id, inside: safe)
        }
        let y0 = state.vector("eye")[1]
        tap(AXID.Drive.eyeHeight)
        tap(AXID.Drive.eyeUp)
        waitFor("서랍 끝 눈높이 조작") { $0.vector("eye").count == 3 && $0.vector("eye")[1] != y0 }
        tap(AXID.Drive.cameraReset)
        XCTAssertTrue(element(AXID.Drive.emergency).isHittable, "서랍이 비상을 가림")
    }

    /// The assist panel must not cover the dock or the open drawer.
    func testAssistDoesNotOverlapDockOrDrawer() {
        for size in [0, 2] {
            launch()
            if size > 0 { setControlSize(size) }
            tap(AXID.Drive.assist)
            assertNoOverlap(AXID.Drive.assisted + dock + [AXID.Drive.emergency, AXID.Drive.power])
            let more = element(AXID.Drive.more)
            more.tap()
            // Drawer and assist never stay open together.
            XCTAssertTrue(more.isSelected, "서랍이 열리지 않음")
            XCTAssertFalse(element(AXID.Drive.assist).isSelected, "서랍을 열었는데 보조가 열린 채")
            tap(AXID.Drive.assist)
            XCTAssertFalse(more.isSelected, "보조를 열었는데 서랍이 열린 채")
            app.terminate()
        }
    }

    /// Twin handle trains and the left-hand layout in compact landscape.
    func testTwinHandleAndLeftHandedCompactLayouts() {
        launch(route: "Kd")
        let safe = safeFrame()
        let twin = direct + [AXID.Drive.brakeLever]
        XCTAssertNotEqual(element(AXID.Drive.brakeLever).elementType, .button, "투핸들 제동 레버")
        for id in twin {
            XCTAssertTrue(visible(id), "투핸들 소형 가로에서 \(id) 바로 보여야 함")
            assertTouchTarget(id, inside: safe)
        }
        assertNoOverlap(twin)
        setControlSize(0, handedness: true)
        waitFor("왼손") { $0["handedness"] == "left" }
        for id in twin {
            assertTouchTarget(id, inside: safeFrame())
        }
        assertNoOverlap(twin)
        tap(AXID.Drive.assist)
        assertNoOverlap(AXID.Drive.assisted + twin)
    }

    /// SE 667×375, largest buttons, twin handle, drawer open — the
    /// emergency button's centre must still take a tap, in both hand layouts.
    func testEmergencyCentreHittableWithLargestButtonsTwinAndDrawer() {
        for left in [false, true] {
            launch(route: "Kd")
            setControlSize(2, handedness: left)
            waitFor("아주 크게·\(left ? "왼손" : "오른손")") {
                $0["controlSize"] == "xlarge" && $0["handedness"] == (left ? "left" : "right")
            }
            tap(AXID.Drive.more)
            XCTAssertTrue(element(AXID.Drive.more).isSelected, "서랍 열림")
            let e = element(AXID.Drive.emergency)
            XCTAssertTrue(e.exists && e.isHittable, "\(left ? "왼손" : "오른손"): 서랍이 열린 채 비상 터치 불가")
            assertTouchTarget(AXID.Drive.emergency, inside: safeFrame())
            // The hit point XCUITest uses is the centre: it must land on the button.
            let centre = e.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            centre.tap()
            waitFor("\(left ? "왼손" : "오른손"): 비상 중심 탭") { $0.int("notch") == -9 }
            app.terminate()
        }
    }
}
