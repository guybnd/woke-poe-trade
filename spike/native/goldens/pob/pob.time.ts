// How long today's app takes; crates/pob/tests/all/today.rs `how_fast` times the
// same work on the same files. Medians in ms.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { deflateSync } from 'zlib'
import { it } from 'vitest'
import * as builds from '../../../../main/src/woke/pob-builds'
import { setActiveGame } from '../../../../main/src/woke/game'

const fixtures = path.resolve(__dirname, '../../../../testing/fixtures')
const FILES = { poe1: ['pob/Loadouts.xml', 'pob/Showcase.xml'], poe2: ['pob-poe2/Flameblast Gemling.xml', 'pob-poe2/Forge Hammer Titan.xml', 'pob-poe2/Gemling import.xml', 'pob-poe2/Hollow Form Monk.xml'] }

for (const game of ['poe1', 'poe2'] as const) {
  it(game, async () => {
    setActiveGame(game)
    const texts = FILES[game].map(f => fs.readFileSync(path.join(fixtures, f), 'utf8')).sort((a, b) => b.length - a.length)
    const code = deflateSync(Buffer.from(texts[0])).toString('base64')
    const times: Record<string, number[]> = {}
    const time = async (name: string, run: () => Promise<unknown>) => { const at = performance.now(); await run(); (times[name] ??= []).push(performance.now() - at) }
    for (let round = 0; round < 15; round++) {
      const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-pob-time-'))
      for (let i = 0; i < 120; i++) fs.writeFileSync(path.join(dir, `${i}.xml`), texts[i % texts.length])
      await time('first list of 120', () => builds.listBuilds({ dir } as never))
      await time('list again', () => builds.listBuilds({ dir } as never))
      await time('read a build', () => builds.readBuild({ dir, relPath: '0.xml' } as never))
      await time('import a code', () => builds.importBuild({ dir, input: code, name: 'new' } as never))
      await time('rename', () => builds.renameBuild({ dir, relPath: '1.xml', name: 'other' } as never))
      fs.rmSync(dir, { recursive: true })
    }
    // The first round is a cold start: shown on its own.
    for (const [name, all] of Object.entries(times)) console.log(`TIME ${game} today ${name}: first ${all[0].toFixed(2)}, usual ${all.slice(1).sort((a, b) => a - b)[7].toFixed(2)}`)
  })
}
