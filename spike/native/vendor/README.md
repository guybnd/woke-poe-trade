# GPUI, with the fault guards

`gpui` and `gpui_platform_windows` are the published 0.3.0 crates (Apache-2.0),
without their examples, tests and docs, plus two changes. A panic costs the part
it happened in, not the app: `faults.patch` is that change; what it guards is
written at the top of `gpui/src/fault.rs`. `crates/ui/tests/faults.rs` proves it.

A newer GPUI: copy both crates from `~/.cargo/registry/src`, delete the same
folders and the `[[example]]`, `[[test]]` and `[[bench]]` parts of `gpui/Cargo.toml`,
then `git apply vendor/faults.patch`.

The second change is `zoom.patch`: a part of a window drawn bigger or smaller
(`zoomed`), all text bigger or smaller (`set_text_scale`), and a part's colours
changed for others (`recolored`). A view inside never knows: its sizes, the
mouse, `viewport_size` and its popups are all in its own pixels. Settings › Look
uses it (`crates/ui/src/look.rs`), so no window has to multiply its lengths.
How it works is written at the top of `gpui/src/zoom.rs`;
`crates/ui/tests/zoom.rs` proves it. Apply it after `faults.patch`.
