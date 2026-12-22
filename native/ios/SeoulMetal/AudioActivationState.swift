import Foundation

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

    /// The system took the session. Invalidates every earlier request and
    /// completion.
    ///
    /// `doubtful`: perhaps nothing has the sound now and nobody will tell
    /// that it is free again. The notice comes late when the app was
    /// suspended, even after it has become active and has its session, and
    /// headphones which go away are announced like a call. Returns a request
    /// then, and only if it fails is the sound really taken.
    mutating func interruptionBegan(doubtful: Bool = false) -> Int? {
        generation += 1
        interrupted = true
        failures = 0
        return doubtful && wantsActive ? generation : nil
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

    /// Activations in a row which failed.
    private(set) var failures = 0

    enum Outcome: Equatable {
        /// An earlier request, or a deactivation.
        case ignored
        /// The engine may play. Also when an interruption was recorded: its
        /// "ended" notice is not always delivered, e.g. after a call that
        /// ended in the background.
        case playing
        /// Something else has the sound, e.g. a call. Do not ask again and
        /// again: its end does, or the player who comes back to the game.
        case taken
        /// Ask again after so many seconds.
        case retry(Double)
    }

    /// Applies a finished request.
    mutating func completed(generation g: Int, active: Bool, ok: Bool) -> Outcome {
        guard g == generation, active, wantsActive else { return .ignored }
        if ok {
            interrupted = false
            failures = 0
            return .playing
        }
        guard !interrupted else { return .taken }
        failures += 1
        return .retry(min(8, 0.5 * pow(2, Double(failures - 1))))
    }

    /// The request that follows a failed one, unless something has happened
    /// since.
    mutating func retry(after g: Int) -> Int? {
        guard g == generation, wantsActive, !interrupted else { return nil }
        generation += 1
        return generation
    }
}
