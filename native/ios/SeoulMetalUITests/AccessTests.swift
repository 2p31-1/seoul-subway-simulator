import XCTest

/// Apple's own inspection of what VoiceOver gets, screen by screen. It does
/// not replace trying the app with VoiceOver.
@MainActor
final class AccessTests: XCTestCase {
    private var app: XCUIApplication!

    private func button(_ label: String) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "label CONTAINS %@", label)).firstMatch
    }
    private func tap(_ label: String, wait: TimeInterval = 30) {
        let target = button(label)
        XCTAssertTrue(target.waitForExistence(timeout: wait), label)
        target.tap()
    }
    /// Sizes are those of the web page, and rows which are partly scrolled
    /// away would count as too small.
    private func inspect(_ name: String) throws {
        sleep(1)
        try app.performAccessibilityAudit(for: XCUIAccessibilityAuditType.all.subtracting(.hitRegion)) { issue in
            let e = issue.element
            XCTFail("\(name): \(issue.compactDescription) · \(e?.label ?? "") \(e.map { "\($0.frame)" } ?? "")")
            return true
        }
    }

    func testInspects() throws {
        continueAfterFailure = true
        XCUIDevice.shared.orientation = .portrait
        app = XCUIApplication()
        app.launchArguments = ["-NativeElements", "1", "-NativeGameQuery", "route=K3&station=옥수&dir=1"]
        app.launch()
        app.fillScreen()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 90))
        try inspect("start")
        tap("역번호 검색")
        try inspect("search")
        tap("닫기")
        tap("설정")
        try inspect("settings")
        // Switches tell whether they are on.
        for name in ["지형", "도로", "제동 보조"] {
            let found = app.descendants(matching: .any).matching(NSPredicate(format: "label == %@ AND value IN {'켬', '끔'}", name))
            XCTAssertTrue(found.firstMatch.exists, name)
        }
        let roads = app.descendants(matching: .any).matching(NSPredicate(format: "label == '도로'")).firstMatch
        let before = roads.value as? String
        for wanted in [before == "켬" ? "끔" : "켬", before] {
            roads.tap()
            sleep(1)
            XCTAssertEqual(roads.value as? String, wanted)
        }
        // A finger that misses the small cross a little closes it all the same.
        button("닫기").coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).withOffset(CGVector(dx: -18, dy: 0)).tap()
        XCTAssertTrue(button("직접 운전").waitForExistence(timeout: 10))
        tap("직접 운전")
        XCTAssertTrue(button("문 닫기").waitForExistence(timeout: 180))
        sleep(3)
        try inspect("trip")
        tap("메뉴")
        try inspect("menu")
        tap("일시 정지")
        try inspect("pause")
    }
}
