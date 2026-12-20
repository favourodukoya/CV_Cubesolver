// Reading move notation and saying it in plain words.
import { SIDE_WORDS, type ColorNames, type FaceLetter } from './colors'

export type ParsedMove = { face: FaceLetter; layers: [number, number]; turns: 1 | 2 | 3 }

export function parseMove(move: string): ParsedMove {
  const letter = move[0]
  const face = letter.toUpperCase() as FaceLetter
  const wide = move[1] === 'w'
  const suffix = move.slice(wide ? 2 : 1)
  const layers: [number, number] = letter !== face ? [2, 2] : wide ? [1, 2] : [1, 1]
  const turns = suffix.startsWith('2') ? 2 : suffix === "'" ? 3 : 1
  return { face, layers, turns }
}

export function describeMove(move: string, names: ColorNames = {}): string {
  const { face, layers, turns } = parseMove(move)
  const side = SIDE_WORDS[face]
  const colour = names[face] ? ` (${names[face]})` : ''
  const which =
    layers[0] === 2 ? `the inner layer next to the ${side}${colour} side`
    : layers[1] === 2 ? `the ${side}${colour} two layers together`
    : `the ${side}${colour} layer`
  if (turns === 2) return `Turn ${which} halfway round.`
  const direction = turns === 1 ? 'clockwise' : 'counter-clockwise'
  return `Turn ${which} a quarter turn ${direction}, as if looking straight at the ${side} side.`
}
