// Shortcut strings keep key codes ("Alt + BracketLeft"); people read the
// printed key ("Alt+[").
const SYMBOLS: Record<string, string> = {
  BracketLeft: '[',
  BracketRight: ']',
  Backquote: '`',
  Minus: '-',
  Equal: '=',
  Backslash: '\\',
  Semicolon: ';',
  Quote: "'",
  Comma: ',',
  Period: '.',
  Slash: '/'
}

export function keyLabel (key: string): string {
  return SYMBOLS[key] ?? key
}

export function hotkeyParts (keys: string | null | undefined): string[] {
  return (keys ?? '').split('+').map(s => s.trim()).filter(Boolean).map(keyLabel)
}

export function hotkeyText (keys: string | null | undefined): string {
  return hotkeyParts(keys).join('+')
}

// A key cap's face: the arrow keys as arrows (Guy's pick, Ctrl+Space polish
// 19 Dec), every other key as its printed label. Only for caps: written
// text (hotkeyText, settings) keeps the word.
const ARROWS: Record<string, string> = {
  Up: '↑',
  Down: '↓',
  Left: '←',
  Right: '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
  ArrowLeft: '←',
  ArrowRight: '→'
}
export function keyCap (part: string): string {
  return ARROWS[part] ?? part
}
// What a screen reader says for a cap: the arrow's name.
export function keyCapName (part: string): string | undefined {
  return part in ARROWS ? `${part.replace(/^Arrow/, '')} arrow` : undefined
}
