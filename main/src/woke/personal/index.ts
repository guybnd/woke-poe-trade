// The stash reader (Net worth). On by default, and quiet: it asks
// pathofexile.com nothing until the player signs in (stashSignedIn). A player
// turns it off in Settings > Modules > Economy; a file named personal.flag in
// the app's data folder keeps it on. Off, no handler is registered, nothing
// listens to the game log, and the overlay is told it's off, so it shows
// nothing either. Turning it off signs out and undoes all that.
import fs from 'fs'
import path from 'path'
import { app, BrowserWindow, net, session } from 'electron'
import type { Logger } from '../../RemoteLogger'
import type { GameLogWatcher } from '../../host-files/GameLogWatcher'
import { allowSignInWindow, isWebUrl } from '../web-guard'
import { appPrefs, setAppPrefs } from '../app-prefs'
import { entersArea, entersHideout } from './stash-parse'
import { POE_SITE, StashReader, fetchAccountName, readCache, readSavedAccount, saveAccount } from './stash-reader'
import type { Fetcher, HttpReply, ReaderStatus } from './stash-reader'
import { TEMPLATES, deleteSet, fitsTemplate, readLeagueTabs, saveSet, setChoice } from './tab-choice'
import type { TabChoice } from './tab-choice'
import { WornReader } from './worn-items'
import { TradeHistory } from './trade-history'
import type { SalesReadMode } from './trade-history'
import { CharacterSync, fileStore } from './character-sync'
import { CATEGORY_LABELS, EXCLUSIONS, Poe2StashSync, cleanExclusions, entersHubArea } from './poe2-stash-sync'
import { tradeTraffic } from '../trade-traffic'
import { tradeAllowance } from '../trade-allowance'
import { activeGame } from '../game'
import type { WokeHandler } from '../../../../ipc/woke-ops'

export const PERSONAL_FLAG = 'personal.flag'

export function personalFlagOn (dir = app.getPath('userData')): boolean {
  try {
    return fs.statSync(path.join(dir, PERSONAL_FLAG)).isFile()
  } catch {
    return false
  }
}


export interface PersonalPrefs {
  experimental: boolean
  stashReader: boolean
  // The player signed in here (app-prefs.ts). Left out: no.
  stashSignedIn?: boolean
  // PoE 2 stash sync (poe2-stash-sync.ts); left out: off.
  poe2StashSync?: boolean
  poe2StashExclude?: string[]
}

export interface PersonalContext {
  register: <K extends ReaderOp>(op: K, handler: WokeHandler<K>) => void
  unregister: (op: ReaderOp) => void
  broadcast: (topic: string, data: unknown) => void
  logger: Logger
  gameLog: Pick<GameLogWatcher, 'onLines'>
  // Tests swap these; the app uses woke-app.json and the cookie store.
  prefs?: { get: () => PersonalPrefs, set: (patch: Partial<PersonalPrefs>) => void }
  signOut?: () => Promise<void>
}

// What the overlay is told. forced: personal.flag, so it can't be turned off.
export interface PersonalState {
  on: boolean
  forced: boolean
  unlocked: boolean
  signedIn: boolean
}

export interface PersonalControl {
  state: () => PersonalState
  setOn: (on: boolean) => Promise<PersonalState>
  setUnlocked: (unlocked: boolean) => Promise<PersonalState>
}

// Every op the reader adds. None may share a name with an always-on handler:
// turning the reader off removes them.
export const READER_OPS = [
  'stash-auth-status', 'stash-sign-in', 'stash-sign-out', 'stash-reader-config',
  'stash-reader-status', 'stash-reader-read', 'stash-cache',
  'stash-tab-list', 'stash-tab-choice', 'stash-tab-set-save', 'stash-tab-set-delete',
  'worn-items', 'character-sync', 'trade-history', 'poe2-stash', 'poe2-stash-history', 'poe2-stash-sync-set', 'poe2-sync-exclusions', 'poe2-stash-sync-pause'
] as const
export type ReaderOp = typeof READER_OPS[number]

const ids = (v: unknown): string[] => Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : []

const TIMEOUT_MS = 30_000

// GET with the default session's cookies (the same store the trade proxy and
// the sign-in window use). Redirects aren't followed: one to the login page
// means signed out.
export const sessionFetch: Fetcher = (url) => new Promise<HttpReply>((resolve, reject) => {
  const req = net.request({
    url,
    method: 'GET',
    useSessionCookies: true,
    redirect: 'manual',
    // JSON for the stash, HTML for /my-account (the account name).
    headers: { 'user-agent': app.userAgentFallback, accept: 'application/json, text/html;q=0.9' }
  })
  const timer = setTimeout(() => { req.abort(); reject(new Error('pathofexile.com did not answer.')) }, TIMEOUT_MS)
  req.on('redirect', (status, _method, _url, headers) => {
    clearTimeout(timer)
    req.abort()
    resolve({ status, headers: headers as HttpReply['headers'], body: '' })
  })
  req.on('response', (res) => {
    const chunks: Buffer[] = []
    res.on('data', (c: Buffer) => chunks.push(c))
    res.on('end', () => {
      clearTimeout(timer)
      resolve({ status: res.statusCode, headers: res.headers as HttpReply['headers'], body: Buffer.concat(chunks).toString('utf8') })
    })
    res.on('error', (e: Error) => { clearTimeout(timer); reject(e) })
  })
  req.on('error', (e) => { clearTimeout(timer); reject(e) })
  req.end()
})

// POST a JSON body with the same session (the PoE 2 trade search).
export const sessionPost = (url: string, body: string) => new Promise<HttpReply>((resolve, reject) => {
  const req = net.request({
    url,
    method: 'POST',
    useSessionCookies: true,
    redirect: 'manual',
    headers: { 'user-agent': app.userAgentFallback, accept: 'application/json', 'content-type': 'application/json' }
  })
  const timer = setTimeout(() => { req.abort(); reject(new Error('pathofexile.com did not answer.')) }, TIMEOUT_MS)
  req.on('redirect', (status, _method, _url, headers) => {
    clearTimeout(timer)
    req.abort()
    resolve({ status, headers: headers as HttpReply['headers'], body: '' })
  })
  req.on('response', (res) => {
    const chunks: Buffer[] = []
    res.on('data', (c: Buffer) => chunks.push(c))
    res.on('end', () => {
      clearTimeout(timer)
      resolve({ status: res.statusCode, headers: res.headers as HttpReply['headers'], body: Buffer.concat(chunks).toString('utf8') })
    })
    res.on('error', (e: Error) => { clearTimeout(timer); reject(e) })
  })
  req.on('error', (e) => { clearTimeout(timer); reject(e) })
  req.write(body)
  req.end()
})

async function removeLoginCookies () {
  const cookies = session.defaultSession.cookies
  for (const url of [POE_SITE, 'https://pathofexile.com']) {
    await cookies.remove(url, 'POESESSID').catch(() => {})
  }
  await cookies.flushStore().catch(() => {})
}

let signInWindow: BrowserWindow | null = null
// Its answer: asked twice (Settings and Net worth), both wait for the one window.
let signInDone: Promise<string | null> | null = null

function closeSignIn () {
  if (signInWindow && !signInWindow.isDestroyed()) signInWindow.close()
}

// A small pathofexile.com window on the default session. Done when the site
// says who is signed in, or when it is closed. onUnsure: closed after the
// account page opened in it (signed out, that page goes to the login instead)
// though the site never told us the name.
function openSignIn (onAccount: (account: string) => void, onUnsure: () => void): Promise<string | null> {
  if (signInWindow && !signInWindow.isDestroyed() && signInDone) {
    signInWindow.focus()
    return signInDone
  }
  const win = new BrowserWindow({
    width: 520,
    height: 760,
    title: 'Sign in to pathofexile.com',
    autoHideMenuBar: true,
    alwaysOnTop: true,
    webPreferences: { session: session.defaultSession, sandbox: true, contextIsolation: true, nodeIntegration: false }
  })
  signInWindow = win
  allowSignInWindow(win.webContents)
  // Sign-in through Steam or another site stays in this window.
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (isWebUrl(url)) win.loadURL(url).catch(() => {})
    return { action: 'deny' }
  })

  signInDone = new Promise((resolve) => {
    let found: string | null = null
    let sawAccount = false
    let checking = false
    let again = false
    const check = async () => {
      if (checking) { again = true; return }
      checking = true
      try {
        do {
          again = false
          const name = await fetchAccountName(sessionFetch).catch(() => null)
          if (name) {
            found = name
            onAccount(name)
            if (!win.isDestroyed()) win.close()
            return
          }
        } while (again)
      } finally {
        checking = false
      }
    }
    const onCookie = (_e: unknown, cookie: Electron.Cookie, _cause: string, removed: boolean) => {
      if (!removed && cookie.name === 'POESESSID' && /pathofexile\.com$/.test(cookie.domain ?? '')) check().catch(() => {})
    }
    session.defaultSession.cookies.on('changed', onCookie)
    win.webContents.on('did-navigate', (_e, url, status) => {
      if (url.startsWith(`${POE_SITE}/my-account`) && status === 200) sawAccount = true
      if (url.startsWith(POE_SITE) && !/\/login/.test(url)) check().catch(() => {})
    })
    win.on('closed', () => {
      session.defaultSession.cookies.removeListener('changed', onCookie)
      signInWindow = null
      if (!found && sawAccount) onUnsure()
      resolve(found)
    })
    win.loadURL(`${POE_SITE}/login`).catch(() => {})
  })
  return signInDone
}

const SIGN_IN_FIRST = 'Sign in to pathofexile.com first.'
const SIGNED_OUT_REPLY: HttpReply = { status: 401, headers: {}, body: '' }

// Registers the reader's handlers and the game log hook. Returns the undo.
function startReader (ctx: PersonalContext, prefs: { get: () => PersonalPrefs, set: (patch: Partial<PersonalPrefs>) => void }, forced: boolean, onSignedIn: () => void): () => void {
  let live = true
  // Before the player has signed in the ops below turn a read down themselves,
  // so it leaves no cooldown and no "signed out" error behind. Every call the
  // readers make also goes through these two, which send nothing until then.
  let mayAsk = forced || prefs.get().stashSignedIn === true
  const siteFetch: Fetcher = async (url) => mayAsk ? await sessionFetch(url) : SIGNED_OUT_REPLY
  const sitePost = async (url: string, body: string) => mayAsk ? await sessionPost(url, body) : SIGNED_OUT_REPLY
  // Counted so an answer still on its way can't undo a sign-out.
  let signOuts = 0
  const setSignedIn = (yes: boolean) => {
    if (!live) return
    mayAsk = forced || yes
    if ((prefs.get().stashSignedIn === true) === yes) return
    prefs.set({ stashSignedIn: yes })
    onSignedIn()
  }
  const reader = new StashReader({
    fetch: siteFetch,
    now: () => Date.now(),
    sleep: async (ms) => { await new Promise(resolve => setTimeout(resolve, ms)) },
    // A read that was under way when it was turned off says nothing more.
    onStatus: (s) => { if (live) ctx.broadcast('stash-reader', s) },
    choice: async (league) => (await readLeagueTabs(league)).choice
  })
  readSavedAccount().then(a => { if (a && live && !signOuts) { setSignedIn(true); reader.restoreAccount(a) } }).catch(() => {})
  const worn = new WornReader({
    fetch: siteFetch,
    now: () => Date.now(),
    account: () => reader.account ?? reader.fallbackAccount,
    league: () => reader.league,
    log: (line) => ctx.logger.write(line),
    signedOut: () => {
      if (!live || !reader.account) return
      reader.signedOut()
      saveAccount(null).catch(() => {})
    }
  })

  // Your character, kept apart from any PoB build (character-sync.ts).
  const character = new CharacterSync({
    fetch: siteFetch,
    now: () => Date.now(),
    account: () => reader.account ?? reader.fallbackAccount,
    league: () => reader.league,
    store: fileStore(path.join(app.getPath('userData'), 'woke-character')),
    onStatus: (s) => { if (live) ctx.broadcast('character-sync', s) },
    log: (line) => ctx.logger.write(line),
    signedOut: () => {
      if (!live || !reader.account) return
      reader.signedOut()
      saveAccount(null).catch(() => {})
    }
  })

  // Your sold items (trade-history.ts), for Net worth's Sold section and Sales view.
  const sales = new TradeHistory({
    fetch: siteFetch,
    now: () => Date.now(),
    log: (line) => ctx.logger.write(line),
    signedOut: () => {
      if (!live || !reader.account) return
      reader.signedOut()
      saveAccount(null).catch(() => {})
    }
  })

  const authStatus = async (verify: boolean) => {
    if (verify && mayAsk) {
      const before = signOuts
      const name = await fetchAccountName(siteFetch).catch(() => undefined)
      if (!live || signOuts !== before) return { signedIn: false, account: null }
      // undefined: no answer (offline, busy). Keep what we knew.
      if (name === null) {
        reader.signedOut()
        await saveAccount(null)
      } else if (name) {
        sales.signedIn()
        reader.signedIn(name)
        await saveAccount(name)
      }
    }
    return { signedIn: !!reader.account, account: reader.account }
  }

  // PoE 2 stash sync (experimental, its own switch): public tabs read through
  // the PoE 2 trade site (poe2-stash-sync.ts). Gives way to price checks.
  const poe2Stash = new Poe2StashSync({
    get: siteFetch,
    post: sitePost,
    now: () => Date.now(),
    sleep: async (ms) => { await new Promise(resolve => setTimeout(resolve, ms)) },
    busyFor: () => tradeTraffic.busyFor(),
    report: (kind, status, headers, category) => { tradeAllowance.record(kind, status, headers, { source: 'stash-sync', category }) },
    exclude: () => prefs.get().poe2StashExclude ?? [],
    onStatus: (r) => { if (live) ctx.broadcast('poe2-stash', r) },
    log: (line) => ctx.logger.write(line),
    signedOut: () => {
      if (!live || !reader.account) return
      reader.signedOut()
      saveAccount(null).catch(() => {})
    }
  })
  const unlistenTrade = tradeTraffic.listen((kind, status, headers) => { poe2Stash.onTrade(kind, status, headers) })
  const poe2StashOn = () => prefs.get().poe2StashSync === true
  // The league the overlay last asked the PoE 2 stash for.
  let poe2StashLeague: string | null = null
  const poe2Account = () => reader.account ?? reader.fallbackAccount

  // The league the overlay last asked sales for. PoE 2 has no Net worth to
  // set the reader's league, so its hideout reads follow the sales view's.
  let salesLeague: string | null = null

  const sameLeague = (args: { league?: unknown } | null | undefined) =>
    typeof args?.league === 'string' && args.league === reader.league ? args.league : null

  const ops: { [K in ReaderOp]: WokeHandler<K> } = {
    'stash-auth-status': async (args) => await authStatus(args?.verify === true),
    'stash-sign-in': async () => {
      const account = await openSignIn((name) => {
        if (!live) return
        setSignedIn(true)
        // Before the reader says so: the overlay asks for your sales on that.
        sales.signedIn()
        reader.signedIn(name)
        saveAccount(name).catch(() => {})
      }, () => { setSignedIn(true) })
      if (!live) return { signedIn: false, account: null }
      return { signedIn: !!(account ?? reader.account), account: account ?? reader.account }
    },
    'stash-sign-out': async () => {
      signOuts++
      poe2Stash.signedOut()
      setSignedIn(false)
      await (ctx.signOut ?? removeLoginCookies)()
      reader.signedOut()
      await saveAccount(null)
      return { signedIn: false, account: null }
    },
    // The overlay says which league to read (and the Account name setting).
    'stash-reader-config': async (args) => {
      reader.fallbackAccount = typeof args?.accountName === 'string' && args.accountName.trim() ? args.accountName.trim() : null
      await reader.setLeague(typeof args?.league === 'string' && args.league ? args.league : null)
      return reader.current
    },
    'stash-reader-status': async () => reader.current,
    'stash-reader-read': async () => mayAsk ? await reader.read('manual') : reader.current,
    'stash-cache': async (args) => {
      const league = typeof args?.league === 'string' ? args.league : reader.league
      return league ? await readCache(league) : null
    },
    // The tab picker: the league's tabs (one call), what each template picks,
    // what is chosen now and the saved sets.
    'stash-tab-list': async () => {
      if (!mayAsk) return { error: SIGN_IN_FIRST }
      const r = await reader.listTabs()
      if (!live) return { error: 'The stash reader is off.' }
      if ('error' in r) return r
      // Switched league meanwhile: that list isn't this league's.
      if (r.league !== reader.league) return { error: 'The league changed. Open it again.' }
      const { league, tabs } = r
      const fits = Object.fromEntries(TEMPLATES.map(t => [t, tabs.filter(tab => fitsTemplate(t, tab)).map(tab => tab.id)]))
      return { league, tabs, fits, ...await readLeagueTabs(league) }
    },
    // Writes name the league the picker was showing, and only that one.
    'stash-tab-choice': async (args) => {
      const league = sameLeague(args)
      const template = args?.template as TabChoice['template']
      if (!league || !(TEMPLATES.includes(template as never) || template === 'custom')) return null
      return await setChoice(league, { template, ids: ids(args?.ids), ...(typeof args?.set === 'string' ? { set: args.set } : {}) })
    },
    'stash-tab-set-save': async (args) => {
      const league = sameLeague(args)
      if (!league || typeof args?.name !== 'string') return null
      const at = typeof args?.restoreAt === 'number' && Number.isFinite(args.restoreAt) ? { at: args.restoreAt } : undefined
      return await saveSet(league, args.name, ids(args?.ids), at)
    },
    'stash-tab-set-delete': async (args) => {
      const league = sameLeague(args)
      if (!league || typeof args?.name !== 'string') return null
      return await deleteSet(league, args.name)
    },
    // The gear the character wears now, for the price check's compare.
    'worn-items': async (args) => {
      if (!mayAsk) return { error: SIGN_IN_FIRST }
      const hint = typeof args?.character === 'string' ? args.character.trim() : ''
      return await worn.read(hint).catch((e: Error) => ({ error: e.message }))
    },
    // Your sales in a league (the reader's league when left out). read:
    // 'manual' (Refresh), 'auto' (at most every 30 min) or 'none' (the file).
    'trade-history': async (args) => {
      const league = typeof args?.league === 'string' && args.league ? args.league : reader.league
      if (!league) return null
      salesLeague = league
      const mode: SalesReadMode = !mayAsk ? 'none' : args?.read === 'manual' || args?.read === 'auto' ? args.read : 'none'
      return await sales.read(league, mode)
    },
    // The PoE 2 stash: the file, or a sync (Sync now). Off: nothing.
    'poe2-stash': async (args) => {
      if (!poe2StashOn()) return { off: true }
      const league = typeof args?.league === 'string' && args.league ? args.league : poe2StashLeague
      if (!league) return null
      poe2StashLeague = league
      const read = mayAsk && args?.read === 'manual' ? 'manual' : 'none'
      // A sync takes minutes: answered now, its progress and end come as events.
      // Started (or turned down) before the answer, so the answer says running.
      if (read === 'manual') {
        const run = await poe2Stash.begin(league, poe2Account(), 'manual')
        run?.done.catch((e: Error) => ctx.logger.write(`warn [poe2-stash] ${e.message}`))
      }
      return await poe2Stash.read(league, poe2Account(), 'none')
    },
    // Net worth's PoE 2 history (poe2-stash-history.ts): read, or add the
    // point the overlay priced for a sync.
    'poe2-stash-history': async (args) => {
      if (!poe2StashOn()) return { off: true }
      const league = typeof args?.league === 'string' && args.league ? args.league : null
      if (!league) return null
      return await poe2Stash.history(league, args?.point)
    },
    // Categories the sync leaves out: read (no args) or set (exclude).
    'poe2-sync-exclusions': async (args) => {
      if (Array.isArray(args?.exclude)) prefs.set({ poe2StashExclude: cleanExclusions(args.exclude) })
      else if (typeof args?.category === 'string' && typeof args.excluded === 'boolean') {
        const now = cleanExclusions(prefs.get().poe2StashExclude).filter(k => k !== args.category)
        prefs.set({ poe2StashExclude: cleanExclusions(args.excluded ? [...now, args.category] : now) })
      }
      const excluded = cleanExclusions(prefs.get().poe2StashExclude)
      return { excluded, options: EXCLUSIONS.map(key => ({ key, label: CATEGORY_LABELS[key] ?? key })) }
    },
    // Pause sync for a while (the trade allowance card's button): minutes > 0
    // pauses (a sync under way stops at its next call), 0 resumes, none reads.
    'poe2-stash-sync-pause': async (args) => {
      const minutes = typeof args?.minutes === 'number' && Number.isFinite(args.minutes) ? Math.min(Math.max(args.minutes, 0), 24 * 60) : null
      if (minutes != null) poe2Stash.pause(minutes > 0 ? Date.now() + minutes * 60_000 : 0)
      return { pausedUntil: poe2Stash.pausedUntil }
    },
    'poe2-stash-sync-set': async (args) => {
      const on = args?.on === true
      prefs.set({ poe2StashSync: on })
      if (on) poe2Stash.resume()
      else poe2Stash.cancel()
      return { on }
    },
    // The synced character. read: 'now' reads (at most every 30 s); auto turns
    // the read on entering an area on or off; character names the one in play.
    'character-sync': async (args) => {
      if (typeof args?.character === 'string' && args.character.trim()) character.hint = args.character.trim()
      if (typeof args?.auto === 'boolean') character.auto = args.auto
      const status = mayAsk && args?.read === 'now' ? await character.read('manual') : await character.current()
      return status
    }
  }
  for (const op of READER_OPS) ctx.register(op, ops[op] as WokeHandler<typeof op>)

  // Quiet read on entering the hideout, from the log watcher that already runs.
  const onLines = (lines: string[]) => {
    if (!mayAsk) return
    if (entersArea(lines)) character.read('area').catch(() => {})
    // PoE 2 stash sync between maps, at most every hour (poe2-stash-sync.ts).
    if (poe2StashOn() && activeGame() === 'poe2' && poe2StashLeague && entersHubArea(lines)) {
      poe2Stash.read(poe2StashLeague, poe2Account(), 'auto').catch(() => {})
    }
    if (!entersHideout(lines)) return
    // New sales tell the overlay; a skipped read (too soon) says nothing.
    const league = reader.league ?? salesLeague
    if (league && reader.account) {
      const before = sales.lastFetchAt
      sales.read(league, 'auto').then((r) => {
        if (live && sales.lastFetchAt !== before) ctx.broadcast('trade-history', r)
      }).catch(() => {})
    }
    const run = reader.readIfDue()
    run?.then((s: ReaderStatus) => {
      if (s.error && s.error.kind !== 'signed-out') ctx.logger.write(`warn [stash-reader] ${s.error.message}`)
    }).catch(() => {})
  }
  ctx.gameLog.onLines = onLines

  return () => {
    live = false
    for (const op of READER_OPS) ctx.unregister(op)
    if (ctx.gameLog.onLines === onLines) ctx.gameLog.onLines = null
    reader.stop()
    character.stop()
    sales.stop()
    poe2Stash.stop()
    unlistenTrade()
  }
}

export function initPersonal (ctx: PersonalContext): PersonalControl {
  const prefs = ctx.prefs ?? { get: appPrefs, set: setAppPrefs }
  const forced = personalFlagOn()
  let stop: (() => void) | null = null
  // One switch at a time, in the order they came.
  let queue: Promise<unknown> = Promise.resolve()

  const state = (): PersonalState => ({ on: stop != null, forced, unlocked: forced || prefs.get().experimental, signedIn: stop != null && (forced || prefs.get().stashSignedIn === true) })

  const turnOn = () => {
    if (stop) return
    stop = startReader(ctx, prefs, forced, () => { ctx.broadcast('personal', state()) })
    ctx.logger.write(`info [personal] stash reader on${forced ? ' (personal.flag)' : ''}.`)
  }
  // Off: no handlers, no hook, and the pathofexile.com login is removed.
  const turnOff = async () => {
    if (!stop) return
    stop()
    stop = null
    closeSignIn()
    await (ctx.signOut ?? removeLoginCookies)().catch(() => {})
    await saveAccount(null).catch(() => {})
    ctx.logger.write('info [personal] stash reader off.')
  }

  const serial = async (fn: () => Promise<void>): Promise<PersonalState> => {
    const next = queue.then(fn, fn)
    queue = next.catch(() => {})
    await next
    return state()
  }

  if (forced || prefs.get().stashReader) turnOn()

  return {
    state,
    setOn: async (on) => await serial(async () => {
      if (forced) return
      // Off signs out (turnOff), so on again starts signed out.
      prefs.set({ stashReader: on, ...(on ? {} : { stashSignedIn: false }) })
      if (on) turnOn()
      else await turnOff()
    }),
    // The experimental rows (the AI link). The stash reader's row is shown to
    // everyone, so hiding them leaves the reader as it is.
    setUnlocked: async (unlocked) => await serial(async () => {
      if (forced) return
      prefs.set({ experimental: unlocked })
    })
  }
}
