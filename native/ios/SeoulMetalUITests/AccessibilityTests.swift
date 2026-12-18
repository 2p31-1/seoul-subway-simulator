import XCTest

/// 접근성: system audit per screen, labels and traits, VoiceOver order and
/// adjustable handle, Dynamic Type (in SafeAreaLayoutTests).
final class AccessibilityTests: SeoulUITestCase {
    let drivingControls = [
        AXID.Drive.power, AXID.Drive.brake, AXID.Drive.neutral, AXID.Drive.emergency,
        AXID.Drive.doors, AXID.Drive.pause, AXID.Drive.freeze, AXID.Drive.cameraCycle,
    ]

    /// The Metal layer itself is decorative for VoiceOver: it has a label but
    /// its pixels can fail contrast checks that do not apply to scenery.
    func audit(_ screen: String) throws {
        try app.performAccessibilityAudit(for: .all) { issue in
            let id = issue.element?.identifier ?? ""
            let scenery = id == AXID.metalView || id == AXID.look
            if scenery && issue.auditType == .contrast { return true }
            // Probe text is test-only and hidden from VoiceOver.
            if id == AXID.debugState { return true }
            let e = issue.element
            var detail = "\(screen): \(issue.compactDescription) — id=\(e?.identifier ?? "") label=\(e?.label ?? "") type=\(e?.elementType.rawValue ?? 0) frame=\(e?.frame ?? .zero)"
            detail += "\n상세: \(issue.detailedDescription)"
            // Build 5: some issues (Text clipped, Dynamic Type) came without an
            // element, so id/label/frame were empty. Keep the whole screen and
            // tree with the issue so the element can be found by hand.
            if e == nil || e?.exists != true {
                detail += "\n(감사가 요소를 지정하지 않음: 같은 이름의 -screen/-tree 첨부 참조)"
            }
            let note = XCTAttachment(string: detail)
            note.name = "audit-\(screen)"
            note.lifetime = .keepAlways
            self.add(note)
            if e == nil || e?.exists != true {
                self.attachDiagnostics("audit-\(screen)")
            }
            XCTContext.runActivity(named: detail) { _ in }
            return false
        }
    }

    func testAuditDriving() throws {
        launch()
        try audit("운전")
    }

    func testAuditMenuMapPauseHelpSettings() throws {
        launch(start: .menu)
        try audit("운행 선택")
        tap(AXID.Menu.map)
        waitFor("노선도") { $0.flag("map") }
        try audit("노선도")
        tap(AXID.Map.close)
        waitFor("노선도 닫힘") { !$0.flag("map") }
        tap(AXID.Menu.start)
        waitFor("운행") { !$0.flag("menu") }
        openPause()
        try audit("일시정지")
        tap(AXID.Pause.help)
        waitFor("도움말") { $0.flag("help") }
        try audit("도움말")
        tap(AXID.Help.close)
        waitFor("도움말 닫힘") { !$0.flag("help") }
        // Help was opened from the pause menu, so closing it returns there
        // (driving dock hidden); open settings through the pause menu item.
        openPause()
        tap(AXID.Pause.settings)
        waitFor("설정") { $0.flag("settings") }
        try audit("설정")
    }

    func testAuditFlight() throws {
        launch(view: .flight)
        try audit("비행")
    }

    func testControlsHaveKoreanLabelsAndButtonTraits() {
        launch()
        let expected: [String: String] = [
            AXID.Drive.emergency: "비상제동", AXID.Drive.doors: "출입문",
            AXID.Drive.pause: "메뉴", AXID.Drive.freeze: "일시정지", AXID.Drive.neutral: "중립",
        ]
        for id in drivingControls {
            let e = reveal(id)
            XCTAssertFalse(e.label.isEmpty, "\(id) 라벨 없음")
            XCTAssertFalse(e.label.hasPrefix("seoul."), "\(id) 라벨에 식별자 노출")
            XCTAssertTrue([XCUIElement.ElementType.button, .slider, .other].contains(e.elementType),
                          "\(id) 형식 \(e.elementType.rawValue)")
            if let word = expected[id] {
                XCTAssertTrue(e.label.contains(word), "\(id) 라벨 '\(e.label)'에 '\(word)' 없음")
            }
        }
        // State lives in the value so VoiceOver reads it after the label.
        let doorValue = reveal(AXID.Drive.doors).value as? String ?? ""
        XCTAssertTrue(["열림", "닫힘", "열리는 중", "닫히는 중"].contains(doorValue), "출입문 상태 값: '\(doorValue)'")
        let doors = state["doors"]
        XCTAssertEqual(doorValue == "열림", doors == "open", "출입문 값과 탐침(\(doors ?? ""))이 다름")
        XCTAssertFalse((reveal(AXID.Drive.power).value as? String ?? "").isEmpty, "현재 단 값 없음")
    }

    /// Disabled controls stay readable (no alpha fade) and announce
    /// notEnabled; the startup selector's "운전 계속" is unavailable or absent.
    func testPrimaryAndDangerControlsExposeState() {
        launch(start: .menu)
        let start = reveal(AXID.Menu.start)
        XCTAssertTrue(start.isEnabled, "운전 시작은 활성이어야 함")
        let close = element(AXID.Menu.close)
        XCTAssertFalse(close.exists && close.isHittable && close.isEnabled, "첫 실행에서 운전 계속이 활성")
        tap(AXID.Menu.start)
        waitFor("운행") { !$0.flag("menu") }
        let emergency = reveal(AXID.Drive.emergency)
        XCTAssertTrue(emergency.isEnabled)
        XCTAssertEqual(emergency.label, Self.emergencyLabel)
    }

    /// A real user launch, as from TestFlight: no -UITestMode, no reset, no
    /// test hooks. The app must reach its normal entry screen (startup
    /// selector, or a resumed run on any screen) with a control a user can
    /// actually touch, and stay in the foreground; the probe must be absent.
    /// The Metal view alone does not count: it exists before the first
    /// overlay is laid out, so a crash right after it would pass unseen.
    /// The user's saved run and settings are left exactly as found: nothing
    /// is tapped, nothing starts.
    func testDebugProbeHiddenOutsideTestMode() {
        let app = XCUIApplication()
        app.launchArguments = []
        app.launch()
        self.app = app
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 20), "앱이 전경으로 실행되지 않음")
        // Each screen the engine can open on, and the control that proves
        // that screen is really up (GameViewController.applyOverlay shows
        // exactly one of these layers).
        let screens: [(name: String, root: String, control: String)] = [
            ("운행 선택", AXID.Menu.root, AXID.Menu.start),
            ("일시정지", AXID.Pause.root, AXID.Pause.resume),
            ("운전", AXID.Drive.pause, AXID.Drive.pause),
            ("노선도", AXID.Map.root, AXID.Map.close),
            ("도움말", AXID.Help.root, AXID.Help.close),
        ]
        var entry: (name: String, root: String, control: String)?
        let deadline = Date().addingTimeInterval(20)
        while Date() < deadline, entry == nil {
            guard app.state == .runningForeground else { break }
            entry = screens.first { element($0.root).exists && element($0.control).isHittable }
            if entry == nil { RunLoop.current.run(until: Date().addingTimeInterval(0.3)) }
        }
        guard let entry else {
            attachDiagnostics("normal-launch-no-entry")
            XCTFail(app.state == .runningForeground
                    ? "일반 실행 20초 안에 조작 가능한 진입 화면(운행 선택·일시정지·운전 등)이 나오지 않음"
                    : "일반 실행 중 첫 화면 전에 앱이 종료됨 (상태 \(app.state.rawValue))")
            return
        }
        XCTContext.runActivity(named: "일반 진입 화면: \(entry.name)") { _ in }
        XCTAssertTrue(reveal(entry.control).isEnabled, "\(entry.name): \(entry.control) 비활성")
        if entry.root == AXID.Menu.root {
            // The startup selector builds one button per departure station
            // (StationStrip); none means the strip never got its route.
            let stations = app.buttons.matching(NSPredicate(format: "identifier MATCHES %@",
                                                            #"seoul\.menu\.station\.[0-9]+"#))
            XCTAssertTrue(stations.firstMatch.waitForExistence(timeout: 5), "운행 선택에 출발역 버튼이 생성되지 않음")
            XCTAssertTrue(stations.allElementsBoundByIndex.contains(where: \.isHittable), "출발역 버튼 중 터치 가능한 것이 없음")
        } else if entry.root == AXID.Drive.pause {
            XCTAssertTrue(element(AXID.Drive.emergency).exists, "운전 화면에 비상제동이 없음")
        }
        // Crashes reported from TestFlight came moments after launch; the
        // process must still be up once layout and the first frames settle.
        RunLoop.current.run(until: Date().addingTimeInterval(3))
        XCTAssertEqual(app.state, .runningForeground, "진입 화면 표시 후 앱이 종료됨 (상태 \(app.state.rawValue))")
        XCTAssertTrue(element(entry.control).exists, "\(entry.name) 조작 요소가 사라짐")
        XCTAssertFalse(element(AXID.debugState).exists, "탐침은 -UITestMode 1에서만")
    }

    /// What VoiceOver actually spoke, in the order a user meets it.
    struct VoiceOverPath {
        /// The first speech after VoiceOver starts. Build 5 showed this can
        /// be a system announcement (e.g. "포트가 오른쪽에 있음"), so it is not
        /// taken as the initial focus.
        var startup = ""
        /// order[0] is the element VoiceOver had focused before the first
        /// swipe, measured as moveForward then moveBackward; order[n] is n
        /// swipes from it. Empty strings never appear: only real utterances.
        var order: [String] = []
        /// Every call and its utterance, for the attachment.
        var log: [String] = []
        var reachedEnd = false
    }

    /// Moves VoiceOver forward from the screen's start until the emergency
    /// button is spoken. VoiceOver is switched on only if it was off, and
    /// only that session is switched off again (see SeoulUITestCase.setUp).
    @available(iOS 27.0, *)
    func voiceOverPathToEmergency() throws -> VoiceOverPath {
        let vo = XCUIDevice.shared.voiceOverService
        guard !vo.isEnabled else {
            XCTFail("VoiceOver가 이미 켜져 있음: 사용자 상태를 바꾸지 않기 위해 중단"); return VoiceOverPath()
        }
        // Teardown blocks run even when continueAfterFailure = false stops
        // the test; Swift `defer` does not.
        addTeardownBlock { @MainActor in
            guard SeoulUITestCase.voiceOverEnabledByTests else { return }
            do {
                try vo.disable()
                SeoulUITestCase.voiceOverEnabledByTests = false
            } catch {
                XCTFail("teardown: 시험이 켠 VoiceOver 끄기 실패 \(error)")
            }
        }
        do { try vo.enable() } catch {
            throw XCTSkip("이 시뮬레이터/기기에서 VoiceOver 자동화 시작 실패: \(error)")
        }
        SeoulUITestCase.voiceOverEnabledByTests = true
        var path = VoiceOverPath()
        func call(_ name: String, _ action: () throws -> XCUIVoiceOverService.Output) -> String? {
            do {
                let said = try action().utterance
                path.log.append("\(name): \(said)")
                return said
            } catch {
                path.log.append("\(name): (낭독 없음: \(error.localizedDescription))")
                return nil
            }
        }
        for _ in 0..<15 where path.startup.isEmpty {
            if let s = call("currentSpeech", { try vo.currentSpeech() }) { path.startup = s }
            else { RunLoop.current.run(until: Date().addingTimeInterval(0.2)) }
        }
        // The initial focus is measured, not assumed: step forward once, then
        // back. In a linear order the element before the first forward
        // target is the one that was focused before any swipe.
        if let first = call("moveForward", { try vo.moveForward() }) {
            let back = call("moveBackward", { try vo.moveBackward() })
            if let back, back != first {
                path.order = [back, first]
                // Return to `first` so later swipes continue the same order.
                _ = call("moveForward", { try vo.moveForward() })
            } else {
                // Nothing before it: `first` itself is where a user starts.
                path.order = [first]
            }
            for _ in 0..<40 where !path.order.contains(where: { $0.contains(Self.emergencyLabel) }) {
                guard let next = call("moveForward", { try vo.moveForward() }) else { break }
                // The last element repeats when VoiceOver cannot move further.
                if next == path.order.last { path.reachedEnd = true; break }
                path.order.append(next)
            }
        }
        // Switch off before any assertion can stop the test.
        do {
            try vo.disable()
            SeoulUITestCase.voiceOverEnabledByTests = false
        } catch { XCTFail("시험이 켠 VoiceOver 끄기 실패: \(error)") }
        XCTAssertFalse(vo.isEnabled, "시험이 켠 VoiceOver가 꺼지지 않음")
        // VoiceOver reports speech, not the element. Match each utterance to
        // the identifiers whose label it starts with, for diagnosis only.
        let labelled = accessibilityOrder().filter { !$0.identifier.isEmpty && !$0.label.isEmpty }
        func ids(_ said: String) -> String {
            let hit = labelled.filter { said.hasPrefix($0.label) || said.hasPrefix("선택됨 " + $0.label) }
            return hit.isEmpty ? "?" : hit.map(\.identifier).joined(separator: "|")
        }
        let text = ["시작 낭독: \(path.startup.isEmpty ? "(없음)" : path.startup)", "",
                    "순서(0 = 첫 스와이프 전 초점, [ ] = 라벨이 일치하는 식별자, 진단용):"]
            + path.order.enumerated().map { "\($0.offset). \($0.element) [\(ids($0.element))]" }
            + (path.reachedEnd ? ["(끝: 같은 낭독 반복)"] : [])
            + ["", "호출 기록:"] + path.log
        let steps = XCTAttachment(string: text.joined(separator: "\n"))
        steps.name = "voiceover-path"
        steps.lifetime = .keepAlways
        add(steps)
        return path
    }

    /// The emergency button's real accessibility label (DriverControlsView,
    /// FlyControlsView, standalone button).
    static let emergencyLabel = "비상제동"

    func checkVoiceOverPath(_ path: VoiceOverPath, _ screen: String) {
        let index = path.order.firstIndex { $0.contains(Self.emergencyLabel) }
        XCTContext.runActivity(named: "\(screen): 시작 낭독 '\(path.startup)', 첫 초점 '\(path.order.first ?? "")', 비상제동 위치 \(index.map(String.init) ?? "미도달")") { _ in }
        // The button itself must carry that label, not just a similar word.
        let button = app.descendants(matching: .any).matching(identifier: AXID.Drive.emergency)
            .allElementsBoundByIndex.first { $0.isHittable }
        XCTAssertEqual(button?.label, Self.emergencyLabel, "\(screen): 보이는 비상 버튼의 접근성 이름")
        if path.order.isEmpty {
            // No swipe produced speech: nothing was verified. The exposed
            // accessibility order is attached only as a diagnostic.
            let order = accessibilityOrder().map { "\($0.identifier) | \($0.label)" }
            let note = XCTAttachment(string: "VoiceOver 이동 낭독 없음(시작 낭독 '\(path.startup)')\n접근성 순서(진단용):\n" + order.joined(separator: "\n"))
            note.name = "voiceover-no-speech-\(screen)"
            note.lifetime = .keepAlways
            add(note)
            attachDiagnostics("voiceover-no-speech-\(screen)")
            XCTFail("\(screen): VoiceOver 이동에 낭독이 없어 검증하지 못함")
            return
        }
        XCTAssertNotNil(index, "\(screen): VoiceOver 순서에서 '비상제동' 미도달(첫 초점 '\(path.order[0])'): \(path.order)")
        // Same bar as before (at most three spoken items): emergency within
        // two swipes of the element focused before the first swipe.
        XCTAssertLessThanOrEqual(index ?? .max, 2, "\(screen): 비상제동까지 VoiceOver 스와이프 \(index ?? -1)회: \(path.order)")
        XCTAssertFalse(path.order.contains { $0.contains("seoul.") }, "\(screen): 식별자가 낭독됨")
    }

    /// Leaf accessibility elements in the order the app exposes them, for
    /// diagnostics only: it is not proof of what VoiceOver actually speaks.
    func accessibilityOrder() -> [(identifier: String, label: String)] {
        guard let root = try? app.snapshot() else { return [] }
        var out: [(String, String)] = []
        func walk(_ e: XCUIElementSnapshot) {
            if e.children.isEmpty || !e.identifier.isEmpty && e.elementType != .other {
                if !e.frame.isEmpty && (!e.label.isEmpty || !e.identifier.isEmpty) {
                    out.append((e.identifier, e.label))
                }
                if e.elementType != .other { return }
            }
            e.children.forEach(walk)
        }
        walk(root)
        return out
    }

    /// VoiceOver speaks through the Mac's speakers in the simulator, and the
    /// app cannot silence it. Run with TEST_RUNNER_SEOUL_AUDIO=1 to opt in.
    private func requireAudio() throws {
        #if targetEnvironment(simulator)
        guard ProcessInfo.processInfo.environment["SEOUL_AUDIO"] == "1" else {
            throw XCTSkip("VoiceOver가 Mac 스피커로 낭독하므로 TEST_RUNNER_SEOUL_AUDIO=1일 때만 실행")
        }
        #endif
    }

    /// iOS 27 adds VoiceOver automation to XCUIAutomation.
    func testVoiceOverReachesEmergencyAndAnnouncesState() throws {
        guard #available(iOS 27.0, *) else { throw XCTSkip("XCUIVoiceOverService는 iOS 27 이상") }
        try requireAudio()
        launch()
        checkVoiceOverPath(try voiceOverPathToEmergency(), "운전")
    }

    func testVoiceOverReachesEmergencyInFlight() throws {
        guard #available(iOS 27.0, *) else { throw XCTSkip("XCUIVoiceOverService는 iOS 27 이상") }
        try requireAudio()
        launch(view: .flight)
        checkVoiceOverPath(try voiceOverPathToEmergency(), "비행")
    }
}
