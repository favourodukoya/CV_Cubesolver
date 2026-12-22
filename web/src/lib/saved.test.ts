import { describe, expect, it } from 'vitest'
import { forgetProgress, loadProgress, saveProgress, type Progress } from './saved'

const SOLVED = 'UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB'

function progress(): Progress {
  return {
    n: 3,
    screen: 'solve',
    state: SOLVED,
    names: { U: 'white' },
    doubtful: [10],
    note: '',
    captures: [{ step: 0, colours: Array(9).fill([1, 2, 3]) }],
    solution: { moves: ['R'], states: [SOLVED, SOLVED] },
    done: 1,
    speed: 2,
  }
}

/** A stand-in for the browser's storage. */
function memory(): Storage {
  const items = new Map<string, string>()
  return {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
    removeItem: (key) => void items.delete(key),
  } as Storage
}

describe('saved progress', () => {
  it('comes back after a refresh', () => {
    const storage = memory()
    saveProgress(progress(), storage)
    expect(loadProgress(storage)).toEqual(progress())
  })

  it('is gone once forgotten', () => {
    const storage = memory()
    saveProgress(progress(), storage)
    forgetProgress(storage)
    expect(loadProgress(storage)).toBeNull()
  })

  it('ignores a save that is broken, edited or from an older version', () => {
    const storage = memory()
    storage.setItem('cube-solver', '{not json')
    expect(loadProgress(storage)).toBeNull()
    storage.setItem('cube-solver', JSON.stringify({ version: 1, progress: progress() }))
    expect(loadProgress(storage)).toBeNull()
    for (const change of [{ n: 5 }, { state: 'X'.repeat(54) }, { done: 9 }, { speed: 3 }, { doubtful: [99] }]) {
      saveProgress({ ...progress(), ...change } as Progress, storage)
      expect(loadProgress(storage), JSON.stringify(change)).toBeNull()
    }
  })

  it('still works when storage is switched off', () => {
    const broken = { getItem: () => { throw new Error('denied') }, setItem: () => { throw new Error('denied') } } as unknown as Storage
    expect(() => saveProgress(progress(), broken)).not.toThrow()
    expect(loadProgress(broken)).toBeNull()
  })
})
