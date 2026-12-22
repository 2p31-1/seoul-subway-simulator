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
    private func number(_ word: String) -> Int {
        let line = app.descendants(matching: .any)["sound"].firstMatch
        guard line.exists, let at = line.label.range(of: word + " ") else { return -1 }
        return Int(line.label[at.upperBound...].prefix { $0.isNumber }) ?? -1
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
    private func ride(_ query: String) {
        app.launchArguments += ["-NativeGameQuery", query]
        app.launch()
        app.fillScreen()
        let start = button("탑승하기")
        XCTAssertTrue(start.waitForExistence(timeout: 120))
        start.tap()
        wait(240, "소리 없음") { number("크기") > 0 }
        // A simulator lists its voices minutes after it has booted.
        wait(600, "한국어 음성 없음") { number("한국어") > 0 }
    }

    private func leave(for seconds: UInt32, _ what: String) {
        let over = number("끝"), before = text()
        let other = XCUIApplication(bundleIdentifier: "com.apple.Preferences")
        other.launch()
        sleep(seconds)
        app.activate()
        let go = button("계속 운행")
        XCTAssertTrue(go.waitForExistence(timeout: 20), what)
        go.tap()
        wait(10, "\(what), \(seconds)초 뒤 소리 없음 (전: \(before))") { number("크기") > 0 }
        XCTContext.runActivity(named: "\(what) \(seconds)초: \(before) → \(text())") { _ in }
        // A line of the next station reaches its end.
        wait(240, "\(what), \(seconds)초 뒤 방송 없음 (전: \(before))") { number("끝") > max(over, 0) }
    }

    func testComesBackAtAPlatform() {
        ride("route=K3&station=옥수&dir=1")
        leave(for: 5, "정차 중")
        leave(for: 60, "주행 중")
    }

    func testComesBackDuringAnAnnouncement() {
        ride("route=K2&station=강남&dir=1")
        for seconds: UInt32 in [5, 60] {
            wait(240, "방송 없음") { text().hasSuffix("나오는 중") }
            leave(for: seconds, "방송 중")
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
            let name = CFNotificationName("org.seoulsubwaysimulator.call.began" as CFString)
            CFNotificationCenterPostNotification(CFNotificationCenterGetDarwinNotifyCenter(), name, nil, nil, true)
            XCTAssertTrue(button("계속 운행").waitForExistence(timeout: 10))
            leave(for: seconds, "통화 중")
        }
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
            XCTAssertEqual(number("실패"), 0, state)
            XCTAssertTrue((0...1).contains(number("방송") - number("끝")), state)
            app.terminate()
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
