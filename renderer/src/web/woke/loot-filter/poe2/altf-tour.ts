// PoE 2's Alt+F card (Loot2Card) gets its own three or four cards the first
// time, like PoE 1's (filter-tour.ts ALTF_TOUR, Guy's F1): PoE 2's card is
// NeverSink's own groups and steps, not PoE 1's price ruler, so the steps
// differ. A step whose target isn't on screen is skipped. No Vue here.
import type { TourStep } from '../../shared/tour'

export const POE2_ALTF_TOUR = 'loot-filter-poe2-altf-tour'

// Each target is looked up inside the card (TourCard's scope).
export const POE2_ALTF_TOUR_STEPS: readonly TourStep[] = [
  {
    id: 'rule',
    title: 'Rule',
    target: '[data-loot2-rule]',
    text: ['Shown or hidden, and by which group and step of the filter. ', { tone: 'dim', text: '(your change)' }, ' marks a step you changed.']
  },
  {
    id: 'steps',
    title: 'Steps',
    // The whole group: a ruler step can be zero wide, and a target needs a size.
    target: '[data-loot2-section]',
    text: ['Its group\'s steps, worst on the left. Click a step\'s eye to show or hide it, or its name to see what it takes.']
  },
  {
    id: 'move',
    title: 'Move',
    target: '[data-loot2-move]',
    text: ['Puts this item in another step of its group: louder or quieter.']
  },
  {
    id: 'save',
    title: 'Save',
    target: '[data-loot2-save]',
    above: true,
    text: ['Saves your filter and reloads it in the game.']
  }
]
