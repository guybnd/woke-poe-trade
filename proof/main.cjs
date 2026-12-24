const { app } = require('electron'); const { spawn } = require('child_process'); const readline = require('readline'); const path = require('path')
process.on('unhandledRejection', e => { console.error('Error', e); app.exit(1) })
app.whenReady().then(async () => {
  const { HostClipboard } = require(process.env.PROOF_CODE)
  const host = new HostClipboard({ write: s => console.log(s) })
  const kid = spawn(process.env.PROOF_COPY, [process.env.PROOF_ITEM], { stdio: ['pipe', 'pipe', 'inherit'] })
  const lines = readline.createInterface({ input: kid.stdout })[Symbol.asyncIterator]()
  // Its first copy is slow: .NET starts up.
  kid.stdin.write('go\n'); await lines.next()
  const took = []
  for (let i = 0; i < 200; i++) {
    const read = host.readItemText().then(() => performance.timeOrigin + performance.now())
    kid.stdin.write('go\n')
    const copied = Number((await lines.next()).value)
    took.push(await read - copied)
  }
  kid.stdin.end(); took.sort((a, b) => a - b)
  const at = p => took[Math.floor(p * (took.length - 1))].toFixed(1)
  console.log(`MEASURED ${process.env.PROOF_NAME}: middle ${at(.5)} ms, average ${(took.reduce((a, b) => a + b) / took.length).toFixed(1)} ms, 95 of 100 within ${at(.95)} ms, longest ${at(1)} ms`)
  app.exit(0)
}).catch(e => { console.error(e); app.exit(1) })
