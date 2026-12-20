// "Check for updates": the Install & updates page's button and the Ctrl+Space
// command share one check and its result (main/src/woke/update-check.ts).
import { shallowRef } from 'vue'
import type { WokeUpdateCheck } from '@ipc/woke-ops'
import type { UpdateInfo } from '@ipc/types'
import { hostRequest } from '../shared/host'

export interface CheckLine {
  text: string
  // The release page, for a copy that updates by hand.
  link: { label: string, url: string } | null
  // busy: a check under way (no tick).
  tone: 'ok' | 'new' | 'error' | 'busy'
}

export function checkLine (r: WokeUpdateCheck): CheckLine {
  switch (r.kind) {
    case 'up-to-date': return {
      text: r.skipped ? `Up to date (${r.current}). Skipping ${r.skipped}: you went back from it.` : `Up to date (${r.current}).`,
      link: null,
      tone: 'ok'
    }
    case 'available': return { text: `${r.version} available.`, link: { label: 'Download', url: r.url }, tone: 'new' }
    case 'downloading': return { text: `Downloading ${r.version}.`, link: null, tone: 'new' }
    case 'downloaded': return {
      text: r.blocked
        ? `${r.version} is downloaded and waits while going back to the previous version.`
        : r.whenClosed
          ? `${r.version} will install when Path of Exile is closed, or when you quit.`
          : `${r.version} will install when you quit.`,
      link: null,
      tone: 'new'
    }
    case 'error': return { text: r.message, link: null, tone: 'error' }
  }
}

// An installed build's check can wait on electron-updater's feed.
const CHECK_TIMEOUT_MS = 45_000

export const updateCheck = shallowRef<{ checking: boolean, result: WokeUpdateCheck | null }>({ checking: false, result: null })
let running: Promise<WokeUpdateCheck> | null = null

// One check at a time: a second click while one runs gets the same answer.
export function runUpdateCheck (): Promise<WokeUpdateCheck> {
  if (running) return running
  updateCheck.value = { checking: true, result: updateCheck.value.result }
  running = hostRequest('update-check', null, CHECK_TIMEOUT_MS)
    .catch((e: unknown): WokeUpdateCheck => ({ kind: 'error', current: updateCheck.value.result?.current ?? '', message: e instanceof Error ? e.message : String(e) }))
    .then((result) => {
      updateCheck.value = { checking: false, result }
      running = null
      return result
    })
  return running
}

// The updater's own state, shown before any check from this page (the
// Version row's chip on Install & updates; About links there).
export interface HostLine extends CheckLine {
  // An update is downloaded and can install now.
  installNow: boolean
}

export function hostLine (info: UpdateInfo, now = Date.now()): HostLine | null {
  switch (info.state) {
    case 'initial': return null
    case 'checking-for-update': return { text: 'Checking…', link: null, tone: 'busy', installNow: false }
    case 'update-not-available': return { text: `Up to date · checked ${agoShort(now - info.checkedAt)}`, link: null, tone: 'ok', installNow: false }
    case 'error': return { text: 'Couldn\'t check for updates', link: { label: 'Releases', url: RELEASES_URL }, tone: 'error', installNow: false }
    case 'update-available': return info.noDownloadReason
      ? { text: `${info.version} available`, link: { label: 'Download', url: RELEASES_URL }, tone: 'new', installNow: false }
      : { text: `Downloading ${info.version}`, link: null, tone: 'new', installNow: false }
    case 'update-downloaded': return {
      text: info.blocked ? `${info.version} waits` : `${info.version} ready`,
      link: null,
      tone: 'new',
      installNow: !info.blocked
    }
  }
}

const RELEASES_URL = 'https://github.com/guybnd/woke-poe-trade/releases/latest'

function agoShort (ms: number): string {
  const min = Math.max(0, Math.round(ms / 60_000))
  if (min < 1) return 'just now'
  if (min < 60) return `${min} min ago`
  const h = Math.round(min / 60)
  if (h < 24) return `${h} h ago`
  return `${Math.round(h / 24)} d ago`
}
