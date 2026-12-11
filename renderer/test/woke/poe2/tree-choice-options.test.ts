// PoE 2 1.0's choice notables list their options as variants on the notable's
// own spot (build-poe2-tree.mjs): the build window draws the notable, never an
// option over it, and no zero-length link between them.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { Poe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import type { Poe2TreeFile } from '@/assets/data/poe2/passive-tree'
import { toTreeNodes } from '@/web/woke/pob-builds/poe2/tree-nodes'
import { nodeRadius } from '@/web/woke/pob-builds/poe2/tree-view'

const file: Poe2TreeFile = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/passive-tree.json'), 'utf8'))
const nodes = toTreeNodes(new Poe2PassiveTree(file))
const placed = (id: number) => ({ ...nodes.get(id)!, placed: true as const })

describe('PoE 2 choice notables in a build', () => {
  it('draws Lessons in War, not its three options on top of it', () => {
    const parent = file.nodes.find(n => n.name === 'Lessons in War')!
    const options = file.nodes.filter(n => n.choiceOf === parent.id)
    expect(options.map(o => o.name).sort()).toEqual(['Brinerot', 'Mutewind', 'Redblade'])
    expect(nodeRadius(placed(parent.id))).toBeGreaterThan(0)
    for (const o of options) {
      expect([o.x, o.y]).toEqual([parent.x, parent.y])
      expect(nodes.get(o.id)!.option).toBe(true)
      expect(nodeRadius(placed(o.id))).toBe(0)
    }
  })
  it('every option sits under a choice notable that is drawn', () => {
    const options = file.nodes.filter(n => n.choiceOf != null)
    expect(options.length).toBeGreaterThan(40)
    for (const o of options) {
      const parent = file.nodes.find(n => n.id === o.choiceOf)!
      expect(parent.choice).toBe(true)
      expect(nodes.get(parent.id)!.option).toBeUndefined()
    }
  })
})
