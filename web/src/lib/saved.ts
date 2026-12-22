// Keeps your progress in this browser, so a refresh doesn't lose it. Nothing leaves the device.
import { FACES } from './colors'
import type { Capture } from './scanning'
import type { Solution } from '../solver/client'

const KEY = 'cube-solver'
/** Raise this when the shape below changes, so an older save is ignored instead of breaking the page. */
const VERSION = 2

export type Progress = {
  n: number
  screen: 'scan' | 'enter' | 'solve'
  state: string
  names: Record<string, string>
  doubtful: number[]
  note: string
  captures: Capture[]
  solution: Solution
  done: number
  speed: number
}

export function loadProgress(storage: Storage | undefined = globalThis.localStorage): Progress | null {
  try {
    const saved = JSON.parse(storage?.getItem(KEY) ?? 'null')
    if (saved?.version !== VERSION) return null
    const progress = saved.progress as Progress
    return looksRight(progress) ? progress : null
  } catch {
    return null // unreadable, or storage is switched off
  }
}

export function saveProgress(progress: Progress, storage: Storage | undefined = globalThis.localStorage) {
  try {
    storage?.setItem(KEY, JSON.stringify({ version: VERSION, progress }))
  } catch {
    // Storage full or switched off: the site still works, it just won't remember.
  }
}

export function forgetProgress(storage: Storage | undefined = globalThis.localStorage) {
  try {
    storage?.removeItem(KEY)
  } catch {
    // Nothing to forget.
  }
}

/** A save someone edited by hand, or a half-written one, is ignored rather than trusted. */
function looksRight(p: Progress): boolean {
  const area = p.n * p.n
  const letters = new RegExp(`^[${FACES.join('')}?]{${6 * area}}$`)
  const sticker = (i: unknown) => Number.isInteger(i) && (i as number) >= 0 && (i as number) < 6 * area
  const colour = (c: unknown) => Array.isArray(c) && c.length === 3 && c.every((v) => Number.isInteger(v) && v >= 0 && v <= 255)
  const { moves, states } = p.solution ?? {}
  return (
    [3, 4].includes(p.n) &&
    ['scan', 'enter', 'solve'].includes(p.screen) &&
    letters.test(p.state) &&
    Array.isArray(p.doubtful) && p.doubtful.every(sticker) &&
    typeof p.note === 'string' &&
    typeof p.names === 'object' && Object.values(p.names).every((name) => typeof name === 'string') &&
    Array.isArray(p.captures) && p.captures.length <= 6 &&
    p.captures.every((c) => Number.isInteger(c.step) && c.step >= 0 && c.step < 6 && c.colours?.length === area && c.colours.every(colour)) &&
    Array.isArray(moves) && moves.every((m) => typeof m === 'string') &&
    Array.isArray(states) && (states.length === moves.length + 1 || states.length === 0) && states.every((s) => letters.test(s)) &&
    Number.isInteger(p.done) && p.done >= 0 && p.done <= moves.length &&
    [0.5, 1, 2, 4].includes(p.speed)
  )
}
