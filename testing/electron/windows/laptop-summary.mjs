// What one round's logs say: the test's and the app's lines, and the C module's.
export function summarise (text, c) {
  const ev = (text + '\n' + c).split(/\r?\n/).map(l => /^@(\d+) (.*)/.exec(l)).filter(Boolean).map(m => [Number(m[1]), m[2]])
    .map((e, i) => [...e, i]).sort((a, b) => a[0] - b[0] || a[2] - b[2])
  const count = (re) => ev.filter(([, l]) => re.test(l)).length
  const wrong = ev.filter(([, l]) => l.startsWith('WRONG')).map(([, l]) => '  ' + l.slice(0, 240))
  const missed = ev.filter(([, l]) => /^WRONG another program/.test(l))
  // The switch to the other program, not the end of the wait for the hide.
  const switchOf = (t) => ev.filter(([a, l]) => a <= t && /^DO (open|front) other/.test(l)).at(-1)?.[0] ?? t
  const marks = [
    ...missed.map(([t, l]) => ({ t: switchOf(t), missed: true, what: l.slice(0, 80) })),
    ...ev.filter(([, l]) => l.startsWith('C event dropped')).slice(0, 2).map(([t, l]) => ({ t, missed: false, what: l }))
  ]
  const shots = marks.map(({ t, missed, what }) => ({
    missed, what,
    lines: ev.filter(([a, l]) => a > t - (missed ? 900 : 250) && a < t + 350 && !/MOVERESIZE|done vis|isFocused|APP }/.test(l)).map(([a, l]) => `  ${a - t} ${l.slice(0, 170)}`)
  }))
  return {
    wrong, shots, missed: missed.length,
    events: count(/^C (event [0-9a-f]+ |check )/), dropped: count(/^C event dropped/),
    timer: count(/^C timer sees/), timerNo: count(/^C timer sees.*msaa=0/), other: count(/^WRONG (?!another program)/)
  }
}
