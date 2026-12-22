import { describe, expect, it } from 'vitest'
import { sameSide, type Rgb } from './sides'

const RGB: Record<string, Rgb> = {
  U: [242, 242, 238], R: [200, 35, 45], F: [30, 155, 85], D: [250, 210, 40], L: [250, 125, 30], B: [35, 90, 200],
}
const side = (letters: string, light = 1) => [...letters].map((l) => RGB[l].map((c) => Math.round(c * light)) as Rgb)

describe('sameSide', () => {
  it('knows a side again in dimmer light, or turned a quarter', () => {
    expect(sameSide(side('URFDLBURF'), side('URFDLBURF', 0.6))).toBe(true)
    expect(sameSide(side('URFDLBURF'), side('UDURLRFBF'))).toBe(true)
  })

  it('tells different sides apart, even plain red from plain orange', () => {
    expect(sameSide(side('URFDLBURF'), side('BBFDRUURL'))).toBe(false)
    expect(sameSide(side('RRRRRRRRR'), side('LLLLLLLLL'))).toBe(false)
  })

  it('works for a 4x4', () => {
    expect(sameSide(side('URFDLBURFDLBURFD'), side('URFDLBURFDLBURFD', 0.8))).toBe(true)
    expect(sameSide(side('URFDLBURFDLBURFD'), side('BBLLDDRRUUFFBLDR'))).toBe(false)
  })
})
