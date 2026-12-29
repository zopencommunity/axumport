# Patches for axum (z/OS support)

## PR1.patch
None required — **axum 0.8.x compiles for s390x-ibm-zos UNMODIFIED** on top
of the patched tokio/mio/socket2/libc stack (see tokioport, mioport,
socket2port, rustlibcport — releases STABLE_*_2 or later carry the
runtime fixes: libc poll constants, mio pipe waker + O_NONBLOCK).

## smoke_test.sh — RUNTIME validation

Builds `test/axum_hello` on LoP, links on z/OS, and RUNS an axum web app
serving on 127.0.0.1:18081:

- `GET /` → 200 text/plain `HELLO_FROM_AXUM_ZOS`
- `GET /json` → 200 application/json `{"message":"axum works on z/OS","status":"ok"}`
- `POST /echo` → 200, echoes the request body

Validated with a raw HTTP client; prints `AXUM_SMOKE_DONE pass=3/3` on
pass. Wired into buildenv `zopen_check` (`RUST_SMOKE=0` skips).

First web framework running natively on z/OS.

## PR1.patch
Single change: **delete the tracked Cargo.lock**. With the z/OS vendored
crates wired via `[patch.crates-io]`, the patch source is the ONLY source
for libc/mio/socket2/tokio — but upstream's lockfile pins versions the
patch source doesn't provide (libc 0.2.169, tokio 1.44.2), which makes
cargo silently fall back to the registry ("patch was not used in the
crate graph") and fail on z/OS. Deleting the lock forces fresh resolution
against the vendored sources (libc 0.2.191, mio 1.2.5, socket2 0.6.5,
tokio 1.54.1 — all satisfying axum's requirements). axum itself is
otherwise UNMODIFIED.
