// What a line of the game's log called you back for, kept over a new load of the
// page: a whisper or a big card written while the page was away is still news,
// and one you heard isn't said again. A reload and a crashed page keep
// sessionStorage; the native app hands it to a new browser too (native.ts).
import { heardBefore, tellHeard } from './native'

const KEY = 'woke-heard'
// Older than this is no news any more: a log found later, a long wait for prices.
const NEWS_MS = 60_000

export interface UnheardCard { line: string, name: string, deck: number, session: string, at: number }
interface Kept {
  // When the app started, or its first page: what was written before is no news.
  from: number
  // Each line that was heard, and when.
  lines: Array<[string, number]>
  // Cards already counted but not checked or heard yet.
  cards: UnheardCard[]
}

function read (text: string | null | undefined): Partial<Kept> {
  try { return JSON.parse(text ?? '{}') ?? {} } catch { return {} }
}

const kept = ((): Kept => {
  const all = [read(sessionStorage.getItem(KEY)), read(heardBefore())]
  // The log has whole seconds.
  const first = Math.floor(performance.timeOrigin / 1000) * 1000
  return {
    from: Math.min(first, ...all.map(k => k.from ?? first)),
    lines: all.flatMap(k => k.lines ?? []),
    // The page's own are the later ones.
    cards: all.find(k => k.cards)?.cards ?? []
  }
})()
// Announced on this page, heard or about to be.
const announced = new Set(kept.lines.map(([line]) => line))

function save () {
  const now = Date.now()
  // The clock can have been a little ahead of the log's.
  kept.lines = kept.lines.filter(([, at]) => now - at < 2 * NEWS_MS)
  const text = JSON.stringify(kept)
  sessionStorage.setItem(KEY, text)
  tellHeard(text)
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
