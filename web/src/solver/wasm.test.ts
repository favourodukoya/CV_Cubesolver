// @vitest-environment node
import { readFileSync } from 'node:fs'
import { beforeAll, describe, expect, it } from 'vitest'
import { apply, check, initSync, layout, prepare, solve } from './pkg/cubesolver'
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
})
