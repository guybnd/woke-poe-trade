// Settings' Undo for the settings kept outside the config (storedPref): sizes
// and panel opacity. Loaded when Settings opens, not at startup.
import { watch } from 'vue'
import type { ShallowRef } from 'vue'
import { panelOpacity, panelSolidOnHover } from '../ui/panel-opacity'
import { uiSize } from '../ui/ui-size'
import { textScale } from '../ui/text-scale'
import { pinScale } from '../pins/pins'

// Labels as the rows show them (LookPage, SizeSettings).
const PREFS: Array<[string, ShallowRef<number> | ShallowRef<boolean>]> = [
  ['Panel opacity', panelOpacity],
  ['Solid when the mouse is over a panel', panelSolidOnHover],
  ['UI size', uiSize],
  ['Text size', textScale],
  ['Pinned size', pinScale]
]

// Calls `changed` with the row's label, a way back, and whether it's a slider.
export function watchPrefs (changed: (label: string, undo: () => void, slider: boolean) => void): () => void {
  const stops = PREFS.map(([label, pref]) => watch(pref as ShallowRef<unknown>, (now, was) => {
    changed(label, () => { (pref as ShallowRef<unknown>).value = was }, typeof now === 'number')
  }))
  return () => { for (const stop of stops) stop() }
}
