# The app's test parts in Wine on Linux

It plays the laptop's parts (`tools/test`) with the real app over the stand-in game. A pass here is no proof: it finds faults before the laptop does.

**It isn't the very program a player gets.** It is a debug build of the same code with `wine/wine.patch` in it, and one Windows function's name is changed in the finished file. The patch is never committed.

## Text

The app draws no text in plain Wine because of one missing function. `make_font_from_font_collection` (`vendor/gpui_platform_windows/src/direct_write.rs`) starts with `IDWriteFontCollection1::GetFontSet`, and Wine 10's `dwrite` has only an empty shell of it. The log says so with `WINEDEBUG=fixme+dwrite`: `fixme:dwrite:dwritefontcollection1_GetFontSet`. No font is found then, not even the app's own. The debug build stops with "failed to resolve font 'Fontin SmallCaps' or any of the fallbacks".

The patch asks the collection itself, with `WOKE_WINE` set: `FindFamilyName`, `GetFontFamily`, `GetFirstMatchingFont`, `CreateFontFace`. All of those work in Wine. The app's fonts load as they do on Windows; no fonts are installed for it, and `dwrite.dll` is Wine's own.

For the very program there is nothing here yet. Two ways, neither tried: a `dwrite.dll` from Wine's source with `GetFontSet` filled in (`dlls/dwrite/font.c`), or the four calls above in the app for when `GetFontSet` fails, on every system.

## What stands in for what

| Part | Here |
| --- | --- |
| Wine | 10.0 (`10.0~repack-12ubuntu1`, Ubuntu's `wine64` and `libwine`). Not tried with 11. |
| Screen | `Xvfb`, 2560x1440x24, one for each worker. Drawing is Wine's own Direct3D 11 on Mesa's llvmpipe. |
| DirectWrite | Wine's own, with the patch above |
| DirectComposition | none: `GPUI_DISABLE_DIRECT_COMPOSITION=1`, which the app knows by itself |
| Direct Manipulation | none: the patch lets a window open without it |
| `SystemTimeToTzSpecificLocalTimeEx` | Wine 10 lacks it and the app doesn't start. `link.sh` cuts `Ex` off the name in the copied file |
| `icuuc.dll` | `wine/icuuc.c`, one function. `x86_64-w64-mingw32-clang -shared -o icuuc.dll icuuc.c` |
| `zlib1.dll` | Ubuntu's package `libz-mingw-w64`, `/usr/x86_64-w64-mingw32/lib/zlib1.dll` |
| WebView2 | none: anything on a real website can't be played |
| `guard.exe` | `guard.mjs` starts the real one in Wine and turns the paths around. The patch also takes out two of its checks, which Wine can't answer (words a program was started with, who holds it) |

Without `icuuc.dll` or `zlib1.dll` in the folder's `system32` the app ends at once (code 53, or 0xC0000135).

## Environment

`wine.sh` sets `WINEPREFIX`, `DISPLAY`, `WINEDEBUG=-all` and `WINEDLLOVERRIDES="mscoree=;mshtml=;winemenubuilder.exe="`. `guard.mjs` sets `WOKE_WINE=1`, `GPUI_DISABLE_DIRECT_COMPOSITION=1` and `RUST_BACKTRACE=1`. The runner sets the rest (`WOKE_TEST_HOME`, `WOKE_NATIVE_KEPT`, the data and the assets), as on Windows.

## Playing a part

In a worktree of its own:

```sh
git apply spike/native/tools/wine/wine.patch   # from the top of the repo; never commit it
cd spike/native
# GPUI_SHADERS_DIR: the .cso files of a Windows build. Without them a debug build has empty shaders and draws nothing.
GPUI_SHADERS_DIR=<folder> cargo build -p woke-app --bins --example press --example guard --example acts --target x86_64-pc-windows-gnullvm
tools/wine/link.sh <target>/x86_64-pc-windows-gnullvm/debug /work/bin

export W_DIR=/work/wine W_NO=1 W_BIN=/work/bin W_ASSETS=<out/assets, whole path>
# Once for each worker:
tools/wine/wine.sh wineboot.exe -i
cp icuuc.dll zlib1.dll $W_DIR/prefix-$W_NO/drive_c/windows/system32/
tools/wine/wine.sh reg add 'HKCU\Control Panel\Desktop' /v LogPixels /t REG_DWORD /d 144 /f

node tools/wine/run.mjs --game 1 --only first-setup,craft-button
```

`WINE` and `XVFB` name the programs where they aren't on the path. Results are in `$W_DIR/out-$W_NO`. Another `W_NO` plays beside it.

## What can't be judged here

Pictures of the stand-in game are black, so parts that read them fail: build-on-the-tree, atlas-tree, map-mods-off-the-screen. Also odd-keys, scan-key, expedition-key, crash-reports, the memory on the performance page.
