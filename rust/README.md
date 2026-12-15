# strip-bom-port

Dependency-free port of [strip-bom 5.0.0](https://github.com/sindresorhus/strip-bom/tree/c691ec5724be8bb61e9df269a2577fcba41353f7).
It removes one leading U+FEFF and returns a borrowed UTF-8 string slice.
The input type is `&str`.

```rust
use strip_bom_port::strip_bom;

assert_eq!(strip_bom("\u{feff}hello"), "hello");
```

Run `cargo test --locked --offline` to check the port. The upstream MIT
license and attribution are in [LICENSE](LICENSE).
