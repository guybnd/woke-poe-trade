// Tells when something was copied (Windows only).
import { loadAddon } from '../addon'

interface ClipboardAddon {
  // False when Windows refused.
  start: (onChange: () => void) => boolean
}

/** Calls `onChange` each time the clipboard changes. False: nobody will. */
export function watchClipboard (onChange: () => void): boolean {
  try {
    return loadAddon<ClipboardAddon>('clipboard-watch').start(onChange)
  } catch {
    // Not built for this system.
    return false
  }
}
