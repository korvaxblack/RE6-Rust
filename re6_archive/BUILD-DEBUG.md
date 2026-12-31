# Debug Viewer Build Stall Report

> **Status:** [IMPLEMENTED] this report records a viewer build investigation/verification, not a native game feature or a Ghidra port.

## Launch command

The `play` example declares `required-features = ["viewer"]` in `Cargo.toml`. The `viewer` feature is
now enabled by default, so the requested command works without an extra flag:

```sh
cargo run --example play
```

The earlier target-selection failure occurs when default features are disabled; opt back in explicitly
with `--features viewer`:

```sh
cargo run --no-default-features --example play  # reproduces the missing-feature error
cargo run --features viewer --example play
cargo build --release --features viewer --example play
```

The default now includes Bevy's full viewer engine (window + PBR + camera). Core-only builds can opt
out with `--no-default-features`. The headless capture wrapper `../scripts/re6cap.sh` explicitly
builds the release example with `--features viewer` before running it under Xvfb.

## Symptom

The correctly feature-enabled command below appears to stop at Cargo progress `389/390: play(example)`:

```sh
CHAR_ID=1 RETARGET=1 cargo run --features viewer --example play
```

## Investigation

- Reproduced the build phase with `cargo build --features viewer --example play -vv` in `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/re6_archive`. This avoided launching the viewer and isolated compilation.
- Cargo launched `rustc` for `examples/play.rs` with `--crate-type bin`, `--emit=dep-info,link`, features `bevy` and `viewer`, and `-C debuginfo=2`. The observed last unit was the viewer example itself; no Rust diagnostic or linker error had appeared when the reproduction was stopped.
- At one process sample, `rustc` was active (about 49 seconds elapsed, ~210 MiB resident memory, ~500 MiB read and ~43 MiB written). Cargo progress therefore represented ongoing work rather than a demonstrated deadlock. The user-visible `389/390` counter alone does not prove the build is stuck.
- The host was under substantial memory/swap and I/O pressure: the 4 GiB disk swap and 16 GiB zram swap were both full at inspection, and `/proc/pressure/io` reported `some avg10=22.13` and `full avg10=17.74`.
- The existing `/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6/re6_archive/target/debug/examples` directory was about 112 GiB across 4,677 files. An older debug `play` executable was about 938 MiB. Full development debuginfo (`-C debuginfo=2`) makes the final example compile/link expensive, especially under the observed system pressure.

## Conclusion

The evidence points to a slow debug-profile compile/codegen/link under heavy system I/O and swap pressure, not a compile error caused by the slide-turnaround changes. The exact debug build was **not verified to completion**: the reproduction task was intentionally stopped at the user's request. No Cargo profile or source changes were made as part of this diagnosis.

## Suggested next checks

1. Retry after reducing competing memory/I/O load and watch whether `rustc` CPU time and output files continue advancing.
2. As a temporary lower-cost profile experiment, run `CARGO_PROFILE_DEV_DEBUG=0 cargo build --features viewer --example play`; if that resolves the stall, consider setting a development-profile debug level in `Cargo.toml`, weighing reduced local debugging information against build size/time.
3. For a quick execution workaround, try `CHAR_ID=1 RETARGET=1 cargo run --release --features viewer --example play`. A prior release-profile test build passed, but the exact release `cargo run` command was not verified in this investigation.

## Verification history

- Prior release tests: `cargo test --release --lib` — 52 passed; `cargo test --release --example play --features viewer` — 40 passed.
- Debug reproduction: intentionally terminated before completion; no success/failure result available.
