import Foundation
import ImageIO
import UIKit
import WebKit

/// Runs the web scene code (`scene-host.js`) in a hidden WKWebView and
/// receives scene packets (docs/metal-parity/scn-format.md). iOS gives JIT
/// only to WebKit's own process, so the same code in an in-app
/// JavaScriptCore would take more than ten times as long.
///
/// The worker (`native/ios/Scene/scene-worker.js`) and its data come from
/// the app bundle through `seoul://app/`; nothing is fetched from the
/// network. Packets come back as the body of a POST to the same scheme,
/// which reaches this process without a text encoding.
@MainActor
final class SceneWebHost: NSObject {
    enum Event {
        case progress(String)
        /// The scene for the last `open` is built.
        case ready
        /// One .scn packet. The first after `open` is complete. Empty when
        /// `tick` ran without a scene, as on the start screen.
        case packet(Data)
        /// JSON `{"state","sounds"}` of the running game, before its packet.
        case state(Data)
        case failed(String)
        /// WebKit's process ended (usually memory). The scene is gone;
        /// call `open` again with the current position.
        case terminated
    }

    /// The number given to `open` comes back with every answer for that
    /// scene; 0 means the page itself.
    var onEvent: ((Event, UInt32) -> Void)?

    /// The web game's saved preferences, as it keeps them in localStorage.
    private var settings: Data {
        get { UserDefaults.standard.data(forKey: "seoul.web.settings") ?? Data() }
        set { UserDefaults.standard.set(newValue, forKey: "seoul.web.settings") }
    }
    private let webView: WKWebView
    private let files: SceneFiles
    private var loaded = false
    private var waiting: [String] = []

    init(resources: URL) {
        files = SceneFiles(root: resources)
        let configuration = WKWebViewConfiguration()
        configuration.setURLSchemeHandler(files, forURLScheme: SceneFiles.scheme)
        configuration.websiteDataStore = .nonPersistent()
        configuration.suppressesIncrementalRendering = true
        // WebKit otherwise suspends a page nobody can see.
        configuration.preferences.inactiveSchedulingPolicy = .none
        configuration.mediaTypesRequiringUserActionForPlayback = .all
        webView = WKWebView(frame: CGRect(x: 0, y: 0, width: 1, height: 1), configuration: configuration)
        super.init()
        webView.isUserInteractionEnabled = false
        // WebKit's layer shows through in the corner even below an opaque view.
        webView.isOpaque = false
        webView.backgroundColor = .clear
        webView.accessibilityElementsHidden = true
        webView.navigationDelegate = self
        files.settings = { [weak self] in self?.settings ?? Data() }
        files.onPost = { [weak self] name, body in self?.receive(name, body) }
        load()
    }

    /// WebKit suspends a page which is not in a window. Insert it below the
    /// Metal view: one point, covered, but still on screen.
    func attach(to view: UIView) {
        view.insertSubview(webView, at: 0)
    }

    private func load() {
        loaded = false
        webView.load(URLRequest(url: URL(string: "\(SceneFiles.scheme)://app/")!))
    }

    /// `pose` has the fields of scripts/parity/poses.json.
    func open(_ pose: [String: Any], scene: UInt32) {
        guard let data = try? JSONSerialization.data(withJSONObject: pose) else { return }
        run("seoul.open(\(String(decoding: data, as: UTF8.self)),\(scene))")
    }

    /// Advance the simulation and answer with one packet.
    func frame(_ dt: Double) { run("seoul.frame(\(dt))") }

    /// Run the web game from its start screen instead of one pose. `query` is
    /// the part of the web address after "?".
    func start(_ query: String, scene: UInt32) {
        let text = (try? JSONSerialization.data(withJSONObject: [query])) ?? Data("[\"\"]".utf8)
        run("seoul.start(\(String(decoding: text, as: UTF8.self))[0],\(scene))")
    }

    /// Advance the game clock by `dt` seconds. Answers with a state and a packet.
    func tick(_ dt: Double) { run("seoul.tick(\(dt),\(Date().timeIntervalSince1970 * 1000))") }

    /// JavaScript for the page: `seoul.open`, `frame`, `start`, `tick`, `script`.
    func run(_ source: String) {
        guard loaded else { waiting.append(source); return }
        webView.evaluateJavaScript(source + ";0") { [weak self] _, error in
            if let error { self?.onEvent?(.failed(String(describing: error)), 0) }
        }
    }

    private func receive(_ name: String, _ body: Data) {
        let parts = name.split(separator: "/"), scene = parts.count > 1 ? UInt32(parts[1]) ?? 0 : 0
        switch parts.first {
        case "packet": onEvent?(.packet(body), scene)
        case "state": onEvent?(.state(body), scene)
        case "settings": settings = body
        case "ready": onEvent?(.ready, scene)
        case "progress": onEvent?(.progress(String(decoding: body, as: UTF8.self)), scene)
        case "loaded":
            loaded = true
            let sources = waiting
            waiting = []
            sources.forEach(run)
        case "log": NSLog("scene: %@", String(decoding: body, as: UTF8.self))
        default: onEvent?(.failed(String(decoding: body, as: UTF8.self)), scene)
        }
    }
}

extension SceneWebHost: WKNavigationDelegate {
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        waiting = []
        load()
        onEvent?(.terminated, 0)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        onEvent?(.failed(String(describing: error)), 0)
    }
}

/// Serves bundle files and accepts packets. WebKit calls it on the main
/// thread; files are read on a queue of their own.
private final class SceneFiles: NSObject, WKURLSchemeHandler {
    static let scheme = "seoul"
    var onPost: ((String, Data) -> Void)?
    var settings: (() -> Data)?
    private let reader: SceneReader
    private let queue = DispatchQueue(label: "scene.files", qos: .userInitiated, attributes: .concurrent)
    private var active = Set<ObjectIdentifier>()

    init(root: URL) { reader = SceneReader(root: root.standardizedFileURL) }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        guard let url = task.request.url else { return }
        let name = String(url.path.drop { $0 == "/" })
        if task.request.httpMethod == "POST" {
            onPost?(name, task.request.httpBody ?? Data())
            answer(task, url, 200, "text/plain", Data())
            return
        }
        if name.isEmpty {
            answer(task, url, 200, "text/html; charset=utf-8", Data(Self.page.utf8))
            return
        }
        if name == "settings" {
            answer(task, url, 200, "application/json", settings?() ?? Data())
            return
        }
        let id = ObjectIdentifier(task), reader = reader
        nonisolated(unsafe) let task = task
        active.insert(id)
        queue.async {
            let data = reader.content(name)
            DispatchQueue.main.async {
                guard self.active.remove(id) != nil else { return }
                let type = Self.types[(name as NSString).pathExtension] ?? "application/octet-stream"
                self.answer(task, url, data == nil ? 404 : 200, type, data ?? Data())
            }
        }
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {
        active.remove(ObjectIdentifier(task))
    }

    private func answer(_ task: WKURLSchemeTask, _ url: URL, _ status: Int, _ type: String, _ data: Data) {
        let headers = ["Content-Type": type, "Content-Length": String(data.count), "Cache-Control": "no-store"]
        task.didReceive(HTTPURLResponse(url: url, statusCode: status, httpVersion: "HTTP/1.1", headerFields: headers)!)
        if !data.isEmpty { task.didReceive(data) }
        task.didFinish()
    }

    private static let types = [
        "js": "text/javascript; charset=utf-8", "json": "application/json", "woff2": "font/woff2",
        "jpg": "image/jpeg", "png": "image/png", "webp": "image/webp",
    ]

    private static let page = """
    <!doctype html><meta charset="utf-8"><script>
    const worker=new Worker('scene-worker.js')
    worker.onerror=e=>fetch('error',{method:'POST',body:e.message+' '+e.filename+':'+e.lineno})
    globalThis.seoul=Object.fromEntries([
      ...['frame','script'].map(name=>[name,value=>worker.postMessage([name,value])]),
      ...['open','start','tick'].map(name=>[name,(...values)=>worker.postMessage([name,values])])])
    </script>
    """
}

/// Contents of the answers, read off the main thread.
private struct SceneReader: Sendable {
    let root: URL

    /// A bundle file, `gunzip/<file>`, `size/<image>` or the font list.
    func content(_ name: String) -> Data? {
        if name == "fonts" { return fonts() }
        for (prefix, convert) in [("gunzip/", Self.gunzip), ("size/", Self.size)] where name.hasPrefix(prefix) {
            return file(String(name.dropFirst(prefix.count))).flatMap(convert)
        }
        return file(name).flatMap { try? Data(contentsOf: $0, options: .mappedIfSafe) }
    }

    private func file(_ name: String) -> URL? {
        let file = root.appendingPathComponent(name).standardizedFileURL
        return file.path.hasPrefix(root.path + "/") ? file : nil
    }

    private static func gunzip(_ file: URL) -> Data? {
        guard let data = try? Data(contentsOf: file, options: .mappedIfSafe), data.count > 18, data[0] == 0x1f, data[1] == 0x8b
        else { return nil }
        let flags = data[3]
        var start = 10
        func skipText() { while start < data.count, data[start] != 0 { start += 1 }; start += 1 }
        if flags & 4 != 0 { start += 2 + Int(data[10]) + Int(data[11]) << 8 }
        if flags & 8 != 0 { skipText() }
        if flags & 16 != 0 { skipText() }
        if flags & 2 != 0 { start += 2 }
        guard start < data.count - 8 else { return nil }
        // NSData's zlib is raw deflate, which is what a gzip member holds.
        return try? (data.subdata(in: start..<data.count - 8) as NSData).decompressed(using: .zlib) as Data
    }

    private static func size(_ file: URL) -> Data? {
        // ImageIO decodes Radiance files, but the header alone is faster.
        if file.pathExtension == "hdr" {
            guard let handle = try? FileHandle(forReadingFrom: file) else { return nil }
            defer { try? handle.close() }
            let head = String(decoding: (try? handle.read(upToCount: 512)) ?? Data(), as: UTF8.self)
            guard let match = head.firstMatch(of: #/-Y (\d+) \+X (\d+)/#) else { return nil }
            return Data("[\(match.2),\(match.1)]".utf8)
        }
        guard let source = CGImageSourceCreateWithURL(file as CFURL, nil),
              let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let width = properties[kCGImagePropertyPixelWidth] as? Int,
              let height = properties[kCGImagePropertyPixelHeight] as? Int
        else { return nil }
        return Data("[\(width),\(height)]".utf8)
    }

    /// The web fonts of the Seoul page. Latin only: hangul uses the system font.
    private func fonts() -> Data {
        Data("""
        [["Inter Variable","scene-fonts/inter-latin-wght-normal.woff2",{"weight":"100 900"}],
        ["Barlow Condensed","scene-fonts/barlow-condensed-latin-600-normal.woff2",{"weight":"600"}]]
        """.utf8)
    }
}
