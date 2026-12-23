// The Craft key pressed just after start, before the window's code has
// loaded: index.ts keeps the item here and the window reads it when it
// mounts, instead of the press being lost (as the map check does).
export interface CraftPress { clipboard: string, position: { x: number, y: number }, at?: number }
// left: back in the game since that press. Only a pinned window opens then.
export const earlyCraft: { mounted: boolean, press: CraftPress | null, at: number, left: boolean } = { mounted: false, press: null, at: 0, left: false }
export const EARLY_CRAFT_MS = 5_000
