import XCTest

/// 모든 시점 (macOS 2 3 4 8 6 7 9 0, C/V cycle, R reset, ← → Shift+↑↓ drag,
/// wheel zoom, PageUp/Down eye height, Y cursor follow).
final class CameraViewTests: SeoulUITestCase {
    func testEveryCameraButton() {
        launch()
        for camera in AXID.Camera.allCases {
            select(camera)
            XCTAssertEqual(state.flag("flight"), camera.flies, "\(camera.rawValue) 비행 여부")
        }
    }

    func testCycleVisitsAllEightViewsInMacOrder() {
        launch(view: .cab)
        var seen: [String] = [state["view"]!]
        for _ in 1..<AXID.Camera.allCases.count {
            let previous = state["view"]
            tap(AXID.Drive.cameraCycle)
            seen.append(waitFor("시점 순환") { $0["view"] != previous }["view"]!)
        }
        XCTAssertEqual(seen, AXID.Camera.allCases.map(\.rawValue))
        tap(AXID.Drive.cameraCycle)
        waitFor("운전실로 순환") { $0["view"] == AXID.Camera.cab.rawValue }
    }

    func testDragLooksPinchZoomsAndResetRestores() {
        launch(view: .cab)
        let look = element(AXID.look)
        XCTAssertTrue(look.waitForExistence(timeout: 3))
        let s0 = state
        let start = look.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.3))
        start.press(forDuration: 0.05,
                    thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.3, dy: 0.18)))
        let s1 = waitFor("시선 회전") {
            abs(($0.double("yaw") ?? 0) - s0.double("yaw")!) > Deg.moved
                && abs(($0.double("pitch") ?? 0) - s0.double("pitch")!) > Deg.turned
        }
        let scene = sceneArea()
        scene.pinch(withScale: 1.8, velocity: 1.5)
        let s2 = waitFor("핀치 확대 (fov 감소)") { ($0.double("fov") ?? 999) < s1.double("fov")! }
        scene.pinch(withScale: 0.5, velocity: -1.5)
        waitFor("핀치 축소") { ($0.double("fov") ?? 0) > s2.double("fov")! }
        tap(AXID.Drive.cameraReset)
        waitFor("시점 초기화") {
            abs(($0.double("yaw") ?? 9) - s0.double("yaw")!) < Deg.same
                && abs(($0.double("pitch") ?? 9) - s0.double("pitch")!) < Deg.same
        }
        XCTAssertNotEqual(look.frame, .zero)
    }

    func testDragDoesNotStartOnControls() {
        launch(view: .cab)
        let s0 = state
        // A drag that starts on a button and leaves it must neither rotate
        // the view nor fire the button.
        let cycle = reveal(AXID.Drive.cameraCycle)
        cycle.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.05,
                   thenDragTo: element(AXID.look).coordinate(withNormalizedOffset: CGVector(dx: 0.4, dy: 0.3)))
        RunLoop.current.run(until: Date().addingTimeInterval(0.3))
        XCTAssertEqual(state.double("yaw")!, s0.double("yaw")!, accuracy: Deg.same)
        XCTAssertEqual(state["view"], s0["view"], "끌어서 벗어난 버튼이 눌림")
    }

    /// Lifting the fingers after a pinch is not a tap. Only the
    /// field of view (or flight speed) may change.
    func testPinchReleaseIsNotATap() {
        for camera in [AXID.Camera.cab, .flight] {
            launch(view: camera)
            let s0 = state
            element(AXID.look).pinch(withScale: 1.6, velocity: 1.2)
            RunLoop.current.run(until: Date().addingTimeInterval(0.5))
            let s1 = state
            for key in ["view", "notch", "paused", "pause", "menu", "map", "help", "doors", "hud", "touch"] {
                XCTAssertEqual(s1[key], s0[key], "\(camera.rawValue): 핀치 뒤 \(key) 변화 (탭으로 처리됨)")
            }
            XCTAssertEqual(s1.double("yaw") ?? 0, s0.double("yaw") ?? 0, accuracy: Deg.same, "\(camera.rawValue): 핀치가 시선을 돌림")
            let changed = camera.flies ? s1["flightSpeed"] != s0["flightSpeed"] : s1["fov"] != s0["fov"]
            XCTAssertTrue(changed, "\(camera.rawValue): 핀치가 \(camera.flies ? "속도" : "화각")를 바꾸지 않음")
            app.terminate()
        }
    }

    func testTwoFingerTapResetsView() {
        launch(view: .chase)
        let s0 = state
        let look = element(AXID.look)
        look.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.3))
            .press(forDuration: 0.05, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.3, dy: 0.2)))
        waitFor("시선 회전") { abs(($0.double("yaw") ?? 0) - s0.double("yaw")!) > Deg.moved }
        look.twoFingerTap()
        waitFor("두 손가락 탭 = R") { abs(($0.double("yaw") ?? 9) - s0.double("yaw")!) < Deg.same }
    }

    /// Reset is offered in every view; eye controls in every view but the
    /// flying ones (outside the cab they read 가까이/멀리).
    func testEyeControlsFollowTheView() {
        launch()
        for camera in AXID.Camera.allCases {
            select(camera)
            XCTAssertTrue(reveal(AXID.Drive.cameraReset).isHittable, "\(camera.rawValue): 시점 초기화")
            closeDrawer()
            // 높이 mode exists only in the cab; elsewhere 앞/뒤 read 높이 +/−.
            let expected = camera == .cab ? [AXID.Drive.eyeUp, AXID.Drive.eyeDown, AXID.Drive.eyeHeight]
                                          : [AXID.Drive.eyeUp, AXID.Drive.eyeDown]
            if camera != .cab {
                if !visibleNow(AXID.Drive.eyeHeight) { element(AXID.Drive.more).tap() }
                XCTAssertFalse(visibleNow(AXID.Drive.eyeHeight), "\(camera.rawValue): 운전실 밖에서 높이 모드 노출")
                closeDrawer()
            }
            for id in expected {
                if camera.flies {
                    let e = element(id)
                    if !(e.exists && e.isHittable) { element(AXID.Drive.more).tap() }
                    XCTAssertFalse(e.exists && e.isHittable, "\(camera.rawValue): 비행에서 \(id) 노출")
                } else {
                    XCTAssertTrue(reveal(id).isHittable, "\(camera.rawValue): \(id)")
                }
                closeDrawer()
            }
        }
    }

    /// In the cab, 앞/뒤 move the seat along the train (PageUp/Down);
    /// with 높이 on they move the eye up and down (Shift+PageUp/Down).
    func visibleNow(_ id: String) -> Bool { element(id).exists && element(id).isHittable }

    func testCabEyeHeightButtons() {
        launch(view: .cab)
        func eye() -> [Double] { state.vector("eye") }
        func distance(_ a: [Double], _ b: [Double]) -> Double {
            guard a.count == 3, b.count == 3 else { return 0 }
            return sqrt(zip(a, b).map { ($0 - $1) * ($0 - $1) }.reduce(0, +))
        }
        let p0 = eye()
        hold(AXID.Drive.eyeUp, seconds: 0.6)
        let p1 = waitFor("좌석 앞으로") { distance($0.vector("eye"), p0) > 0.02 }.vector("eye")
        XCTAssertEqual(p1[1], p0[1], accuracy: 0.005, "앞뒤 이동이 높이를 바꿈")
        let height = reveal(AXID.Drive.eyeHeight)
        height.tap()
        XCTAssertTrue(height.isSelected, "높이 조절 모드가 켜짐 상태를 보여야 함")
        hold(AXID.Drive.eyeUp, seconds: 0.6)
        func y(_ s: AppState) -> Double? { s.vector("eye").count == 3 ? s.vector("eye")[1] : nil }
        let p2 = waitFor("눈높이 올림") { (y($0) ?? 0) > p1[1] + 0.02 }.vector("eye")
        hold(AXID.Drive.eyeDown, seconds: 1.0)
        waitFor("눈높이 내림") { (y($0) ?? 9e9) < p2[1] - 0.02 }
    }

    // MARK: Y (따라보기) on touch, as fixed by the engine owner:
    // normal views track the finger while down/moving, release clears the
    // target and keeps the gaze, R faces front; free/flight stay relative.

    func setFollow(_ on: Bool) {
        if state.flag("follow") != on {
            tap(AXID.Drive.follow)
            waitFor("따라보기 \(on)") { $0.flag("follow") == on }
            closeDrawer()
        }
    }

    /// Press and hold a screen point, then release. The hold is long enough
    /// for the smoothed follow to settle on the target.
    /// The offset is within the touchable scene area (see `sceneArea`), so
    /// the press is never swallowed by the dock or eye controls.
    func holdLook(at offset: CGVector, seconds: TimeInterval = 1.2) {
        sceneArea().coordinate(withNormalizedOffset: offset).press(forDuration: seconds)
    }

    func testFollowTracksFingerKeepsGazeOnReleaseAndResetsFront() {
        launch(view: .cab)
        setFollow(true)
        let front = state
        holdLook(at: CGVector(dx: 0.8, dy: 0.25))
        let aimed = state
        // Engine Host::aim: right of centre → yaw +, above centre → pitch +.
        XCTAssertGreaterThan(aimed.double("yaw")! - front.double("yaw")!, Deg.moved, "오른쪽 위를 눌렀는데 yaw가 +로 가지 않음")
        XCTAssertGreaterThan(aimed.double("pitch")! - front.double("pitch")!, Deg.turned, "오른쪽 위를 눌렀는데 pitch가 +로 가지 않음")
        // Up/cancel clears the target but keeps the gaze: no drift, no return.
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(state.double("yaw")!, aimed.double("yaw")!, accuracy: Deg.same, "손을 뗀 뒤 시선이 움직임")
        XCTAssertEqual(state.double("pitch")!, aimed.double("pitch")!, accuracy: Deg.same)
        // Moving the finger follows its position (absolute, not a delta).
        let look = sceneArea()
        look.coordinate(withNormalizedOffset: CGVector(dx: 0.8, dy: 0.25))
            .press(forDuration: 0.6, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.2, dy: 0.25)),
                   withVelocity: .slow, thenHoldForDuration: 1.2)
        let left = state.double("yaw")!
        XCTAssertLessThan(left - front.double("yaw")!, -Deg.moved,
                          "왼쪽 지점을 따라 yaw가 −로 가야 함 (\(aimed.double("yaw")!) → \(left))")
        tap(AXID.Drive.cameraReset)
        waitFor("R 정면") {
            abs(($0.double("yaw") ?? 9) - front.double("yaw")!) < Deg.same
                && abs(($0.double("pitch") ?? 9) - front.double("pitch")!) < Deg.same
        }
    }

    func testFollowIsAbsoluteRegardlessOfSensitivity() {
        launch(view: .cab)
        setFollow(true)
        func aimYaw() -> Double {
            holdLook(at: CGVector(dx: 0.75, dy: 0.3))
            let y = state.double("yaw")!
            tap(AXID.Drive.cameraReset)
            return y
        }
        openSettings()
        adjustSetting(AXID.Settings.lookSensitivity, to: 0)
        closeSettingsAndResume()
        let low = aimYaw()
        openSettings()
        adjustSetting(AXID.Settings.lookSensitivity, to: 1)
        closeSettingsAndResume()
        let high = aimYaw()
        XCTAssertEqual(low, high, accuracy: Deg.aimSame, "따라보기는 절대 위치라 감도와 무관해야 함 (\(low) / \(high))")
    }

    /// Assumption to confirm with the engine owner: the absolute aim points
    /// where the finger is, so invertY (a drag setting) does not flip it.
    func testFollowIsAbsoluteRegardlessOfInvertY() {
        launch(view: .cab)
        setFollow(true)
        func aimPitch() -> Double {
            holdLook(at: CGVector(dx: 0.5, dy: 0.15))
            let p = state.double("pitch")!
            tap(AXID.Drive.cameraReset)
            return p
        }
        let front = state.double("pitch")!
        let normal = aimPitch()
        XCTAssertGreaterThan(normal - front, Deg.turned, "위쪽을 눌렀는데 pitch가 +로 가지 않음")
        openSettings()
        flipSetting(AXID.Settings.invertY)
        waitFor("상하 반전") { $0.flag("invertY") }
        closeSettingsAndResume()
        XCTAssertEqual(aimPitch(), normal, accuracy: Deg.aimSame, "상하 반전이 절대 따라보기를 뒤집음")
    }

    func testFollowDoesNotApplyInFlight() {
        for camera in [AXID.Camera.free, .flight] {
            launch(view: camera)
            setFollow(true)
            let s0 = state
            // A still press is not a target in flying views.
            holdLook(at: CGVector(dx: 0.8, dy: 0.25), seconds: 0.8)
            XCTAssertEqual(state.double("yaw")!, s0.double("yaw")!, accuracy: Deg.same,
                           "\(camera.rawValue): 따라보기가 비행에서 위치를 추적함")
            // Drag stays relative.
            let look = element(AXID.look)
            look.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: 0.25))
                .press(forDuration: 0.05, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.7, dy: 0.25)))
            XCTAssertGreaterThan(abs(state.double("yaw")! - s0.double("yaw")!), Deg.turned, "\(camera.rawValue): 상대 드래그 없음")
            app.terminate()
        }
    }

    func testCursorFollowToggleFromPause() {
        launch()
        let follow = state.flag("follow")
        openPause()
        tap(AXID.Pause.follow)
        waitFor("따라보기 전환") { $0.flag("follow") != follow }
    }

    func testPauseCameraButtonsSelectWhilePaused() {
        launch(speed: 30)
        for camera in AXID.Camera.allCases {
            openPause()
            tap(camera.pauseID)
            let s = waitFor("일시정지에서 \(camera.rawValue)") { $0["view"] == camera.rawValue && !$0.flag("pause") }
            XCTAssertTrue(s.flag("paused"), "일시정지 메뉴의 시점 선택은 멈춘 채 전환 (macOS)")
        }
    }
}

extension SeoulUITestCase {
    /// The largest part of the scene where a touch really reaches the Metal
    /// view (`seoul.metalView.free`, measured by hit tests in UI test mode).
    /// XCUIElement.pinch below scale 1 starts at the element's corners; on
    /// the full-screen view those are under the dock and controls. Presses
    /// and drags that must land on the scene use it too. Map, menu and
    /// follow positions are still measured against the whole view by the
    /// engine; only where the finger goes down is chosen here.
    func sceneArea(file: StaticString = #filePath, line: UInt = #line) -> XCUIElement {
        let area = element("seoul.metalView.free")
        XCTAssertTrue(area.waitForExistence(timeout: 3), "seoul.metalView.free 없음", file: file, line: line)
        let frame = area.frame, full = element(AXID.look).frame
        // Big enough for pinch's 50 pt inset and a drag, and inside the view.
        XCTAssertGreaterThan(frame.width, 200, "조작 가능한 화면 폭 부족: \(frame)", file: file, line: line)
        XCTAssertGreaterThan(frame.height, 200, "조작 가능한 화면 높이 부족: \(frame)", file: file, line: line)
        XCTAssertTrue(full.insetBy(dx: -1, dy: -1).contains(frame), "\(frame) ⊄ \(full)", file: file, line: line)
        return area
    }
}
