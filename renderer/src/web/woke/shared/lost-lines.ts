// A chat line or stash search the game never got: say which, so a click or a
// hotkey is never silently lost. Tools that show it themselves (Trades, the loot
// filter's reload) give their lines an id and are left out.
import { MainProcess } from '@/web/background/IPC'
import { dismissToast, toast } from '../ui/layer'

const SHOWN_MS = 8000

export function lineName (what: string | undefined, text: string): string {
  if (what === 'stash search') return 'the stash search'
  const to = /^@(?!last\s)(\S+)\s/.exec(text)
  if (to) return `your whisper to ${to[1]}`
  return `"${text.length > 40 ? `${text.slice(0, 40)}…` : text}"`
}

/** Returns what stops it. */
export function watchLostLines (): () => void {
  let lost: string[] = []
  let note: number | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  // The overlay is hidden behind another program: the note waits for you.
  let away = false

  function tell () {
    if (away || !lost.length) return
    // One note for all of them: a second in the same place would replace the first.
    if (note != null) dismissToast(note)
    note = toast(`Not sent: ${lost.join(', ')}. The game wasn't in front, try again.`, { ms: SHOWN_MS })
    clearTimeout(timer)
    timer = setTimeout(() => { lost = [] }, SHOWN_MS)
  }

  const front = MainProcess.onEvent('MAIN->OVERLAY::focus-change', ({ game, overlay }) => {
    const was = away
    away = !game && !overlay
    if (was && !away) tell()
  })
  const dropped = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
    if (topic !== 'chat-dropped') return
    const { what, text, id } = data as { what?: string, text: string, id?: string }
    if (id != null) return
    const name = lineName(what, text)
    if (!lost.includes(name)) lost.push(name)
    tell()
  })
  return () => {
    front.abort()
    dropped.abort()
    clearTimeout(timer)
  }
}
