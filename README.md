[![Automatic version updates](https://github.com/zopencommunity/axumport/actions/workflows/bump.yml/badge.svg)](https://github.com/ZOSOpenTools/axumport/actions/workflows/bump.yml)

# axum

Ergonomic and modular web framework for Rust, for z/OS (via zopen).

axum 0.8.x runs UNMODIFIED on z/OS on top of the z/OS-patched Rust
foundation crates (tokio, mio, socket2, libc — see those ports). Runtime
verified: an axum app with routing, JSON handlers and extractors serves
HTTP on z/OS.

# Installation and Usage

Use the zopen package manager ([QuickStart Guide](https://zopen.community/#/Guides/QuickStart)) to install:
```bash
zopen install axum
```

This installs the crate source under `share/rust-zos/axum` so downstream
Rust ports can `[patch.crates-io]` against it.

# Building from Source

1. Clone the repository:
```bash
git clone https://github.com/zopencommunity/axumport.git
cd axumport
```
2. Build using zopen:
```bash
zopen build -vv
```

The build cross-compiles on a LoP host with IBM's cross rustc
(s390x-ibm-zos), then links and RUNS a runtime smoke test on z/OS: an
axum app serving on 127.0.0.1:18081 (`GET /`, `GET /json`, `POST /echo`),
validated with a raw HTTP client.

See the [zopen porting guide](https://zopen.community/#/Guides/Porting) for more details.

# Documentation

- Patches: see [patches/README.md](patches/README.md) — the only patch
  deletes the upstream `Cargo.lock` (its stale pins would make cargo
  ignore the z/OS vendored crates).

# Troubleshooting

# Contributing
Contributions are welcome! Please follow the [zopen contribution guidelines](https://github.com/zopencommunity/meta/blob/main/CONTRIBUTING.md).
