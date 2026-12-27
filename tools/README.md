# epr: test and report tool

For working on the map. Players do not need it.

Needs [Rust](https://rustup.rs) with the target `x86_64-unknown-linux-musl`, and `ffmpeg` and `git`. No other packages.

```
cd tools
cargo build --release
target/x86_64-unknown-linux-musl/release/epr
```

Without a command it lists all of them. What each one does and why: [DOCS/008](../DOCS/008-report-tool.md)
and [DOCS/012](../DOCS/012-tools-in-rust.md). `capture` also needs a test copy of the game and the tools that drive it (`ee1`), which are not here. Building the
reports (`build`, `check`) needs neither.
