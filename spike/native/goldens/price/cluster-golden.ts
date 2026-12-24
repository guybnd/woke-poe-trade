// The cluster jewel title: every size's types, what typed words find, and the
// search after picks in a row. One line per jewel: { id, text, size, own, types, asked, steps }.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { CLUSTER_SIZES, applyClusterType, clusterSizeOf, clusterTypes, currentType, matchTypes, ownType, pickedSize, type ClusterSize } from '@/web/woke/cluster-type/apply'
import { ItemCategory, parseClipboard } from '@/parser'
import { fixture } from '../../../../renderer/test/helpers/game-data'
import { FILES, bodyOf, build, plain, rowOrGroup } from './price-golden'

const QUERIES = ['', 'dual', 'damage cold', 'zzz', 'LIFE', 'minion', '12%', 'over time', 'axe sword']

export function writeCluster () {
  const texts = new Map<string, string>()
  for (const id of FILES.poe1()) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isOk() && res.value.category === ItemCategory.ClusterJewel && clusterSizeOf(res.value.info.refName)) texts.set(id, text)
  }
  const plainJewel = (size: string, enchant?: string) => ['Item Class: Jewels', 'Rarity: Normal', `${size} Cluster Jewel`, '--------', 'Item Level: 84', ...(enchant ? ['--------', 'Adds 2 Passive Skills (enchant)', `Added Small Passive Skills grant: ${enchant} (enchant)`] : [])].join('\n')
  texts.set('small/life', plainJewel('Small', '4% increased maximum Life'))
  texts.set('small/old strength', plainJewel('Small', '+10 to Strength'))
  texts.set('large/no enchant', plainJewel('Large'))
  const lines: string[] = []
  for (const [id, text] of texts) {
    const res = parseClipboard(text)
    if (res.isErr()) throw new Error(`${id} doesn't read`)
    const size = clusterSizeOf(res.value.info.refName)!
    const presets = build(res.value, 'Standard').presets
    for (const p of presets) {
      const { filters, stats } = p
      const say = () => ({ now: currentType(pickedSize(filters, size), stats)?.name, size: pickedSize(filters, size), own: ownType(filters, stats, size), stats: stats.map(rowOrGroup), filters: plain(filters), body: plain(bodyOf(filters, stats)) })
      const start = say()
      const own = ownType(filters, stats, size)
      const picks: [ClusterSize, string][] = [['Large', 'Spell Damage'], ['Medium', 'Critical Chance'], ['Small', 'Life'], ['Large', 'Axe and Sword Damage'], [size, 'own'], ['Medium', 'Trap and Mine Damage'], [size, 'own']]
      const steps = picks.flatMap(([s, name]) => {
        const t = name === 'own' ? own : clusterTypes(s).find(t => t.name === name)
        if (!t) return []
        applyClusterType(filters, stats, size, s, t)
        return [{ do: [s, name], ...say() }]
      })
      lines.push(JSON.stringify({ id, text, preset: p.id, start, steps }))
    }
  }
  const lists = Object.fromEntries(CLUSTER_SIZES.map(s => [s, { types: clusterTypes(s), asked: QUERIES.map(q => [q, matchTypes(clusterTypes(s), q).map(t => t.name)]) }]))
  lines.unshift(JSON.stringify({ lists }))
  fs.writeFileSync(path.join(__dirname, 'cluster-poe1.ndjson.gz'), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${lines.length - 1} cluster jewels`)
}
