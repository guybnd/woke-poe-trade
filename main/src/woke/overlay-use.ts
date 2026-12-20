// woke: when the player last used the overlay this run (a hotkey, a click on
// the dock or a panel). The updater restarts the app to install only when
// nobody is using it (update-install.ts restartVerdict), never mid price check.
let lastUse: number | null = null

export function noteOverlayUse (now = Date.now()) { lastUse = now }
export function lastOverlayUse (): number | null { return lastUse }
