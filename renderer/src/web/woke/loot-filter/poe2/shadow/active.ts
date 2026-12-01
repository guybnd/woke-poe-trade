// Shadow mode as run by the Loot filter tool, for the price check's chip and
// the editor's Shadow page.
import { shallowRef } from 'vue'
import type { Shadow2 } from './store'

export const activeShadow2 = shallowRef<Shadow2 | null>(null)
