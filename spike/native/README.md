# Native spike

Throwaway: the price check and the loot filter as a native Windows app in Rust, to compare with today's app. Never merges to master, never ships.

- `source env.sh` in Git Bash first. The toolchain sits in `C:\GitHub\woke\tools`; no admin, no Windows SDK.
- `crates/core`: game data, item reader, price check filters, trade requests. No drawing, no Windows calls.
- `crates/loot`: loot filter logic: prices, weights, steps, the filter file text. No drawing.
- `crates/app`: the program: windows, hotkeys, screens (gpui).
- `goldens/`: scripts that run today's TypeScript and save its answers, which the Rust tests compare with.
- `FEATURES-*.md`: what each feature does today; ticked when the native one does it.
- All builds share one target folder, so only one runs at a time.
- The app keeps its own data folder and never touches today's app's settings or PoE's filter folder.
