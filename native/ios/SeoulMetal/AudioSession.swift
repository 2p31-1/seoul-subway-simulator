import AVFoundation
import UIKit

/// AVAudioSession policy for the simulator sound.
/// - `.ambient`: obeys the Ring/Silent switch and the lock screen, and mixes
///   with the user's music instead of stopping it — a driving sim is not a
///   media player, and silent mode must mean silent.
/// - Interruptions (calls, Siri, alarms) pause the trip and hold the sound.
///   The screen stays alive, so that the player can go on in silence. The
///   sound returns when the interruption ends.
/// - Activation and deactivation never block the main thread (they can take
///   a noticeable time and the system warns about calling them there): they
///   run in request order off the main thread, and only the latest request
///   is carried out (activate → deactivate in quick succession ends
///   deactivated). Callers keep the same synchronous-looking API.
@MainActor
final class AudioSession {
    static let shared = AudioSession()

    /// Same rule as `silenced()` in native/metal/src/audio.rs: the simulator
    /// plays through the Mac's speakers, so the session stays untouched there
    /// unless SEOUL_AUDIO=1. SEOUL_MUTE=1 silences any platform.
    static let silenced: Bool = {
        let env = ProcessInfo.processInfo.environment
        func on(_ name: String) -> Bool { env[name].map { !$0.isEmpty && $0 != "0" } ?? false }
        #if targetEnvironment(simulator)
        return on("SEOUL_MUTE") || !on("SEOUL_AUDIO")
        #else
        return on("SEOUL_MUTE")
        #endif
    }()

    /// SEOUL_AUDIO=quiet: everything runs, but the device gets zeros.
    static let hushed = ProcessInfo.processInfo.environment["SEOUL_AUDIO"] == "quiet"

    /// Reports whether the engine may run audio now.
    var onAvailabilityChange: ((Bool) -> Void)?
    var interrupted: Bool { state.interrupted }
    private var state = AudioActivationState()
    private var observers: [NSObjectProtocol] = []
    /// The category is set once (again only after a media-services reset).
    private var configured = false
    private let activator = SessionActivator()
    /// When the app last came to the front.
    private var asked = -Double.infinity

    private init() {
        let nc = NotificationCenter.default
        let session = AVAudioSession.sharedInstance()
        observers.append(nc.addObserver(forName: AVAudioSession.interruptionNotification, object: session, queue: .main) { [weak self] n in
            let raw = (n.userInfo?[AVAudioSessionInterruptionTypeKey] as? NSNumber)?.uintValue
            let reason = (n.userInfo?[AVAudioSessionInterruptionReasonKey] as? NSNumber)?.uintValue ?? 0
            MainActor.assumeIsolated { self?.interruption(raw.flatMap(AVAudioSession.InterruptionType.init(rawValue:)), reason: reason) }
        })
        #if DEBUG
        // The simulator has no calls: interface tests announce one.
        for name in ["began", "ended"] {
            let center = CFNotificationCenterGetDarwinNotifyCenter()
            CFNotificationCenterAddObserver(center, nil, { _, _, name, _, _ in
                let type: AVAudioSession.InterruptionType = (name?.rawValue as String?)?.hasSuffix("began") == true ? .began : .ended
                NotificationCenter.default.post(name: AVAudioSession.interruptionNotification, object: AVAudioSession.sharedInstance(),
                                                userInfo: [AVAudioSessionInterruptionTypeKey: NSNumber(value: type.rawValue)])
            }, "org.seoulsubwaysimulator.call.\(name)" as CFString, nil, .deliverImmediately)
        }
        #endif
        if #available(iOS 27.0, *) {
            // What replaces the notice above, which still comes first. In
            // case it does not: the system took the session all the same.
            observers.append(nc.addObserver(forName: AVAudioSession.didBecomeInactiveNotification, object: session, queue: .main) { [weak self] n in
                let context = n.userInfo?[AVAudioSession.deactivationContextKey] as? AVAudioSession.DeactivationContext
                guard context?.source == .system else { return }
                MainActor.assumeIsolated { self?.missed() }
            })
            observers.append(nc.addObserver(forName: AVAudioSession.resumptionRecommendationNotification, object: session, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated {
                    guard let self, self.state.interrupted else { return }
                    self.interruption(.ended, reason: 0)
                }
            })
        }
        observers.append(nc.addObserver(forName: AVAudioSession.mediaServicesWereResetNotification, object: session, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                // Every session setting is lost: set the category again.
                self.configured = false
                self.configure()
                let g = self.state.mediaServicesReset()
                self.activator.cancelPending()
                if let g { self.issue(active: true, generation: g) }
            }
        })
    }

    /// Sets the category. Idempotent: repeated calls do nothing. Stays
    /// synchronous and cheap so the category is in place before the engine
    /// creates its audio output (SceneDelegate calls this at connect time).
    func configure() {
        guard !configured, !Self.silenced else { return }
        do {
            try AVAudioSession.sharedInstance().setCategory(.ambient, mode: .default, options: [.mixWithOthers])
            configured = true
        } catch {
            NSLog("SeoulMetal audio category failed: %@", error.localizedDescription)
        }
    }

    /// Call when the scene becomes active. Returns at once; the activation
    /// completes off the main thread. An ambient session also starts by
    /// itself when the engine begins output, so audio is not held back.
    func activate() {
        asked = ProcessInfo.processInfo.systemUptime
        configure()
        issue(active: true, generation: state.activate())
    }

    /// Call when the scene enters the background; lets other apps' audio
    /// return to full volume. The system may suspend the app at any time from
    /// then on: ask for the time this takes, or the session is cut off later.
    func deactivate() {
        let app = UIApplication.shared
        var task = UIBackgroundTaskIdentifier.invalid
        let end: @MainActor @Sendable () -> Void = {
            guard task != .invalid else { return }
            app.endBackgroundTask(task)
            task = .invalid
        }
        task = app.beginBackgroundTask(withName: "audio session", expirationHandler: end)
        issue(active: false, generation: state.deactivate(), done: end)
    }

    /// The player goes on with the trip although an interruption has not
    /// ended as far as one knows. Perhaps nobody told.
    func resume() {
        if state.interrupted { activate() }
    }

    /// For the information on the screen.
    private var last = "요청 전"
    /// Interruptions so far and the latest one. `last` soon tells of the
    /// request which follows.
    private var notices = (count: 0, latest: "")
    func describe() -> String {
        let session = AVAudioSession.sharedInstance()
        let outputs = session.currentRoute.outputs.map(\.portType.rawValue).joined(separator: ",")
        let taken = notices.count == 0 ? "" : " · 중단 \(notices.count)번(\(notices.latest))"
        return "세션 \(last)\(state.interrupted ? ", 다른 소리가 사용 중" : "")\(taken) · \(outputs.isEmpty ? "출력 없음" : outputs) · 음량 \(Int(session.outputVolume * 100))%"
    }

    private func issue(active: Bool, generation g: Int, done: (@MainActor () -> Void)? = nil) {
        guard !Self.silenced else {
            finished(generation: g, active: active, ok: true, error: nil)
            done?()
            return
        }
        activator.request(active: active) { [weak self] ok, error in
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    self?.finished(generation: g, active: active, ok: ok, error: error)
                    done?()
                }
            }
        }
    }

    private func finished(generation g: Int, active: Bool, ok: Bool, error: String?) {
        if let error {
            NSLog("SeoulMetal audio %@ failed: %@", active ? "activate" : "deactivate", error)
        }
        if ok || error != nil { last = (active ? "켜기 " : "끄기 ") + (ok ? "됨" : "실패") }
        switch state.completed(generation: g, active: active, ok: ok) {
        case .ignored:
            break
        case .playing:
            onAvailabilityChange?(true)
        case .taken:
            onAvailabilityChange?(false)
        case .retry(let seconds):
            Task { @MainActor [weak self] in
                try? await Task.sleep(for: .seconds(seconds))
                guard let self, let g = self.state.retry(after: g) else { return }
                self.issue(active: true, generation: g)
            }
        }
    }

    /// The session is off. Ask for it, unless the usual notice comes yet.
    private func missed() {
        let before = state
        Task { @MainActor [weak self] in
            try? await Task.sleep(for: .milliseconds(300))
            guard let self, self.state == before, before.wantsActive, !before.interrupted else { return }
            self.interruption(.began, reason: .max)
        }
    }

    private func interruption(_ type: AVAudioSession.InterruptionType?, reason: UInt) {
        switch type {
        case .began:
            // Any reason but another session: the app was suspended (told
            // only before iOS 16), the microphone or the output went away.
            let late = ProcessInfo.processInfo.systemUptime - asked < 3
            let g = state.interruptionBegan(doubtful: reason != 0 || late)
            notices = (notices.count + 1, "\(reason)\(late ? ", 돌아온 직후" : "")")
            last = "중단됨"
            activator.cancelPending()
            if let g { issue(active: true, generation: g) } else { onAvailabilityChange?(false) }
        case .ended:
            // Resume even without .shouldResume: an ambient session that was
            // cut by a call should come back once the call is over — but
            // only if the scene still wants audio (not in the background).
            let g = state.interruptionEnded()
            activator.cancelPending()
            if let g { issue(active: true, generation: g) }
            onAvailabilityChange?(true)
        default:
            break
        }
    }
}

/// Runs AVAudioSession activation changes one at a time on a private serial
/// queue, in request order. A request that is no longer the latest when its
/// turn comes is skipped (latest wins). On iOS 27+ the system's asynchronous
/// activate / deactivate is used and the queue waits for its completion
/// (suspend / resume, never blocking a thread); earlier versions call the
/// synchronous setActive on the queue, off the main thread.
private final class SessionActivator: @unchecked Sendable {
    private let queue = DispatchQueue(label: "org.seoulsubwaysimulator.audio-session", qos: .userInitiated)
    private let lock = NSLock()
    private var latest = 0

    /// Voids every request that has not started yet (it completes as
    /// skipped). One already running finishes; its result is then ignored
    /// by the generation check in AudioActivationState.
    func cancelPending() {
        lock.withLock { latest += 1 }
    }

    /// `done(ok, errorDescription)` is called on an arbitrary thread, also
    /// for a skipped request (ok = false, no error).
    func request(active: Bool, done: @escaping @Sendable (Bool, String?) -> Void) {
        let id = lock.withLock { latest += 1; return latest }
        queue.async { [self] in
            guard lock.withLock({ id == latest }) else { done(false, nil); return }
            let session = AVAudioSession.sharedInstance()
            if #available(iOS 27.0, *) {
                // Hold later requests until this one has completed.
                queue.suspend()
                let once = Once()
                let finish: @Sendable (Bool, Error?) -> Void = { [queue] ok, error in
                    guard once.first() else { return }
                    done(ok, error?.localizedDescription)
                    queue.resume()
                }
                // An answer that never comes, e.g. because the app was
                // suspended, must not hold back every later request.
                DispatchQueue.global().asyncAfter(deadline: .now() + 5) {
                    finish(false, CocoaError(.userCancelled))
                }
                if active {
                    session.activate(options: [], completionHandler: finish)
                } else {
                    session.deactivate(options: [.notifyOthersOnDeactivation], completionHandler: finish)
                }
            } else {
                do {
                    if active {
                        try session.setActive(true)
                    } else {
                        try session.setActive(false, options: [.notifyOthersOnDeactivation])
                    }
                    done(true, nil)
                } catch {
                    done(false, error.localizedDescription)
                }
            }
        }
    }
}

private final class Once: @unchecked Sendable {
    private let lock = NSLock()
    private var over = false
    func first() -> Bool {
        lock.withLock {
            defer { over = true }
            return !over
        }
    }
}
