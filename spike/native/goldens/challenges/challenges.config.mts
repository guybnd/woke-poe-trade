// Today's League challenges: its addresses, scripts, what a profile adds to the guide, and the
// league a count belongs to, for crates/challenges. From renderer/:
//   node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/challenges/challenges.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))

export default {
  ...base,
  root: path.resolve(here, '../../../../renderer'),
  test: { ...base.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 600_000, hookTimeout: 300_000 }
}
