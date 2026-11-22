# First-party Rust development commands

Embed `RustArgs` as a clap argument group under `codetether rust` and call
`run(args).await`. Native tools and editors can use `plan(&args)` to preview the
exact command before approval, but must call `run` to retain manifest/version
preflight and full doctor diagnostics. The plan alone is not an authorization
or prerequisite check. No dependency on the agent's tool runtime is required.

```text
codetether rust build --cwd /workspace --package app --bin app
codetether rust run --cwd /workspace --bin app -- --help
codetether rust test --cwd /workspace -- --nocapture name_filter
codetether rust check --cwd /workspace --package app
codetether rust doctor --cwd /workspace --toolchain stable
codetether rust status
codetether rust stop
```

The default toolchain is `stable`; before every ra-jit operation, its rustc
must report exactly `1.99.0`. `--toolchain 1.99.0` selects an already-installed
named toolchain instead. `check` always runs normal Cargo and does not require
that version. Child processes disable rustup automatic toolchain installation.
Doctor checks Cargo, rustc, ra-jit and rust-src and reports all failures.

Only run/test accept arguments after `--`; they are program/test-harness argv,
never Cargo flags. No shell, arbitrary Cargo flags, release mode, installation
or global enable operation is exposed. Stop affects the per-user ra-jit daemon.
Cancellation kills the immediate child; it does not stop persistent daemons.
ra-jit does not accelerate editor analysis and does not replace borrow checking.
