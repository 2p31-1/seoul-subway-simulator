import XCTest

/// 일시정지 메뉴와 도움말 (macOS Esc/P, pause buttons, F1).
final class PauseMenuAndHelpTests: SeoulUITestCase {
    func testPauseFreezesAndResume() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        openPause()
        let s = state
        RunLoop.current.run(until: Date().addingTimeInterval(1.5))
        XCTAssertEqual(state.double("speed")!, s.double("speed")!, accuracy: 0.05, "일시정지 중 주행")
        XCTAssertEqual(state["time"], s["time"], "일시정지 중 시계 진행")
        tap(AXID.Pause.resume)
        waitFor("재개") { !$0.flag("pause") && !$0.flag("paused") }
    }

    func testLookAroundKeepsTrainFrozen() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        openPause()
        tap(AXID.Pause.lookAround)
        let s = waitFor("멈춘 채 둘러보기 (macOS: 비행 시점)") {
            !$0.flag("pause") && $0.flag("paused") && $0["view"] == AXID.Camera.flight.rawValue
        }
        // Look-around uses the flight overlay: no power lever, but emergency.
        XCTAssertFalse(element(AXID.Drive.power).exists && element(AXID.Drive.power).isHittable,
                       "둘러보기 중 역행 레버 노출 금지")
        XCTAssertTrue(element(AXID.Drive.emergency).isHittable)
        hold(AXID.Flight.up, seconds: 0.5)
        RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        XCTAssertEqual(state.int("notch"), s.int("notch"), "둘러보기 중 단 변화 금지")
        XCTAssertEqual(state.double("speed")!, s.double("speed")!, accuracy: 0.05)
    }

    func testEveryPauseItem() {
        launch()
        openPause()
        tap(AXID.Pause.menu)
        waitFor("운행 선택") { $0.flag("menu") && !$0.flag("pause") }
        tap(AXID.Menu.close)
        waitFor("운행 선택 닫힘") { !$0.flag("menu") }

        openPause()
        let hud = state.flag("hud")
        tap(AXID.Pause.hud)
        waitFor("HUD 전환") { $0.flag("hud") != hud }

        openPause()
        tap(AXID.Pause.map)
        waitFor("노선도") { $0.flag("map") }
        tap(AXID.Map.close)
        waitFor("노선도 닫힘") { !$0.flag("map") }

        openPause()
        tap(AXID.Pause.help)
        waitFor("도움말") { $0.flag("help") }
        tap(AXID.Help.close)
        waitFor("도움말 닫힘") { !$0.flag("help") }

        openPause()
        let follow = state.flag("follow")
        tap(AXID.Pause.follow)
        waitFor("따라보기") { $0.flag("follow") != follow }

        openPause()
        tap(AXID.Pause.settings)
        waitFor("설정") { $0.flag("settings") }
        dismissSettings()
    }

    func testHelpFromDrivingListsTouchControls() {
        launch()
        tap(AXID.Drive.help)
        waitFor("도움말 열림") { $0.flag("help") }
        let help = element(AXID.Help.root)
        XCTAssertTrue(help.exists)
        // The touch help names controls, not only keyboard keys.
        for word in ["비상", "출입문", "시점", "비행"] {
            XCTAssertTrue(help.descendants(matching: .any)
                .containing(NSPredicate(format: "label CONTAINS %@", word)).firstMatch.exists
                || app.staticTexts.containing(NSPredicate(format: "label CONTAINS %@", word)).firstMatch.exists,
                "도움말에 '\(word)' 설명 없음")
        }
        tap(AXID.Help.close)
        waitFor("도움말 닫힘") { !$0.flag("help") }
    }
}
