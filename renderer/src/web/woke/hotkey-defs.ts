// Every tool hotkey, once: what it's called, the games that have it and what it
// does. A new key goes here and nowhere else. Order is the order they're
// registered and listed in.
// Kept free of Vue component imports, like shortcuts.ts: Config.ts reaches it.
import { isPoe2Data } from '@/assets/data'
import type { ShortcutAction } from '@ipc/types'
import { toolHotkeys } from './shared/hotkey-def'
import type { ToolHotkeys } from './shared/hotkey-def'
import { LAB_TYPE, hotkeyTarget as labHotkeyTarget } from './lab/lab'
import type { LabWidget } from './lab/lab'
import { CHALLENGES_TYPE, hotkeyTarget as challengesHotkeyTarget } from './challenges/widget'
import type { ChallengesWidget } from './challenges/widget'
import { MAP_MODS_TYPE, MAP_MODS_TARGET, mapModsPasteText } from './map-mods/widget'
import type { MapModsWidget } from './map-mods/widget'
import { rollHotkeyTarget, scanHotkeyTarget } from './map-mods/scan'
import { ESSENCE_SCAN_TYPE, essenceHotkeyTarget, essenceOnceTarget } from './essence-scan/widget'
import type { EssenceScanWidget } from './essence-scan/widget'
import { RUNESHAPE_SCAN_TYPE, runeshapeHotkeyTarget } from './runeshape/widget'
import type { RuneshapeScanWidget } from './runeshape/widget'
import { LOOT_FILTER_TYPE, LOOT_FILTER_SAMPLE_TARGET, editorHotkeyTarget, levelsOn, reloadHotkeyTarget, strictnessHotkeyTarget } from './loot-filter/widget'
import type { LootFilterWidget } from './loot-filter/widget'
import { CAMPAIGN_TYPE, hotkeyTarget as campaignHotkeyTarget } from './campaign/widget'
import type { CampaignWidget } from './campaign/widget'
import { RUN_TIMER_TYPE, hotkeyTarget as timerHotkeyTarget } from './campaign/run-timer'
import type { RunTimerWidget } from './campaign/run-timer'
import { DROP_COUNTER_TYPE, DROP_COUNTER_TARGET } from './drop-counter/drop-counter'
import type { DropCounterWidget } from './drop-counter/drop-counter'
import { SCARAB_FLIP_TYPE, stashHotkeyTarget } from './scarab-flip/widget'
import type { ScarabFlipWidget } from './scarab-flip/widget'
import { TRADE_TYPE, hotkeyTarget as tradeHotkeyTarget } from './trade/widget'
import type { TradeWidget } from './trade/widget'
import { CRAFT_TYPE, CRAFT_TARGET } from './craft/widget'
import type { CraftWidget } from './craft/widget'
import { SEARCH_TYPE, SEARCH_TARGET } from './search/widget'
import type { SearchWidget } from './search/widget'
import { SESSION_STORY_TYPE, CHIP_CLOSE_TARGET } from './session-story/widget'
import type { SessionStoryWidget } from './session-story/widget'

type Action = ShortcutAction['action']
const event = (target: string): Action => ({ type: 'trigger-event', target })
// Gives the overlay focus too, so you can click or type right away.
const focusEvent = (target: string): Action => ({ type: 'trigger-event', target, focusOverlay: true })
const copyItem = (target: string): Action => ({ type: 'copy-item', target })
const focusCopyItem = (target: string): Action => ({ type: 'copy-item', target, focusOverlay: true })

// Strictness steps: our own filter, or NeverSink from GitHub (always, in PoE 2).
const hasLevels = (w: LootFilterWidget) => levelsOn(w) || isPoe2Data()

// Built on first use, never while modules load: map-mods/widget imports Config,
// which leads back here, so when it loads first its type isn't set yet and its
// keys would silently go missing.
let table: Record<string, ToolHotkeys> | null = null
export function toolHotkeysFor (wmType: string): ToolHotkeys | undefined {
  table ??= buildTable()
  return table[wmType]
}

const buildTable = (): Record<string, ToolHotkeys> => ({
  [SEARCH_TYPE]: toolHotkeys<SearchWidget>('search', [
    // Every key is released first: with Ctrl still down, the first letter typed
    // would be Ctrl + R (reload) or Ctrl + W (close).
    { prop: 'hotkey', label: 'Search items, prices, tools and settings', action: () => focusEvent(SEARCH_TARGET), opensWindow: true }
  ]),
  [LAB_TYPE]: toolHotkeys<LabWidget>('lab', [
    { prop: 'hotkeyOverlay', label: 'Lab layout in the overlay', keepModKeys: true, action: w => event(labHotkeyTarget(w.wmId, 'overlay')), opensWindow: true },
    { prop: 'hotkeyExternal', label: 'Lab layout in your browser', keepModKeys: true, action: w => event(labHotkeyTarget(w.wmId, 'external')) }
  ]),
  [CHALLENGES_TYPE]: toolHotkeys<ChallengesWidget>('challenges', [
    // The hotkey also gives the overlay focus, so you can scroll and tick at once.
    { prop: 'hotkey', label: 'Show / hide the challenge guide', keepModKeys: true, action: w => focusEvent(challengesHotkeyTarget(w.wmId)), opensWindow: true }
  ]),
  [MAP_MODS_TYPE]: toolHotkeys<MapModsWidget>('map-mods', [
    { prop: 'hotkey', label: 'Check the hovered map', action: () => focusCopyItem(MAP_MODS_TARGET) },
    {
      prop: 'regexHotkey',
      label: 'Paste the map regex',
      when: w => !!mapModsPasteText(w, isPoe2Data()),
      action: w => ({ type: 'stash-search', text: mapModsPasteText(w, isPoe2Data()) })
    },
    // Map scan runs in the first Map mods window only (scan-session.ts). PoE 2
    // has no map scan (no screen reading there), so its keys stay free.
    { prop: 'scanHotkey', label: 'Map scan on / off', games: ['poe1'], firstOnly: true, scan: true, keepModKeys: true, action: w => event(scanHotkeyTarget(w.wmId)), command: 'Map scan on or off' },
    { prop: 'scanRollHotkey', label: 'Map scan: rolling mode', games: ['poe1'], firstOnly: true, scan: true, keepModKeys: true, action: w => event(rollHotkeyTarget(w.wmId)), command: 'Map scan: rolling mode on or off' }
  ]),
  [SESSION_STORY_TYPE]: toolHotkeys<SessionStoryWidget>('farming', [
    { prop: 'chipKey', label: 'Sessions: close the map chip', when: w => w.chipPlace !== 'off', freeUnlessWhen: true, keepModKeys: true, action: () => event(CHIP_CLOSE_TARGET) }
  ]),
  [DROP_COUNTER_TYPE]: toolHotkeys<DropCounterWidget>('drop-counter', [
    { prop: 'hotkey', label: 'Drop counter: +1 the hovered item', action: () => copyItem(DROP_COUNTER_TARGET) }
  ]),
  [CRAFT_TYPE]: toolHotkeys<CraftWidget>('hotkeys', [
    { prop: 'hotkey', label: 'Craft: what each currency can do to the hovered item', action: () => focusCopyItem(CRAFT_TARGET) }
  ]),
  [SCARAB_FLIP_TYPE]: toolHotkeys<ScarabFlipWidget>('market', [
    // Stash outlines read PoE 1's stash tabs: in PoE 2 the key stays free.
    { prop: 'stashHotkey', label: 'Flips: outline flips in the open stash tab', games: ['poe1'], keepModKeys: true, action: w => event(stashHotkeyTarget(w.wmId)) }
  ]),
  // Its panels are PoE 2's: in PoE 1 the keys stay free.
  [RUNESHAPE_SCAN_TYPE]: toolHotkeys<RuneshapeScanWidget>('runeshape-scan', [
    { prop: 'hotkey', label: 'Expedition mode on / off', games: ['poe2'], scan: true, keepModKeys: true, action: w => event(runeshapeHotkeyTarget(w.wmId, 'scan')), command: 'Expedition mode on or off' },
    { prop: 'scanHotkey', label: 'Read the screen once: rune chart or island', games: ['poe2'], scan: true, keepModKeys: true, action: w => event(runeshapeHotkeyTarget(w.wmId, 'read')), command: 'Read the screen once: rune chart or island' },
    { prop: 'carryHotkey', label: 'Expedition Solver: the rune under the mouse is carried', games: ['poe2'], scan: true, keepModKeys: true, action: w => event(runeshapeHotkeyTarget(w.wmId, 'carry')) },
    { prop: 'resetHotkey', label: 'Expedition Solver: new run', games: ['poe2'], scan: true, keepModKeys: true, action: w => event(runeshapeHotkeyTarget(w.wmId, 'reset')), command: 'Expedition Solver: new run' }
  ]),
  [ESSENCE_SCAN_TYPE]: toolHotkeys<EssenceScanWidget>('essence-scan', [
    { prop: 'hotkey', label: 'Essence scan on / off', scan: true, keepModKeys: true, action: w => event(essenceHotkeyTarget(w.wmId)), command: 'Essence scan on or off' },
    { prop: 'onceHotkey', label: 'Read every essence once', scan: true, keepModKeys: true, action: w => event(essenceOnceTarget(w.wmId)), command: 'Read every essence once' }
  ]),
  [LOOT_FILTER_TYPE]: toolHotkeys<LootFilterWidget>('loot-filter', [
    // keepModKeys: an item your filter hides only has a ground label while
    // Alt is down; letting go of it before the copy would lose the item.
    { prop: 'sampleHotkey', label: 'Loot filter rule for the hovered item', keepModKeys: true, action: () => focusCopyItem(LOOT_FILTER_SAMPLE_TARGET) },
    { prop: 'editorHotkey', label: 'Open the loot filter editor', keepModKeys: true, action: w => focusEvent(editorHotkeyTarget(w.wmId)), opensWindow: true },
    // Every key is released first, so a held Alt can't change what gets typed.
    { prop: 'reloadHotkey', label: 'Reload the saved loot filter in game', when: w => w.reloadViaChat, action: w => event(reloadHotkeyTarget(w.wmId)), command: 'Reload the saved loot filter in game' },
    { prop: 'stricterHotkey', label: 'Loot filter one step stricter', when: hasLevels, keepModKeys: true, action: w => event(strictnessHotkeyTarget(w.wmId, 'stricter')), command: 'Make the loot filter stricter' },
    { prop: 'looserHotkey', label: 'Loot filter one step looser', when: hasLevels, keepModKeys: true, action: w => event(strictnessHotkeyTarget(w.wmId, 'looser')), command: 'Make the loot filter looser' }
  ]),
  [CAMPAIGN_TYPE]: toolHotkeys<CampaignWidget>('campaign', [
    { prop: 'hotkeyCard', label: 'Campaign: keep the card open', keepModKeys: true, action: w => event(campaignHotkeyTarget(w.wmId, 'card')) },
    { prop: 'hotkeyNext', label: 'Campaign: step done', keepModKeys: true, action: w => event(campaignHotkeyTarget(w.wmId, 'next')) },
    { prop: 'hotkeyPrev', label: 'Campaign: step back', keepModKeys: true, action: w => event(campaignHotkeyTarget(w.wmId, 'prev')) }
  ]),
  [RUN_TIMER_TYPE]: toolHotkeys<RunTimerWidget>('campaign', [
    { prop: 'hotkeyPause', label: 'Run timer: pause / resume', keepModKeys: true, action: w => event(timerHotkeyTarget(w.wmId, 'pause')), command: 'Pause or resume the run timer' },
    { prop: 'hotkeySplits', label: 'Run timer: show / hide splits', keepModKeys: true, action: w => event(timerHotkeyTarget(w.wmId, 'splits')) }
  ]),
  // Every key is released before the reply is typed, so a held Ctrl or
  // Alt can't turn the chat line into something else.
  [TRADE_TYPE]: toolHotkeys<TradeWidget>('trade', [
    { prop: 'stepHotkey', label: 'Trade: next step for the top offer', action: w => event(tradeHotkeyTarget(w.wmId, 'step')) },
    { prop: 'busyHotkey', label: 'Trade: busy reply', action: w => event(tradeHotkeyTarget(w.wmId, 'busy')) },
    { prop: 'skipHotkey', label: 'Trade: skip to the next offer', action: w => event(tradeHotkeyTarget(w.wmId, 'skip')) }
  ])
})
