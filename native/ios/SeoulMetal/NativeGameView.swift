import QuartzCore
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// The whole game drawn by the engine (native/metal/src/host/ios_app.rs).
/// UIKit supplies the layer, fingers, keys, the system keyboard and the
/// accessibility tree; nothing about the game is decided here.
final class NativeGameView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }

    struct Field: Decodable, Equatable {
        var kind: String
        var value: String
        var rect: [CGFloat]
    }
    struct State: Decodable {
        var screen = ""
        var stage: String?
        var field: Field?
        /// auto, landscape or portrait. Empty until the engine has read its
        /// settings.
        var turn = ""
        var error: String?
        var fault: String?
        var faults = 0
        var link: String?
        var links = 0
        /// `picture` or `preset` to choose one, or a file to hand on.
        var file: String?
        var files = 0
        /// What the engine knows about its sound, in the debug mode.
        var sound: String?
    }
    private struct Report: Decodable { var state: State }
    private struct Element: Decodable {
        var id: UInt32
        var kind: String
        var label: String
        var value: String?
        var rect: [CGFloat]
        var disabled: Bool?
        var on: Bool?
        var hidden: Bool?
    }

    /// Called on the main thread when the screen, the trip or an error changes.
    var onState: ((State) -> Void)?
    /// The player wants the screen to follow the device, or to stay one way.
    var onTurn: ((String) -> Void)?
    /// The player asks for a web page or a text of the bundle.
    var onLink: ((String) -> Void)?
    /// The player wants to choose a file, or to hand one on.
    var onFile: ((String) -> Void)?
    /// A scene did not open, with what the engine knows about it.
    var onFault: ((String) -> Void)?
    private(set) var state = State()

    private var app: OpaquePointer?
    private var audible = true
    private var link: CADisplayLink?
    private var fingers: [ObjectIdentifier: UInt32] = [:]
    private var nextFinger: UInt32 = 1
    private let keyboard = FieldProxy()
    private var elements: [UIAccessibilityElement] = []
    private var describing = false
    /// The system keyboard on the screen.
    private var keyboardFrame = CGRect.zero
    private let query: String

    init(query: String) {
        self.query = query
        super.init(frame: .zero)
        backgroundColor = .black
        isMultipleTouchEnabled = true
        isOpaque = true
        accessibilityIdentifier = "seoul.native"
        keyboard.onChange = { [weak self] text in
            guard let self else { return }
            text.withCString { seoul_metal_app_set_field(self.app, $0) }
        }
        keyboard.onEnd = { [weak self] in seoul_metal_app_end_editing(self?.app) }
        addSubview(keyboard)
        let wheel = UIPanGestureRecognizer(target: self, action: #selector(wheeled))
        wheel.allowedScrollTypesMask = .all
        wheel.allowedTouchTypes = []
        addGestureRecognizer(wheel)
        NotificationCenter.default.addObserver(self, selector: #selector(covered),
                                               name: UIResponder.keyboardWillChangeFrameNotification, object: nil)
        for name in [
            UIAccessibility.voiceOverStatusDidChangeNotification,
            UIAccessibility.switchControlStatusDidChangeNotification,
            UIAccessibility.reduceMotionStatusDidChangeNotification,
            UIAccessibility.darkerSystemColorsStatusDidChangeNotification,
        ] {
            NotificationCenter.default.addObserver(self, selector: #selector(assist), name: name, object: nil)
        }
    }

    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    deinit { seoul_metal_app_destroy(app) }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        link?.invalidate()
        link = nil
        guard window != nil else { return }
        let link = CADisplayLink(target: LinkTarget(self), selector: #selector(LinkTarget.tick))
        rate = 60
        ask(link)
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    /// Refreshes a second the link was last asked for.
    private var rate: Float = 60
    /// A screen with 120 Hz would get warm for little gain, unless every other
    /// picture is made and not drawn. No less than 60 either: the engine draws
    /// less before the system has to slow down.
    private func ask(_ link: CADisplayLink) {
        link.preferredFrameRateRange = CAFrameRateRange(minimum: rate, maximum: rate, preferred: rate)
    }
    private func keepRate() {
        guard let link, let screen = window?.windowScene?.screen else { return }
        let wanted = max(60, min(Float(seoul_metal_app_rate(app)), Float(screen.maximumFramesPerSecond)))
        guard wanted != rate else { return }
        rate = wanted
        ask(link)
    }

    /// CADisplayLink retains its target.
    private final class LinkTarget: NSObject {
        weak var view: NativeGameView?
        init(_ view: NativeGameView) { self.view = view }
        @MainActor @objc func tick(_ link: CADisplayLink) {
            guard let view else { return link.invalidate() }
            view.tick(link.targetTimestamp)
        }
    }

    // MARK: Size

    /// Pixels per point of the drawable: the panel's own, without the
    /// extra oversampling of the zoomed and Plus displays.
    private var density: CGFloat { window?.windowScene?.screen.nativeScale ?? traitCollection.displayScale }

    override func layoutSubviews() {
        super.layoutSubviews()
        resize()
    }
    override func safeAreaInsetsDidChange() {
        super.safeAreaInsetsDidChange()
        resize()
    }

    /// What the content keeps clear of. In a window on an iPad that is also
    /// the system's window controls at the top left, and the status bar when
    /// the window touches the top of the screen.
    private var edges: UIEdgeInsets {
        guard #available(iOS 26.0, *), let window, window.bounds.size != window.windowScene?.screen.bounds.size
        else { return safeAreaInsets }
        return edgeInsets(for: .safeArea(cornerAdaptation: .vertical))
    }

    /// What the engine knows. A layout comes with every change of the notice,
    /// too, and a new size makes the engine let go of all fingers.
    private var sent: (width: UInt32, height: UInt32, scale: CGFloat, edge: UIEdgeInsets) = (0, 0, 0, .zero)

    private func resize() {
        guard window != nil, bounds.width > 0, bounds.height > 0 else { return }
        let scale = density
        layer.contentsScale = scale
        let width = UInt32((bounds.width * scale).rounded()), height = UInt32((bounds.height * scale).rounded())
        let edge = edges
        if app == nil {
            open(width, height, scale)
        } else if (width, height, scale) != (sent.width, sent.height, sent.scale) || edge != sent.edge {
            seoul_metal_app_resize(app, width, height, Float(scale), Float(edge.top), Float(edge.left),
                                   Float(edge.bottom), Float(edge.right))
        }
        sent = (width, height, scale, edge)
        cover()
    }

    private func open(_ width: UInt32, _ height: UInt32, _ scale: CGFloat) {
        let resources = Bundle.main.resourcePath ?? Bundle.main.bundlePath
        let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
        let edge = edges
        let options: [String: Any] = [
            "resources": resources,
            "settings": support?.appendingPathComponent("settings.json").path ?? "",
            "query": query,
            "width": width, "height": height, "scale": Double(scale),
            "insets": [edge.top, edge.right, edge.bottom, edge.left].map(Double.init),
            "silent": AudioSession.silenced,
            "measure": UserDefaults.standard.double(forKey: "NativeGameSeconds") > 0,
        ]
        guard let json = try? JSONSerialization.data(withJSONObject: options),
              let text = String(data: json, encoding: .utf8) else { return }
        // Until a picture of the new size is there, a turned screen shows a
        // part of the old one in its right proportions.
        layer.contentsGravity = .resizeAspectFill
        app = text.withCString { seoul_metal_app_create(Unmanaged.passUnretained(layer).toOpaque(), $0) }
        giveWaiting()
        if app == nil {
            state.error = "화면을 만들지 못했습니다."
            onState?(state)
        }
        assist()
        if !audible { seoul_metal_app_set_audible(app, false) }
    }

    /// A new engine with the start screen, in place of one that has ended.
    /// The settings are kept, the trip is not.
    func reopen() {
        keyboard.show(nil)
        seoul_metal_app_destroy(app)
        app = nil
        state = State()
        describing = false
        elements = []
        releaseFingers()
        resize()
    }

    // MARK: Frames

    private func tick(_ time: CFTimeInterval) {
        guard app != nil else { return }
        brighten()
        seoul_metal_app_frame(app, time)
        keepRate()
        pulse(seoul_metal_app_haptic(app))
        let news = seoul_metal_app_news(app)
        if news & UInt32(SEOUL_METAL_APP_STATE) != 0 { readState() }
        if news & UInt32(SEOUL_METAL_APP_ELEMENTS) != 0 { readElements() }
    }

    /// How many times as bright as white the display was last known to be, now
    /// and at best.
    private var headroom: (now: Float, most: Float) = (0, 0)
    private func brighten() {
        guard let screen = window?.windowScene?.screen else { return }
        let room = (now: Float(screen.currentEDRHeadroom), most: Float(screen.potentialEDRHeadroom))
        guard abs(room.now - headroom.now) > 0.02 || room.most != headroom.most else { return }
        headroom = room
        seoul_metal_app_set_headroom(app, room.now, room.most)
    }

    // MARK: Haptics

    private let step = UISelectionFeedbackGenerator()
    private let neutral = UIImpactFeedbackGenerator(style: .rigid)
    private let emergency = UINotificationFeedbackGenerator()

    /// The lever has a detent at every step; N and the emergency brake feel
    /// different. The system setting for haptics applies.
    private func pulse(_ kind: UInt32) {
        switch kind {
        case 1: step.selectionChanged()
        case 2: neutral.impactOccurred()
        case 3: emergency.notificationOccurred(.warning)
        default: return
        }
        step.prepare()
    }

    func setActive(_ active: Bool) {
        if !active { releaseFingers() }
        seoul_metal_app_set_active(app, active)
    }

    /// A call or an alarm takes only the sound.
    func setAudible(_ audible: Bool) {
        self.audible = audible
        seoul_metal_app_set_audible(app, audible)
    }

    /// The system wants memory back.
    func lowMemory() { seoul_metal_app_low_memory(app) }

    private func json(_ get: (UnsafeMutablePointer<CChar>?, Int) -> Int) -> Data {
        var buffer = [CChar](repeating: 0, count: 16384)
        var length = get(&buffer, buffer.count)
        // It can grow between the calls.
        while length >= buffer.count {
            buffer = [CChar](repeating: 0, count: length + 4096)
            length = get(&buffer, buffer.count)
        }
        return buffer.withUnsafeBytes { Data($0.prefix(length)) }
    }

    /// Files for an engine which has not started yet.
    private var waiting: [(URL, Bool)] = []
    /// A copy of a file: `asked` for by the engine, or sent to the app.
    func give(_ file: URL, asked: Bool) {
        guard app != nil else { return waiting.append((file, asked)) }
        file.path.withCString { seoul_metal_app_file(app, $0, asked) }
    }
    private func giveWaiting() {
        guard app != nil, !waiting.isEmpty else { return }
        let files = waiting
        waiting = []
        files.forEach { give($0.0, asked: $0.1) }
    }

    /// State and timings as the engine reports them.
    func report() -> String {
        String(data: json { seoul_metal_app_state_json(app, $0, $1) }, encoding: .utf8) ?? "{}"
    }

    private func readState() {
        guard let report = try? JSONDecoder().decode(Report.self, from: json { seoul_metal_app_state_json(app, $0, $1) })
        else { return }
        let before = state
        state = report.state
        if before.turn != state.turn, !state.turn.isEmpty { onTurn?(state.turn) }
        if before.links != state.links, let link = state.link { onLink?(link) }
        if before.files != state.files, let file = state.file { onFile?(file) }
        if before.faults != state.faults, let fault = state.fault { onFault?(fault) }
        if before.field != state.field { keyboard.show(state.field) }
        if before.sound != state.sound { tell() }
        if (before.screen, before.stage, before.error) != (state.screen, state.stage, state.error) { onState?(state) }
    }

    /// The state of the sound below the readings of the engine, for reports
    /// from testers.
    private var notice: UILabel?
    private func tell() {
        guard let sound = state.sound, !sound.isEmpty else {
            notice?.removeFromSuperview()
            notice = nil
            return
        }
        let label = notice ?? {
            let label = UILabel()
            label.numberOfLines = 0
            label.font = .systemFont(ofSize: 9, weight: .medium)
            label.textColor = UIColor(red: 0.53, green: 0.92, blue: 0.78, alpha: 1)
            label.backgroundColor = UIColor(white: 0, alpha: 0.45)
            // Only the interface tests read it.
            label.isAccessibilityElement = AudioSession.hushed
            label.accessibilityIdentifier = "sound"
            addSubview(label)
            return label
        }()
        notice = label
        label.text = "\(AudioSession.shared.describe())\n\(sound)"
        let room = bounds.inset(by: safeAreaInsets)
        if AudioSession.hushed { NSLog("SeoulMetal sound: %@", label.text ?? "") }
        let size = label.sizeThatFits(CGSize(width: room.width * 0.6, height: .infinity))
        label.frame = CGRect(x: room.minX + 12, y: room.minY + (bounds.width > bounds.height ? 150 : 215), width: size.width, height: size.height)
    }

    // MARK: Fingers

    private func send(_ phase: UInt32, _ touches: Set<UITouch>, _ event: UIEvent?) {
        for touch in touches {
            let key = ObjectIdentifier(touch)
            if phase == SEOUL_METAL_POINTER_DOWN {
                fingers[key] = nextFinger
                nextFinger = nextFinger % 1_000_000 + 1
            }
            guard let id = fingers[key] else { continue }
            let at = touch.location(in: self)
            seoul_metal_app_touch(app, phase, id, Float(at.x), Float(at.y), touch.timestamp)
            if phase == SEOUL_METAL_POINTER_UP || phase == SEOUL_METAL_POINTER_CANCEL { fingers[key] = nil }
        }
    }
    private func releaseFingers() {
        // The engine lets go of them by itself when it is deactivated.
        fingers.removeAll()
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        if !keyboard.isFirstResponder { becomeFirstResponder() }
        send(SEOUL_METAL_POINTER_DOWN, touches, event)
    }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        send(SEOUL_METAL_POINTER_MOVE, touches, event)
    }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        send(SEOUL_METAL_POINTER_UP, touches, event)
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        send(SEOUL_METAL_POINTER_CANCEL, touches, event)
    }

    /// Trackpad and mouse wheel. Fingers scroll inside the engine.
    @objc private func wheeled(_ pan: UIPanGestureRecognizer) {
        let at = pan.location(in: self), by = pan.translation(in: self)
        pan.setTranslation(.zero, in: self)
        seoul_metal_app_wheel(app, Float(at.x), Float(at.y), Float(-by.x), Float(-by.y))
    }

    // MARK: Hardware keyboard

    override var canBecomeFirstResponder: Bool { true }

    private func keys(_ presses: Set<UIPress>, down: Bool) -> Set<UIPress> {
        presses.filter { press in
            guard let key = press.key else { return true }
            let flags = UInt32(HIDModifiers(key.modifierFlags).rawValue)
            return !key.characters.withCString {
                seoul_metal_app_key(app, UInt16(key.keyCode.rawValue), $0, down, flags)
            }
        }
    }
    override func pressesBegan(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = keys(presses, down: true)
        if !rest.isEmpty { super.pressesBegan(rest, with: event) }
    }
    override func pressesEnded(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = keys(presses, down: false)
        if !rest.isEmpty { super.pressesEnded(rest, with: event) }
    }
    override func pressesCancelled(_ presses: Set<UIPress>, with event: UIPressesEvent?) {
        let rest = keys(presses, down: false)
        if !rest.isEmpty { super.pressesCancelled(rest, with: event) }
    }

    /// The system keyboard or the time wheel comes, goes or changes. One that
    /// floats on an iPad covers nothing for good.
    @objc private func covered(_ note: Notification) {
        guard let end = note.userInfo?[UIResponder.keyboardFrameEndUserInfoKey] as? CGRect else { return }
        keyboardFrame = end
        cover()
    }
    private func cover() {
        guard let window, app != nil else { return }
        let over = bounds.intersection(convert(keyboardFrame, from: window.screen.coordinateSpace))
        let docked = !over.isEmpty && over.maxY > bounds.maxY - 1 && over.width > bounds.width * 0.9
        seoul_metal_app_set_keyboard(app, docked ? Float(over.height) : 0)
    }

    // MARK: Accessibility

    /// Interface tests ask for elements as VoiceOver does, but nothing tells
    /// the app that one runs.
    private static let tested = UserDefaults.standard.bool(forKey: "NativeElements")

    @objc private func assist() {
        let reader = UIAccessibility.isVoiceOverRunning || UIAccessibility.isSwitchControlRunning
        seoul_metal_app_set_comfort(app, UIAccessibility.isReduceMotionEnabled, reader,
                                    UIAccessibility.isDarkerSystemColorsEnabled)
        let wanted = Self.tested || reader
        guard wanted != describing else { return }
        describing = wanted
        if !wanted { elements = [] }
        seoul_metal_app_describe(app, wanted)
    }

    private func readElements() {
        guard let list = try? JSONDecoder().decode([Element].self, from: json { seoul_metal_app_elements_json(app, $0, $1) })
        else { return }
        // Keep the objects, so that the VoiceOver cursor stays where it is.
        var known = Dictionary(elements.compactMap { e in (e as? PageElement).map { ($0.node, $0) } }, uniquingKeysWith: { a, _ in a })
        let old = elements.map(ObjectIdentifier.init)
        elements = list.map { item in
            let e = known.removeValue(forKey: item.id) ?? PageElement(view: self, node: item.id)
            e.accessibilityLabel = item.label
            e.accessibilityValue = item.value
            e.accessibilityFrameInContainerSpace = CGRect(x: item.rect[0], y: item.rect[1], width: item.rect[2], height: item.rect[3])
            var traits: UIAccessibilityTraits = item.kind == "text" ? .staticText : item.kind == "link" ? .link : .button
            if item.kind == "range" { traits = .adjustable }
            if item.kind == "field" { traits = .searchField }
            if item.kind == "image" { traits = .image }
            // Switches tell whether they are on.
            if item.kind == "toggle" {
                traits = .toggleButton
                e.accessibilityValue = item.on == true ? "켬" : "끔"
            }
            e.typed = item.kind == "field" || item.kind == "time"
            if item.disabled == true { traits.insert(.notEnabled) }
            if item.on == true, item.kind != "toggle" { traits.insert(.selected) }
            e.accessibilityTraits = traits
            e.hidden = item.hidden == true
            return e
        }
        if old != elements.map(ObjectIdentifier.init) {
            UIAccessibility.post(notification: .layoutChanged, argument: nil)
        }
    }
    override var isAccessibilityElement: Bool { get { false } set {} }
    #if DEBUG
    private lazy var probe = PictureProbe(of: self)
    #endif
    /// The text field being edited stands in for its picture, so that
    /// assistive technology finds the keyboard's focus.
    override var accessibilityElements: [Any]? {
        get {
            #if DEBUG
            if PictureProbe.wanted { return elements + [probe] }
            #endif
            if AudioSession.hushed, let notice { return elements + [notice] }
            guard keyboard.isFirstResponder else { return elements }
            let at = keyboard.frame
            let under = elements.first {
                ($0 as? PageElement)?.typed == true && $0.accessibilityFrameInContainerSpace.intersects(at)
            }
            keyboard.accessibilityLabel = under?.accessibilityLabel
            return elements.map { $0 === under ? keyboard : $0 }
        }
        set {}
    }

    /// The lists scroll to what the cursor of VoiceOver reaches.
    fileprivate func show(_ element: UInt32) { seoul_metal_app_show(app, element) }

    /// A tap in the middle, as a finger would do it.
    fileprivate func activate(_ rect: CGRect) { tap(CGPoint(x: rect.midX, y: rect.midY)) }
    fileprivate func tap(_ point: CGPoint) {
        let time = CACurrentMediaTime(), id = nextFinger
        nextFinger = nextFinger % 1_000_000 + 1
        for phase in [SEOUL_METAL_POINTER_DOWN, SEOUL_METAL_POINTER_UP] {
            seoul_metal_app_touch(app, phase, id, Float(point.x), Float(point.y), time)
        }
    }

    /// The two-finger scrub of VoiceOver closes a sheet, as Escape does.
    override func accessibilityPerformEscape() -> Bool {
        let escape = UInt16(UIKeyboardHIDUsage.keyboardEscape.rawValue)
        _ = seoul_metal_app_key(app, escape, "", true, 0)
        return seoul_metal_app_key(app, escape, "", false, 0)
    }

    private final class PageElement: UIAccessibilityElement {
        let node: UInt32
        /// Scrolled out of view.
        var hidden = false
        /// The system's field stands in for it while it is edited.
        var typed = false
        private weak var view: NativeGameView?
        init(view: NativeGameView, node: UInt32) {
            self.node = node
            self.view = view
            super.init(accessibilityContainer: view)
        }
        override func accessibilityElementDidBecomeFocused() {
            if hidden { view?.show(node) }
        }
        override func accessibilityActivate() -> Bool {
            // A finger there would press what covers it.
            if hidden {
                view?.show(node)
                return false
            }
            view?.activate(accessibilityFrameInContainerSpace)
            return view != nil
        }
        override func accessibilityIncrement() { move(0.1) }
        override func accessibilityDecrement() { move(-0.1) }
        /// Press a slider a tenth further along than its value.
        private func move(_ by: CGFloat) {
            guard let text = accessibilityValue, let value = Double(text.trimmingCharacters(in: ["%"])) else { return }
            let rect = accessibilityFrameInContainerSpace
            // Half a thumb from either end.
            let room = rect.insetBy(dx: min(8, rect.width / 4), dy: 0)
            let share = min(1, max(0, (text.hasSuffix("%") ? value / 100 : value) + by))
            view?.tap(CGPoint(x: room.minX + room.width * share, y: rect.midY))
        }
    }
}

/// Brings up the system keyboard for the page's focused field. It has the
/// same content, so composition (Hangul), correction and dictation work as
/// in any text field; the engine draws what comes out.
private final class FieldProxy: UITextField, UITextFieldDelegate {
    var onChange: ((String) -> Void)?
    var onEnd: (() -> Void)?
    private var shown: NativeGameView.Field?
    private let clock = UIDatePicker()
    private var closing = false

    init() {
        super.init(frame: .zero)
        // Hidden views and those without interaction cannot become first
        // responder. Touches go to the game, see point(inside:).
        alpha = 0.02
        textColor = .clear
        tintColor = .clear
        autocorrectionType = .no
        autocapitalizationType = .none
        spellCheckingType = .no
        returnKeyType = .done
        delegate = self
        addTarget(self, action: #selector(edited), for: .editingChanged)
        clock.datePickerMode = .time
        clock.preferredDatePickerStyle = .wheels
        clock.locale = Locale(identifier: "en_GB") // 24 hours
        clock.addTarget(self, action: #selector(turned), for: .valueChanged)
    }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    override func point(inside _: CGPoint, with _: UIEvent?) -> Bool { false }

    func show(_ field: NativeGameView.Field?) {
        guard let field else {
            shown = nil
            if isFirstResponder {
                closing = true
                resignFirstResponder()
                closing = false
                superview?.becomeFirstResponder()
            }
            return
        }
        let same = shown?.kind == field.kind && shown?.rect == field.rect && isFirstResponder
        shown = field
        if field.rect.count == 4 {
            frame = CGRect(x: field.rect[0], y: field.rect[1], width: field.rect[2], height: field.rect[3])
        }
        // What came back may be older than what was typed since.
        if same { return }
        text = field.value
        let time = field.kind == "time"
        inputView = time ? clock : nil
        if time, let date = Self.format.date(from: field.value) { clock.date = date }
        if isFirstResponder { reloadInputViews() } else { becomeFirstResponder() }
    }

    private static let format: DateFormatter = {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.dateFormat = "HH:mm"
        return f
    }()
    @objc private func turned() {
        let time = Self.format.string(from: clock.date)
        // The picture of the engine shows it, but VoiceOver reads this field.
        text = time
        onChange?(time)
    }
    @objc private func edited() { onChange?(text ?? "") }
    func textFieldShouldReturn(_: UITextField) -> Bool { resignFirstResponder(); return false }
    func textFieldDidEndEditing(_: UITextField) { if !closing { shown = nil; onEnd?() } }
}
