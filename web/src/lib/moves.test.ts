// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { describeMove, parseMove } from './moves'
import { DEFAULT_NAMES } from './colors'

describe('describeMove', () => {
  it.each([
    ['R', 'Turn the right (red) layer a quarter turn clockwise, as if looking straight at the right side.'],
    ["R'", 'Turn the right (red) layer a quarter turn counter-clockwise, as if looking straight at the right side.'],
    ['R2', 'Turn the right (red) layer halfway round.'],
    ['Uw', 'Turn the top (white) two layers together a quarter turn clockwise, as if looking straight at the top side.'],
    ["r'", 'Turn the inner layer next to the right (red) side a quarter turn counter-clockwise, as if looking straight at the right side.'],
  ])('%s', (move, text) => {
    expect(describeMove(move, DEFAULT_NAMES)).toBe(text)
  })

  it('leaves the colour out when there are no colour names', () => {
    expect(describeMove('F2')).toBe('Turn the front layer halfway round.')
  })
})

describe('parseMove', () => {
  it('reads the layers and quarter turns', () => {
    expect(parseMove("Lw'")).toEqual({ face: 'L', layers: [1, 2], turns: 3 })
    expect(parseMove('b2')).toEqual({ face: 'B', layers: [2, 2], turns: 2 })
  })
})
