import XCTest

/// 운행 선택 (macOS Tab/startup selector, keys ← → ↑ ↓ V H J K L Y Enter, digits).
final class ServiceSelectionTests: SeoulUITestCase {
    func testRouteDirectionStationAndStart() {
        launch(start: .menu)
        let first = state
        XCTAssertFalse(element(AXID.Menu.close).exists && element(AXID.Menu.close).isHittable,
                       "첫 실행 운행 선택은 닫을 수 없어야 함 (macOS startup)")

        tap(AXID.Menu.routeNext)
        let next = waitFor("다음 노선") { $0["route"] != first["route"] || $0.int("dirIndex") != first.int("dirIndex") }
        tap(AXID.Menu.routePrev)
        waitFor("이전 노선 복귀") { $0["route"] == first["route"] && $0.int("dirIndex") == first.int("dirIndex") }
        XCTAssertNotEqual(next["route"].map { $0 + String(next.int("dirIndex") ?? 0) },
                          first["route"].map { $0 + String(first.int("dirIndex") ?? 0) })

        tap(AXID.Menu.direction)
        let flipped = waitFor("방향 전환") { $0.int("dirIndex") != first.int("dirIndex") }
        XCTAssertEqual(flipped["route"], first["route"])
        XCTAssertEqual(flipped["stopName"], first["stopName"], "반대 방향도 같은 역을 유지해야 함")
        tap(AXID.Menu.direction)
        waitFor("방향 복귀") { $0.int("dirIndex") == first.int("dirIndex") }

        let stop = state.int("stop")!
        tap(AXID.Menu.stationDown)
        let down = waitFor("다음 정차역") { $0.int("stop") != stop }
        tap(AXID.Menu.stationUp)
        waitFor("이전 정차역") { $0.int("stop") == stop }

        // Direct pick of a listed station, as a mouse click does on macOS.
        let pick = down.int("stop")!
        tap(AXID.Menu.station(pick))
        waitFor("역 직접 선택") { $0.int("stop") == pick }

        tap(AXID.Menu.start)
        let s = waitFor("운행 시작") { !$0.flag("menu") }
        XCTAssertEqual(s.int("stop"), pick)
        XCTAssertEqual(s["route"], first["route"])
    }

    func testDepartureTimeButtonsAndFollowToggle() {
        launch(start: .menu)
        func minutes(_ s: AppState) -> Int {
            let p = s["time"]!.split(separator: ":").compactMap { Int($0) }
            return p[0] * 60 + p[1]
        }
        let t0 = minutes(state)
        tap(AXID.Menu.hourUp)
        waitFor("+1시간") { minutes($0) == (t0 + 60) % 1440 }
        tap(AXID.Menu.minuteUp)
        waitFor("+1분") { minutes($0) == (t0 + 61) % 1440 }
        tap(AXID.Menu.minuteDown)
        tap(AXID.Menu.hourDown)
        waitFor("원래 시각") { minutes($0) == t0 }
        // Holding repeats like a held H/J/K/L key.
        hold(AXID.Menu.minuteUp, seconds: 1.5)
        let held = minutes(state)
        XCTAssertGreaterThan((held - t0 + 1440) % 1440, 2, "길게 누르면 분이 반복 증가해야 함")

        let follow = state.flag("follow")
        tap(AXID.Menu.follow)
        waitFor("따라보기 전환") { $0.flag("follow") != follow }
        let muted = state["muted"]
        tap(AXID.Menu.mute)
        waitFor("운행 선택 음소거") { $0["muted"] != muted }
    }

    /// macOS types HHMM digits and Backspace; touch uses a number pad.
    func testDepartureTimeNumberPad() {
        launch(start: .menu)
        tap(AXID.Menu.time)
        for d in [0, 7, 3, 9] { tap(AXID.Menu.pad(d)) }
        tap(AXID.Menu.padBackspace)
        tap(AXID.Menu.pad(0))
        tap(AXID.Menu.padDone)
        waitFor("숫자 패드 07:30") { $0["time"] == "07:30" }
        // Digits outside HH:MM (e.g. 3 as the first hour digit) are refused.
        tap(AXID.Menu.time)
        tap(AXID.Menu.pad(3))
        tap(AXID.Menu.padDone)
        RunLoop.current.run(until: Date().addingTimeInterval(0.3))
        XCTAssertEqual(state["time"], "07:30", "잘못된 시각 입력이 반영됨")
        XCTAssertTrue(state.flag("menu"), "숫자 입력이 운행 시작으로 이어지면 안 됨")
    }

    /// 2960: the engine refuses 9 and 6 after "2". A refused or incomplete
    /// entry must leave no digits behind, or 운행 시작 stays locked.
    func testInvalidPadEntryLeavesStartAvailable() {
        launch(start: .menu)
        let time = state["time"]
        tap(AXID.Menu.time)
        for d in [2, 9, 6, 0] { tap(AXID.Menu.pad(d)) }
        tap(AXID.Menu.padDone)
        RunLoop.current.run(until: Date().addingTimeInterval(0.3))
        XCTAssertEqual(state["time"], time, "잘못된 시각 2960이 반영됨")
        XCTAssertTrue(state.flag("menu"))
        XCTAssertTrue(element(AXID.Menu.start).isEnabled, "잘못된 입력 뒤 운행 시작이 잠김")
        tap(AXID.Menu.start)
        waitFor("잘못된 입력 뒤 운행 시작") { !$0.flag("menu") }
    }

    func testMenuReopensFromDrivingAndPreservesChoice() {
        launch()
        let before = state
        openPause()
        tap(AXID.Pause.menu)
        waitFor("운행 선택 열림") { $0.flag("menu") }
        XCTAssertTrue(element(AXID.Menu.close).isHittable, "운행 중 연 선택 화면은 닫을 수 있어야 함")
        XCTAssertTrue(element(AXID.Menu.close).label.contains("운전 계속"), "닫기 라벨: \(element(AXID.Menu.close).label)")
        tap(AXID.Menu.close)
        let s = waitFor("운행 선택 닫힘") { !$0.flag("menu") }
        XCTAssertEqual(s["route"], before["route"])
        XCTAssertEqual(s.int("stop"), before.int("stop"))
    }
}
