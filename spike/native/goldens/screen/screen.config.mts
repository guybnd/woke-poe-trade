// Saves what today's app reads off the test screenshots, for the Rust tests
// (crates/screen). See README.md.
import path from 'path'
import { fileURLToPath } from 'url'
import base from '../../../../testing/vitest.config'

const here = path.dirname(fileURLToPath(import.meta.url))
const root = path.resolve(here, '../../../..')
const what = process.env.WOKE_TIME ? 'time' : process.env.WOKE_JUDGE ? 'judge' : 'golden'

export default {
  ...base,
  root: path.join(root, 'testing'),
  test: { ...base.test, dir: here, include: [`**/*.${what}.ts`], deps: { interopDefault: false }, server: { deps: { external: [/cv-ocr/] } }, testTimeout: 1_200_000, hookTimeout: 600_000 }
}
