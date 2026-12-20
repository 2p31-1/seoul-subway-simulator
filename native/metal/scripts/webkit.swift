// Apple's WebKit for scripts/webkit.mjs, without a window. Every line of the
// input is a command in JSON, every line of the output its answer.
import AppKit
import WebKit

func say(_ v: [String: Any]) {
  let data = try! JSONSerialization.data(withJSONObject: v)
  FileHandle.standardOutput.write(data + Data([10]))
}
let app = NSApplication.shared
app.setActivationPolicy(.prohibited)

final class Page: NSObject, WKNavigationDelegate {
  let view: WKWebView
  init(scale: CGFloat) {
    let setup = WKWebViewConfiguration()
    setup.websiteDataStore = .nonPersistent()
    setup.mediaTypesRequiringUserActionForPlayback = .all
    view = WKWebView(frame: NSRect(x: 0, y: 0, width: 393, height: 852), configuration: setup)
    super.init()
    view.navigationDelegate = self
    // The scale of a screen which this Mac need not have.
    let name = NSSelectorFromString("_setOverrideDeviceScaleFactor:")
    typealias Set = @convention(c) (AnyObject, Selector, CGFloat) -> Void
    unsafeBitCast(view.method(for: name), to: Set.self)(view, name, scale)
  }
  func webView(_ view: WKWebView, didFinish navigation: WKNavigation!) { say(["ok": true]) }
  func webView(_ view: WKWebView, didFail navigation: WKNavigation!, withError error: Error) { say(["error": "\(error)"]) }
  func webView(_ view: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) { say(["error": "\(error)"]) }
  func run(_ c: [String: Any]) {
    if let url = c["go"] as? String { view.load(URLRequest(url: URL(string: url)!)) }
    if let s = c["size"] as? [Double] {
      view.setFrameSize(NSSize(width: s[0], height: s[1]))
      say(["ok": true])
    }
    if let js = c["js"] as? String {
      view.callAsyncJavaScript("return JSON.stringify(await(\(js)))??null", arguments: [:], in: nil, in: .page) { r in
        switch r {
        case .success(let v): say(["value": v as? String ?? NSNull()])
        case .failure(let e): say(["error": "\((e as NSError).userInfo["WKJavaScriptExceptionMessage"] ?? e)"])
        }
      }
    }
  }
}
let page = Page(scale: CGFloat(Double(CommandLine.arguments[1])!))
Thread.detachNewThread {
  while let line = readLine() {
    let c = try! JSONSerialization.jsonObject(with: Data(line.utf8)) as! [String: Any]
    DispatchQueue.main.async { page.run(c) }
  }
  exit(0)
}
app.run()
