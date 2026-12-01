// PoE 2's loot filter as loaded in its widget, for Ctrl+Space (search.ts).
import { shallowRef } from 'vue'
import type { Loot2Store } from './store'

export const activeLoot2 = shallowRef<Loot2Store | null>(null)
// The widget's "area level when none is known" (fallbackAreaLevel), for the
// price check's filter chip, which matches without the widget's config.
export const loot2FallbackArea = shallowRef(83)
