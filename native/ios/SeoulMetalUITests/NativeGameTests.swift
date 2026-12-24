import XCTest

/// The game without a web view, driven by real touches. Its elements come
/// from the engine's own page.
@MainActor
final class NativeGameTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        // Silent in the simulator: AudioSession.silenced.
        app.launchArguments = ["-NativeElements", "1", "-NativeGameSeconds", "5"]
    }

    override func tearDown() async throws { XCUIDevice.shared.orientation = .portrait }

    private func launch(_ query: String = "route=K3&station=옥수&dir=1") {
        app.launchArguments += ["-NativeGameQuery", query]
        app.launch()
        app.fillScreen()
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    private func button(_ label: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
    }

    private func tap(_ label: String, wait: TimeInterval = 10) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: wait), label)
        target.tap()
    }

    /// Names fade after a while; a tap on the scene brings them back.
    private func wake() {
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
    }

    /// On a small phone the buttons at the lower end cover some of the start
    /// screen. It is in the list all the same, for VoiceOver.
    private func uncover(_ control: XCUIElement) {
        XCTAssertTrue(control.waitForExistence(timeout: 90))
        guard control.frame.height < 30 else { return }
        let list = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.8))
        list.press(forDuration: 0.05, thenDragTo: list.withOffset(CGVector(dx: 0, dy: -200)))
        sleep(2)
    }

    private func depart() {
        tap("직접 운전", wait: 90)
        // Without JIT the scene takes a while.
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        sleep(3)
    }

    func testDrivesWithTouches() {
        launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        keep("select")
        depart()
        keep("stop")
        wake()
        tap("문 닫기")
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 30))
        sleep(7)
        for _ in 0..<5 { button("역행 쪽으로 한 단계").tap() }
        sleep(8)
        keep("run")
        wake()
        tap("시점")
        tap("외부")
        sleep(3)
        keep("exterior")
        wake()
        tap("메뉴")
        tap("일시 정지")
        sleep(1)
        keep("pause")
        tap("계속 운행")
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(4)
        // In a window on an iPad the home button would not pause the trip.
        app.fillScreen()
        keep("landscape")
        // Away and back: the trip pauses and is still there.
        XCUIDevice.shared.press(.home)
        sleep(3)
        app.activate()
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
        keep("back")
    }

    /// The system ends the app without a word, as it does when memory runs
    /// short. The next start offers the trip, which waits for its driver.
    func testGoesOnAfterBeingKilled() {
        launch("")
        // Left by another test.
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        if button("저장한 운행 지우기").exists { tap("저장한 운행 지우기") }
        XCTAssertTrue(button("계속하기").waitForNonExistence(timeout: 10))
        depart()
        wake()
        tap("문 닫기")
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 30))
        sleep(7)
        for _ in 0..<5 { button("역행 쪽으로 한 단계").tap() }
        // More than the time between two saves.
        sleep(12)
        keep("before")
        app.terminate()
        app.launch()
        app.fillScreen()
        XCTAssertTrue(button("계속하기").waitForExistence(timeout: 90))
        keep("offer")
        tap("계속하기")
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 180))
        sleep(3)
        keep("paused")
        tap("계속 운행")
        XCTAssertTrue(button("계속 운행").waitForNonExistence(timeout: 10))
        sleep(3)
        keep("after")
        // Whoever leaves the trip is not asked again.
        wake()
        tap("메뉴")
        tap("일시 정지")
        tap("노선도로 돌아가기")
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 30))
        XCTAssertFalse(button("계속하기").exists)
    }

    /// A call pauses the trip and takes the sound. The screen still answers.
    /// Debug builds only: AudioSession listens to the test there.
    func testGoesOnDuringACall() throws {
        #if !DEBUG
        throw XCTSkip("Debug에서만 가짜 통화를 받는다")
        #endif
        launch()
        depart()
        ring("began")
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
        keep("call")
        tap("계속 운행")
        XCTAssertTrue(button("계속 운행").waitForNonExistence(timeout: 10))
        wake()
        tap("메뉴")
        tap("일시 정지")
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
        // Away and back without hearing that the call is over.
        XCUIDevice.shared.press(.home)
        sleep(3)
        app.activate()
        tap("계속 운행")
        XCTAssertTrue(button("계속 운행").waitForNonExistence(timeout: 10))
        ring("ended")
        sleep(2)
        XCTAssertFalse(button("계속 운행").exists)
        keep("after-call")
    }
    private func ring(_ what: String) {
        let name = CFNotificationName("org.seoulsubwaysimulator.call.\(what)" as CFString)
        CFNotificationCenterPostNotification(CFNotificationCenterGetDarwinNotifyCenter(), name, nil, nil, true)
    }

    /// A hardware keyboard drives like that of a Mac. The test tool does not
    /// pass on Escape, nor Return under its own name.
    func testDrivesWithKeys() {
        launch()
        depart()
        app.typeKey("p", modifierFlags: [])
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
        app.typeKey("p", modifierFlags: [])
        XCTAssertTrue(button("계속 운행").waitForNonExistence(timeout: 10))
        // From button to button.
        app.typeKey("p", modifierFlags: [])
        XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
        app.typeKey(.tab, modifierFlags: [])
        sleep(1)
        keep("keys-ring")
        app.typeKey("\n", modifierFlags: [])
        XCTAssertTrue(button("계속 운행").waitForNonExistence(timeout: 10))
        wake()
        tap("문 닫기")
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 30))
        sleep(7)
        for _ in 0..<5 { app.typeKey("z", modifierFlags: []) }
        sleep(6)
        keep("keys-power")
        app.typeKey("1", modifierFlags: [])
        sleep(3)
        keep("keys-emergency")
    }

    /// Away while the scene is being made, and back.
    func testLeavesWhileTheSceneOpens() {
        launch()
        tap("직접 운전", wait: 90)
        XCUIDevice.shared.press(.home)
        sleep(6)
        app.activate()
        // A scene which was ready before the app left the screen is a trip, and
        // leaving pauses it.
        let open = NSPredicate { [self] _, _ in button("메뉴").exists || button("계속 운행").exists }
        XCTAssertEqual(XCTWaiter.wait(for: [expectation(for: open, evaluatedWith: nil)], timeout: 180), .completed)
        if button("계속 운행").exists { tap("계속 운행") }
        XCTAssertTrue(button("메뉴").waitForExistence(timeout: 30))
        sleep(2)
        keep("opened-after-return")
    }

    /// The pause menu does not fit a phone on its side: a finger moves it.
    func testMovesTheLowPauseMenu() {
        launch()
        depart()
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(4)
        wake()
        tap("메뉴")
        tap("일시 정지")
        let last = button("노선도로 돌아가기"), first = button("계속 운행")
        XCTAssertTrue(first.waitForExistence(timeout: 10))
        sleep(1)
        keep("pause-low")
        let place = first.frame
        let x = app.frame.width / 2, y = app.frame.height
        func swipe(from: CGFloat, to: CGFloat) {
            let origin = app.coordinate(withNormalizedOffset: .zero)
            origin.withOffset(CGVector(dx: x, dy: y * from))
                .press(forDuration: 0.05, thenDragTo: origin.withOffset(CGVector(dx: x, dy: y * to)))
            sleep(1)
        }
        // The finger starts on a button, which must not go off.
        swipe(from: 0.75, to: 0.2)
        keep("pause-low-end")
        XCTAssertTrue(last.exists)
        XCTAssertLessThanOrEqual(last.frame.maxY, y)
        if UIDevice.current.userInterfaceIdiom == .phone { XCTAssertLessThan(first.frame.minY, place.minY) }
        swipe(from: 0.3, to: 0.9)
        XCTAssertEqual(first.frame.minY, place.minY, accuracy: 1)
        tap("계속 운행")
        XCTAssertTrue(first.waitForNonExistence(timeout: 10))
    }

    /// As on the page, a touch beside a dialog does not close it, and one
    /// between the two large buttons does not reach what they cover.
    func testTouchesBesideTheButtons() {
        launch()
        let ride = button("탑승하기"), drive = button("직접 운전")
        XCTAssertTrue(drive.waitForExistence(timeout: 90))
        let station = app.buttons.matching(NSPredicate(format: "label == %@", "출발역")).firstMatch
        let before = station.value as? String
        XCTAssertNotNil(before)
        let origin = app.coordinate(withNormalizedOffset: .zero)
        let a = ride.frame, b = drive.frame
        let gap = a.maxX <= b.minX || b.maxX <= a.minX
            ? CGPoint(x: (min(a.maxX, b.maxX) + max(a.minX, b.minX)) / 2, y: a.midY)
            : CGPoint(x: a.midX, y: (min(a.maxY, b.maxY) + max(a.minY, b.minY)) / 2)
        for point in [gap, CGPoint(x: min(a.minX, b.minX) - 6, y: a.midY)] {
            origin.withOffset(CGVector(dx: point.x, dy: point.y)).tap()
            sleep(1)
            XCTAssertTrue(drive.exists, "\(point)")
            XCTAssertEqual(station.value as? String, before, "\(point)")
        }
        keep("beside-buttons")
        for name in ["역번호 검색", "설정"] {
            tap(name)
            XCTAssertTrue(drive.waitForNonExistence(timeout: 10), name)
            sleep(1)
            keep("beside-\(name)")
            for spot in [CGVector(dx: 0.5, dy: 0.02), CGVector(dx: 0.01, dy: 0.5), CGVector(dx: 0.5, dy: 0.99)] {
                app.coordinate(withNormalizedOffset: spot).tap()
                sleep(1)
                XCTAssertTrue(button("닫기").exists, "\(name) \(spot)")
                XCTAssertFalse(drive.exists, "\(name) \(spot)")
            }
            tap("닫기")
            XCTAssertTrue(drive.waitForExistence(timeout: 10), name)
        }
    }

    /// The lever under a thumb, and the camera under the other fingers.
    func testDragsTheLever() {
        launch("route=K7&station=도봉산&dir=1")
        depart()
        wake()
        tap("문 닫기")
        XCTAssertTrue(button("문 닫기").waitForNonExistence(timeout: 30))
        sleep(7)
        let lever = button("역행 쪽으로 한 단계")
        XCTAssertTrue(lever.waitForExistence(timeout: 10))
        let low = button("제동 쪽으로 한 단계").coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        // Up by a good part of the scale, starting between the two halves.
        let grip = lever.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.9))
        grip.press(forDuration: 0.05, thenDragTo: grip.withOffset(CGVector(dx: 0, dy: -70)))
        sleep(6)
        keep("lever-up")
        low.press(forDuration: 0.05, thenDragTo: low.withOffset(CGVector(dx: 0, dy: 90)))
        sleep(2)
        keep("lever-down")
        wake()
        tap("시점")
        tap("드론")
        sleep(2)
        app.otherElements["seoul.native"].pinch(withScale: 0.5, velocity: -1)
        sleep(1)
        keep("drone")
    }

    /// Two quick taps on the scene turn the view back, two slow ones do not.
    func testTapsTwiceToLookAhead() {
        launch()
        depart()
        // The names over the scene fade after four seconds.
        sleep(5)
        let first = desk("ahead")
        let middle = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4))
        middle.press(forDuration: 0.05, thenDragTo: middle.withOffset(CGVector(dx: 120, dy: 0)))
        sleep(6)
        let turned = desk("turned")
        XCTAssertGreaterThan(apart(first, turned), 10)
        middle.tap()
        sleep(1)
        middle.tap()
        sleep(6)
        let slow = desk("slow-taps")
        XCTAssertLessThan(apart(turned, slow), apart(first, turned) / 4)
        middle.doubleTap()
        sleep(6)
        let back = desk("double-tap")
        XCTAssertLessThan(apart(first, back), apart(first, turned) / 4)
    }

    /// Walks along the platform, flies off with two quick taps and lands.
    func testWalksAndFlies() {
        launch("route=K2&station=209&dir=1")
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        keep("walk-select")
        depart()
        wake()
        tap("시점")
        tap("걷기")
        XCTAssertTrue(button("점프").waitForExistence(timeout: 20))
        sleep(2)
        let platform = CGRect(x: 0.05, y: 0.2, width: 0.9, height: 0.3)
        let start = grey("walk-start", platform)
        button("앞으로").press(forDuration: 2)
        sleep(1)
        XCTAssertGreaterThan(apart(start, grey("walk-forward", platform)), 4)
        button("점프").doubleTap()
        XCTAssertTrue(button("상승").waitForExistence(timeout: 10))
        keep("fly")
        // Touching the ground ends the flight.
        app.buttons["하강"].press(forDuration: 4)
        XCTAssertTrue(button("점프").waitForExistence(timeout: 10))
        keep("land")
    }

    /// The desk of the cab, where no other train passes by.
    private func desk(_ name: String) -> [UInt8] {
        grey(name, CGRect(x: 0.05, y: 0.57, width: 0.7, height: 0.16))
    }
    /// A part of the screen, small and without colours.
    private func grey(_ name: String, _ share: CGRect) -> [UInt8] {
        keep(name)
        let image = XCUIScreen.main.screenshot().image.cgImage!
        let part = share.applying(CGAffineTransform(scaleX: CGFloat(image.width), y: CGFloat(image.height)))
        let side = 48
        var grey = [UInt8](repeating: 0, count: side * side)
        grey.withUnsafeMutableBytes { bytes in
            let context = CGContext(data: bytes.baseAddress, width: side, height: side, bitsPerComponent: 8, bytesPerRow: side,
                                    space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue)!
            context.interpolationQuality = .high
            context.draw(image.cropping(to: part)!, in: CGRect(x: 0, y: 0, width: side, height: side))
        }
        return grey
    }
    /// Mean difference of two pictures, of 255.
    private func apart(_ a: [UInt8], _ b: [UInt8]) -> Double {
        zip(a, b).reduce(0) { $0 + abs(Double($1.0) - Double($1.1)) } / Double(a.count)
    }

    /// Two fingers on the map zoom it and pick no station.
    func testMovesTheMapWithTwoFingers() {
        launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        sleep(2)
        let station = app.buttons.matching(NSPredicate(format: "label == %@", "출발역")).firstMatch
        let before = station.value as? String
        XCTAssertNotNil(before)
        keep("map")
        let map = app.images["수도권 전철 지도"], frame = map.frame, all = app.frame
        let share = CGRect(x: frame.minX / all.width, y: frame.minY / all.height,
                           width: frame.width / all.width, height: frame.height / all.height)
        let first = grey("map", share)
        // Not the other way: those fingers would start in the corners, and one
        // of them on the link to OpenStreetMap, which the map does not hear.
        map.pinch(withScale: 2, velocity: 2)
        sleep(1)
        let large = grey("map-in", share)
        XCTAssertGreaterThan(apart(first, large), 1.5)
        XCTAssertEqual(station.value as? String, before)
        map.twoFingerTap()
        sleep(1)
        XCTAssertEqual(station.value as? String, before)
        // The buttons over the map are not behind it for a reader.
        for name in ["확대", "축소", "출발역으로 이동", "선택 노선 전체 보기"] { XCTAssertTrue(button(name).isHittable, name) }
        tap("선택 노선 전체 보기")
        sleep(1)
        XCTAssertGreaterThan(apart(large, grey("map-all", share)), 1.5)
    }

    /// A passenger underground who looks around and changes the settings.
    func testRidesAndChangesSettings() {
        launch("route=K2&station=강남&dir=1")
        tap("탑승하기", wait: 90)
        XCTAssertTrue(button("메뉴").waitForExistence(timeout: 180))
        sleep(3)
        keep("saloon")
        let middle = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4))
        middle.press(forDuration: 0.05, thenDragTo: middle.withOffset(CGVector(dx: 140, dy: 0)))
        sleep(1)
        keep("saloon-side")
        wake()
        tap("메뉴")
        tap("설정")
        sleep(1)
        keep("settings")
        let quality = app.buttons.matching(NSPredicate(format: "label == %@", "그래픽")).firstMatch
        XCTAssertTrue(quality.exists)
        quality.tap()
        tap("낮음")
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "label == %@ AND value == %@", "그래픽", "낮음"))
            .firstMatch.waitForExistence(timeout: 120))
        tap("닫기")
        sleep(2)
        keep("low")
    }

    /// An express train chosen in the timetable, which a player could not open.
    func testOpensAnExpress() {
        launch("route=K1&station=160&dir=-1")
        uncover(button("시간표 ·"))
        tap("시간표 ·")
        tap("열차 종류")
        tap("급행·직통")
        let train = app.buttons.matching(NSPredicate(format: "label CONTAINS ' 급행 용산행'")).firstMatch
        XCTAssertTrue(train.waitForExistence(timeout: 20))
        train.tap()
        XCTAssertTrue(button("급행 · 용산행").waitForExistence(timeout: 10))
        depart()
        XCTAssertFalse(app.alerts.firstMatch.exists)
        keep("express")
    }

    /// One line after another. Documents/native.txt then tells whether
    /// the memory goes up with every trip; nothing here checks it.
    func testChangesLines() {
        launch()
        for line in ["3호선", "2호선", "7호선", "1호선", "4호선", "3호선", "2호선", "7호선"] {
            let choice = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", line)).firstMatch
            XCTAssertTrue(choice.waitForExistence(timeout: 90), line)
            choice.tap()
            sleep(1)
            tap("직접 운전", wait: 90)
            XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180), line)
            sleep(12)
            keep("line-\(line)")
            wake()
            tap("메뉴")
            tap("일시 정지")
            tap("노선도로 돌아가기")
        }
    }

    /// A list has rows for fingers and changes the departure station.
    func testChoosesFromAList() {
        launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        let list = app.buttons.matching(NSPredicate(format: "label == %@", "출발역")).firstMatch
        XCTAssertTrue(list.exists)
        list.tap()
        let row = button("334")
        XCTAssertTrue(row.waitForExistence(timeout: 10))
        XCTAssertGreaterThan(row.frame.height, 43.9)
        // Clear of the camera and the home indicator.
        XCTAssertGreaterThan(button("335").frame.minY, app.frame.height * 0.08)
        XCTAssertLessThan(button("335").frame.maxY, app.frame.height * 0.93)
        sleep(1)
        keep("list")
        row.tap()
        let chosen = app.buttons.matching(NSPredicate(format: "label == %@ AND value CONTAINS %@", "출발역", "금호"))
        XCTAssertTrue(chosen.firstMatch.waitForExistence(timeout: 10))
    }

    /// The system keyboard fills in the page's search field.
    func testSearchesWithTheKeyboard() {
        launch("")
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        tap("역번호 검색")
        let field = app.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        // The rest of the page cannot be reached behind the dialog.
        XCTAssertFalse(button("직접 운전").exists)
        field.typeText("341")
        sleep(1)
        keep("search")
        XCTAssertEqual(field.value as? String, "341")
    }

    /// What is typed in stays above the keyboard, whichever way the phone
    /// is held.
    func testSearchesAboveTheKeyboard() {
        launch("")
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        tap("역번호 검색")
        let field = app.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.typeText("산")
        turned { name in
            keep("many-\(name)")
            let edge = app.keyboards.firstMatch.frame.minY
            XCTAssertGreaterThan(edge, 0, name)
            XCTAssertLessThanOrEqual(field.frame.maxY, edge, name)
            XCTAssertLessThanOrEqual(button("산").frame.maxY, edge, name)
        }
        tap("도봉산")
        let chosen = app.buttons.matching(NSPredicate(format: "label == %@ AND value CONTAINS %@", "출발역", "도봉산"))
        XCTAssertTrue(chosen.firstMatch.waitForExistence(timeout: 10))
    }

    /// The same with the time wheel over the start screen and the settings.
    func testSetsTheTimeAboveTheWheel() {
        launch()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        func check(_ name: String) {
            let wheel = app.datePickers.firstMatch, field = app.textFields.firstMatch
            XCTAssertTrue(wheel.waitForExistence(timeout: 10), name)
            turned { way in
                keep("\(name)-\(way)")
                XCTAssertLessThanOrEqual(field.frame.maxY, wheel.frame.minY, "\(name) \(way)")
            }
        }
        let start = app.buttons["자유 운행 출발 시각"]
        uncover(start)
        start.tap()
        check("start")
        // On a small phone the wheel moves the top of the page out of view.
        if !button("설정").exists { tap("오금행") }
        // One tap closes the wheel and presses the button.
        tap("설정")
        sleep(2)
        let field = app.buttons["시각 설정"], light = button("시간대")
        // The settings outlive the test.
        func follow() {
            light.tap()
            tap("현재 시각 · 시간표")
            sleep(1)
            XCTAssertEqual(light.value as? String, "현재 시각 · 시간표")
        }
        follow()
        field.tap()
        check("settings")
        // What the wheel says goes into both fields, and stays in the settings.
        XCUIDevice.shared.orientation = .portrait
        sleep(4)
        let wheels = app.datePickers.firstMatch.pickerWheels
        wheels.element(boundBy: 0).adjust(toPickerWheelValue: "09")
        wheels.element(boundBy: 1).adjust(toPickerWheelValue: "41")
        func chosen(_ when: String, in field: XCUIElement) {
            let both = NSPredicate { _, _ in field.value as? String == "09:41" && light.value as? String == "직접 지정" }
            let seen = XCTWaiter.wait(for: [XCTNSPredicateExpectation(predicate: both, object: nil)], timeout: 10)
            XCTAssertEqual(seen, .completed, "\(when): \(field.value ?? "") \(light.value ?? "")")
        }
        // A field in use is one of the system.
        chosen("turned", in: app.textFields.firstMatch)
        keep("settings-turned")
        // The wheel may leave the last button below the view of the sheet.
        if button("완료").frame.height < 30 {
            let from = light.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            from.press(forDuration: 0.05, thenDragTo: from.withOffset(CGVector(dx: 0, dy: -150)))
            sleep(2)
            keep("settings-scrolled")
        }
        tap("완료")
        tap("설정")
        chosen("opened again", in: field)
        follow()
    }

    private func turned(_ check: (String) -> Void) {
        for (way, name) in [(UIDeviceOrientation.portrait, "portrait"), (.landscapeLeft, "landscape")] {
            XCUIDevice.shared.orientation = way
            sleep(4)
            check(name)
        }
        XCUIDevice.shared.orientation = .portrait
        sleep(3)
    }
}
