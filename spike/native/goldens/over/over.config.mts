// Saves what today's rules make of readings, for crates/over/tests. From renderer/:
// node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/over/over.config.mts
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../renderer/vitest.config.mts'

const here = path.dirname(fileURLToPath(import.meta.url))
const cfg = base as { test?: object }
export default { ...cfg, root: path.resolve(here, '../../../../renderer'), test: { ...cfg.test, dir: here, include: ['**/*.golden.ts'], globals: true, testTimeout: 600_000 } }
