// The read key (Alt + Q) checks the Expedition panels first; with nothing
// there it asks Essence scan to read the screen once, as its own key would.
let essenceReader: (() => void) | null = null

export function setEssenceReader (read: (() => void) | null): void {
  essenceReader = read
}

// False when no Essence scan is there to ask.
export function readEssenceOnce (): boolean {
  if (!essenceReader) return false
  essenceReader()
  return true
}
