// After a merge the devbox compiles the test programs for Windows by itself, in all three folders: else the next feature that
// needs them pays for what the others merged, 3 to 5 minutes. join.mjs starts this and doesn't wait for it:
//   node tools/ahead.mjs <commit>
// There devbox.sh does it (--ahead), with the lowest priority. It ends within a second or two when a check comes or somebody
// waits for room on the machine, and goes on once nobody does. What it said: /var/tmp/woke/ahead.log
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawn, spawnSync } from 'node:child_process'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { devbox, reach } from './devbox.mjs'

const tools = path.dirname(fileURLToPath(import.meta.url))
/** Starts it there and comes back at once. 0, or 3 without a devbox that answers. */
export function ahead (cwd, commit, { box = devbox(cwd), folder = '/var/tmp/woke' } = {}) {
  if (!box) return 3
  const name = `ahead-${process.pid}`, how = box.host ? reach(box) : []
  try { execFileSync('git', ['push', '-q', `${box.host ? `ssh://${box.host}` : ''}${box.work}/native-checks`, `${commit}:refs/checks/${name}`], { cwd, stdio: 'ignore', env: { ...process.env, ...(box.host ? { GIT_SSH_COMMAND: `ssh ${how.map(h => `'${h}'`).join(' ')}` } : {}) } }) } catch { return 3 }
  // A file of its own: the one that may be running is read as it goes.
  const line = `mkdir -p ${folder} && cat > ${folder}/${name}.sh && mv ${folder}/${name}.sh ${folder}/ahead.sh && setsid -f bash ${folder}/ahead.sh ${box.work} ${name} ${commit} ${commit} --ahead < /dev/null > /dev/null 2>&1`
  const [program, args] = box.host ? ['ssh', [...how, box.host, line]] : ['bash', ['-c', line]]
  return spawnSync(program, args, { input: fs.readFileSync(path.join(tools, 'devbox.sh'), 'utf8').replaceAll('\r\n', '\n'), stdio: ['pipe', 'ignore', 'ignore'], windowsHide: true }).status ? 3 : 0
}
/** The same, and nobody waits for it. */
export const startAhead = (cwd, commit) => { try { spawn(process.execPath, [path.join(tools, 'ahead.mjs'), commit], { cwd, detached: true, stdio: 'ignore', windowsHide: true }).unref() } catch {} }

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) process.exitCode = ahead(process.cwd(), process.argv[2])
