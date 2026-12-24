// Runs today's bundle, loaded again for each start of the app: its settings
// and preferences are read once per run and kept in the modules.
const readline = require('readline')
const bundle = process.argv[2]
process.argv = [process.argv[0], bundle, '--listen=127.0.0.1:0']
let now
readline.createInterface({ input: process.stdin }).on('line', (l) => {
  const m = JSON.parse(l)
  if (m.start) {
    process.env.WOKE_FAKE_USER_DATA = m.start.kept
    delete require.cache[require.resolve(bundle)]
    now = require(bundle)
  }
  void now.hear(m)
}).on('close', () => process.exit(0))
