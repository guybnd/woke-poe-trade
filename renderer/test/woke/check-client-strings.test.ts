// scripts/check-client-strings.mjs: the game wording sheets checked against the
// game's own text. Fixture rows stand in for ClientStrings here.
import { describe, expect, it } from 'vitest'
import * as script from '../../scripts/check-client-strings.mjs'
import sources from '../../scripts/data/client-strings-sources.json'
import en from '../../public/data/en/client_strings.js'

// Plain JS build script: its inferred types are too narrow for fixtures.
const { forms, checkSheet } = script as any

const strings = new Map<string, string>([
  ['ItemDisplayStringRarity', 'Rarity'],
  ['QualityItem', 'Superior {0}'],
  ['ModDescriptionLinePrefix', 'Prefix Modifier "{0}"'],
  ['ModDescriptionLineCrafted', 'Master Crafted {0}'],
  ['DescriptionLabelFixedValueStat', '<italic>{<rgb(170,170,170)>{ — Unscalable Value}}'],
  ['ItemDisplayMapDropScalingBonus', '[AtlasDropScaling|Atlas Drops]'],
  ['SynthesisedItem', '<if:MS>{{Синтезированный}}<elif:FS>{{Синтезированная}}<elif:NS>{{Синтезированное}}<else>{{Синтезированные}} {0}']
])
const tables = { strings, HeistJobs: [{ Name: 'Lockpicking' }] }
const src = {
  RARITY: { id: 'ItemDisplayStringRarity', label: true },
  ITEM_SUPERIOR: { id: 'QualityItem', re: true },
  PREFIX_MODIFIER: { id: 'ModDescriptionLinePrefix' },
  CRAFTED_PREFIX: { id: 'ModDescriptionLineCrafted', fill: ['PREFIX_MODIFIER'] },
  UNSCALABLE_VALUE: { id: 'DescriptionLabelFixedValueStat' },
  MAP_ATLAS_DROPS: { id: 'ItemDisplayMapDropScalingBonus', label: true },
  HEIST_JOB_LOCKPICKING: { table: 'HeistJobs', row: 0, col: 'Name' },
  ITEM_SYNTHESISED: { id: 'SynthesisedItem', re: true, known: { ko: 'test reason' } }
}

describe('forms', () => {
  it('gives every gendered form and drops markup', () => {
    expect(forms(strings.get('SynthesisedItem'))).toEqual(['Синтезированный {0}', 'Синтезированная {0}', 'Синтезированное {0}', 'Синтезированные {0}'])
    expect(forms(strings.get('DescriptionLabelFixedValueStat'))).toEqual([' — Unscalable Value'])
    expect(forms(strings.get('ItemDisplayMapDropScalingBonus'))).toEqual(['Atlas Drops'])
  })
})

describe('checkSheet', () => {
  const good = {
    RARITY: 'Rarity: ',
    ITEM_SUPERIOR: /^Superior (.*)$/,
    PREFIX_MODIFIER: 'Prefix Modifier',
    CRAFTED_PREFIX: 'Master Crafted Prefix Modifier',
    UNSCALABLE_VALUE: ' — Unscalable Value',
    MAP_ATLAS_DROPS: 'Atlas Drops: ',
    HEIST_JOB_LOCKPICKING: 'Lockpicking',
    ITEM_SYNTHESISED: /^(?:Синтезированный|Синтезированная|Синтезированное|Синтезированные) (.*)$/,
    CHAT_SYSTEM: /^: (?<body>.+)$/
  }

  it('passes a sheet that holds the game\'s wordings, keys without a source hand-kept', () => {
    const res = checkSheet(good, src, tables)
    expect(res.wrong).toEqual([])
    expect(res.ok).toHaveLength(8)
    expect(res.handKept).toEqual(['CHAT_SYSTEM'])
  })

  it('fails a changed wording, and a regex that misses one gendered form', () => {
    const res = checkSheet({ ...good, RARITY: 'Rareness: ', ITEM_SYNTHESISED: /^(?:Синтезированный|Синтезированная) (.*)$/ }, src, tables)
    expect(res.wrong.map((w: string) => w.split(':')[0])).toEqual(['RARITY', 'ITEM_SYNTHESISED'])
  })

  it('holds a label to the exact text the parser takes off the line', () => {
    for (const RARITY of ['Rarity:', 'Rarity', 'Rarity : ', 'Rarity:  ']) {
      expect(checkSheet({ ...good, RARITY }, src, tables).wrong.map((w: string) => w.split(':')[0])).toEqual(['RARITY'])
    }
  })

  it('fails a regex that reads a number, or anything, where the game writes a name', () => {
    for (const ITEM_SUPERIOR of [/^Superior (\d)$/, /Superior/, /./, /^Superior .*$/]) {
      expect(checkSheet({ ...good, ITEM_SUPERIOR }, src, tables).wrong.map((w: string) => w.split(':')[0])).toEqual(['ITEM_SUPERIOR'])
    }
  })

  it('lists a key the game has that the sheet lacks, and keeps a known difference apart', () => {
    const less: Record<string, unknown> = { ...good }
    delete less.MAP_ATLAS_DROPS
    const res = checkSheet(less, src, tables, 'ko')
    expect(res.missing).toEqual(['MAP_ATLAS_DROPS: game "Atlas Drops"'])
    expect(res.known).toEqual(['ITEM_SYNTHESISED: test reason'])
  })
})

describe('sources', () => {
  it('names only keys the English sheet has', () => {
    expect(Object.keys(sources).filter(k => !(k in en))).toEqual([])
  })
})
