import SwiftUI
import WebKit

// This adapter consumes only Vellum's prepared document, never raw sender HTML.
public struct VellumView {
    public let html: String
    public let readingFont: URL?
    public init(html: String, readingFont: URL? = nil) { self.html = html; self.readingFont = readingFont }
    final class FontResource: NSObject, WKURLSchemeHandler {
        let data: Data
        init(data: Data) { self.data = data }
        func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
            guard task.request.url?.absoluteString == "vellum-resource://font/reading.ttf" else {
                task.didFailWithError(URLError(.unsupportedURL)); return
            }
            task.didReceive(URLResponse(url: task.request.url!, mimeType: "font/ttf", expectedContentLength: data.count, textEncodingName: nil))
            task.didReceive(data); task.didFinish()
        }
        func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) { }
    }
    public final class Coordinator: NSObject, WKNavigationDelegate {
        var loaded = ""
        public func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
            if action.navigationType == .linkActivated, let url = action.request.url,
               ["https", "http", "mailto"].contains(url.scheme?.lowercased() ?? "") {
                #if os(macOS)
                NSWorkspace.shared.open(url)
                #else
                UIApplication.shared.open(url)
                #endif
                decisionHandler(.cancel)
                return
            }
            decisionHandler(action.request.url?.absoluteString == "about:blank" && action.navigationType == .other ? .allow : .cancel)
        }
    }
    public func makeCoordinator() -> Coordinator { Coordinator() }
    func makeWebView(_ coordinator: Coordinator) -> WKWebView {
        let configuration = WKWebViewConfiguration()
        configuration.websiteDataStore = .nonPersistent()
        configuration.defaultWebpagePreferences.allowsContentJavaScript = false
        if let readingFont, let data = try? Data(contentsOf: readingFont, options: .mappedIfSafe) {
            configuration.setURLSchemeHandler(FontResource(data: data), forURLScheme: "vellum-resource")
        }
        let view = WKWebView(frame: .zero, configuration: configuration)
        view.navigationDelegate = coordinator
        #if os(macOS)
        view.setValue(false, forKey: "drawsBackground")
        #else
        view.isOpaque = false
        view.backgroundColor = .clear
        view.scrollView.backgroundColor = .clear
        #endif
        return view
    }
    func update(_ view: WKWebView, coordinator: Coordinator) {
        guard coordinator.loaded != html else { return }
        coordinator.loaded = html
        let document = readingFont == nil ? html : html.replacingOccurrences(of: "</head>", with: "<style>@font-face{font-family:Inter;src:url('vellum-resource://font/reading.ttf');font-weight:100 900}body{font-family:Inter,system-ui,sans-serif}</style></head>")
        view.loadHTMLString(document, baseURL: nil)
    }
}

#if os(macOS)
extension VellumView: NSViewRepresentable {
    public func makeNSView(context: Context) -> WKWebView { makeWebView(context.coordinator) }
    public func updateNSView(_ view: WKWebView, context: Context) { update(view, coordinator: context.coordinator) }
}
#else
extension VellumView: UIViewRepresentable {
    public func makeUIView(context: Context) -> WKWebView { makeWebView(context.coordinator) }
    public func updateUIView(_ view: WKWebView, context: Context) { update(view, coordinator: context.coordinator) }
}
#endif
