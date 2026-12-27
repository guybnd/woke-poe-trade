// node --test tools/private.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { here, traces } from './private.mjs'

const who = { users: ['kim', 'Robin Hall'], words: ['kims-pc', 'kim@mail.example', 'halls'], addresses: ['192.0.2.14'] }
const of = (text, code = 'latin1') => traces(Buffer.concat([Buffer.from([0, 200, 7]), Buffer.from(text, code), Buffer.from([0, 255])]), who)

test('who built it and where is found, in both kinds of text, whatever its case', () => {
  for (const [text, what] of [
    ['/srv/kim/rust/src/raw.rs', 'folder'], ['C:\\Users\\Kim\\x', 'folder'], ['C:\\Users\\robin hall\\AppData', 'folder'], ['ssh kim@box', 'account'], ['made on KIMS-PC', 'word'], ['from kim@mail.example', 'word'],
    ['http://192.0.2.14:80', 'address'], ['/home/somebody/x.rs', 'home folder'], ['key AKIAABCDEFGHIJKLMNOP', 'key'], [`token ghp_${'a1B2'.repeat(9)}`, 'key'], [`-----BEGIN RSA PRIVATE KEY-----\nMIIE${'abcd'.repeat(12)}`, 'key']]) {
    for (const code of ['latin1', 'utf16le']) assert.match(of(text, code).join(), new RegExp(what), `${text} as ${code}`)
  }
  assert.match(of('0000\0kim\0').join(), /name/)
})
test('nothing is found where there is nothing: a short name inside a word, others\' folders, what reads keys', () => {
  for (const text of ['kimono, /kimono/x, \\kimberley', '/rustc/abc/library/core/src/x.rs', '/home/runner/work/llvm-mingw', '1192.0.2.14 or 192.0.2.140', '-----BEGIN PRIVATE KEY-----\0expected', 'ghp_short', 'okaomrakiagatewaybasaltic', 'crates/home/src/lib.rs', '/var/tmp/woke/1/spike/native/crates/app']) for (const code of ['latin1', 'utf16le']) assert.deepEqual(of(text, code), [], text)
})
test('it knows this machine, the devbox, and what is named beside it', () => {
  const h = here('.', { host: 'kim@192.0.2.14', private: ['halls'] })
  assert.ok(h.users.includes('kim') && h.users.every((u, i) => i === 2 || u.length > 0)); assert.ok(h.addresses.includes('192.0.2.14')); assert.ok(h.words.includes('halls') && h.words[0])
  assert.deepEqual(traces(Buffer.from('nothing here'), here('.', null)), [])
})
test('a name that the compiler makes is no key, a key in the middle of a text is', () => {
  const of = text => traces(Buffer.from(text), {}), key = 'gh' + 's_', real = 'a1B2c3D4e5'.repeat(4)
  assert.deepEqual(of('_RNv4boss6fi' + key + '0NCNvMs2_4core3ops_function6FnOnceE9call_once'), [])
  for (const text of [key + real, '"' + key + '12345_abcdefghijklmnopqrstuvwxyz1234', 'token\\n' + key + real]) assert.deepEqual(of(text), ['a key'], text.slice(0, 8))
})
