# The old app's native addons

The old Electron app stood on two small C libraries, kept here with their source: `overlay-window` (from [electron-overlay-window](https://github.com/SnosMe/electron-overlay-window), MIT) and `uiohook` (from [uiohook-napi](https://github.com/SnosMe/uiohook-napi), MIT, with [libuiohook](https://github.com/kwhat/libuiohook), LGPL-3.0, inside). They went with that app.

**The source of the addons in versions up to 1.330.47**, with our changes, the licence texts and how to build them, is in this folder as it was in that release: [main/native at v1.330.47](https://github.com/guybnd/woke-poe-trade/tree/v1.330.47/main/native). Don't delete that tag: those versions' licence notice sends people here for the source.

What is left is our own TypeScript over them. The page tests run it on the fake game's stand-in (`testing/fake-host/stubs/native-addon.ts`).
