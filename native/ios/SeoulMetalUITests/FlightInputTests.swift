import XCTest

/// 비행 (macOS 9 free / 0 flight, WASD, E·Space up, Q·Shift down, + - and
/// wheel speed, R reset, mouse look; keys may be held together).
final class FlightInputTests: SeoulUITestCase {
    func eye() -> [Double] { state.vector("eye") }

    func distance(_ a: [Double], _ b: [Double]) -> Double {
        guard a.count == 3, b.count == 3 else { return 0 }
        return sqrt(zip(a, b).map { ($0 - $1) * ($0 - $1) }.reduce(0, +))
    }

    func testFlightControlsAppearOnlyInFlyingViews() {
        launch(view: .cab)
        XCTAssertFalse(element(AXID.Flight.stick).isHittable, "운전실에서 비행 스틱이 보이면 안 됨")
        for camera in [AXID.Camera.free, .flight] {
            select(camera)
            for id in [AXID.Flight.stick, AXID.Flight.up, AXID.Flight.down,
                       AXID.Flight.speedUp, AXID.Flight.speedDown] {
                XCTAssertTrue(element(id).waitForExistence(timeout: 2) && element(id).isHittable,
                              "\(camera.rawValue): \(id)")
            }
            // Flying keeps the driving safety control on screen.
            XCTAssertTrue(element(AXID.Drive.emergency).isHittable)
        }
    }

    func testStickMovesAndReleaseStops() {
        launch(view: .flight)
        let stick = element(AXID.Flight.stick)
        let center = stick.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        let forward = stick.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.0))
        let p0 = eye()
        center.press(forDuration: 0.05, thenDragTo: forward, withVelocity: .default, thenHoldForDuration: 1.2)
        let p1 = waitFor("스틱 전진 이동") { self.distance($0.vector("eye"), p0) > 1 }.vector("eye")
        // After the finger lifts the camera must not keep drifting.
        RunLoop.current.run(until: Date().addingTimeInterval(0.4))
        let p2 = eye()
        RunLoop.current.run(until: Date().addingTimeInterval(1.0))
        XCTAssertLessThan(distance(eye(), p2), 0.05, "손을 뗀 뒤 표류")
        XCTAssertGreaterThan(distance(p1, p0), 1)
    }

    func testAscendDescendAndSpeed() {
        launch(view: .flight)
        let y0 = eye()[1]
        hold(AXID.Flight.up, seconds: 1.0)
        let y1 = waitFor("상승") { $0.vector("eye").count == 3 && $0.vector("eye")[1] > y0 + 0.5 }.vector("eye")[1]
        hold(AXID.Flight.down, seconds: 1.0)
        waitFor("하강") { $0.vector("eye").count == 3 && $0.vector("eye")[1] < y1 - 0.5 }

        let v0 = state.double("flightSpeed")!
        tap(AXID.Flight.speedUp)
        let v1 = waitFor("속도 증가") { ($0.double("flightSpeed") ?? 0) > v0 }.double("flightSpeed")!
        tap(AXID.Flight.speedDown)
        waitFor("속도 감소") { ($0.double("flightSpeed") ?? .infinity) < v1 }
    }

    /// In free/flight views pinch is the wheel: it changes flight speed.
    func testPinchChangesFlightSpeed() {
        launch(view: .flight)
        let v0 = state.double("flightSpeed")!
        let scene = sceneArea()
        scene.pinch(withScale: 2, velocity: 2)
        let v1 = waitFor("핀치 벌림 = 속도 증가") { ($0.double("flightSpeed") ?? 0) > v0 }.double("flightSpeed")!
        scene.pinch(withScale: 0.4, velocity: -2)
        waitFor("핀치 오므림 = 속도 감소") { ($0.double("flightSpeed") ?? .infinity) < v1 }
    }

    func testLookDragWhileFlying() {
        launch(view: .free)
        let yaw = state.double("yaw")!
        let look = element(AXID.look)
        look.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: 0.25))
            .press(forDuration: 0.05, thenDragTo: look.coordinate(withNormalizedOffset: CGVector(dx: 0.75, dy: 0.25)))
        waitFor("비행 중 시선") { abs(($0.double("yaw") ?? yaw) - yaw) > Deg.moved }
    }

    func testCameraResetInFlightReturnsToStart() {
        launch(view: .flight)
        let p0 = eye()
        hold(AXID.Flight.up, seconds: 1.0)
        waitFor("이동") { self.distance($0.vector("eye"), p0) > 0.5 }
        tap(AXID.Drive.cameraReset)
        waitFor("비행 시점 초기화") { self.distance($0.vector("eye"), p0) < 0.5 }
    }

    /// The stick, ascend button and look surface must accept three fingers at
    /// once (macOS: W+D+Space held together with mouse look).
    ///
    /// XCUITest has no public API for independent concurrent touches:
    /// every gesture call is synchronous and `pinch`/`rotate`/`twoFingerTap`
    /// drive two fingers on a single element. The XCUIAutomation headers of
    /// Xcode 27.2 add VoiceOver automation but no multi-path touch events.
    /// Verify with the app's unit test of the touch router and the device
    /// checklist in TESTING.md (F-SIM-1 … F-SIM-4).
    func testSimultaneousStickAscendAndLook() throws {
        throw XCTSkip("XCUITest는 서로 다른 요소에 대한 동시 독립 터치를 합성할 수 없음. TESTING.md F-SIM 수동 점검과 터치 라우터 단위 시험으로 검증.")
    }

    /// What XCUITest can check: a held stick does not block the next control
    /// and no stale movement survives the gesture that ended.
    func testSequentialInputsDoNotLeaveStuckAxes() {
        launch(view: .flight)
        let stick = element(AXID.Flight.stick)
        stick.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
            .press(forDuration: 0.05,
                   thenDragTo: stick.coordinate(withNormalizedOffset: CGVector(dx: 1.0, dy: 0.5)),
                   withVelocity: .fast, thenHoldForDuration: 0.5)
        hold(AXID.Flight.up, seconds: 0.5)
        element(AXID.look).pinch(withScale: 1.4, velocity: 1)
        RunLoop.current.run(until: Date().addingTimeInterval(0.4))
        let p = eye()
        RunLoop.current.run(until: Date().addingTimeInterval(1.0))
        XCTAssertLessThan(distance(eye(), p), 0.05, "입력이 끝난 뒤 축이 남아 있음")
    }
}
