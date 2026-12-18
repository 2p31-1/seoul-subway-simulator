import XCTest

/// 출입문 (macOS D / Space toggle, X auto/manual mode, interlocks).
final class DoorTests: SeoulUITestCase {
    func testToggleDoorsAtStation() {
        launch()
        let first = state["doors"]!
        XCTAssertNotEqual(first, "moving")
        let target = first == "open" ? "closed" : "open"
        tap(AXID.Drive.doors)
        waitFor("출입문 \(target)", timeout: 12) { $0["doors"] == target }
        tap(AXID.Drive.doors)
        waitFor("출입문 \(first)", timeout: 12) { $0["doors"] == first }
    }

    func testDoorModeToggle() {
        launch()
        let mode = state["doorMode"]
        tap(AXID.Drive.doorMode)
        waitFor("자동/수동 전환") { $0["doorMode"] != mode }
        tap(AXID.Drive.doorMode)
        waitFor("모드 복귀") { $0["doorMode"] == mode }
    }

    func testDoorsInterlockedWhileMoving() {
        launch(speed: 30)
        tap(AXID.Drive.neutral)
        waitFor("주행") { ($0.double("speed") ?? 0) > 20 }
        tap(AXID.Drive.doors)
        RunLoop.current.run(until: Date().addingTimeInterval(1))
        XCTAssertEqual(state["doors"], "closed", "주행 중 출입문이 열리면 안 됨")
    }

    func testHalfOpenDoorFreezesDuringPauseAndResumes() throws {
        launch()
        // The engine stops reporting doors_moving while paused (DoorMotion
        // .moving), so `doors` reads "open" in the pause menu whatever the
        // leaves do. Only the leaf position, door_phase as the probe's
        // doorPhase (0 closed … 1 open), shows a half-open door.
        guard state["doorPhase"] != nil else {
            XCTFail("탐침에 doorPhase(엔진 door_phase, 0 닫힘…1 열림)가 없어 반개 정지를 판정할 수 없음: UI 담당에 추가 요청")
            return
        }
        let doors = element(AXID.Drive.doors)
        let pause = element(AXID.Drive.pause)
        var frozen: Double?
        // A leaf takes 0.8 s; one XCUITest tap takes about 0.4 s. Retry the
        // setup when the pause landed after the leaf finished; the checks
        // below run only on a pause that caught it mid-way.
        for attempt in 1...3 where frozen == nil {
            if state["doors"] != "closed" || (state.double("doorPhase") ?? 0) > 0 {
                if state.flag("pause") { tap(AXID.Pause.resume) }
                waitFor("동작 끝(\(attempt))", timeout: 12) { $0["doors"] != "moving" && !$0.flag("pause") }
                if state["doors"] == "open" { tap(AXID.Drive.doors) }
                waitFor("닫힘(\(attempt))", timeout: 12) { $0["doors"] == "closed" && $0.double("doorPhase") == 0 }
            }
            XCTAssertTrue(doors.isHittable && pause.isHittable, "출입문·일시정지 버튼이 바로 눌려야 함")
            doors.tap()
            pause.tap()
            let s = waitFor("일시정지 메뉴") { $0.flag("pause") && $0.flag("paused") }
            let phase = s.double("doorPhase") ?? -1
            XCTContext.runActivity(named: "시도 \(attempt): 일시정지 시 doorPhase=\(phase)") { _ in }
            if phase > 0 && phase < 1 { frozen = phase }
        }
        guard let frozen else {
            XCTFail("3회 모두 출입문 동작이 끝난 뒤 일시정지가 걸려 반개 정지를 시험하지 못함")
            return
        }
        RunLoop.current.run(until: Date().addingTimeInterval(2))
        let held = state.double("doorPhase") ?? -1
        XCTAssertEqual(held, frozen, accuracy: 0.001, "일시정지 동안 출입문 날개가 움직임")
        tap(AXID.Pause.resume)
        waitFor("재개 후 끝까지 열림", timeout: 12) { $0["doors"] == "open" && $0.double("doorPhase") == 1 }
    }
}
