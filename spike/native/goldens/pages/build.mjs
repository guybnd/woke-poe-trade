// Builds the native test host with every part the pages talk to. See README.md.
import { execFileSync as run } from 'child_process'
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const here = path.dirname(fileURLToPath(import.meta.url))
const native = path.join(here, '../..')
const repo = path.join(native, '../..')
const out = path.join(here, 'out')
const world = path.join(out, 'world')

// Parts newer than what is merged here, as they were on these commits.
const parts = JSON.parse(fs.readFileSync(path.join(here, 'parts.json'), 'utf8'))
fs.mkdirSync(path.join(world, 'crates'), { recursive: true })
for (const [name, commit] of Object.entries(parts)) {
  const to = path.join(world, 'crates', name)
  const mark = path.join(world, `${name}.commit`)
  if (fs.existsSync(mark) && fs.readFileSync(mark, 'utf8') === commit) continue
  fs.rmSync(to, { recursive: true, force: true })
  fs.mkdirSync(to, { recursive: true })
  run('sh', ['-c', `git -C "$1" archive "$2" "spike/native/crates/$3" | tar -x --strip-components=4 -C "$4"`, 'sh', repo, commit, name, to], { stdio: 'inherit' })
  fs.writeFileSync(mark, commit)
}
for (const name of fs.readdirSync(path.join(native, 'crates'))) {
  if (['app', 'platform'].includes(name) || parts[name]) continue
  run('rsync', ['-a', '--delete', '--exclude', 'target', path.join(native, 'crates', name) + '/', path.join(world, 'crates', name) + '/'])
}
run('rsync', ['-a', '--delete', path.join(here, 'host') + '/', path.join(world, 'crates/host') + '/'])
// Who holds its memory, as in the app: `WOKE_HEAP=1` builds it in.
fs.copyFileSync(path.join(native, 'crates/app/src/heap.rs'), path.join(world, 'crates/host/src/heap.rs'))
// Patched outside crates, named by the workspace file.
fs.rmSync(path.join(world, 'vendor'), { recursive: true, force: true })
fs.symlinkSync(path.join(native, 'vendor'), path.join(world, 'vendor'))
const toml = fs.readFileSync(path.join(native, 'Cargo.toml'), 'utf8').replace(/members = .*/, 'members = ["crates/host"]').replace(/exclude = .*\n/, '')
const put = (f, s) => { if (!fs.existsSync(f) || fs.readFileSync(f, 'utf8') !== s) fs.writeFileSync(f, s) }
put(path.join(world, 'Cargo.toml'), toml)
if (!fs.existsSync(path.join(world, 'Cargo.lock'))) fs.copyFileSync(path.join(native, 'Cargo.lock'), path.join(world, 'Cargo.lock'))
run('cargo', ['build', '-p', 'woke-pages-host', ...process.env.WOKE_HEAP ? ['--features', 'heap'] : []], { cwd: world, stdio: 'inherit' })

console.log('Built. Run specs with run.sh.')
