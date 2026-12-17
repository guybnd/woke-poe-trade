// Text helpers for Runeshape scan: OCR comes back mangled (the rumour lines
// are handwriting), so names are matched by edit distance, not equality.

// Letters only, lower case, one space between words: "Nothin' to drink..."
// gives "nothin to drink".
export function normalizeWords (text: string): string {
  return (text.toLowerCase().match(/\p{L}+/gu) ?? []).join(' ')
}

// Letters and digits only, lower case, no spaces.
export function compact (text: string): string {
  return (text.toLowerCase().match(/[\p{L}\p{N}]+/gu) ?? []).join('')
}

// Levenshtein distance, or -1 once it must exceed `max`.
export function editDistance (a: string, b: string, max: number): number {
  if (max < 1) return a === b ? 0 : -1
  if (Math.abs(a.length - b.length) > max) return -1
  if (!a.length) return b.length <= max ? b.length : -1
  if (!b.length) return a.length <= max ? a.length : -1
  if (a.length > b.length) [a, b] = [b, a]
  let prev = Array.from({ length: a.length + 1 }, (_, j) => j)
  let curr = new Array<number>(a.length + 1)
  for (let i = 1; i <= b.length; i++) {
    curr[0] = i
    let best = i
    for (let j = 1; j <= a.length; j++) {
      const cost = a[j - 1] === b[i - 1] ? 0 : 1
      curr[j] = Math.min(curr[j - 1] + 1, prev[j] + 1, prev[j - 1] + cost)
      if (curr[j] < best) best = curr[j]
    }
    if (best > max) return -1
    ;[prev, curr] = [curr, prev]
  }
  return prev[a.length] <= max ? prev[a.length] : -1
}
