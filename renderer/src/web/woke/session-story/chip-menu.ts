// The session card's "After a map" settings as a menu (Guy's pick s4 A,
// 2026-12-20): the cog in the card's head opens it, so the card keeps its
// height. The same choices as ChipSettings.vue (Settings › Sessions keeps that
// grid); the glance bar's fields are one step further, in a second menu.
import type { MenuEntry } from '../ui/layer'
import { chipPlaceOf, glanceOn } from './glance'
import { GLANCE_FIELDS, GLANCE_SHOW, glanceFields, glanceShow } from './glance-fields'
import type { ChipPlace, GlanceField, SessionStoryWidget } from './widget'

export interface ChipMenuHooks {
  // Draw the open menu again with fresh lines (a switch moved, a box ticked).
  redraw: (items: MenuEntry[]) => void
  // Open a follow-up menu in the same spot.
  open: (items: MenuEntry[]) => void
  // The close key is set in Settings › Sessions.
  openKeySettings: () => void
  // The preview with your last map; null: nothing to show it with.
  showMe: (() => void) | null
  // A change the main process needs (the close key registers only while the line shows).
  push: () => void
  save: () => void
}

const PLACES: Array<{ value: ChipPlace, label: string, icon: string, title: string }> = [
  { value: 'bar', label: 'Bar', icon: 'fas fa-grip-lines', title: 'On the Glance bar' },
  { value: 'dock', label: 'Dock', icon: 'fas fa-th-large', title: 'On the dock icon' },
  { value: 'center', label: 'Middle', icon: 'fas fa-window-maximize', title: 'A toast in the middle of the screen' },
  { value: 'off', label: 'Off', icon: 'fas fa-times', title: 'Nowhere' }
]
export const CHIP_SECONDS: Array<{ value: number, label: string, title: string }> = [
  { value: 5, label: '5 s', title: 'Goes after 5 seconds' },
  { value: 8, label: '8 s', title: 'Goes after 8 seconds' },
  { value: 15, label: '15 s', title: 'Goes after 15 seconds' },
  { value: 30, label: '30 s', title: 'Goes after 30 seconds' },
  { value: 0, label: 'Map', title: 'Stays until you go into a map' }
]

export function chipMenu (config: SessionStoryWidget, h: ChipMenuHooks): MenuEntry[] {
  const again = () => h.redraw(chipMenu(config, h))
  const place = chipPlaceOf(config)
  const glance = glanceOn(config)
  // The glance bar is a place only while it's on.
  const places = glance ? PLACES : PLACES.filter(p => p.value !== 'bar')
  const secs = config.chipSeconds ?? 8
  const items: MenuEntry[] = [
    { separator: true, heading: 'After a map, show its time', headingIcon: 'fas fa-cog' },
    {
      switch: true,
      options: places.map(p => ({
        label: p.label,
        icon: p.icon,
        title: p.title,
        on: p.value === place,
        action: () => { config.chipPlace = p.value; h.push(); again() }
      }))
    }
  ]
  if (place !== 'off') {
    items.push(
      { separator: true, heading: 'Goes away', headingIcon: 'fas fa-hourglass-half' },
      {
        switch: true,
        options: CHIP_SECONDS.map(s => ({
          label: s.label,
          title: s.title,
          on: s.value === secs,
          action: () => { config.chipSeconds = s.value; h.save(); again() }
        }))
      },
      { separator: true },
      { label: 'Close key', icon: 'fas fa-keyboard', value: config.chipKey || 'None', title: 'Set in Settings › Sessions', action: h.openKeySettings }
    )
  } else {
    items.push({ separator: true })
  }
  items.push({
    label: 'Glance bar',
    icon: 'fas fa-grip-lines',
    checked: glance,
    title: 'A thin bar at the top while in a map: the map, its time, maps and profit so far',
    action: () => {
      config.glance = !glance
      h.push()
      h.open(chipMenu(config, h))
    }
  })
  if (glance) {
    const n = glanceFields(config.glanceFields).size
    items.push({ label: 'Glance bar fields', icon: 'fas fa-list', value: `${n}`, title: 'What the bar shows, and when', action: () => h.open(glanceMenu(config, h)) })
  }
  items.push({ label: 'Show me', icon: 'fas fa-eye', note: 'with your last map', disabled: place === 'off' || !h.showMe, action: () => h.showMe?.() })
  return items
}

// The glance bar's own settings (GlanceSettings.vue as menu lines).
export function glanceMenu (config: SessionStoryWidget, h: ChipMenuHooks): MenuEntry[] {
  const again = () => h.redraw(glanceMenu(config, h))
  const show = glanceShow(config.glanceShow)
  const fields = glanceFields(config.glanceFields)
  const setField = (id: GlanceField) => {
    const next = new Set(fields)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    // Kept in the bar's own order, whatever order they were ticked in.
    config.glanceFields = GLANCE_FIELDS.map(f => f.id).filter(f => next.has(f))
    h.save()
    h.open(glanceMenu(config, h))
  }
  return [
    { separator: true, heading: 'Bar shows', headingIcon: 'fas fa-grip-lines' },
    {
      switch: true,
      options: GLANCE_SHOW.map(o => ({
        label: o.label,
        on: o.value === show,
        action: () => { config.glanceShow = o.value; h.save(); again() }
      }))
    },
    { separator: true, heading: 'On the bar', headingIcon: 'fas fa-list' },
    ...GLANCE_FIELDS.map(f => ({ label: f.label, checked: fields.has(f.id), title: f.hint, action: () => setField(f.id) })),
    { separator: true },
    { label: 'After a map', icon: 'fas fa-arrow-left', title: 'Back to the After a map settings', action: () => h.open(chipMenu(config, h)) }
  ]
}
