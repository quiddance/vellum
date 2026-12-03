# Vellum

Vellum prepares email for native system WebViews. Its shared Rust pipeline decodes MIME, selects content and produces a conservative reading-mode document. Applications bring their own account management, storage and synchronization.

Vellum is independently buildable and has no dependency on Morrow or other commercial application code. It is available under MIT OR Apache-2.0.

## Use

```rust
let message = vellum::parse(raw_email)?;
let document = vellum::render(&message.html, &message.text, false)?;
// Display document in a locked-down system WebView.
# Ok::<(), &'static str>(())
```

The generated document contains sanitized content, a restrictive CSP, light/dark reading colors and responsive typography. The Apple adapter in `adapters/swift/VellumView.swift` uses `WKWebView` with JavaScript disabled, nonpersistent storage, intercepted navigation and no application message handlers. It optionally serves one host-selected local reading font through a narrowly scoped resource handler. It does not load a bundled browser engine.

## Current scope

MIME parsing uses Stalwart's `mail-parser`, with legacy encoding support. HTML sanitization uses `ammonia`. Vellum does not implement its own MIME parser or HTML security parser.

Reading mode removes sender styles, scripts, forms, frames, images and other active/remote content. It preserves ordinary text, safe links and table structure. Remote images, CID resources, original newsletter styling, attachment extraction, quote folding and visual-compatibility normalization are not implemented yet. There is no claim of full email-client rendering compatibility.

Input is limited to 25 MiB per MIME message, 2 MiB per decoded body and 8 KiB per displayed header. Oversized content returns an error rather than entering the WebView. Applications should preserve the original message separately.

The repository also exposes the `VellumView` Swift package for macOS 14+ and iOS/iPadOS 17+. Pass its view the Rust renderer's prepared HTML; the package does not decode raw MIME. A host may pass its bundled reading font URL through `readingFont`.

## Host responsibilities

Only load prepared Vellum documents. Disable script execution and privileged bridges; isolate storage; prevent local file access; restrict resource requests and navigation. Open approved user-clicked HTTP, HTTPS and mailto links outside the message view. Do not use the renderer as an authorization or encryption boundary.

The Rust CSP and sanitization are part of the defense. A platform adapter is still responsible for enforcing its WebView's policies. Non-Apple adapter implementations remain future work.

```sh
cargo test --locked
cargo clippy --all-targets -- -D warnings
```

See [security boundaries](SECURITY.md), [dependency sources](THIRD_PARTY.md), [MIT](LICENSE-MIT) and [Apache-2.0](LICENSE-APACHE).
