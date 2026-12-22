// @vitest-environment node
import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, it } from 'vitest'
import { apply, check, initSync, layout, prepare, read_cube, read_face, solve } from './pkg/cubesolver'
import fixtures from '../../../solver/tests/fixtures/problems3.json'
import scrambles from '../../../solver/tests/fixtures/scrambles3.json'

beforeAll(() => {
  initSync({ module: readFileSync(new URL('./pkg/cubesolver_bg.wasm', import.meta.url)) })
  prepare(3)
})

describe('solver compiled to WebAssembly', () => {
  it('solves a scrambled cube, listing every state along the way', () => {
    const state = scrambles[150].state
    const { moves, states } = JSON.parse(solve(3, state))
    expect(states[0]).toBe(state)
    expect(states).toHaveLength(moves.length + 1)
    expect(states.at(-1)).toMatch(/^U{9}R{9}F{9}D{9}L{9}B{9}$/)
  })

  it('explains an impossible cube', () => {
    const twisted = fixtures.find((f) => f.problem === 'One corner is twisted in place.')!
    expect(check(3, twisted.state)).toBe('One corner is twisted in place.')
    expect(() => solve(3, twisted.state)).toThrow('One corner is twisted in place.')
  })

  it('refuses unfinished colours', () => {
    const unfinished = '????U????' + scrambles[0].state.slice(9)
    expect(() => solve(3, unfinished)).toThrow('Every colour must appear exactly 9 times.')
  })

  it('needs no moves for a solved cube', () => {
    const { moves } = JSON.parse(solve(3, 'UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB'))
    expect(moves).toEqual([])
  })

  it('gives a position and direction for each sticker', () => {
    expect(layout(3)).toHaveLength(54 * 6)
    expect(Array.from(layout(3).slice(0, 6))).toEqual([-2, 3, -2, 0, 1, 0])
  })

  it('applies a scramble, the same way the desktop app does', () => {
    const solved = 'UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB'
    expect(apply(3, solved, scrambles[7].scramble)).toBe(scrambles[7].state)
    expect(() => apply(3, solved, 'R Q')).toThrow('Unknown move "Q".')
  })

  it('solves a 4x4, naming the stages', () => {
    prepare(4)
    const solved4 = ['U', 'R', 'F', 'D', 'L', 'B'].map((f) => f.repeat(16)).join('')
    const scrambled = apply(4, solved4, "Rw U2 r' F Dw2 l B' u R2 f' D Lw2 b U' d2 F2")
    const { moves, states, stages } = JSON.parse(solve(4, scrambled))
    expect(states[0]).toBe(scrambled)
    expect(states.at(-1)).toBe(solved4)
    expect(states).toHaveLength(moves.length + 1)
    expect(stages[0]).toEqual(['Centres', 0])
  })

  it('explains an impossible 4x4', () => {
    const solved4 = [...['U', 'R', 'F', 'D', 'L', 'B'].map((f) => f.repeat(16)).join('')]
    ;[solved4[15], solved4[16], solved4[35]] = [solved4[16], solved4[35], solved4[15]]
    expect(check(4, solved4.join(''))).toBe('One corner is twisted in place.')
  })

  it('reads the guide spots when no cube is in view', () => {
    const reading = JSON.parse(read_face(3, new Uint8Array(320 * 240 * 4).fill(128), 320, 240))
    expect(reading.detected).toBe(false)
    expect(reading.centres).toHaveLength(9)
    expect(reading.colours).toEqual(Array(9).fill([128, 128, 128]))
    expect(reading.pitch).toBeGreaterThan(0)
  })

  it('refuses a picture whose size does not match its pixels', () => {
    expect(() => read_face(3, new Uint8Array(10), 320, 240)).toThrow('picture')
  })

  const RGB = { U: [242, 242, 238], R: [200, 35, 45], F: [30, 155, 85], D: [250, 210, 40], L: [250, 125, 30], B: [35, 90, 200] }
  const colours = (state: string) => new Uint8Array([...state].flatMap((letter) => RGB[letter as keyof typeof RGB]))

  it('reads a scanned cube and names its colours', () => {
    const state = scrambles[150].state
    expect(JSON.parse(read_cube(colours(state)))).toEqual({
      state,
      names: { U: 'white', R: 'red', F: 'green', D: 'yellow', L: 'orange', B: 'blue' },
      doubtful: [],
      sides: [[0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [5, 0]],
      fixed: null,
      problem: null,
      suspect: null,
    })
    expect(() => read_cube(new Uint8Array(5))).toThrow('54')
  })

  it('puts back sides scanned in another order, turned, with their colour names', () => {
    const state = scrambles.find((s) => s.scramble.split(' ').length >= 25)!.state
    const side = (i: number) => state.slice(i * 9, i * 9 + 9)
    const turned = [6, 3, 0, 7, 4, 1, 8, 5, 2].map((i) => side(0)[i]).join('')
    // The left and right sides swapped, and the top turned a quarter.
    const result = JSON.parse(read_cube(colours(turned + side(4) + side(2) + side(3) + side(1) + side(5))))
    expect(result.state).toBe(state)
    expect(result.names).toEqual({ U: 'white', R: 'red', F: 'green', D: 'yellow', L: 'orange', B: 'blue' })
    expect(result.sides).toEqual([[0, 3], [4, 0], [2, 0], [3, 0], [1, 0], [5, 0]])
    expect(result.fixed).toContain('put back in place')
  })

  it('reads a scanned 4x4 and points at a misread side', () => {
    const solved = ['U', 'R', 'F', 'D', 'L', 'B'].map((f) => f.repeat(16)).join('')
    const state = apply(4, solved, "Rw U2 r' F Dw2 l B' u R2 f' D Lw2 b U' d2 F2")
    expect(JSON.parse(read_cube(colours(state))).state).toBe(state)
    const misread = [...state]
    misread[80] = misread[3] // the back's first sticker read as its corner neighbour on top
    const result = JSON.parse(read_cube(colours(misread.join(''))))
    expect(result.problem).toBeTruthy()
    expect(result.state).toHaveLength(96)
  })
})
