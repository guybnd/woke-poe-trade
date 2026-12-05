import type { Widget, Anchor } from '@/web/overlay/widgets'
import type { CoreId } from './imbue'

export const SOUL_CORES_TYPE = 'woke-soul-cores'

export interface SoulCoresWidget extends Widget {
  anchor: Anchor
  core: CoreId
  // Only skills whose average beats the core and the clean gem.
  paysOnly: boolean
}

export function initSoulCores (w: SoulCoresWidget) {
  w.core = 'instability'
  w.paysOnly = false
}
