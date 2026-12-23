// main/build/script.mjs: what is bundled and how, and Electron started again
// after each good build in dev.
import { afterEach, expect, it, vi } from 'vitest'
import { on, pin } from './pin'

const h = vi.hoisted(() => ({ log: [] as unknown[], ended: null as null | ((r: { errors: unknown[] }) => void) }))
vi.mock('electron', () => ({ default: 'ELECTRON' }))
vi.mock('child_process', () => ({ default: { spawn (...a: unknown[]) { h.log.push(['spawn', ...a]); return { kill () { h.log.push('kill') } } } } }))
vi.mock('fs', async (orig) => {
  const fs = (await orig<{ default: typeof import('fs') }>()).default
  // The script writes to dist; the rest (this test's recordings) is real.
  return { default: { ...fs, writeFileSync (file: string, text: string) { if (file.startsWith('dist/')) h.log.push(['write', file, text]); else fs.writeFileSync(file, text) } } }
})
vi.mock('../../../main/node_modules/esbuild/lib/main.js', () => {
  const plain = (o: { plugins?: Array<{ name: string, setup: (b: unknown) => void }> }) => ({ ...o, ...(o.plugins && { plugins: o.plugins.map(p => { p.setup({ onEnd (fn: never) { h.ended = fn } }); return p.name }) }) })
  const metafile = { inputs: { 'src/a.ts': {}, 'node_modules/ws/lib/x.js': {}, 'node_modules\\@a\\b\\c.js': {}, 'node_modules/a/node_modules/b/i.js': {}, 'node_modules/ws/y.js': {} } }
  return { default: {
    build: async (o: never) => { h.log.push(['build', plain(o)]); return { metafile } },
    context: async (o: never) => { h.log.push(['context', plain(o)]); return { watch: async () => { h.log.push('watch') }, rebuild: async () => { h.log.push('rebuild'); return { metafile } }, dispose () { h.log.push('dispose') } } }
  } }
})

const argv = [...process.argv]
afterEach(() => { process.argv = [...argv]; delete process.env.WOKE_ELECTRON_ARGS })

it('builds the workers and the app', async () => {
  vi.spyOn(console, 'info').mockImplementation(() => {})
  const all: Record<string, unknown> = {}
  const run = async (name: string, platform: string) => {
    h.log.length = 0
    vi.resetModules()
    await on(platform, async () => {
      // eslint-disable-next-line @typescript-eslint/ban-ts-comment
      // @ts-ignore a plain script
      await import('../../../main/build/script.mjs')
      if (name !== 'prod') for (const errors of [[], ['bad'], []]) { h.log.push(`built, ${errors.length} errors`); h.ended!({ errors }) }
    })
    all[name] = structuredClone(h.log)
  }
  await run('dev', 'win32')
  process.env.WOKE_ELECTRON_ARGS = '--remote-debugging-port=1  --x'
  await run('dev on Linux with flags', 'linux')
  process.argv.push('--prod')
  await run('prod', 'win32')
  pin('build-script', all)
})
