// Sticker strings: faces U R F D L B, n×n each, read row by row as you look at that face.
import { FACES, type FaceLetter } from './colors'

/** On odd-sized cubes the middle sticker of each side never moves. */
export function isFixedCentre(n: number, index: number): boolean {
  const middle = (n * n - 1) / 2
  return n % 2 === 1 && index % (n * n) === middle
}

export function blankState(n: number): string {
  return Array.from({ length: 6 * n * n }, (_, i) => (isFixedCentre(n, i) ? FACES[Math.floor(i / (n * n))] : '?')).join('')
}

export function solvedState(n: number): string {
  return FACES.map((face) => face.repeat(n * n)).join('')
}

export function countColors(state: string): Record<FaceLetter, number> {
  const counts = { U: 0, R: 0, F: 0, D: 0, L: 0, B: 0 }
  for (const letter of state) if (letter in counts) counts[letter as FaceLetter]++
  return counts
}

export function setSticker(state: string, index: number, letter: string): string {
  return state.slice(0, index) + letter + state.slice(index + 1)
}

/** A random sequence of moves, never turning the same side twice in a row.
 * On a 4x4 it also uses wide (Rw) and inner (r) turns, or the inner pieces would never move. */
export function randomScramble(n = 3, random = Math.random): string {
  const length = n === 3 ? 25 : 40
  const kinds = n === 3 ? [''] : ['', 'w', 'inner']
  const moves: string[] = []
  let previous = ''
  while (moves.length < length) {
    const face = FACES[Math.floor(random() * 6)]
    if (face === previous) continue
    previous = face
    const kind = kinds[Math.floor(random() * kinds.length)]
    const letter = kind === 'inner' ? face.toLowerCase() : face + kind
    moves.push(letter + ['', "'", '2'][Math.floor(random() * 3)])
  }
  return moves.join(' ')
}
