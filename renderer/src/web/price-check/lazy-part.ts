// A part of the price check whose code loads on first use. Counts the ones
// still loading, so the window can wait for them and show in one piece
// (one-piece.ts) instead of guessing from when things stop moving.
import { defineAsyncComponent } from 'vue'
import type { AsyncComponentLoader, Component } from 'vue'

let loading = 0
export const partsLoading = (): boolean => loading > 0

export function lazyPart<T extends Component> (load: AsyncComponentLoader<T>): T {
  return defineAsyncComponent<T>((async () => {
    loading++
    try { return await load() } finally { loading-- }
  }) as AsyncComponentLoader<T>)
}
