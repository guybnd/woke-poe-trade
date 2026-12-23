// The warm-up items (warm-check.ts), marked so nothing asks a website about them.
import { toRaw } from 'vue'

const samples = new WeakSet<object>()
export function markWarmItem (item: object): void { samples.add(toRaw(item)) }
export const isWarmItem = (item: object | null | undefined): boolean => item != null && samples.has(toRaw(item))
