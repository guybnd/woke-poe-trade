// The active PoB build, read once and shared by every module that uses it
// (campaign card, PoB panel tabs, price check chip, loot filter rules).
import { computed, shallowRef, watch } from 'vue'
import { createGlobalState } from '@vueuse/core'
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../modules'
import { CAMPAIGN_TYPE } from '../campaign/widget'
import type { CampaignWidget } from '../campaign/widget'
import { Host } from '@/web/background/IPC'
import { reportProblem } from '../dock/health'
import { POB_BUILDS_TYPE, pobApi } from './widget'
import type { PobBuildsWidget, PobDetails } from './widget'
import { POE2_ACT_START_LEVEL, POE2_QUEST_POINTS, useActStarts, useLivePoints, useQuestPoints } from './build-model'
import { livePointsFor } from './character'
import { activeGame } from '../game'

export const useActiveBuild = createGlobalState(() => {
  // Every loadout follows your character's real passive points when there's
  // a fresh read of it (character.ts). Set here, before any window asks.
  // PoE 2 has no account read of its character (and PoE 1's tree ids).
  useLivePoints(() => activeGame.value === 'poe2' ? null : livePointsFor(charName.value, level.value))
  // PoE 2 writes the quest passive points it gives: the campaign tracker
  // counts them from a character's start. One met mid-campaign (or from
  // before the count) goes by PoE 2's points per act. PoE 1 by its own table.
  useQuestPoints(() => {
    if (activeGame.value !== 'poe2') return null
    const counted = campaign.value?.questPoints
    if (counted != null) return counted
    return POE2_QUEST_POINTS[Math.min(act.value ?? 1, POE2_QUEST_POINTS.length - 1)]
  })
  useActStarts(() => activeGame.value === 'poe2' ? POE2_ACT_START_LEVEL : null)

  const pobWidget = computed(() => {
    const cfg = AppConfig()
    if (!isWidgetTypeOn(cfg, POB_BUILDS_TYPE)) return undefined
    return cfg.widgets.find(w => w.wmType === POB_BUILDS_TYPE && (w as PobBuildsWidget).activeBuild) as PobBuildsWidget | undefined
  })
  const relPath = computed(() => pobWidget.value?.activeBuild ?? null)
  // Read through this, so every window agrees on the loadout in use.
  const loadout = computed(() => relPath.value ? pobWidget.value?.loadouts?.[relPath.value] : undefined)
  const details = shallowRef<PobDetails | null>(null)
  const error = shallowRef('')
  const version = shallowRef(0)

  // Character from the campaign tracker's Client.txt reading: each game's
  // own progress (campaign-game.ts progressFor; PoE 2's lives in `poe2`).
  const campaign = computed(() => {
    const w = AppConfig<CampaignWidget>(CAMPAIGN_TYPE)
    return activeGame.value === 'poe2' ? w?.poe2?.state : w?.state
  })
  // PoE 2's interludes (act 21-23) come after act 4: "Act N" titles go up to 4.
  const level = computed(() => campaign.value?.level ?? null)
  const act = computed(() => {
    const a = campaign.value?.act ?? null
    return a != null && activeGame.value === 'poe2' && a > 20 ? 4 : a
  })
  const charName = computed(() => campaign.value?.charName ?? '')
  // Class from Client.txt (ascendancy names work too), else the build's.
  const className = computed(() => campaign.value?.className || details.value?.ascendClassName || details.value?.className || '')

  watch(error, (err) => {
    reportProblem('pob-active-build', err ? `Can't read your active PoB build (${err}). Pick it again in PoB builds.` : null)
  })

  // Reads can land out of order; only the newest one counts.
  let latestRead = 0
  watch([relPath, version], async ([path]) => {
    const read = ++latestRead
    if (!path || !pobWidget.value) { details.value = null; error.value = ''; return }
    try {
      const d = await pobApi.read(pobWidget.value, path)
      if (read !== latestRead) return
      error.value = ''
      // An unchanged file keeps its object, so nothing that reads it recalculates.
      if (JSON.stringify(d) !== JSON.stringify(details.value)) details.value = d
    } catch (err) {
      // A build you already switched away from failing doesn't matter.
      if (read !== latestRead) return
      // The file moved or was deleted; helpers just go quiet.
      details.value = null
      error.value = (err as Error).message
    }
  }, { immediate: true })

  // PoB may have saved it since: read again whenever it is about to matter.
  Host.onEvent('MAIN->OVERLAY::focus-change', (state) => { if (state.overlay) version.value++ })
  Host.onEvent('MAIN->CLIENT::item-text', () => { version.value++ })

  return {
    pobWidget,
    relPath,
    loadout,
    details,
    error,
    level,
    act,
    charName,
    className,
    // Read the file again (after PoB saved it).
    reload: () => { version.value++ }
  }
})
