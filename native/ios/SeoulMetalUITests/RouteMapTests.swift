import XCTest

/// 노선도 (macOS G, Esc/Tab close, + - 0 R, arrows, V, Enter, mouse drag/pick).
final class RouteMapTests: SeoulUITestCase {
    func testMapFromMenuZoomLocateAndConfirm() throws {
        launch(start: .menu)
        tap(AXID.Menu.map)
        waitFor("노선도 열림") { $0.flag("map") }
        // G4 (TESTING.md): the engine exposes no map zoom yet. Use the probe value when it
        // arrives; until then require the rendered map itself to change.
        let numeric = reports("mapZoom")
        let zoom0 = state.double("mapZoom") ?? 0
        let image0 = pixels(AXID.Map.root)
        func zoomed(_ what: String, _ larger: Bool?) {
            if numeric {
                waitFor(what) { s in
                    let z = s.double("mapZoom") ?? zoom0
                    return larger == nil ? abs(z - zoom0) < 0.01 : (larger! ? z > zoom0 : z < zoom0)
                }
            } else {
                let deadline = Date().addingTimeInterval(4)
                var same = true
                while Date() < deadline {
                    same = pixels(AXID.Map.root) == image0
                    if (larger == nil) == same { break }
                    RunLoop.current.run(until: Date().addingTimeInterval(0.2))
                }
                XCTAssertEqual(same, larger == nil, "\(what): 노선도 화면 변화 \(same ? "없음" : "있음")")
            }
        }
        tap(AXID.Map.zoomIn)
        zoomed("확대", true)
        tap(AXID.Map.reset)
        zoomed("전체 보기", nil)
        tap(AXID.Map.zoomOut)
        tap(AXID.Map.zoomOut)
        zoomed("축소", false)
        tap(AXID.Map.reset)
        zoomed("전체 보기", nil)
        // Pinch is the touch equivalent of the wheel.
        element(AXID.Map.root).pinch(withScale: 2, velocity: 2)
        zoomed("핀치 확대", true)
        tap(AXID.Map.locate)

        let stop = state.int("stop")!
        tap(AXID.Map.stationNext)
        waitFor("다음 역") { $0.int("stop") != stop }
        tap(AXID.Map.stationPrev)
        waitFor("이전 역") { $0.int("stop") == stop }

        let route = state["route"]
        tap(AXID.Map.routeNext)
        waitFor("다른 노선") { $0["route"] != route }
        tap(AXID.Map.routePrev)
        waitFor("노선 복귀") { $0["route"] == route }

        let dir = state.int("dirIndex")
        tap(AXID.Map.direction)
        waitFor("방향 전환") { $0.int("dirIndex") != dir }

        let chosen = state
        tap(AXID.Map.confirm)
        let s = waitFor("노선도에서 운행 시작") { !$0.flag("map") && !$0.flag("menu") }
        XCTAssertEqual(s["route"], chosen["route"])
        XCTAssertEqual(s.int("stop"), chosen.int("stop"))
    }

    func testMapStationListSelectorAndMute() {
        launch(start: .menu)
        tap(AXID.Menu.map)
        let opened = waitFor("노선도") { $0.flag("map") }
        let stop = opened.int("stop")!
        // The list holds departure stops only; pick a neighbour that exists.
        let pick = [stop + 1, stop - 1, stop + 2].first { element(AXID.Map.station($0)).exists }
        XCTAssertNotNil(pick, "노선도 역 목록 없음 (seoul.map.station.<i>)")
        if let pick {
            tap(AXID.Map.station(pick))
            waitFor("목록에서 역 선택") { $0.int("stop") == pick }
        }
        let muted = state["muted"]
        tap(AXID.Map.mute)
        waitFor("노선도 음소거 (M)") { $0["muted"] != muted }
        tap(AXID.Map.selector)
        let s = waitFor("운행 선택으로 (Tab)") { !$0.flag("map") && $0.flag("menu") }
        if let pick { XCTAssertEqual(s.int("stop"), pick, "선택이 운행 선택으로 이어져야 함") }
    }

    /// One-finger drag pans the map; it is neither a zoom nor a station pick
    /// (macOS: map_mouse_uses_letterboxed_hud_and_drag_is_not_a_pick).
    func testMapDragPansWithoutPicking() {
        launch(start: .menu)
        tap(AXID.Menu.map)
        let s0 = waitFor("노선도") { $0.flag("map") }
        // Drag on the drawn map, not on the control panel over its lower
        // half (a drag there scrolls the station strip instead).
        let map = sceneArea()
        let before = pixels(AXID.Map.root)
        map.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.05, thenDragTo: map.coordinate(withNormalizedOffset: CGVector(dx: 0.3, dy: 0.35)))
        RunLoop.current.run(until: Date().addingTimeInterval(0.5))
        let s1 = state
        XCTAssertNotEqual(pixels(AXID.Map.root), before, "드래그로 지도가 움직이지 않음")
        XCTAssertEqual(s1.int("stop"), s0.int("stop"), "드래그가 역 선택으로 처리됨")
        XCTAssertEqual(s1["route"], s0["route"])
        if reports("mapZoom") {
            XCTAssertEqual(s1.double("mapZoom")!, s0.double("mapZoom")!, accuracy: 0.001, "드래그가 확대를 바꿈")
        }
        XCTAssertTrue(s1.flag("map"), "드래그로 노선도가 닫힘")
    }

    /// invertY is a look setting: the same map drag must give the same map
    /// with it on or off. This is a relative regression check only: it does
    /// not measure absolute direction or distance, so a drag that is wrong
    /// the same way in both runs still passes. The four raw captures are
    /// attached so a failure can be told apart from non-map dynamic changes.
    func testMapDragIgnoresInvertY() {
        launch(start: .menu)
        func dragFromReset() -> (start: Data, end: Data) {
            tap(AXID.Menu.map)
            waitFor("노선도") { $0.flag("map") }
            tap(AXID.Map.reset)
            RunLoop.current.run(until: Date().addingTimeInterval(0.4))
            let start = pixels(AXID.Map.root)
            // (0.5, 0.5) of the map root is the control panel's station
            // strip: drag where the map itself is drawn.
            let map = sceneArea()
            map.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
                .press(forDuration: 0.05, thenDragTo: map.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.3)),
                       withVelocity: .slow, thenHoldForDuration: 0.2)
            RunLoop.current.run(until: Date().addingTimeInterval(0.4))
            let end = pixels(AXID.Map.root)
            for (name, data) in [("start", start), ("end", end)] {
                let shot = XCTAttachment(data: data, uniformTypeIdentifier: "public.png")
                shot.name = "map-\(state.flag("invertY") ? "invertY" : "normal")-\(name)"
                shot.lifetime = .keepAlways
                add(shot)
            }
            tap(AXID.Map.close)
            waitFor("운행 선택") { !$0.flag("map") && $0.flag("menu") }
            return (start, end)
        }
        let normal = dragFromReset()
        XCTAssertGreaterThan(difference(normal.start, normal.end), 0.02, "드래그로 지도가 움직이지 않음")
        tap(AXID.Menu.settings)
        waitFor("설정") { $0.flag("settings") }
        flipSetting(AXID.Settings.invertY)
        waitFor("상하 반전") { $0.flag("invertY") }
        dismissSettings()
        let inverted = dragFromReset()
        XCTAssertLessThan(difference(normal.start, inverted.start), 0.01, "전체 보기 시작 화면이 다름: 비교 무효")
        XCTAssertLessThan(difference(normal.end, inverted.end), 0.02,
                          "상하 반전이 지도 드래그 방향·거리를 바꿈 (차이 \(difference(normal.end, inverted.end)))")
    }

    func testMapCloseReturnsToMenuWithoutStarting() {
        launch(start: .menu)
        tap(AXID.Menu.map)
        waitFor("노선도 열림") { $0.flag("map") }
        tap(AXID.Map.close)
        waitFor("운행 선택 복귀") { !$0.flag("map") && $0.flag("menu") }
    }

    func testMapFromDrivingFreezesAndReturnsToSameTrip() {
        launch(speed: 50)
        let before = state
        openPause()
        tap(AXID.Pause.map)
        let opened = waitFor("운행 중 노선도") { $0.flag("map") }
        RunLoop.current.run(until: Date().addingTimeInterval(1.5))
        XCTAssertEqual(state.double("speed")!, opened.double("speed")!, accuracy: 0.1, "노선도 동안 열차가 움직이면 안 됨")
        tap(AXID.Map.close)
        let s = waitFor("같은 운행 복귀") { !$0.flag("map") && !$0.flag("menu") }
        XCTAssertEqual(s["route"], before["route"])
    }
}
