import { constants, promises as fs } from 'fs'

async function isReadable (file: string): Promise<boolean> {
  try {
    await fs.access(file, constants.R_OK)
    return true
  } catch {
    return false
  }
}

/**
 * The one path of these that is there to read. Null for none, and for several
 * (the game's own installer and Steam's side by side): which one is played
 * can't be told, so it isn't guessed.
 */
export async function guessFileLocation (entries: Iterable<string>): Promise<string | null> {
  const paths = [...entries]
  const readable = await Promise.all(paths.map(isReadable))
  const found = paths.filter((_, i) => readable[i])
  return found.length === 1 ? found[0] : null
}
