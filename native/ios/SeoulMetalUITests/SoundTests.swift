import XCTest

/// The sound of the trip and its announcements, before and after the app was
/// away. The device, the session and the voices are real, but the device gets
/// zeros (SEOUL_AUDIO=quiet): nothing is heard. The line which the app shows
/// about its sound tells what the mixer made.
@MainActor
final class SoundTests: XCTestCase {
    private var app: XCUIApplication!

    override func setUp() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        app.launchArguments = ["-NativeElements", "1"]
        app.launchEnvironment = ["SEOUL_AUDIO": "quiet"]
    }

    /// The number after a word of the line, e.g. "끝 3".
    private func number(_ word: String, in state: String? = nil) -> Int {
        let line = app.descendants(matching: .any)["sound"].firstMatch
        guard let label = state ?? (line.exists ? line.label : nil), let at = label.range(of: word + " ") else { return -1 }
        return Int(label[at.upperBound...].prefix { $0.isNumber }) ?? -1
    }

    private func text() -> String { app.descendants(matching: .any)["sound"].firstMatch.label }

    private func wait(_ seconds: TimeInterval, _ what: String, until done: () -> Bool) {
        let end = Date(timeIntervalSinceNow: seconds)
        while !done() {
            guard Date() < end else { return XCTFail("\(what): \(text())") }
            usleep(300_000)
        }
    }

    private func button(_ label: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
    }

    /// As a passenger: the train runs by itself.
    private func ride(_ query: String, as role: String = "탑승하기", voices: Bool = true) {
        app.launchArguments += ["-NativeGameQuery", query]
        app.launch()
        app.fillScreen()
        let start = button(role)
        XCTAssertTrue(start.waitForExistence(timeout: 120))
        start.tap()
        wait(240, "소리 없음") { number("크기") > 0 }
        // A simulator lists its voices minutes after it has booted.
        if voices { wait(600, "한국어 음성 없음") { number("한국어") > 0 } }
    }

    /// Returns what the app said of its sound right after its return.
    @discardableResult
    private func leave(for seconds: UInt32, _ what: String, opening: Bool = false, announces: Bool = true) -> String {
        let over = number("끝"), before = text()
        // At once: another app takes seconds to open.
        XCUIDevice.shared.press(.home)
        if opening { XCUIApplication(bundleIdentifier: "com.apple.Preferences").launch() }
        sleep(seconds)
        app.activate()
        let go = button("계속 운행")
        XCTAssertTrue(go.waitForExistence(timeout: 20), what)
        go.tap()
        wait(10, "\(what), \(seconds)초 뒤 소리 없음 (전: \(before))") { number("크기") > 0 }
        let after = text()
        XCTContext.runActivity(named: "\(what) \(seconds)초: \(before) → \(after)") { _ in }
        // A line of the next station reaches its end.
        guard announces else { return after }
        wait(240, "\(what), \(seconds)초 뒤 방송 없음 (전: \(before))") { number("끝") > max(over, 0) }
        return after
    }

    /// The driver has not closed the doors yet: the train stands.
    func testComesBackAtAPlatform() {
        ride("route=K3&station=옥수&dir=1", as: "직접 운전")
        for seconds: UInt32 in [5, 60] { leave(for: seconds, "정차 중", opening: seconds == 5, announces: false) }
        XCTAssertEqual(number("끝"), 0, text())
        // Made anew after the return. On a busy Mac that takes longer than the
        // closing doors wait for it: then a caption is right.
        wait(120, "문 닫힘 방송이 준비되지 않음") { number("준비") >= 2 }
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
        button("문 닫기").tap()
        wait(30, "문 닫힘 방송 없음") { number("끝") == 1 }
    }

    func testComesBackOnTheWay() {
        ride("route=K3&station=옥수&dir=1")
        wait(120, "출발 방송 없음") { number("끝") >= 2 }
        for seconds: UInt32 in [5, 60] { leave(for: seconds, "주행 중") }
    }

    /// The report of a problem opens in the browser. Its address leads
    /// nowhere here, as without a network, so that nobody is told of anything.
    func testComesBackFromTheReportOfAProblem() throws {
        #if !DEBUG
        throw XCTSkip("Debug에서만 주소를 바꿀 수 있다")
        #endif
        app.launchArguments += ["-NativeLinks", "https://report.invalid/"]
        ride("route=K3&station=옥수&dir=1", voices: false)
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(4)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.4)).tap()
        button("메뉴").tap()
        button("설정").tap()
        let report = button("문제 신고")
        XCTAssertTrue(report.waitForExistence(timeout: 10))
        let list = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.7))
        for _ in 0..<8 { list.press(forDuration: 0.05, thenDragTo: list.withOffset(CGVector(dx: 0, dy: -160))) }
        sleep(1)
        keep("report")
        XCTAssertGreaterThanOrEqual(report.frame.height, 43)
        XCTAssertLessThanOrEqual(report.frame.maxY, button("완료").frame.minY)
        // The readings must not lie over the state of the sound.
        app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@ AND value IN {'켬', '끔'}", "디버그 모드")).firstMatch.tap()
        let browser = XCUIApplication(bundleIdentifier: "com.apple.mobilesafari")
        report.tap()
        XCTAssertTrue(browser.wait(for: .runningForeground, timeout: 60))
        sleep(5)
        keep("browser")
        app.activate()
        XCTAssertTrue(button("완료").waitForExistence(timeout: 20))
        button("완료").tap()
        let go = button("계속 운행")
        XCTAssertTrue(go.waitForExistence(timeout: 20))
        keep("back")
        go.tap()
        XCTAssertTrue(go.waitForNonExistence(timeout: 10))
        sleep(3)
        keep("debug")
        wait(10, "브라우저에 다녀온 뒤 소리 없음") { number("크기") > 0 }
        // A simulator that was just made may have no voices.
        guard number("한국어") > 0 else { return XCTContext.runActivity(named: "음성이 없어 방송은 보지 못함") { _ in } }
        let over = number("끝")
        wait(240, "브라우저에 다녀온 뒤 방송 없음") { number("끝") > max(over, 0) }
        keep("on")
    }

    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    func testComesBackDuringAnAnnouncement() {
        ride("route=K2&station=강남&dir=1")
        for seconds: UInt32 in [5, 60] {
            // The line may end before the home button does its work.
            var after = ""
            for _ in 0..<4 where !after.hasSuffix("도중에 멈춤") {
                wait(240, "방송 없음") { text().hasSuffix("나오는 중") }
                after = leave(for: seconds, "방송 중")
            }
            XCTAssertTrue(after.hasSuffix("도중에 멈춤"), after)
        }
        XCTAssertEqual(number("실패"), 0, text())
    }

    /// A call which ends while the app is away is never told to have ended.
    func testComesBackAfterACall() throws {
        #if !DEBUG
        throw XCTSkip("Debug에서만 가짜 통화를 받는다")
        #endif
        ride("route=K3&station=옥수&dir=1")
        for seconds: UInt32 in [5, 60] {
            ring()
            XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
            leave(for: seconds, "통화 중")
        }
    }

    /// The system may tell only after the return that it took the session
    /// while the app was away, and never that it is free.
    func testComesBackWithALateNotice() throws {
        #if !DEBUG
        throw XCTSkip("Debug에서만 가짜 통화를 받는다")
        #endif
        ride("route=K3&station=옥수&dir=1")
        // Soon after the return the app asks for the session again. Later it
        // takes the notice for a call until the player goes on.
        for late in [false, true] {
            XCUIDevice.shared.press(.home)
            sleep(5)
            app.activate()
            let go = button("계속 운행")
            XCTAssertTrue(go.waitForExistence(timeout: 20))
            if late { sleep(4) }
            // Only now, with the session active again: the activation would
            // answer an earlier notice.
            wait(10, "세션이 켜지지 않음") { text().contains("켜기 됨") }
            let before = text(), notices = max(number("중단", in: before), 0)
            ring()
            wait(5, "알림이 오지 않음") { number("중단") == notices + 1 }
            sleep(2)
            let after = text()
            XCTContext.runActivity(named: "늦은 알림 뒤: \(before) → \(after)") { _ in }
            if late { XCTAssertTrue(after.contains("다른 소리가 사용 중"), after) }
            go.tap()
            sleep(4)
            for _ in 0..<5 {
                sleep(1)
                XCTAssertGreaterThan(number("크기"), 0, text())
            }
            let over = max(number("끝"), 0)
            wait(240, "늦은 알림 뒤 방송 없음") { number("끝") > over }
            XCTContext.runActivity(named: "늦은 알림 뒤 방송: \(text())") { _ in }
        }
    }

    private func ring() {
        let name = CFNotificationName("org.seoulsubwaysimulator.call.began" as CFString)
        CFNotificationCenterPostNotification(CFNotificationCenterGetDarwinNotifyCenter(), name, nil, nil, true)
    }

    /// A line which comes late or never is played by the system, and only
    /// once: every line asked for has one end.
    func testSpeaksWhatComesLate() {
        for seconds in [3, 10, 100_000] {
            app.launchEnvironment["SEOUL_SPEECH"] = "late:\(seconds)"
            ride("route=K3&station=옥수&dir=1")
            wait(300, "\(seconds)초 늦은 방송 없음") { number("끝") >= 4 }
            let state = text()
            XCTContext.runActivity(named: "\(seconds)초 늦음: \(state)") { _ in }
            // From one reading: the line goes on changing between two.
            XCTAssertEqual(number("실패", in: state), 0, state)
            XCTAssertTrue((0...1).contains(number("방송", in: state) - number("끝", in: state)), state)
            app.terminate()
        }
    }

    /// The first question for the voices never returns, then none at all.
    func testSpeaksWhenTheVoicesAreNotListed() {
        for test in ["stuck", "stuck:all"] {
            app.launchEnvironment["SEOUL_SPEECH"] = test
            ride("route=K3&station=옥수&dir=1")
            wait(300, "\(test): 음성 없음") { number("끝") >= 2 }
            XCTContext.runActivity(named: "막힘 \(test): \(text())") { _ in }
        }
    }

    /// Where the voices cannot write to memory the system plays them.
    func testSpeaksWithoutTheMixer() {
        app.launchEnvironment["SEOUL_SPEECH"] = "direct"
        ride("route=K3&station=옥수&dir=1")
        wait(300, "직접 재생 없음") { number("끝") >= 2 }
        XCTAssertTrue(text().contains("직접"), text())
    }
}
