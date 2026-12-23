// The pop-up after saving a filter file the game hasn't listed yet
// (NewFilePopup.vue). The game only finds new files as it starts or on Reload,
// next to Item Filter in Options, Game tab: the same words in both games.
import { shallowRef } from 'vue'

export interface NewFile {
  // As the game's list shows it, without ".filter".
  name: string
  // The loot filter icon keeps the steps while the reload waits.
  onDock: boolean
  // "I've done it": the game lists it now, so load it.
  done: () => void
}

export const newFilePopup = shallowRef<NewFile | null>(null)

// The same steps on one line, for notes.
export const RELOAD_STEPS = 'in Options › Game, press Reload next to Item Filter'
