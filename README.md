# memex

memex is a notes app deeply linked to PDF books. It is built on [gpui](https://github.com/zed-industries/gpui) and modelled on the editor of [Zed](https://github.com/zed-industries/zed).

Notes are markdown files. Headings can carry Pandoc-style attributes (`# Chapter 3 {#ch3 book=sicp page=42}`), and `pdf:` links point into books (`[p. 42](pdf:sicp.pdf#page=42)`).

> Early development. The editor is being built bottom-up, following Zed's crate structure. Most of the features above do not exist yet.

## Relation to Zed

memex follows Zed's implementation and ports code from it, crate by crate. Where memex differs from Zed, the difference is deliberate.

| Source | Revision                                   |
| ------ | ------------------------------------------ |
| Zed    | `0e7e2d57b34ec0c743f2badf7b095dbf5727ecc0` |
| gpui   | `72729192efec27c9f1072f5fba3c272dc38ee2fa` |

## Crates

| Crate          | Purpose                                                           | Zed counterpart |
| -------------- | ----------------------------------------------------------------- | --------------- |
| `crates/memex` | the application binary                                            | `crates/zed`    |
| `crates/clock` | Lamport timestamps and version vectors for buffer edits           | `crates/clock`  |
| `crates/rope`  | text storage and positions (`Point`, `PointUtf16`, `OffsetUtf16`) | `crates/rope`   |

## Building

The toolchain is pinned in `rust-toolchain.toml` (Rust 1.100.0, same as Zed); rustup installs it on first use.

```sh
cargo run                                  # open the app
cargo test --workspace                     # run all tests
cargo clippy --workspace --all-targets     # lint
cargo fmt                                  # format
```

Set `MEMEX_EXPERIMENTAL_A11Y=1` to start with accessibility (AccessKit) enabled.
