// Travel to an instant buyout seller's hideout, the trade site's own button.
//
// A signed-in /api/trade/fetch gives each instant buyout (merchant tab)
// listing a `hideout_token`: a JWT that expires about 5 minutes after the
// fetch. POST /api/trade/whisper { token } with it, and the game sends you to
// the seller's hideout. The site answers:
//   { success: true }   -> travelling
//   { success: false }  -> "item is in demand"; the site's next click adds
//                          continue: true, which travels anyway
//   { error: { code, message } } (also with HTTP 200) -> refused
// main/src/proxy.ts adds the Origin and Referer this endpoint wants.
import { shallowReactive, shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { hostRequest } from '@/web/woke/shared/host'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { tradeApiPath } from '@/web/price-check/trade/poe2-trade'

export type TravelState =
  | { kind: 'sending' }
  // `at`: when the site said yes; the door shows a tick for TICK_MS after it.
  | { kind: 'travelling', at: number }
  | { kind: 'in-demand' }
  | { kind: 'expired' }
  // 429: `until` is when the site's Retry-After runs out (null: it gave none).
  | { kind: 'limited', until: number | null }
  | { kind: 'failed', reason: string }

// How long the door shows its green tick after the site said yes.
export const TICK_MS = 5000

// Seconds of margin before `exp`: the click, the request and a clock a little
// off from the site's.
const EXP_MARGIN_S = 10

// The token's `exp` in ms since the epoch, or null when it can't be read.
export function tokenExpiry (token: string): number | null {
  const part = token.split('.')[1]
  if (!part) return null
  try {
    const b64 = part.replace(/-/g, '+').replace(/_/g, '/')
    const json = JSON.parse(atob(b64 + '='.repeat((4 - b64.length % 4) % 4))) as { exp?: unknown }
    return typeof json.exp === 'number' ? json.exp * 1000 : null
  } catch {
    return null
  }
}

export function tokenExpired (token: string, now = Date.now()): boolean {
  const exp = tokenExpiry(token)
  // Unreadable: let the site decide.
  return exp != null && now > exp - EXP_MARGIN_S * 1000
}

// Per token, not per listing: a listing keeps its id across searches, but each
// fetch gives it a new token, so a fresh search starts clean.
export const travelStates = shallowReactive(new Map<string, TravelState>())

export function travelState (token: string | undefined): TravelState | undefined {
  return token ? travelStates.get(token) : undefined
}

export type WhisperReply = { success?: boolean, error?: { code?: number, message?: string } | null }

// What a reply means. `status` is the HTTP status, `body` the parsed JSON (or
// null when it wasn't JSON).
export function readReply (status: number, body: WhisperReply | null, retryAfterS: number | null, now = Date.now()): TravelState {
  if (body?.error) {
    const msg = body.error.message?.trim()
    return { kind: 'failed', reason: msg || `Trade site error ${body.error.code ?? status}` }
  }
  if (status === 429) {
    return { kind: 'limited', until: retryAfterS ? now + retryAfterS * 1000 : null }
  }
  if (status < 200 || status >= 300) return { kind: 'failed', reason: `Trade site answered ${status}` }
  if (body?.success === true) return { kind: 'travelling', at: now }
  if (body?.success === false) return { kind: 'in-demand' }
  return { kind: 'failed', reason: 'Unexpected answer from the trade site' }
}

// One request per call. A second click on an in-demand row sends continue.
// While the door shows its tick (the site said yes), further clicks send nothing;
// after it the door is a door again and a click travels again.
export async function travelToHideout (token: string): Promise<void> {
  const prev = travelStates.get(token)
  if (prev?.kind === 'sending' || (prev?.kind === 'travelling' && Date.now() < prev.at + TICK_MS)) return
  // Rate limited: another request now would only make the wait longer.
  if (prev?.kind === 'limited' && prev.until != null && Date.now() < prev.until) return
  if (tokenExpired(token)) {
    setState(token, { kind: 'expired' })
    return
  }
  const body: { token: string, continue?: boolean } = { token }
  if (prev?.kind === 'in-demand') body.continue = true
  setState(token, { kind: 'sending' })
  try {
    const res = await Host.proxy(`${getTradeEndpoint()}${tradeApiPath('whisper')}`, {
      method: 'POST',
      headers: {
        'Accept': 'application/json',
        'Content-Type': 'application/json',
        'X-Requested-With': 'XMLHttpRequest'
      },
      body: JSON.stringify(body)
    })
    let json: WhisperReply | null = null
    try { json = await res.json() as WhisperReply } catch { json = null }
    const retry = Number(res.headers.get('retry-after'))
    setState(token, readReply(res.status, json, Number.isFinite(retry) && retry > 0 ? retry : null))
  } catch (e) {
    setState(token, { kind: 'failed', reason: e instanceof Error && e.message ? e.message : 'No answer from the trade site' })
  }
}

// Signed out of pathofexile.com, the site sends no travel pass on any listing
// (PoE 1 and PoE 2 alike), so instant buyout rows lost their door without a
// word. A merchant row from someone else with no pass anywhere in the results
// means signed out: one pass on any row means signed in, and a row without
// one is just the site's choice.
export function travelNeedsSignIn (rows: ReadonlyArray<{ hasFee: boolean, hideoutToken?: string, isMine: boolean }>): boolean {
  let merchant = false
  for (const r of rows) {
    if (!r.hasFee || r.isMine) continue
    if (r.hideoutToken) return false
    merchant = true
  }
  return merchant
}

// The sign-in the door opens, shared by every price check window.
export const travelSignIn = shallowRef<'idle' | 'waiting'>('idle')

// Opens the app's pathofexile.com sign-in window. 'already' when the app was
// signed in all along (the rows lacked a pass for another reason, or the
// search ran before signing in elsewhere): no window then.
export async function signInForTravel (): Promise<'signed-in' | 'already' | 'no'> {
  if (travelSignIn.value === 'waiting') return 'no'
  travelSignIn.value = 'waiting'
  try {
    const now = await hostRequest('stash-auth-status', { verify: true })
    if (now.signedIn) return 'already'
    // Waits until the sign-in window closes.
    const auth = await hostRequest('stash-sign-in', null, 30 * 60_000)
    return auth.signedIn ? 'signed-in' : 'no'
  } catch {
    return 'no'
  } finally {
    travelSignIn.value = 'idle'
  }
}

// ---- the door: the trip's state shows on the door itself ----
// The row's Listed cell always keeps its time (Guy's picks H1 B, H2 A, H3 A,
// 2026-12-20). The door keeps one box in every state, so nothing moves.

export type DoorLook = 'idle' | 'dim' | 'busy' | 'ok' | 'warn' | 'wait' | 'bad'

export interface TravelDoor {
  look: DoorLook
  // Font Awesome classes for the face; none when the door shows `count`.
  icon?: string
  // A small mark in the door's corner.
  mark?: '!'
  // Seconds left of a rate limit, shown in place of the icon.
  count?: number
  // The word the door slides out on row hover.
  label: string
  title: string
}

const DOOR = 'fas fa-door-open'

/** The door for a listing's pass and its trip state at `now`. */
export function travelDoor (s: TravelState | undefined, token: string, now = Date.now()): TravelDoor {
  if (s?.kind === 'sending') return { look: 'busy', icon: 'fas fa-circle-notch fa-spin', label: 'Sending', title: 'Asking the trade site' }
  if (s?.kind === 'travelling' && now < s.at + TICK_MS) {
    return { look: 'ok', icon: 'fas fa-check', label: 'Sent', title: 'The trade site accepted it: the game loads the hideout' }
  }
  if (s?.kind === 'limited' && s.until != null && now < s.until) {
    const left = Math.ceil((s.until - now) / 1000)
    return { look: 'wait', count: left, label: 'Wait', title: `Rate limited: too many requests to the trade site. Wait ${left}s.` }
  }
  // The pass is too old (or the click found out): dim, until a new search.
  if (s?.kind === 'expired' || tokenExpired(token, now)) {
    return { look: 'dim', icon: DOOR, label: 'Travel', title: 'Search again to travel: the travel pass lasts about 5 minutes after the search' }
  }
  switch (s?.kind) {
    case 'in-demand': return { look: 'warn', icon: DOOR, mark: '!', label: 'Again', title: 'In demand: others are buying this item too. Click again to go anyway.' }
    // No Retry-After: an hourglass (a click asks again). A countdown that ran out: a door again.
    case 'limited': if (s.until == null) return { look: 'wait', icon: 'fas fa-hourglass-half', label: 'Wait', title: 'Rate limited: too many requests to the trade site. Wait a moment.' }
      break
    case 'failed': return { look: 'bad', icon: DOOR, mark: '!', label: 'Travel', title: `Couldn't travel: ${s.reason}. Click to try again.` }
    case 'travelling': return { look: 'idle', icon: DOOR, label: 'Travel', title: 'Sent: the trade site accepted it. Click to travel there again.' }
  }
  return { look: 'idle', icon: DOOR, label: 'Travel', title: "Travel to the seller's hideout" }
}

// ---- the clock the doors read ----
// Ticks only when a door changes: a pass running out, the tick's 5 s ending,
// and each second of a rate limit countdown. Nothing ticks while nothing waits.

export const travelNow = shallowRef(Date.now())
// Passes on screen, by token: their doors dim when they run out.
const passes = new Set<string>()
// Tokens of the listings on screen now (the last list shown).
let shown = new Set<string>()
let tick: ReturnType<typeof setTimeout> | undefined

function passEnd (token: string): number | null {
  const exp = tokenExpiry(token)
  return exp == null ? null : exp - EXP_MARGIN_S * 1000
}

/** The next moment a door changes after `now`, or null. */
export function nextDoorChange (states: Iterable<TravelState>, tokens: Iterable<string>, now: number): number | null {
  let at = Infinity
  const list = [...tokens]
  for (const s of states) {
    if (s.kind === 'travelling' && s.at + TICK_MS > now) at = Math.min(at, s.at + TICK_MS)
    if (s.kind === 'limited' && s.until != null && s.until > now) at = Math.min(at, now + ((s.until - now) % 1000 || 1000))
  }
  for (const t of list) {
    const end = passEnd(t)
    if (end != null && end > now) at = Math.min(at, end + 1)
  }
  return Number.isFinite(at) ? at : null
}

function runClock () {
  clearTimeout(tick)
  const now = Date.now()
  travelNow.value = now
  for (const t of passes) { const end = passEnd(t); if (end == null || end <= now) passes.delete(t) }
  // Only doors on screen count down: a closed window's long wait ticks nothing.
  const at = nextDoorChange([...shown].map(t => travelStates.get(t)).filter((x): x is TravelState => x != null), passes, now)
  tick = at == null ? undefined : setTimeout(runClock, Math.max(at - now, 16))
}

function setState (token: string, s: TravelState) {
  travelStates.set(token, s)
  runClock()
}

/** The passes a list shows: their doors dim on time once each runs out. */
export function watchTravelPasses (tokens: Iterable<string | undefined>) {
  shown = new Set([...tokens].filter((t): t is string => !!t))
  passes.clear()
  for (const t of shown) passes.add(t)
  runClock()
}
