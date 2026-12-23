import { computed, shallowRef, readonly } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { AppConfig, poeWebApi } from '@/web/Config'
import { Host } from './IPC'
import { ensureWokeConfig } from '@/web/woke/modules'
import { fallbackLeague, leagueCheckDelay, leagueRetryDelay, newLeagueOffer, rememberLeagues } from '@/web/woke/shared/league-pick'
import { isPoe2Data } from '@/assets/data'
import { POE2_FIRST_LEAGUE, POE2_FIRST_LEAGUE_AT, poe2Leagues, poe2FirstLeague } from '@/web/price-check/trade/poe2-trade'

// pc-ggg, pc-garena
export const PERMANENT_SC = ['Standard', '標準模式']
const PERMANENT_HC = ['Hardcore', '專家模式']

interface ApiLeague {
  id: string
  event?: boolean
  startAt?: string | null
  rules: Array<{ id: string }>
}

interface League {
  id: string
  isPopular: boolean
  // woke: from this launch's read only, not last launch's list.
  startAt?: number
}

export const useLeagues = createGlobalState(() => {
  const isLoading = shallowRef(false)
  const error = shallowRef<string | null>(null)
  const tradeLeagues = shallowRef<League[]>([])
  // woke: a league that opened since the last launch, offered in the price check.
  const offer = shallowRef<string | null>(null)
  let failures = 0
  let retryTimer: ReturnType<typeof setTimeout> | undefined

  // woke: PoE 2 keeps its own league and league list (WOKEPOET-732), so
  // playing it never moves PoE 1's pick.
  const savedLeagueId = () => isPoe2Data() ? AppConfig().woke?.poe2?.leagueId : AppConfig().leagueId
  const saveLeagueId = (id: string | undefined) => {
    if (!isPoe2Data()) { AppConfig().leagueId = id; return }
    const woke = ensureWokeConfig(AppConfig()).woke
    woke.poe2 = { ...woke.poe2, leagueId: id }
  }
  const savedLists = () => {
    const woke = AppConfig().woke
    return isPoe2Data() ? woke?.poe2?.leagues : woke?.leagues
  }
  const saveLists = (lists: { list: string[], known: string[] }) => {
    const woke = ensureWokeConfig(AppConfig()).woke
    if (isPoe2Data()) woke.poe2 = { ...woke.poe2, leagues: lists }
    else woke.leagues = lists
  }

  const selectedId = computed<string | undefined>({
    get () {
      return (tradeLeagues.value.length)
        ? savedLeagueId()
        : undefined
    },
    set (id) {
      saveLeagueId(id)
    }
  })

  const selected = computed(() => {
    const leagueId = savedLeagueId()
    if (!tradeLeagues.value || !leagueId) return undefined
    const listed = tradeLeagues.value.find(league => league.id === leagueId)
    return {
      id: leagueId,
      realm: AppConfig().realm,
      isPopular: !isPrivateLeague(leagueId) && Boolean(listed?.isPopular)
    }
  })

  // woke: when the picked league opened, for the item data checks.
  const startedAt = computed(() => tradeLeagues.value.find(league => league.id === selectedId.value)?.startAt ?? null)

  // woke: the list is read again now and then, so a league that opens while
  // the app runs is listed and offered. It never moves your pick, and a failed
  // read waits for the next one.
  let checkTimer: ReturnType<typeof setTimeout> | undefined
  function scheduleCheck () {
    clearTimeout(checkTimer)
    const opensAt = isPoe2Data() && !tradeLeagues.value.some(l => l.id === POE2_FIRST_LEAGUE) ? POE2_FIRST_LEAGUE_AT : null
    checkTimer = setTimeout(() => { check().catch(() => {}) }, leagueCheckDelay(opensAt))
  }
  async function check () {
    const poe2 = isPoe2Data()
    const realm = AppConfig().realm
    try {
      // A launch read that failed is being tried again already.
      if (isLoading.value || error.value) return
      const listed = await readLeagues(poe2)
      if (isLoading.value || poe2 !== isPoe2Data() || realm !== AppConfig().realm) return
      tradeLeagues.value = listed
      rememberList()
    } catch {
    } finally {
      scheduleCheck()
    }
  }

  // woke: read at launch. A failed read is tried again, after 1, 2, then every
  // 5 minutes, and that stops at the first answer.
  async function load () {
    clearTimeout(retryTimer)
    retryTimer = undefined
    // woke: last launch's list until this launch's read answers, so a failed
    // read at a league's launch hour still has a league to price in. Read here,
    // not when this is first used: that can be before the settings load.
    if (!tradeLeagues.value.length) {
      tradeLeagues.value = (savedLists()?.list ?? []).map(id => ({ id, isPopular: true }))
    }
    isLoading.value = true
    error.value = null

    try {
      tradeLeagues.value = await readLeagues()
      failures = 0

      const start = startLeague(tradeLeagues.value.map(l => l.id), savedLeagueId(), isPoe2Data())
      if (start !== savedLeagueId()) selectedId.value = start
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

  function rememberList () {
    const ids = tradeLeagues.value.map(league => league.id)
    const known = savedLists()?.known
    offer.value = newLeagueOffer(ids, known, selectedId.value)
    // A league offered stays unknown until it's picked or turned down.
    const remembered = rememberLeagues(ids.filter(id => id !== offer.value), known)
    saveLists({ list: ids, known: remembered })
  }

  function settleOffer (pick: boolean) {
    const id = offer.value
    if (!id) return
    if (pick) selectedId.value = id
    offer.value = null
    const lists = savedLists()
    saveLists({
      list: lists?.list ?? tradeLeagues.value.map(league => league.id),
      known: rememberLeagues([id], lists?.known)
    })
  }

  return {
    isLoading,
    error,
    selectedId,
    selected,
    list: readonly(tradeLeagues),
    load,
    offer: readonly(offer),
    startedAt,
    settleOffer
  }
})

// woke: a game's league list, this start's unless told otherwise (setup asks
// for both games').
export async function readLeagues (poe2 = isPoe2Data()): Promise<League[]> {
  // PoE 2's leagues come from its trade site.
  const site = poeWebApi(poe2)
  const response = await Host.proxy(poe2 ? `${site}/api/trade2/data/leagues` : `${site}/api/leagues?type=main&realm=pc`)
  if (!response.ok) throw new Error(JSON.stringify(Object.fromEntries(response.headers)))
  const json = await response.json()
  const listed = poe2
    // "HC Conquerors" opens with Conquerors.
    ? poe2Leagues(json).map(id => ({ id, isPopular: true, ...(id.replace(/^HC /, '') === POE2_FIRST_LEAGUE ? { startAt: POE2_FIRST_LEAGUE_AT } : {}) }))
    : poe1Listed(json as ApiLeague[])
  // An empty answer would leave no league at all.
  if (!listed.length) throw new Error('The league list came back empty')
  return listed
}

// woke: the league to be on with this list: the saved one while it's listed or
// private. A fresh PoE 2 profile starts on the challenge league (poe2-trade.ts);
// otherwise the challenge league (second listed), never a hardcore one for a
// softcore player.
export function startLeague (ids: readonly string[], saved: string | undefined, poe2: boolean): string | undefined {
  if (saved && (ids.includes(saved) || isPrivateLeague(saved))) return saved
  return (poe2 && !saved ? poe2FirstLeague(ids) : undefined) ?? fallbackLeague(ids, saved)
}

function isPrivateLeague (id: string) {
  if (id.includes('Ruthless')) {
    return true
  }
  return /\(PL\d+\)$/.test(id)
}

// woke: PoE 1's leagues, as the price check lists them.
function poe1Listed (leagues: ApiLeague[]) {
  return leagues
    .filter(league =>
      !PERMANENT_HC.includes(league.id) &&
    !league.rules.some(rule => rule.id === 'NoParties' ||
      (rule.id === 'HardMode' && !league.event)))
    .map(league => {
      const startAt = league.startAt ? Date.parse(league.startAt) : NaN
      return { id: league.id, isPopular: true, ...(Number.isFinite(startAt) ? { startAt } : {}) }
    })
}
