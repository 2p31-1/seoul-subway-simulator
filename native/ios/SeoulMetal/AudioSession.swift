import AVFoundation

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
/// Pure state machine behind AudioSession (no AVAudioSession calls), so
/// its transitions can be checked on their own.
///
/// Every activation request carries a generation number. Interruption
/// start, a media-services reset, deactivation and every newer request
/// advance the generation, so a completion of an earlier request is
/// ignored: an activate still in flight when a call begins can no longer
/// clear `interrupted` and switch the engine back on.
struct AudioActivationState: Equatable {
    private(set) var interrupted = false
    /// The scene wants an active session (between activate() and
    /// deactivate()). An interruption that ends while the app is in the
    /// background must not reactivate: an ambient app cannot activate in
    /// the background and the attempt only fails.
    private(set) var wantsActive = false
    private(set) var generation = 0

    /// Returns the generation of the activation request to issue.
    mutating func activate() -> Int {
        wantsActive = true
        generation += 1
        return generation
    }

    /// Returns the generation of the deactivation request to issue.
    mutating func deactivate() -> Int {
        wantsActive = false
        generation += 1
        return generation
    }

    /// Invalidates every earlier request and completion.
    mutating func interruptionBegan() {
        interrupted = true
        generation += 1
    }

    /// Returns a reactivation request's generation, or nil when the scene
    /// does not want audio (background).
    mutating func interruptionEnded() -> Int? {
        interrupted = false
        guard wantsActive else { generation += 1; return nil }
        generation += 1
        return generation
    }

    /// All session state was lost: earlier requests are void; reactivate
    /// only if the scene still wants audio.
    mutating func mediaServicesReset() -> Int? {
        generation += 1
        guard wantsActive else { return nil }
        generation += 1
        return generation
    }

    /// Applies a finished request. Returns true when the engine may resume
    /// (an activation of the current generation succeeded while an
    /// interruption was still recorded — its "ended" notice is not always
    /// delivered, e.g. after a call that ended in the background).
    mutating func completed(generation g: Int, active: Bool, ok: Bool) -> Bool {
        guard g == generation, active, ok, wantsActive, interrupted else { return false }
        interrupted = false
        return true
    }
}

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

    /// Reports whether the engine may run audio now.
    var onAvailabilityChange: ((Bool) -> Void)?
    var interrupted: Bool { state.interrupted }
    private var state = AudioActivationState()
    private var observers: [NSObjectProtocol] = []
    /// The category is set once (again only after a media-services reset).
    private var configured = false
    private let activator = SessionActivator()

    private init() {
        let nc = NotificationCenter.default
        let session = AVAudioSession.sharedInstance()
        observers.append(nc.addObserver(forName: AVAudioSession.interruptionNotification, object: session, queue: .main) { [weak self] n in
            let raw = (n.userInfo?[AVAudioSessionInterruptionTypeKey] as? NSNumber)?.uintValue
            let options = (n.userInfo?[AVAudioSessionInterruptionOptionKey] as? NSNumber)?.uintValue ?? 0
            MainActor.assumeIsolated { self?.interruption(raw.flatMap(AVAudioSession.InterruptionType.init(rawValue:)), options: options) }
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
        configure()
        issue(active: true, generation: state.activate())
    }

    /// Call when the scene enters the background; lets other apps' audio
    /// return to full volume.
    func deactivate() {
        issue(active: false, generation: state.deactivate())
    }

    private func issue(active: Bool, generation g: Int) {
        guard !Self.silenced else {
            finished(generation: g, active: active, ok: true, error: nil)
            return
        }
        activator.request(active: active) { [weak self] ok, error in
            DispatchQueue.main.async {
                MainActor.assumeIsolated { self?.finished(generation: g, active: active, ok: ok, error: error) }
            }
        }
    }

    private func finished(generation g: Int, active: Bool, ok: Bool, error: String?) {
        if let error {
            NSLog("SeoulMetal audio %@ failed: %@", active ? "activate" : "deactivate", error)
        }
        if state.completed(generation: g, active: active, ok: ok) {
            onAvailabilityChange?(true)
        }
    }

    private func interruption(_ type: AVAudioSession.InterruptionType?, options: UInt) {
        switch type {
        case .began:
            state.interruptionBegan()
            activator.cancelPending()
            onAvailabilityChange?(false)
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
                let finish: @Sendable (Bool, Error?) -> Void = { [queue] ok, error in
                    done(ok, error?.localizedDescription)
                    queue.resume()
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
