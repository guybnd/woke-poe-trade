// The warm-up item (warm-check.ts), marked so nothing asks a website about it.
import { toRaw } from 'vue'

let sample: object | null = null
export function markWarmItem (item: object): void { sample = toRaw(item) }
export const isWarmItem = (item: object | null | undefined): boolean => item != null && sample === toRaw(item)
