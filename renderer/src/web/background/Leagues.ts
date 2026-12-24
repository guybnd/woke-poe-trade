// The leagues of the game being played, and the one prices and searches are for.
import { computed, readonly, shallowRef } from 'vue'
import { createGlobalState } from '@/util/vue'
import { AppConfig, poeWebApi } from '@/web/Config'
import { Host } from './IPC'
import { ensureWokeConfig } from '@/web/woke/modules'
import { fallbackLeague, leagueCheckDelay, leagueRetryDelay, newLeagueOffer, rememberLeagues } from '@/web/woke/shared/league-pick'
import { isPoe2Data } from '@/assets/data'
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT, poe2Leagues, poe2FirstLeague } from '@/web/price-check/trade/poe2-trade'

// Always there, in English and in Traditional Chinese.
export const PERMANENT_SC = ['Standard', '標準模式']
const PERMANENT_HC = ['Hardcore', '專家模式']

interface League {
  id: string
  // Has a trade economy of its own, so prices.
  isPopular: boolean
  // From this launch's read only, not last launch's list.
  startAt?: number
}

/** What the settings keep between launches: the leagues last listed, and every one seen. */
interface RememberedLeagues { list: string[], known: string[] }

// PoE 2 keeps its own league and list, so playing it never moves PoE 1's pick.
const saved = {
  get league () {
    return isPoe2Data() ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId
  },
  set league (id: string | undefined) {
    if (isPoe2Data()) this.changePoe2({ leagueId: id })
    else AppConfig().leagueId = id
  },
  get lists () {
    const { woke } = AppConfig()
    return isPoe2Data() ? woke?.poe2?.leagues : woke?.leagues
  },
  set lists (leagues: RememberedLeagues | undefined) {
    if (isPoe2Data()) this.changePoe2({ leagues })
    else ensureWokeConfig(AppConfig()).woke.leagues = leagues
  },
  changePoe2 (part: { leagueId?: string, leagues?: RememberedLeagues }) {
    const { woke } = ensureWokeConfig(AppConfig())
    woke.poe2 = { ...woke.poe2, ...part }
  }
}

export const useLeagues = createGlobalState(() => {
  const listed = shallowRef<League[]>([])
  const isLoading = shallowRef(false)
  const error = shallowRef<string | null>(null)
  // One that opened since the last launch, offered in the price check.
  const offer = shallowRef<string | null>(null)
  let failures = 0
  let retryTimer: ReturnType<typeof setTimeout> | undefined
  let checkTimer: ReturnType<typeof setTimeout> | undefined

  const find = (id: string | undefined) => listed.value.find(league => league.id === id)
  const listedIds = () => listed.value.map(league => league.id)

  // Unset until there is a list.
  const selectedId = computed<string | undefined>({
    get: () => listed.value.length ? saved.league : undefined,
    set: (id) => { saved.league = id }
  })
  const selected = computed(() => {
    const id = saved.league
    if (!id) return undefined
    return { id, realm: AppConfig().realm, isPopular: !isPrivateLeague(id) && Boolean(find(id)?.isPopular) }
  })
  // When the picked league opened, for the item data checks.
  const startedAt = computed(() => find(selectedId.value)?.startAt ?? null)

  // Read at launch. A failed read is tried again, after 1, 2, then every 5
  // minutes, and that stops at the first answer.
  async function load () {
    clearTimeout(retryTimer)
    retryTimer = undefined
    // Last launch's list until this launch's read answers, so a failed read at
    // a league's launch hour still has a league to price in. Read here, not
    // when this is first used: that can be before the settings load.
    if (!listed.value.length) {
      listed.value = (saved.lists?.list ?? []).map(id => ({ id, isPopular: true }))
    }
    isLoading.value = true
    error.value = null
    try {
      listed.value = await readLeagues()
      failures = 0
      const start = startLeague(listedIds(), saved.league, isPoe2Data())
      if (start !== saved.league) saved.league = start
      rememberList()
    } catch (e) {
      error.value = (e as Error).message
      failures++
      retryTimer = setTimeout(() => { load().catch(() => {}) }, leagueRetryDelay(failures))
    } finally {
      isLoading.value = false
      scheduleCheck()
    }
  }

  // The list is read again now and then, so a league that opens while the app
  // runs is listed and offered. It never moves your pick, and a failed read
  // waits for the next one.
  function scheduleCheck () {
    clearTimeout(checkTimer)
    const opensAt = isPoe2Data() && !find(POE2_FIRST_LEAGUE) ? POE2_FIRST_LEAGUE_AT : null
    checkTimer = setTimeout(() => { check().catch(() => {}) }, leagueCheckDelay(opensAt))
  }
  async function check () {
    const poe2 = isPoe2Data()
    const { realm } = AppConfig()
    try {
      // A launch read that failed is being tried again already.
      if (isLoading.value || error.value) return
      const leagues = await readLeagues(poe2)
      if (isLoading.value || poe2 !== isPoe2Data() || realm !== AppConfig().realm) return
      listed.value = leagues
      rememberList()
    } catch {
    } finally {
      scheduleCheck()
    }
  }

  function rememberList () {
    const list = listedIds()
    const known = saved.lists?.known
    offer.value = newLeagueOffer(list, known, selectedId.value)
    // A league offered stays unknown until it's picked or turned down.
    saved.lists = { list, known: rememberLeagues(list.filter(id => id !== offer.value), known) }
  }

  function settleOffer (pick: boolean) {
    const id = offer.value
    if (!id) return
    if (pick) selectedId.value = id
    offer.value = null
    const lists = saved.lists
    saved.lists = { list: lists?.list ?? listedIds(), known: rememberLeagues([id], lists?.known) }
  }

  return {
    list: readonly(listed),
    selectedId,
    selected,
    startedAt,
    offer: readonly(offer),
    settleOffer,
    isLoading,
    error,
    load
  }
})

/** A game's league list, this start's unless told otherwise (setup asks for both games'). */
export async function readLeagues (poe2 = isPoe2Data()): Promise<League[]> {
  // PoE 2's leagues come from its trade site.
  const path = poe2 ? 'api/trade2/data/leagues' : 'api/leagues?type=main&realm=pc'
  const response = await Host.proxy(`${poeWebApi(poe2)}/${path}`)
  // The headers say why (a rate limit, Cloudflare).
  if (!response.ok) throw new Error(JSON.stringify(Object.fromEntries(response.headers)))
  const answer = await response.json()
  const leagues = poe2 ? poe2Listed(answer) : poe1Listed(answer)
  // An empty answer would leave no league at all.
  if (!leagues.length) throw new Error('The league list came back empty')
  return leagues
}

function poe2Listed (answer: Parameters<typeof poe2Leagues>[0]): League[] {
  return poe2Leagues(answer).map(id => ({
    id,
    isPopular: true,
    // "HC Conquerors" opens with Conquerors.
    ...(id.replace(/^HC /, '') === POE2_FIRST_LEAGUE ? { startAt: POE2_FIRST_LEAGUE_AT } : {})
  }))
}

interface Poe1League {
  id: string
  event?: boolean
  startAt?: string | null
  rules: Array<{ id: string }>
}

// Leagues people trade in: no solo ones, no Ruthless ones unless it's an event.
function poe1Listed (answer: Poe1League[]): League[] {
  return answer
    .filter(({ id, event, rules }) => {
      const has = (rule: string) => rules.some(r => r.id === rule)
      return !PERMANENT_HC.includes(id) && !has('NoParties') && (event || !has('HardMode'))
    })
    .map(({ id, startAt }) => {
      const opened = Date.parse(startAt ?? '')
      return { id, isPopular: true, ...(Number.isNaN(opened) ? {} : { startAt: opened }) }
    })
}

/** The league to be on with this list: the saved one while it's listed or
 *  private. A fresh PoE 2 profile starts on the challenge league (poe2-trade.ts);
 *  otherwise the challenge league (second listed), never a hardcore one for a
 *  softcore player. */
export function startLeague (ids: readonly string[], saved: string | undefined, poe2: boolean): string | undefined {
  if (saved && (ids.includes(saved) || isPrivateLeague(saved))) return saved
  return (poe2 && !saved ? poe2FirstLeague(ids) : undefined) ?? fallbackLeague(ids, saved)
}

// "My league (PL12345)". A Ruthless one has no economy to price in either.
function isPrivateLeague (id: string) {
  return id.includes('Ruthless') || /\(PL\d+\)$/.test(id)
}
