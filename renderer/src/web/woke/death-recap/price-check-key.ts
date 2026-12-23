// The PoE 2 price check key as the player set it: hold key + key, or
// the key whose window stays open. Null when neither is set.
export function priceCheckKey (w: { hotkey?: string | null, hotkeyHold?: string, hotkeyLocked?: string | null } | null | undefined): string | null {
  if (!w?.hotkey) return w?.hotkeyLocked ?? null
  return `${w.hotkeyHold || 'Ctrl'} + ${w.hotkey}`
}
