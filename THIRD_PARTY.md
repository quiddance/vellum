# Dependencies

- [mail-parser 0.11.4](https://docs.rs/mail-parser/0.11.4/) — MIME and charset decoding; MIT OR Apache-2.0. Pinned for the Rust 1.96 development baseline; newer 1.0 releases require Rust 1.98.
- [ammonia](https://github.com/rust-ammonia/ammonia) — HTML sanitization; MIT OR Apache-2.0. Minimum 4.2.4; Cargo.lock currently resolves 4.2.5. This includes the CSS URL filtering fix recorded in [RUSTSEC-2026-0373](https://rustsec.org/advisories/RUSTSEC-2026-0373.html); sender CSS remains disabled here.
- [serde](https://serde.rs/) — data serialization; MIT OR Apache-2.0.
- Apple SwiftUI and WebKit — platform SDK frameworks, not bundled browser engines.

Cargo.lock records exact transitive versions. Consult each dependency's license before distributing it under another packaging arrangement.
