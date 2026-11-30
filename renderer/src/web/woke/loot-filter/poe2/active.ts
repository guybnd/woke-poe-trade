// PoE 2's loot filter as loaded in its widget, for Ctrl+Space (search.ts).
import { shallowRef } from 'vue'
import type { Loot2Store } from './store'

export const activeLoot2 = shallowRef<Loot2Store | null>(null)
