// A captured beast's chance to survive the Blood Altar: "20% chance not to be
// consumed when sacrificed at the Blood Altar" (Two-Hearted Hunt atlas notable,
// 10% or 20% since 3.28, up to 40% on older beasts). The trade site has no
// filter for it or any other beast mod, so the price check reads it from the
// copy and from each listing's mods. Pure.

// An advanced copy may write the roll with its range, "20(10-20)%".
const KEEP = /^(\d+)(?:\(\d+-\d+\))?% chance not to be consumed when sacrificed at the Blood Altar$/

/** The chance in percent, from text lines (a copy's raw text, a listing's explicit mods). */
export function beastKeepChance (lines: ReadonlyArray<string | { description?: string } | null | undefined>): number | null {
  for (const line of lines) {
    const text = typeof line === 'string' ? line : line?.description
    const m = text != null ? KEEP.exec(text.trim()) : null
    if (m) return Number(m[1])
  }
  return null
}
