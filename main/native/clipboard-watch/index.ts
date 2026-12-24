// Tells when something was copied (Windows only).
import { loadAddon } from '../addon'

interface ClipboardAddon {
  // False when Windows refused.
  start: (onChange: () => void) => boolean
}

/** Calls `onChange` each time the clipboard changes. Gives why it won't, or null. */
export function watchClipboard (onChange: () => void): string | null {
  try {
    return loadAddon<ClipboardAddon>('clipboard-watch').start(onChange) ? null : 'Windows refused'
  } catch (e) {
    // Also where it isn't built for the system.
    return e instanceof Error ? e.message : String(e)
  }
}
