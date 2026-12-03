# Security boundaries

Email is untrusted input. The initial reading pipeline uses a maintained HTML sanitizer, strips sender CSS and all images, limits allowed link schemes, rejects relative URLs and adds a restrictive Content Security Policy. No remote resource permission is provided in this version.

The native host must enforce JavaScript, network, navigation, storage and local-file policies. The Apple adapter uses an ephemeral WKWebView without script handlers. A custom resource handler can serve only the exact `vellum-resource://font/reading.ttf` host font. Nothing in a sender's message can choose a filesystem path.

Resource size limits are admission controls, not a hard CPU or memory sandbox. Process isolation and operating-system WebView controls remain necessary. Vellum does not authenticate senders, scan attachments, encrypt data or prevent phishing in the text of a message.

Tests cover representative active content, remote images, CSS tracking URLs, dangerous link schemes, relative links and oversized bodies. They are not an exhaustive security audit or browser-engine qualification.
