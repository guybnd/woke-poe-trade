// The Windows app id (AppUserModelID) this run's windows carry.
//
// The installer stamps APP_ID on the Start menu and desktop shortcuts
// (electron-builder.yml appId). Windows ties pins and taskbar grouping to this
// id. Without it the window is known only by its exe path, so a pin made from
// the running window points at the exe, and Windows drops it while an update
// moves the old program folder aside. With the shortcut's id the pin hangs off
// the shortcut, which updates keep.
//
// Only the installed app takes that id. A dev run (`electron .`, an unpacked
// build) gets its own, so its window never groups with or takes over the
// player's pin. The portable exe has no shortcut to match: it keeps Windows'
// default.

// Must match appId in main/electron-builder.yml (testing/main/app-id.test.ts).
export const APP_ID = 'io.github.guybnd.woke-poe-trade'
export const DEV_APP_ID = `${APP_ID}.dev`

export interface AppIdRun {
  platform: NodeJS.Platform
  packaged: boolean
  // PORTABLE_EXECUTABLE_DIR: set by electron-builder's portable launcher.
  portable: boolean
}

export function appUserModelId (run: AppIdRun): string | null {
  if (run.platform !== 'win32') return null
  if (!run.packaged) return DEV_APP_ID
  if (run.portable) return null
  return APP_ID
}
