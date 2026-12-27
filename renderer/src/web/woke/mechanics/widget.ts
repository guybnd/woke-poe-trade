import type { Widget, Anchor } from '@/web/overlay/widgets'

export const MECHANICS_TYPE = 'woke-mechanics'

export interface MechanicsWidget extends Widget {
  anchor: Anchor
  // Selected mechanic id.
  tab: string
  // false: small icon that shows a glance card on hover; true: full view.
  expanded: boolean
  // Switch tabs when entering a mechanic's zone (Client.txt).
  autoSwitch: boolean
  // Mechanic ids hidden from the tab list.
  hidden: string[]
  // PoE 2's, kept apart: its mechanics share PoE 1's ids (poe2-set.ts).
  poe2Hidden?: string[]
  // Starred Betrayal slots ("Member|divisionIndex").
  betrayalStars: string[]
  // User overrides of Betrayal reward text, by slot key.
  betrayalOverrides: Record<string, string>
  // Where each Syndicate member is now (division index), set by the player.
  betrayalAt?: Record<string, number>
  // Leave thin-market prices out of the lists and the Best pick (unset: on).
  skipThin?: boolean
  // The rail shows full mechanic names instead of short tags (unset: off).
  railNames?: boolean
  // The icon's position was checked against the stash area once.
  posChecked?: boolean
}

export const newMechanicsWidget = (wmId: number, anchor: Anchor): MechanicsWidget => ({
  wmId,
  wmType: MECHANICS_TYPE,
  wmTitle: 'League mechanics',
  wmWants: 'hide',
  wmZorder: null,
  wmFlags: ['invisible-on-blur'],
  anchor,
  tab: 'delve',
  expanded: false,
  autoSwitch: true,
  hidden: [],
  betrayalStars: [],
  betrayalOverrides: {}
})
