// The stash reader (net worth from your own stash tabs). On by default; a
// player turns it off in Settings › Modules › Economy, and personal.flag in the
// data folder keeps it on. Until they sign in it reads nothing (main's
// personal/index.ts), and Net worth is all it adds.
// Main owns the switch (woke-app.json). Off, nothing here loads: no module,
// widget or settings. On, a small chunk adds those, and the window's code
// loads when it first opens.
import { computed, shallowRef } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { hostRequest } from './shared/host'

// What main answers (main/src/woke/personal/index.ts).
export interface PersonalState {
  on: boolean
  // personal.flag: always on, the switch can't turn it off.
  forced: boolean
  // The Economy heading was clicked 5 times (experimental.ts).
  unlocked: boolean
  // The player has signed in to pathofexile.com here (an expired login counts).
  signedIn: boolean
}

export const personalOn = shallowRef(false)
export const personalForced = shallowRef(false)
export const experimentalUnlocked = shallowRef(false)
const signedIn = shallowRef(false)
// On and signed in: what reads your account outside Net worth (your character
// in PoB builds, the travel doors) shows only then.
export const personalSignedIn = computed(() => personalOn.value && signedIn.value)

let chunk: typeof import('./net-worth/enable') | null = null

// Once config has loaded (main.ts): one Net worth window at most.
export function tidyPersonal (config: Parameters<typeof import('./net-worth/enable').dedupeWidgets>[0]) {
  if (personalOn.value && chunk?.dedupeWidgets(config)) chunk.saveNow()
}

export function takePersonal (s: Partial<PersonalState> | null | undefined) {
  personalOn.value = s?.on === true
  personalForced.value = s?.forced === true
  experimentalUnlocked.value = s?.unlocked === true
  signedIn.value = s?.signedIn === true
}

// Runs once at startup, before the overlay mounts. The switch itself is in
// personal-switch.ts, loaded with the Settings rows.
export async function loadPersonal (): Promise<void> {
  if (!Host.isElectron) return
  // Main says so when the player signs in or out.
  MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
    if (topic === 'personal') signedIn.value = (data as Partial<PersonalState>).signedIn === true
  })
  let s: PersonalState | null = null
  try {
    s = await hostRequest('personal-flag', null, 5000)
  } catch {}
  takePersonal(s)
  if (!personalOn.value) return
  try {
    chunk = await import('./net-worth/enable')
    chunk.enableNetWorth(false)
  } catch (e) {
    console.warn('[personal] could not load', e)
    // This run only: the switch stays as the player has it.
    personalOn.value = false
  }
}
