// The app's look: Path of Exile 1's interface art or Path of Exile 2's, picked
// per game. Kept apart from theme.ts (which styles the page as it loads) so
// tests and game.ts can use it without a document.
import { computed, shallowRef } from 'vue'
import { storedPref } from './stored-pref'

export type UiArt = 'poe1' | 'poe2'

/** Every look the pickers offer: Settings, the price check's palette and the rail. */
export const WOKE_LOOKS: Array<{ id: UiArt, label: string, hint: string }> = [
  { id: 'poe1', label: 'PoE 1', hint: 'The default UI theme of Path of Exile 1' },
  { id: 'poe2', label: 'PoE 2', hint: 'The default UI theme of Path of Exile 2' }
]

const isArt = (v: string | null): v is UiArt => WOKE_LOOKS.some(l => l.id === v)

// Up to 1.330.47 there were four more looks: 'woke.theme' (hybrid, native, modern,
// classic) said which, and hybrid, the default, was these two while an art was
// picked. Someone on a removed look goes to each game's own.
try {
  const theme = localStorage.getItem('woke.theme')
  for (const key of ['woke.uiArt', 'woke.uiArt.poe2']) {
    if ((theme != null && theme !== 'hybrid') || localStorage.getItem(key) === 'simple') localStorage.removeItem(key)
  }
  localStorage.removeItem('woke.theme')
} catch {}

// Each game keeps its own pick, and starts on its own game's art.
const poe1Art = storedPref<UiArt>('woke.uiArt', v => isArt(v) ? v : 'poe1')
const poe2Art = storedPref<UiArt>('woke.uiArt.poe2', v => isArt(v) ? v : 'poe2')

/** The game this window's art pick belongs to; game.ts sets it at startup. */
export const artGame = shallowRef<'poe1' | 'poe2'>('poe1')

export const uiArt = computed<UiArt>({
  get: () => (artGame.value === 'poe2' ? poe2Art : poe1Art).value,
  set: (v) => { (artGame.value === 'poe2' ? poe2Art : poe1Art).value = v }
})
