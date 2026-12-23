// Session story in PoE 2's Ctrl+Space: "this session" (tonight's numbers, or
// the last session's) and "last maps", the same answers as PoE 1's palette
// (../session.ts), from PoE 2's own nights and maps.
import { loadSession, sessionLookup, sessionOn } from '../session'
import type { Poe2SearchProvider } from './registry'

let asked = false

export const provider: Poe2SearchProvider = {
  id: 'session-story',
  order: 25,
  lookup () {
    // Read once per palette load (the store keeps them; the window reads them
    // too). Not per key: a locked file would be asked for on every key.
    if (!asked && sessionOn()) {
      asked = true
      loadSession()
    }
    return sessionLookup()
  }
}
