import XCTest

/// 운전 (macOS W S Z A Q N , . ↑ ↓ [ \ ] F 1 B /, held-key repeat).
final class DrivingControlTests: SeoulUITestCase {
    func testSingleHandleLeverCoversPowerBrakeAndRepeatButton() {
        launch(route: "K3")
        readyToDepart()
        // One lever covers P…N…B8…EB; a touch jumps to the notch under it.
        setLever(AXID.Drive.power, to: 1)
        setLever(AXID.Drive.power, to: 3)
        RunLoop.current.run(until: Date().addingTimeInterval(0.6))
        XCTAssertEqual(state.int("notch"), 3, "손을 뗀 뒤 레버 단이 바뀜")
        setLever(AXID.Drive.power, to: -4)

        tap(AXID.Drive.neutral)
        waitFor("중립") { $0.int("notch") == 0 }
        // "제동 한 단" (S) repeats like a held key: 0.31 s, then every 0.135 s.
        tap(AXID.Drive.brake)
        waitFor("제동 1단") { $0.int("notch") == -1 }
        hold(AXID.Drive.brake, seconds: 1.0)
        let held = waitFor("길게 눌러 제동 증가") { ($0.int("notch") ?? 0) <= -3 }
        RunLoop.current.run(until: Date().addingTimeInterval(0.6))
        XCTAssertEqual(state.int("notch"), held.int("notch"), "손을 뗀 뒤에도 반복")
        // The lever follows the engine after a button changes the notch.
        XCTAssertTrue((reveal(AXID.Drive.power).value as? String ?? "").contains("제동"),
                      "레버 값이 버튼 조작을 따라가지 않음")

        tap(AXID.Drive.brakeStep)
        let braked = waitFor("제동 투입") { ($0.int("notch") ?? 0) < held.int("notch")! }.int("notch")!
        tap(AXID.Drive.release)
        waitFor("완해 한 단") { ($0.int("notch") ?? -9) > braked }
    }

    func testSingleHandleLeverBrakeEndIsEmergency() {
        launch(route: "K3")
        readyToDepart()
        leverPoint(AXID.Drive.power, 0).tap()
        waitFor("레버 끝 = 비상") { $0.int("notch") == -9 }
    }

    func testTwinHandleLevers() {
        launch(route: "Kd")
        readyToDepart()
        // Twin handle: `brakeLever` is the brake lever, `brake` the step button.
        let lever = reveal(AXID.Drive.brakeLever)
        XCTAssertNotEqual(lever.elementType, .button, "분리 핸들 제동 레버(brakeLever)")
        XCTAssertEqual(reveal(AXID.Drive.brake).elementType, .button, "제동 한 단 버튼(brake)")
        setLever(AXID.Drive.power, to: 2)
        tap(AXID.Drive.neutral)
        waitFor("중립") { $0.int("notch") == 0 }
        setLever(AXID.Drive.brakeLever, to: -3)
        tap(AXID.Drive.brake)
        waitFor("제동 한 단") { $0.int("notch") == -4 }
        leverPoint(AXID.Drive.brakeLever, 0).tap()
        waitFor("제동 레버 끝 = 비상") { $0.int("notch") == -9 }
        tap(AXID.Drive.neutral)
        tap(AXID.Drive.emergency)
        waitFor("투핸들 비상 버튼") { $0.int("notch") == -9 }
    }

    /// W/Z (lever) and F (ATO) during the departure tone are
    /// dropped, not queued for when the tone ends.
    func testInputsDuringDepartureToneAreNotQueued() throws {
        launch()
        if state["doors"] == "open" {
            tap(AXID.Drive.doors)
            waitFor("출입문 닫힘", timeout: 12) { $0["doors"] == "closed" }
        }
        guard state["ready"] == "0" else {
            throw XCTSkip("시작 시 이미 ready=1(부저 종료)이라 부저 중 입력을 재현할 수 없음")
        }
        leverPoint(AXID.Drive.power, 0.95).tap()
        tap(AXID.Drive.ato)
        XCTAssertEqual(state["ready"], "0", "입력이 부저 중에 들어가지 않음: 시험 무효")
        XCTAssertLessThanOrEqual(state.int("notch")!, 0, "부저 중 역행 허용")
        waitFor("부저 종료", timeout: 15) { $0.flag("ready") }
        RunLoop.current.run(until: Date().addingTimeInterval(1.5))
        let s = state
        XCTAssertLessThanOrEqual(s.int("notch")!, 0, "부저 중 역행이 예약되어 실행됨")
        XCTAssertFalse(s.flag("ato"), "부저 중 ATO가 예약되어 실행됨")
        XCTAssertLessThan(s.double("speed") ?? 0, 0.5, "부저 뒤 저절로 출발")
    }

    /// Traction refused during the departure tone stays refused
    /// for the rest of that touch, even if the same finger moves to another
    /// power notch after the tone ends (macOS: a rejected W/Z must be
    /// released and pressed again). One continuous gesture, so XCUITest can
    /// drive it: hold in power across the 0.8 s tone, then slide further.
    func testRefusedTractionStaysRefusedForTheSameFinger() throws {
        launch()
        tap(AXID.Drive.neutral)
        if state["doors"] != "open" {
            tap(AXID.Drive.doors)
            waitFor("출입문 열림", timeout: 12) { $0["doors"] == "open" }
        }
        tap(AXID.Drive.doors)
        waitFor("출입문 닫힘", timeout: 12) { $0["doors"] == "closed" }
        guard state["ready"] == "0" else {
            throw XCTSkip("문이 닫힌 직후 이미 ready=1이라 부저 중 거절을 재현할 수 없음")
        }
        leverPoint(AXID.Drive.power, 0.7)
            .press(forDuration: 2.5, thenDragTo: leverPoint(AXID.Drive.power, 0.95),
                   withVelocity: .slow, thenHoldForDuration: 0.8)
        XCTAssertTrue(state.flag("ready"), "제스처 동안 부저가 끝나지 않음: 시험 무효")
        RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        XCTAssertLessThanOrEqual(state.int("notch")!, 0, "부저 중 거절된 손가락이 다른 단으로 옮겨 역행이 들어감")
        XCTAssertLessThan(state.double("speed") ?? 0, 0.5)
    }

    /// Emergency must hold while the finger that was already on the
    /// lever keeps moving (the app now latches the lever session). Needs two
    /// simultaneous touches, which XCUITest cannot synthesize: device check
    /// F-SIM-5 in TESTING.md.
    func testEmergencyHoldsWhileOtherFingerStillMovesLever() throws {
        throw XCTSkip("동시 터치 필요(XCUITest 불가). TESTING.md 수동 F-SIM-5")
    }

    /// Same rule with a hardware key (1, /, B) pressed while a finger drags
    /// the lever. typeKey is synchronous and cannot run during a drag, and
    /// performWithKeyModifiers holds only modifier keys.
    func testKeyboardEmergencyHoldsWhileFingerStillMovesLever() throws {
        throw XCTSkip("터치 중 키 입력을 동시에 합성할 수 없음(XCUITest 불가). TESTING.md 수동 F-SIM-6")
    }

    /// ATO stays tappable when unavailable so it can always be switched off;
    /// it says why instead of doing nothing silently.
    func testUnavailableAtoExplainsAndDoesNotEngage() {
        launch()
        if state["doors"] != "open" {
            tap(AXID.Drive.doors)
            waitFor("출입문 열림", timeout: 12) { $0["doors"] == "open" }
        }
        let ato = reveal(AXID.Drive.ato)
        XCTAssertTrue(ato.isEnabled, "사용할 수 없을 때도 ATO 버튼은 활성(해제 경로 보장)")
        XCTAssertEqual(ato.value as? String, "지금은 사용할 수 없음")
        XCTAssertTrue(ato.label.contains("ATO"))
        ato.tap()
        RunLoop.current.run(until: Date().addingTimeInterval(0.8))
        XCTAssertFalse(state.flag("ato"), "문이 열린 채 ATO가 켜짐")
    }

    /// A held repeat stops when the finger slides off (cancel).
    /// Released by emergency, view change, modal and background are checked
    /// by testEmergencyOverridesLeverHeldInPower, LifecycleTests and the
    /// device checklist (simultaneous touches).
    func testBrakeRepeatStopsWhenFingerSlidesOff() {
        launch(route: "K3")
        readyToDepart()
        let brake = reveal(AXID.Drive.brake)
        // ~0.4 s on the button (≈ 1–2 repeats), then 1.5 s off it.
        brake.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.4,
                   thenDragTo: element(AXID.look).coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.2)),
                   withVelocity: .fast, thenHoldForDuration: 1.5)
        let n = state.int("notch")!
        XCTAssertLessThan(n, 0, "제동 한 단이 들어가지 않음")
        // Continuing for 1.5 s more would reach about −8.
        XCTAssertGreaterThanOrEqual(n, -4, "손가락이 버튼을 벗어난 뒤에도 반복 (\(n))")
    }

    func testTractionRejectedUntilDoorsCloseAndNotQueued() {
        launch()
        if state["doors"] != "open" {
            tap(AXID.Drive.doors)
            waitFor("출입문 열림", timeout: 10) { $0["doors"] == "open" }
        }
        tap(AXID.Drive.neutral)
        leverPoint(AXID.Drive.power, 0.95).tap()
        RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        XCTAssertLessThanOrEqual(state.int("notch")!, 0, "문 열림 중 역행 허용 금지")
        tap(AXID.Drive.doors)
        waitFor("출입문 닫힘", timeout: 10) { $0["doors"] == "closed" }
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertLessThanOrEqual(state.int("notch")!, 0, "거부된 입력이 지연 출발로 바뀌면 안 됨")
    }

    func testReverserButtons() {
        launch()
        tap(AXID.Drive.neutral)
        waitFor("중립") { $0.int("notch") == 0 }
        tap(AXID.Drive.reverserReverse)
        waitFor("후진") { $0.int("dir") == -1 }
        tap(AXID.Drive.reverserNeutral)
        waitFor("역전기 중립") { $0.int("dir") == 0 }
        tap(AXID.Drive.reverserForward)
        waitFor("전진") { $0.int("dir") == 1 }
    }

    func testOneStopATOEngagesAndReleases() {
        // K3 (the default) has no ATO (Drive::supports_ato); K2 does.
        launch(route: "K2")
        readyToDepart()
        XCTAssertEqual(reveal(AXID.Drive.ato).value as? String, "꺼짐", "출발 준비 후 ATO 사용 가능")
        tap(AXID.Drive.ato)
        waitFor("ATO 작동") { $0.flag("ato") }
        waitFor("ATO 출발", timeout: 10) { ($0.double("speed") ?? 0) > 1 }
        tap(AXID.Drive.ato)
        waitFor("ATO 해제") { !$0.flag("ato") }
    }

    func testEmergencyBrakeStopsMovingTrain() {
        launch(speed: 60)
        tap(AXID.Drive.neutral)
        waitFor("주행") { ($0.double("speed") ?? 0) > 50 }
        tap(AXID.Drive.emergency)
        waitFor("비상제동 단") { $0.int("notch") == -9 }
        waitFor("정지", timeout: 30) { ($0.double("speed") ?? 1) < 0.1 }
    }

    func testEmergencyOverridesLeverHeldInPower() {
        launch()
        readyToDepart()
        // XCUITest cannot keep a finger on the lever while tapping another
        // control; hold, release, then emergency must still win.
        leverPoint(AXID.Drive.power, 0.95).press(forDuration: 0.8)
        waitFor("역행") { ($0.int("notch") ?? 0) > 0 }
        tap(AXID.Drive.emergency)
        waitFor("비상") { $0.int("notch") == -9 }
        RunLoop.current.run(until: Date().addingTimeInterval(0.8))
        XCTAssertEqual(state.int("notch"), -9, "비상 뒤 역행이 이어지면 안 됨")
        XCTAssertTrue((reveal(AXID.Drive.power).value as? String ?? "").contains("비상"), "레버 표시가 비상을 따라가야 함")
    }

    /// P freezes in place without the menu; Esc (pause) opens the menu.
    func testFreezeButtonPausesWithoutMenu() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        tap(AXID.Drive.freeze)
        let s = waitFor("즉시 정지") { $0.flag("paused") && !$0.flag("pause") }
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(state.double("speed")!, s.double("speed")!, accuracy: 0.05, "정지 중 주행")
        XCTAssertTrue(reveal(AXID.Drive.freeze).isSelected, "정지 버튼이 켜짐 상태를 보여야 함")
        XCTAssertTrue(element(AXID.Drive.emergency).isHittable, "정지 중에도 비상 가능")
        tap(AXID.Drive.freeze)
        waitFor("재개") { !$0.flag("paused") }
    }

    /// macOS accepts 1·B·/ inside the pause menu; the pause panel carries the
    /// emergency button while the driving overlay is hidden.
    func testEmergencyFromPauseMenu() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        openPause()
        let buttons = app.descendants(matching: .any).matching(identifier: AXID.Drive.emergency)
        XCTAssertEqual(buttons.allElementsBoundByIndex.filter(\.isHittable).count, 1, "비상 버튼은 한 번에 하나만")
        tap(AXID.Drive.emergency)
        waitFor("일시정지 메뉴에서 비상") { $0.int("notch") == -9 }
    }

    func testHidingTouchControlsLeavesEmergencyAndRestore() {
        launch(speed: 40)
        // The engine always runs its touch HUD on iOS (--touch, touch on),
        // whatever the overlay or keyboard state. 0 is an engine wiring fault.
        waitFor("엔진 터치 HUD") { $0["engineTouch"] == "1" }
        tap(AXID.Drive.neutral)
        tap(AXID.Drive.controlsToggle)
        waitFor("조작부 숨김") { $0["touch"] == "0" }
        XCTAssertEqual(state["engineTouch"], "1", "조작부를 접어도 엔진 터치 HUD 유지")
        // Only the lever/door group folds; the top dock stays.
        for id in [AXID.Drive.pause, AXID.Drive.freeze, AXID.Drive.cameraCycle, AXID.Drive.more] {
            XCTAssertTrue(element(id).exists && element(id).isHittable, "조작부 숨김 중 상단 독 \(id) 유지")
        }
        XCTAssertFalse(element(AXID.Drive.doors).exists && element(AXID.Drive.doors).isHittable, "숨김 중 출입문 버튼 노출")
        XCTAssertTrue(element(AXID.Drive.power).waitForNonExistence(timeout: 3) || !element(AXID.Drive.power).isHittable,
                      "조작부 숨김 후 레버가 남아 있음")
        let e = element(AXID.Drive.emergency)
        XCTAssertTrue(e.exists && e.isHittable, "조작부 숨김 중 단독 비상 버튼 필요")
        assertTouchTarget(AXID.Drive.emergency, inside: safeFrame())
        e.tap()
        waitFor("숨김 중 비상") { $0.int("notch") == -9 }
        tap(AXID.Drive.controlsToggle)
        waitFor("조작부 표시") { $0["touch"] == "1" }
        XCTAssertEqual(state["engineTouch"], "1", "조작부 복원 후 엔진 터치 HUD 유지")
        XCTAssertTrue(element(AXID.Drive.power).waitForExistence(timeout: 3), "조작부 복원 실패")
    }

    func testEmergencyReachableFromEveryCamera() {
        launch(speed: 40)
        for camera in AXID.Camera.allCases {
            // Flying views hide the driving cluster (only 비상 stays), so
            // the previous EB is cleared from the cab before switching.
            if camera.flies {
                select(.cab)
                tap(AXID.Drive.neutral)
                waitFor("\(camera.rawValue) 전 중립") { $0.int("notch") == 0 }
                select(camera)
                XCTAssertEqual(state.int("notch"), 0, "시점 전환이 단을 바꾸면 안 됨")
            } else {
                select(camera)
                tap(AXID.Drive.neutral)
                waitFor("\(camera.rawValue) 중립") { $0.int("notch") == 0 }
            }
            let e = element(AXID.Drive.emergency)
            XCTAssertTrue(e.exists && e.isHittable, "\(camera.rawValue) 시점에서 비상제동이 바로 보여야 함 (서랍 금지)")
            e.tap()
            let s = waitFor("\(camera.rawValue) 비상") { $0.int("notch") == -9 }
            XCTAssertEqual(s["view"], camera.rawValue, "비상제동이 시점을 바꾸면 안 됨")
        }
    }

    func testEmergencyWhilePausedLookAround() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        openPause()
        tap(AXID.Pause.lookAround)
        waitFor("둘러보기") { !$0.flag("pause") && $0.flag("paused") && $0.flag("flight") }
        tap(AXID.Drive.emergency)
        waitFor("둘러보기 중 비상 허용 (macOS: 1 B / 허용)") { $0.int("notch") == -9 }
    }

    func testLightsSoundAndHudToggles() {
        launch()
        let pairs: [(String, String)] = [
            (AXID.Drive.headlight, "lights"), (AXID.Drive.foglight, "fog"),
            (AXID.Drive.lighting, "night"), (AXID.Drive.mute, "muted"),
            (AXID.Drive.traction, "traction"), (AXID.Drive.fps, "fps"),
        ]
        for (id, key) in pairs {
            let before = state[key]
            tap(id)
            waitFor("\(key) 전환") { $0[key] != before }
            tap(id)
            waitFor("\(key) 복귀") { $0[key] == before }
        }
        tap(AXID.Drive.hudToggle)
        waitFor("HUD 숨김") { !$0.flag("hud") }
        // Hiding the HUD must never strand a touch user.
        let pause = element(AXID.Drive.pause)
        XCTAssertTrue(pause.exists && pause.isHittable, "HUD 숨김 중에도 일시정지 진입 수단 필요")
        XCTAssertTrue(element(AXID.Drive.emergency).isHittable, "HUD 숨김 중에도 비상제동 필요")
        openPause()
        tap(AXID.Pause.hud)
        waitFor("HUD 표시") { $0.flag("hud") }
    }
}
