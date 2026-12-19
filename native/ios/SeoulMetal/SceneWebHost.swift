#if DEBUG
import UIKit
import WebKit

/// The web game in a transparent WKWebView: start screen, controls, sound and
/// operation are the web page itself. Only its 3D renderer is replaced by one
/// which sends scene packets (docs/metal-parity/scn-format.md) to the app.
/// iOS gives JIT only to WebKit's own process, so the same code in an in-app
/// JavaScriptCore would take more than ten times as long.
///
/// The page (`native/ios/Scene`) and its data come from the app bundle
/// through `seoul://app/`; nothing is fetched from the network. Packets come
/// back as the body of a POST to the same scheme, which reaches this process
/// without a text encoding.
@MainActor
final class SceneWebHost: NSObject {
    /// One packet and its number since the page loaded. Call the closure when
    /// the packet was applied; the page rests while two are unanswered. With
    /// false it sends the complete scene again.
    var onPacket: ((Data, Int, @escaping @Sendable (Bool) -> Void) -> Void)?
    /// WebKit's process ended, usually for memory. The page reloads at the
    /// start screen with the last station selected.
    var onLost: (() -> Void)?
    /// The start screen or the pose is there. Also after a reload.
    var onLoaded: (() -> Void)?
    let view: WKWebView

    private let files: SceneFiles
    /// Part of the address after "?".
    private let query: String
    private var trip: String?

    init(resources: URL, query: String, muted: Bool) {
        self.query = query
        files = SceneFiles(root: resources)
        let configuration = WKWebViewConfiguration()
        configuration.setURLSchemeHandler(files, forURLScheme: SceneFiles.scheme)
        configuration.suppressesIncrementalRendering = true
        configuration.mediaTypesRequiringUserActionForPlayback = muted ? .all : []
        if muted {
            configuration.userContentController.addUserScript(WKUserScript(
                source: "globalThis.seoulMuted=true", injectionTime: .atDocumentStart, forMainFrameOnly: true))
        }
        view = WKWebView(frame: .zero, configuration: configuration)
        super.init()
        view.isOpaque = false
        view.backgroundColor = .clear
        view.underPageBackgroundColor = .clear
        view.allowsLinkPreview = false
        let scroll = view.scrollView
        scroll.backgroundColor = .clear
        scroll.isScrollEnabled = false
        scroll.contentInsetAdjustmentBehavior = .never
        #if DEBUG
        view.isInspectable = true
        #endif
        view.navigationDelegate = self
        view.uiDelegate = self
        files.onPost = { [weak self] name, body, done in self?.receive(name, body, done) }
        load(query)
    }

    private func load(_ query: String) {
        view.load(URLRequest(url: URL(string: "\(SceneFiles.scheme)://app/?\(query)")!))
    }

    private func receive(_ name: String, _ body: Data, _ done: @escaping @Sendable (Bool) -> Void) {
        let parts = name.split(separator: "/")
        if parts.first == "packet", parts.count == 2, let number = Int(parts[1]), let onPacket {
            onPacket(body, number, done)
            return
        }
        switch parts.first {
        case "loaded": onLoaded?()
        case "trip": trip = String(decoding: body, as: UTF8.self)
        case "log": NSLog("page: %@", String(decoding: body, as: UTF8.self))
        default: break
        }
        done(true)
    }
}

extension SceneWebHost: WKNavigationDelegate, WKUIDelegate {
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        NSLog("page: WebKit process ended")
        onLost?()
        load(trip ?? query)
    }

    /// Links with target=_blank: the map's copyright page and the licenses.
    func webView(_ webView: WKWebView, createWebViewWith configuration: WKWebViewConfiguration,
                 for action: WKNavigationAction, windowFeatures: WKWindowFeatures) -> WKWebView? {
        guard let url = action.request.url else { return nil }
        if url.scheme == SceneFiles.scheme {
            guard let data = files.content(url) else { return nil }
            let document = DocumentViewController(text: String(decoding: data, as: UTF8.self))
            view.window?.rootViewController?.present(UINavigationController(rootViewController: document), animated: true)
        } else if url.scheme == "https" {
            UIApplication.shared.open(url)
        }
        return nil
    }
}

/// A text file of the bundle.
private final class DocumentViewController: UIViewController {
    private let text: String
    init(text: String) { self.text = text; super.init(nibName: nil, bundle: nil) }
    @available(*, unavailable) required init?(coder: NSCoder) { fatalError() }

    override func loadView() {
        let page = UITextView()
        page.text = text
        page.isEditable = false
        page.dataDetectorTypes = .link
        page.font = .preferredFont(forTextStyle: .footnote)
        page.adjustsFontForContentSizeCategory = true
        page.textContainerInset = UIEdgeInsets(top: 16, left: 12, bottom: 16, right: 12)
        view = page
        navigationItem.rightBarButtonItem = UIBarButtonItem(
            systemItem: .done, primaryAction: UIAction { [weak self] _ in self?.dismiss(animated: true) })
    }
}

/// Serves bundle files and accepts packets. WebKit calls it on the main
/// thread; files are read on a queue of their own.
private final class SceneFiles: NSObject, WKURLSchemeHandler {
    static let scheme = "seoul"
    var onPost: ((String, Data, @escaping @Sendable (Bool) -> Void) -> Void)?
    private let reader: SceneReader
    private let queue = DispatchQueue(label: "scene.files", qos: .userInitiated, attributes: .concurrent)
    /// Tasks which WebKit has not cancelled.
    private var active = Set<ObjectIdentifier>()

    init(root: URL) { reader = SceneReader(root: root.standardizedFileURL) }

    func content(_ url: URL) -> Data? { reader.content(Self.name(url)) }

    private static func name(_ url: URL) -> String {
        let name = String(url.path.drop { $0 == "/" })
        return name.isEmpty ? "index.html" : name
    }

    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        guard let url = task.request.url else { return }
        let name = Self.name(url), id = ObjectIdentifier(task)
        active.insert(id)
        nonisolated(unsafe) let task = task
        if task.request.httpMethod == "POST" {
            onPost?(name, task.request.httpBody ?? Data()) { ok in
                DispatchQueue.main.async { self.answer(task, id, url, ok ? 200 : 409, "text/plain", Data()) }
            }
            return
        }
        let reader = reader
        queue.async {
            let data = reader.content(name)
            let type = Self.types[(name as NSString).pathExtension] ?? "application/octet-stream"
            DispatchQueue.main.async { self.answer(task, id, url, data == nil ? 404 : 200, type, data ?? Data()) }
        }
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {
        active.remove(ObjectIdentifier(task))
    }

    private func answer(_ task: WKURLSchemeTask, _ id: ObjectIdentifier, _ url: URL, _ status: Int, _ type: String, _ data: Data) {
        guard active.remove(id) != nil else { return }
        let headers = ["Content-Type": type, "Content-Length": String(data.count), "Cache-Control": "no-store"]
        task.didReceive(HTTPURLResponse(url: url, statusCode: status, httpVersion: "HTTP/1.1", headerFields: headers)!)
        if !data.isEmpty { task.didReceive(data) }
        task.didFinish()
    }

    private static let types = [
        "html": "text/html; charset=utf-8", "js": "text/javascript; charset=utf-8", "css": "text/css; charset=utf-8",
        "json": "application/json", "wasm": "application/wasm", "woff2": "font/woff2", "woff": "font/woff",
        "webp": "image/webp", "png": "image/png", "jpg": "image/jpeg", "svg": "image/svg+xml", "wav": "audio/wav",
    ]
}

/// Contents of the answers, read off the main thread. `scene/` holds the
/// page; everything else lies below the bundle as it does in public/.
private struct SceneReader: Sendable {
    let root: URL

    func content(_ name: String) -> Data? {
        for base in [root.appendingPathComponent("scene"), root] {
            let file = base.appendingPathComponent(name).standardizedFileURL
            guard file.path.hasPrefix(base.path + "/") else { return nil }
            if let data = try? Data(contentsOf: file, options: .mappedIfSafe) { return data }
        }
        return nil
    }
}
#endif
