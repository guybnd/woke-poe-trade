// The passives behind the total under the mouse in the loadout panel: the
// tree rings them, wherever the two panels sit.
import { shallowRef } from 'vue'

export const totalsHover = shallowRef<number[] | null>(null)

// A passive chip's "Show on the tree" (pick atlnodes A): the tree centres on
// it. A new object each ask, so the same passive twice still moves the tree.
export const treeFocus = shallowRef<{ id: number } | null>(null)
