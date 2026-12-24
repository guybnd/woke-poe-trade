# The native addons

The overlay stands on two small C libraries, and a third of our own. We keep their source, their
binaries and our own TypeScript over them here, so the app can be built and
fixed without anyone else's package.

| Folder | What it does | C source from | Licence |
| --- | --- | --- | --- |
| `overlay-window/` | Finds the game's window, reports when it's in front, moves or closes, gives focus back to it, takes screenshots | [electron-overlay-window](https://github.com/SnosMe/electron-overlay-window) 4.1.0 (commit `22a4dd2`) | MIT |
| `clipboard-watch/` | Says when something was copied, so a hotkey's item is read at once. Windows only; without it the app looks every 24 ms | ours | as the app |
| `uiohook/` | The global keyboard and mouse hook, and key presses | [uiohook-napi](https://github.com/SnosMe/uiohook-napi) 1.5.5 (commit `44e0d86`), with [libuiohook](https://github.com/kwhat/libuiohook) commit `f259ff3` inside | MIT; libuiohook LGPL-3.0 |

In each:

- `index.ts` (and `uiohook/keys.ts`): ours. Everything in the app imports these.
- `clipboard-watch/`: `source/` is written here, and its binary comes from our **Native addons** workflow. For the other two:
- `source/`: the C source, `binding.gyp` and licence, byte for byte as published on npm. `uiohook/source/libuiohook.patch` is what uiohook-napi changed in libuiohook (already applied to the files beside it); libuiohook's licence texts and authors come from its own repository.
- `prebuilds/<system>/`: the binaries, byte for byte as published on npm. `win32-x64` is what ships. `linux-x64` is only for CI's real-Electron smoke test. The packages' Mac and ARM binaries were left out: we build for neither.

`SHA256SUMS` lists every file under `source/` and `prebuilds/`; `testing/main/native-files.test.ts` checks it. `addon.ts` picks and loads the right binary.

They use Node-API, which stays the same across Node and Electron versions, so a new Electron doesn't need a rebuild.

## Rebuilding

```bash
cd main
node native/rebuild.mjs
```

builds them from `source/` into `main/dist/native-rebuilt` and checks they load. It needs Python and the Visual Studio 2022 C++ build tools (on Linux gcc and a few X11 headers, see the script). The **Native addons** workflow does the same on GitHub for Windows and Linux: run it by hand from the Actions tab, or change a file here, and take the binaries from its artifacts.

A build never gives the same bytes twice (the linker writes the time in), so a rebuilt file can't be compared with the shipped one by hash. To ship one: change the source, note the change at the end of this file, copy the new file over the one in `prebuilds/`, write `SHA256SUMS` again (from this folder: `sha256sum $(git ls-files '*/source/*' '*/prebuilds/*') > SHA256SUMS`), and try it over the real game: of the C side, the tests only cover that a copy is heard.

**libuiohook is LGPL.** Players may swap `uiohook-napi.node` for their own build, so it has to stay a file of its own outside `app.asar` (`asarUnpack` in `electron-builder.yml`), and `build/notices/sources.mjs` has to name its real path. Mark any change to its source as ours.

## How the C side behaves

Things to know before touching the code above it. None of this was changed. Read from the Windows source.

Overlay window (`overlay-window/source/src/lib/windows.c`):

- The game is found by its **exact** window title, and only once it is in front. Later title changes are only watched on the window in front.
- **Any** other window coming to the front is a blur, whatever it is, and `index.ts` then hides the overlay. The Snipping Tool counts: `src/windowing/snip-hold.ts` holds that hide back.
- Windows' foreground event can be missed or false, so a timer also looks every 83 ms. A focus change can therefore arrive that much late.
- A closed game gives blur, then detach. There is no detach while it's only minimised; its size becomes 0.
- Attach says `hasAccess: false` when the game runs as administrator and the app doesn't (`src/woke/run-as-admin.ts`). `isFullscreen` is always undefined on Windows.
- `screenshot()` copies the **screen** where the game is, so anything over the game is in the picture, the overlay too. Its size is the last size reported to JavaScript; its position is read at that moment.
- Watching can't be stopped or started a second time.
- Reading a window title leaks a few bytes each time (`get_title` doesn't free its UTF-16 copy). Harmless at this rate.

Input hook (`uiohook/source`):

- Windows silently drops a hook that answers too slowly, and it can be dead after sleep. Nothing reports that. `src/main.ts` restarts it on resume, and `OverlayWindow.ts` has a failsafe for the mouse.
- Keys the app presses itself come back through the hook like the player's, unmarked. `src/shortcuts/synthetic-keys.ts` tells them apart by order.
- Moves with a button held arrive as plain `mousemove` (`dispatch_proc` in `addon.c` renames libuiohook's "dragged"). A move back to the exact point of the last press isn't reported.
- Mouse positions are physical pixels, cut to 16 bits.
- While an administrator's window is in front the hook sees nothing; the held modifiers are read again afterwards. Ctrl+Alt+Delete clears them.
- `keyTap` sends virtual keys without a scan code.

Clipboard watch (`clipboard-watch/source`):

- It never opens the clipboard and doesn't say what was copied, by whom or how often: two copies can come as one call.
- It starts once per process and stops with it.
- Other programs hear of the same copy at the same moment and may hold the clipboard then, so `HostClipboard.ts` keeps looking too.

## Our changes to the C source

None yet in the two we took over.
