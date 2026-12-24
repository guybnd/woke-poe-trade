# GPUI, with the fault guards

`gpui` and `gpui_platform_windows` are the published 0.3.0 crates (Apache-2.0),
without their examples, tests and docs, plus one change: a panic costs the part
it happened in, not the app. `faults.patch` is that change; what it guards is
written at the top of `gpui/src/fault.rs`. `crates/ui/tests/faults.rs` proves it.

A newer GPUI: copy both crates from `~/.cargo/registry/src`, delete the same
folders and the `[[example]]`, `[[test]]` and `[[bench]]` parts of `gpui/Cargo.toml`,
then `git apply vendor/faults.patch`.
