import Foundation
import UIKit
#if canImport(SeoulMetalCore)
import SeoulMetalCore
#endif

/// Carries commands from the engine to the hidden web view and scene packets
/// back (native/metal/src/host/ios_web.rs). One per process.
@MainActor
final class SceneFeed {
    private let host: SceneWebHost

    init(resources: URL, under view: UIView) {
        host = SceneWebHost(resources: resources)
        host.attach(to: view)
        host.onEvent = { Self.pass($0, $1) }
        seoul_metal_scene_set_handler({ context, script in
            guard let context, let script else { return }
            let source = String(cString: script)
            // The engine runs on the main thread only.
            MainActor.assumeIsolated {
                Unmanaged<SceneFeed>.fromOpaque(context).takeUnretainedValue().host.run(source)
            }
        }, Unmanaged.passUnretained(self).toOpaque())
    }

    /// Call before releasing the feed: the engine holds no reference to it.
    func stop() {
        seoul_metal_scene_set_handler(nil, nil)
        host.onEvent = nil
    }

    private static func pass(_ event: SceneWebHost.Event, _ scene: UInt32) {
        let (kind, data) = switch event {
        case .progress(let text): (SEOUL_METAL_SCENE_PROGRESS, Data(text.utf8))
        case .ready: (SEOUL_METAL_SCENE_READY, Data())
        case .packet(let data): (SEOUL_METAL_SCENE_PACKET, data)
        case .state(let data): (SEOUL_METAL_SCENE_STATE, data)
        case .failed(let text): (SEOUL_METAL_SCENE_ERROR, Data(text.utf8))
        case .terminated: (SEOUL_METAL_SCENE_LOST, Data())
        }
        data.withUnsafeBytes {
            seoul_metal_scene_event(scene, kind, $0.bindMemory(to: UInt8.self).baseAddress, $0.count)
        }
    }
}
