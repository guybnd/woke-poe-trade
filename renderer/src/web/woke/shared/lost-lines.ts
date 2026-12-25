// A chat line or stash search the game never got: say which, so a click or a
// hotkey is never silently lost. Tools that show it themselves (Trades, the loot
// filter's reload) give their lines an id and are left out.
import { MainProcess } from '@/web/background/IPC'
import { dismissToast, toast } from '../ui/layer'

const SHOWN_MS = 8000
const TOGETHER_MS = 2000

export function lineName (what: string | undefined, text: string): string {
  if (what === 'stash search') return 'the stash search'
  const to = /^@(?!last\s)(\S+)\s/.exec(text)
  if (to) return `your whisper to ${to[1]}`
  return `"${text.length > 40 ? `${text.slice(0, 40)}…` : text}"`
}

/** Returns what stops it. */
export function watchLostLines (): () => void {
  // `told`: when the note first showed it.
  let lost: Array<{ name: string, busy: boolean, told?: number }> = []
  let note: number | null = null
  // Hidden behind another program, or a dock card has the keyboard for a
  // moment: the note waits for you.
  let away = false

  function tell () {
    if (away || lost.every(l => l.told != null)) return
    // A second note replaces the first, so it says again what only just showed.
    const now = Date.now()
    lost = lost.filter(l => l.told == null || now - l.told < TOGETHER_MS)
    for (const l of lost) l.told ??= now
    if (note != null) dismissToast(note)
    const names = [...new Set(lost.map(l => l.name))].join(', ')
    const why = lost.every(l => l.busy) ? 'Too many at once' : "The game wasn't in front"
    note = toast(`Not sent: ${names}. ${why}, try again.`, { ms: SHOWN_MS })
  }

  const front = MainProcess.onEvent('MAIN->OVERLAY::focus-change', ({ game, overlay }) => {
    const was = away
    away = !game && !overlay
    if (was && !away) tell()
  })
  const dropped = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
    if (topic !== 'chat-dropped') return
    const { what, text, id, busy = false } = data as { what?: string, text: string, id?: string, busy?: boolean }
    if (id != null) return
    lost.push({ name: lineName(what, text), busy })
    tell()
  })
  return () => {
    front.abort()
    dropped.abort()
  }
}
