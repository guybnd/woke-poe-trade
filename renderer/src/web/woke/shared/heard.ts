// What a line of the game's log called you back for, kept over a new load of the
// page: a whisper or a big card written while the page was away is still news,
// and one you heard isn't said again. A reload and a crashed page keep
// sessionStorage; the app started again has none.
const KEY = 'woke-heard'
// Older than this is no news any more: a log found later, a long wait for prices.
const NEWS_MS = 60_000

export interface UnheardCard { line: string, name: string, deck: number, session: string, at: number }
interface Kept {
  // When the app's first page began: what was written before is no news.
  from: number
  // Each line that was heard, and when.
  lines: Array<[string, number]>
  // Cards already counted but not checked or heard yet.
  cards: UnheardCard[]
}

function read (): Partial<Kept> {
  try { return JSON.parse(sessionStorage.getItem(KEY) ?? '{}') ?? {} } catch { return {} }
}

// The log has whole seconds.
const kept: Kept = { from: Math.floor(performance.timeOrigin / 1000) * 1000, lines: [], cards: [], ...read() }
// Announced on this page, heard or about to be.
const announced = new Set(kept.lines.map(([line]) => line))

function save () {
  const now = Date.now()
  // The clock can have been a little ahead of the log's.
  kept.lines = kept.lines.filter(([, at]) => now - at < 2 * NEWS_MS)
  sessionStorage.setItem(KEY, JSON.stringify(kept))
}
save()

export function wasAnnounced (line: string): boolean {
  return announced.has(line)
}
// A line of the log read back (`at`: its own time), written while the app ran
// and not announced: nobody was there to hear it.
export function isNews (line: string, at: number): boolean {
  return !announced.has(line) && at >= kept.from && Date.now() - at < NEWS_MS
}
// Not again on this page.
export function announcing (line: string) {
  announced.add(line)
}
// Nor on the next one: said a moment into the sound, so a page that ends before
// that leaves it to the next.
export function heard (lines: string[]) {
  const now = Date.now()
  for (const line of lines) {
    announced.add(line)
    kept.lines.push([line, now])
  }
  kept.cards = kept.cards.filter(c => !lines.includes(c.line))
  save()
}

// Cards the next page has to check, if this one ends first.
export function keepCards (cards: UnheardCard[]) {
  const lines = new Set(cards.map(c => c.line))
  kept.cards = [...kept.cards.filter(c => !lines.has(c.line)), ...cards].slice(-500)
  save()
}
export function keptCards (): UnheardCard[] {
  return kept.cards.filter(c => !announced.has(c.line) && Date.now() - c.at < NEWS_MS)
}
