// The order of events around a call and an app that was away, without a
// phone: checks/audio-state.sh
import Foundation

/// The scene, the session and the engine as AudioSession.swift connects them.
/// A request is answered later, when `answer` is called.
struct Phone {
    var state = AudioActivationState()
    var audible = true
    var call = false
    var pending: [(Int, Bool)] = []
    var retries: [(Int, Double)] = []

    mutating func front() { pending.append((state.activate(), true)) }
    mutating func away() { pending.append((state.deactivate(), false)) }
    mutating func began(doubtful: Bool) {
        if let g = state.interruptionBegan(doubtful: doubtful) { pending.append((g, true)) } else { audible = false }
    }
    mutating func ended() {
        if let g = state.interruptionEnded() { pending.append((g, true)) }
        audible = true
    }
    mutating func resume() { if state.interrupted { front() } }
    mutating func answer(ok: Bool? = nil) {
        let all = pending
        pending = []
        for (g, active) in all {
            switch state.completed(generation: g, active: active, ok: ok ?? !call) {
            case .ignored: break
            case .playing: audible = true
            case .taken: audible = false
            case .retry(let s): retries.append((g, s))
            }
        }
    }
    mutating func wait() {
        let all = retries
        retries = []
        for (g, _) in all { if let g = state.retry(after: g) { pending.append((g, true)) } }
    }
}

var failures = 0
func check(_ ok: Bool, _ what: String) {
    print(ok ? "ok   \(what)" : "FAIL \(what)")
    if !ok { failures += 1 }
}
func started() -> Phone {
    var p = Phone()
    p.front()
    p.answer()
    return p
}

do { // The notice that the app was suspended, at any time around the return.
    for moment in 0..<3 {
        var p = started()
        p.away()
        p.answer()
        if moment == 0 { p.began(doubtful: true) }
        p.front()
        if moment == 1 { p.began(doubtful: true) }
        p.answer()
        if moment == 2 { p.began(doubtful: true) }
        p.answer()
        check(p.audible && !p.state.interrupted, "정지 알림, 시점 \(moment): 소리가 돌아옴")
    }
}
do { // A call, with and without its end.
    var p = started()
    p.call = true
    p.began(doubtful: false)
    check(!p.audible && p.pending.isEmpty, "통화 중에는 요청하지 않음")
    p.call = false
    p.ended()
    p.answer()
    check(p.audible && !p.state.interrupted, "통화가 끝나면 소리가 돌아옴")

    p.call = true
    p.began(doubtful: false)
    p.away()
    p.call = false
    p.front()
    p.answer()
    check(p.audible, "끝 알림 없이 돌아와도 소리가 돌아옴")
}
do { // Back to the game while the call goes on.
    var p = started()
    p.call = true
    p.began(doubtful: false)
    p.away()
    p.answer()
    p.front()
    p.answer()
    check(!p.audible && p.retries.isEmpty, "통화 중 복귀: 한 번만 요청하고 조용함")
    p.resume()
    p.answer()
    check(!p.audible && p.retries.isEmpty, "통화 중 계속 운행: 조용함")
    p.call = false
    p.resume()
    p.answer()
    check(p.audible, "끝 알림이 없어도 계속 운행을 누르면 소리가 돌아옴")
}
do { // A call at the very moment of the return.
    var p = started()
    p.away()
    p.answer()
    p.front()
    p.answer()
    p.call = true
    p.began(doubtful: true)
    p.answer()
    check(!p.audible && p.retries.isEmpty, "돌아온 직후의 진짜 통화는 통화로 봄")
    p.call = false
    p.ended()
    p.answer()
    check(p.audible, "그 통화가 끝나면 소리가 돌아옴")
}
do { // The session does not start at first.
    var p = Phone()
    p.front()
    var waits: [Double] = []
    for _ in 0..<7 {
        p.answer(ok: false)
        waits += p.retries.map(\.1)
        p.wait()
    }
    check(waits == [0.5, 1, 2, 4, 8, 8, 8], "실패하면 간격을 두고 다시 요청: \(waits)")
    p.answer(ok: true)
    check(p.audible && p.retries.isEmpty, "성공하면 그만둠")
    p.front()
    p.answer(ok: false)
    p.away()
    p.wait()
    check(!p.pending.contains { $0.1 }, "화면을 떠나면 다시 요청하지 않음")
}
do { // Twice to the front, and an old answer.
    var p = started()
    p.front()
    p.front()
    p.answer()
    check(p.audible && p.retries.isEmpty, "전경 복귀 두 번")
    p.front()
    p.away()
    p.answer()
    check(!p.state.wantsActive && p.retries.isEmpty, "늦은 답은 버림")
}
exit(failures == 0 ? 0 : 1)
