import XCTest

/// Small iPhone and iPad safe areas: every primary control is inside the safe
/// area, at least 44 pt, and never stacked on another control.
final class SafeAreaLayoutTests: SeoulUITestCase {
    /// Controls visible at every size without opening "보조" or "더보기".
    let primary = [
        AXID.Drive.pause, AXID.Drive.freeze, AXID.Drive.cameraCycle, AXID.Drive.more,
        AXID.Drive.controlsToggle, AXID.Drive.power, AXID.Drive.brake, AXID.Drive.neutral,
        AXID.Drive.emergency, AXID.Drive.doors, AXID.Drive.ato,
    ]
    /// Phone landscape: behind "보조" (assist). Elsewhere: always visible.
    let assisted = [
        AXID.Drive.reverserForward, AXID.Drive.reverserNeutral, AXID.Drive.reverserReverse,
        AXID.Drive.doorMode, AXID.Drive.release, AXID.Drive.brakeStep,
    ]
    /// Drawer contents, plus the cab-only eye controls (launch view is cab;
    /// in the drawer at compact height).
    let secondary = [
        AXID.Drive.headlight, AXID.Drive.foglight, AXID.Drive.lighting, AXID.Drive.mute,
        AXID.Drive.traction, AXID.Drive.hudToggle, AXID.Drive.fps, AXID.Drive.follow,
        AXID.Drive.map, AXID.Drive.menu, AXID.Drive.help, AXID.Drive.settings,
        AXID.Drive.cameraReset, AXID.Drive.eyeUp, AXID.Drive.eyeDown, AXID.Drive.eyeHeight,
    ] + AXID.Camera.allCases.map(\.id)

    var orientations: [UIDeviceOrientation] {
        // iPhone supports portrait driving too (levers along the bottom).
        isPad ? [.landscapeLeft, .landscapeRight, .portrait, .portraitUpsideDown]
              : [.landscapeLeft, .landscapeRight, .portrait]
    }

    func rotate(_ o: UIDeviceOrientation) {
        syncOrientation(o)
    }

    func testDrivingPrimaryControlsInsideSafeAreaInEveryOrientation() {
        launch()
        for o in orientations {
            rotate(o)
            let safe = safeFrame()
            for id in primary {
                let e = element(id)
                XCTAssertTrue(e.exists && e.isHittable, "\(o.rawValue): 주 조작 \(id)는 서랍 없이 보여야 함")
                assertTouchTarget(id, inside: safe)
            }
            assertNoOverlap(primary)
        }
    }

    func testSecondaryControlsReachableInsideSafeArea() {
        launch()
        for o in orientations {
            rotate(o)
            let safe = safeFrame()
            for id in assisted + secondary {
                assertTouchTarget(id, inside: safe)
                closeDrawer()
            }
        }
    }

    /// Emergency sits in the lower thumb zone of every ride and
    /// look-around view, apart from other controls, and stays with the HUD
    /// off or the overlay folded. Side is left to the layout (P1).
    func testEmergencyInBottomThumbZoneEverywhere() {
        launch(speed: 30)
        tap(AXID.Drive.neutral)
        func check(_ when: String) {
            let safe = safeFrame()
            let visible = app.descendants(matching: .any).matching(identifier: AXID.Drive.emergency)
                .allElementsBoundByIndex.filter(\.isHittable)
            XCTAssertEqual(visible.count, 1, "\(when): 비상 버튼은 정확히 하나")
            guard let e = visible.first else { return }
            let f = e.frame
            XCTAssertTrue(safe.insetBy(dx: -0.5, dy: -0.5).contains(f), "\(when): 비상 \(f) 안전영역 밖")
            XCTAssertGreaterThan(f.midY, safe.midY, "\(when): 비상이 하단 엄지권 밖 \(f)")
            XCTAssertGreaterThanOrEqual(min(f.width, f.height), 44, "\(when): 비상 크기")
            // Spaced from neighbours so a slip does not hit it.
            for id in primary + assisted where id != AXID.Drive.emergency {
                let other = element(id)
                guard other.exists && other.isHittable else { continue }
                let o = other.frame
                let dx = max(0, max(o.minX - f.maxX, f.minX - o.maxX))
                let dy = max(0, max(o.minY - f.maxY, f.minY - o.maxY))
                XCTAssertGreaterThanOrEqual(max(dx, dy), 8, "\(when): 비상과 \(id) 간격 부족")
            }
        }
        for o in orientations {
            rotate(o)
            for camera in AXID.Camera.allCases {
                select(camera)
                check("\(o.rawValue)/\(camera.rawValue)")
            }
        }
        select(.cab)
        tap(AXID.Drive.hudToggle)
        waitFor("HUD 꺼짐") { !$0.flag("hud") }
        closeDrawer()
        check("HUD 꺼짐")
        tap(AXID.Drive.controlsToggle)
        waitFor("조작부 숨김") { $0["touch"] == "0" }
        check("조작부 숨김")
        tap(AXID.Drive.controlsToggle)
        openPause()
        tap(AXID.Pause.lookAround)
        waitFor("둘러보기") { $0.flag("paused") && !$0.flag("pause") }
        check("멈춘 채 둘러보기")
    }

    func testMenuAndPauseItemsInsideSafeArea() {
        launch(start: .menu)
        for o in orientations {
            rotate(o)
            let safe = safeFrame()
            for id in [AXID.Menu.routePrev, AXID.Menu.routeNext, AXID.Menu.direction,
                       AXID.Menu.stationUp, AXID.Menu.stationDown, AXID.Menu.hourDown,
                       AXID.Menu.hourUp, AXID.Menu.minuteDown, AXID.Menu.minuteUp,
                       AXID.Menu.follow, AXID.Menu.map, AXID.Menu.start] {
                assertTouchTarget(id, inside: safe)
            }
        }
        tap(AXID.Menu.start)
        waitFor("운행 시작") { !$0.flag("menu") }
        openPause()
        let safe = safeFrame()
        var ids = [AXID.Pause.resume, AXID.Pause.lookAround, AXID.Pause.menu, AXID.Pause.hud,
                   AXID.Pause.map, AXID.Pause.help, AXID.Pause.follow, AXID.Pause.settings]
        ids += AXID.Camera.allCases.map(\.pauseID)
        for id in ids {
            assertTouchTarget(id, inside: safe)
        }
        assertNoOverlap(ids)
    }

    func testLargestDynamicTypeKeepsControlsReachable() {
        launch(extra: ["-UIPreferredContentSizeCategoryName",
                       "UICTContentSizeCategoryAccessibilityXXXL"])
        let safe = safeFrame()
        for id in primary {
            assertTouchTarget(id, inside: safe)
        }
        assertNoOverlap(primary)
    }

    /// The app tells the engine which edge bands the touch controls occupy
    /// (seoul_metal_set_overlay_insets); the engine merges them with the safe
    /// area, max per edge, and lays the HUD out inside. Every visible primary
    /// control must therefore lie outside that HUD rectangle.
    func testEngineHudAreaAvoidsTouchControls() throws {
        launch()
        guard reports("overlayInsets") else {
            XCTFail("탐침 overlayInsets(top,left,bottom,right) 없음"); return
        }
        func check(_ when: String) {
            let window = app.windows.firstMatch.frame
            let o = state.vector("overlayInsets"), safe = state.vector("safeArea")
            XCTAssertEqual(o.count, 4, "overlayInsets 형식")
            XCTAssertEqual(safe.count, 4, "safeArea 형식")
            guard o.count == 4, safe.count == 4 else { return }
            let e = (0..<4).map { max(o[$0], safe[$0]) }
            let hud = CGRect(x: window.minX + e[1], y: window.minY + e[0],
                             width: window.width - e[1] - e[3], height: window.height - e[0] - e[2])
            XCTAssertGreaterThan(hud.width, 0, "\(when): HUD 영역 폭 없음")
            XCTAssertGreaterThan(hud.height, 0, "\(when): HUD 영역 높이 없음")
            let ids = primary + [AXID.Drive.emergency]
            for id in ids where element(id).exists && element(id).isHittable {
                let overlap = hud.intersection(element(id).frame)
                XCTAssertTrue(overlap.isNull || overlap.width < 1 || overlap.height < 1,
                              "\(when): \(id) \(element(id).frame)가 엔진 HUD 영역 \(hud)과 겹침")
            }
        }
        // Insets update on the frame after layout changes.
        func settle() {
            var last = state["overlayInsets"]
            for _ in 0..<10 {
                RunLoop.current.run(until: Date().addingTimeInterval(0.2))
                let now = state["overlayInsets"]
                if now == last { return }
                last = now
            }
        }
        for o in orientations {
            rotate(o)
            settle()
            check("방향 \(o.rawValue)")
        }
        // Folding the lever group frees its band; the standalone emergency
        // button and the top dock must still sit outside the HUD.
        let before = state["overlayInsets"]
        tap(AXID.Drive.controlsToggle)
        waitFor("조작부 숨김") { $0["touch"] == "0" }
        waitFor("띠 갱신") { $0["overlayInsets"] != before }
        settle()
        check("조작부 숨김")
        // Unfolding "보조" (phone landscape) widens a side band.
        let assist = element(AXID.Drive.assist)
        if assist.exists && assist.isHittable {
            let narrow = state["overlayInsets"]
            assist.tap()
            waitFor("보조 띠 갱신") { $0["overlayInsets"] != narrow }
            settle()
            check("보조 펼침")
            closeDrawer()
        }
        // The cab eye row sits in the top band (drawer at compact height).
        select(.cab)
        tap(AXID.Drive.controlsToggle)
        waitFor("조작부 표시") { $0["touch"] == "1" }
        settle()
        check("운전실 시점")
    }

    func testRotationKeepsDrivingState() {
        launch(speed: 40)
        tap(AXID.Drive.neutral)
        let before = waitFor("중립 주행") { $0.int("notch") == 0 && ($0.double("speed") ?? 0) > 30 }
        for o in orientations {
            rotate(o)
        }
        let after = state
        XCTAssertEqual(after["route"], before["route"])
        XCTAssertEqual(after.int("notch"), 0)
        XCTAssertEqual(after["view"], before["view"])
        XCTAssertFalse(after.flag("pause"), "회전만으로 일시정지되면 안 됨")
    }
}
