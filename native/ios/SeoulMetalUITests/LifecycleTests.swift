import XCTest

/// 백그라운드 복귀 (macOS Focused(false)/Occluded: reset held keys, stop
/// propulsion sound; iOS adds scene phases and interruptions).
final class LifecycleTests: SeoulUITestCase {
    func background(for seconds: TimeInterval = 2) {
        XCUIDevice.shared.press(.home)
        XCTAssertTrue(app.wait(for: .runningBackground, timeout: 10)
                      || app.wait(for: .runningBackgroundSuspended, timeout: 5), "백그라운드 진입 실패")
        RunLoop.current.run(until: Date().addingTimeInterval(seconds))
        app.activate()
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 10), "전경 복귀 실패")
        XCTAssertTrue(probe.waitForExistence(timeout: 10))
    }

    func testMovingTrainPausesOnBackgroundAndStaysPaused() {
        launch(speed: 60)
        tap(AXID.Drive.neutral)
        let before = waitFor("주행") { ($0.double("speed") ?? 0) > 50 }
        background(for: 3)
        let s = waitFor("복귀 후 일시정지 메뉴") { $0.flag("pause") && $0.flag("paused") && $0["scene"] == "active" }
        XCTAssertEqual(s["route"], before["route"])
        XCTAssertEqual(s.double("speed")!, before.double("speed")!, accuracy: 3,
                       "백그라운드 동안 열차가 계속 달리면 안 됨")
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertTrue(state.flag("paused"), "복귀 직후 자동 재개 금지")
        tap(AXID.Pause.resume)
        waitFor("재개") { !$0.flag("paused") }
    }

    func testPowerDoesNotCreepAfterBackground() {
        launch()
        readyToDepart()
        setLever(AXID.Drive.power, to: 1)
        let notch = state.int("notch")!
        background()
        tap(AXID.Pause.resume)
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertLessThanOrEqual(state.int("notch")!, notch, "복귀 후 반복 입력이 이어지면 안 됨")
    }

    func testFlightAxesClearedByBackground() {
        launch(view: .flight)
        hold(AXID.Flight.up, seconds: 0.3)
        background()
        tap(AXID.Pause.resume)
        let p = state.vector("eye")
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(state.vector("eye"), p, "복귀 후 비행 축 고착")
    }

    func testMenuAndMapStateSurviveBackground() {
        launch(start: .menu)
        tap(AXID.Menu.routeNext)
        tap(AXID.Menu.stationDown)
        let chosen = state
        background()
        let s = waitFor("운행 선택 유지") { $0.flag("menu") }
        XCTAssertEqual(s["route"], chosen["route"])
        XCTAssertEqual(s.int("stop"), chosen.int("stop"))
        XCTAssertEqual(s["time"], chosen["time"])

        tap(AXID.Menu.map)
        waitFor("노선도") { $0.flag("map") }
        background()
        waitFor("노선도 유지") { $0.flag("map") }
    }

    func testRelaunchAfterTerminationStartsCleanly() {
        launch(speed: 30)
        app.terminate()
        launch(reset: false)
        let s = state
        XCTAssertNotNil(s["route"], "재실행 후 노선 상태 없음: \(s)")
        XCTAssertNotNil(s["view"], "재실행 후 시점 상태 없음: \(s)")
        XCTAssertEqual(s["scene"], "active")
        XCTAssertTrue(element(AXID.Drive.emergency).isHittable, "재실행 후 운전 조작 불가")
    }
}
