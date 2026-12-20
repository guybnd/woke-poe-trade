import type { PartKind } from './route-parse'

// The icon before each kind of route word, in the word's own colour (pick C3):
// the colours get a key you can see. Zones, towns and plain text stay bare.
export const KIND_ICON: Partial<Record<PartKind, string>> = {
  kill: 'fas fa-skull',
  waypoint: 'fas fa-dharmachakra',
  portal: 'fas fa-dot-circle',
  trial: 'fas fa-star',
  quest: 'fas fa-scroll',
  item: 'fas fa-key',
  craft: 'fas fa-hammer'
}
