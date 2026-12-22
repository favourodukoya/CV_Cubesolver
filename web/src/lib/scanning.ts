// The order the sides are scanned in, and what has been captured so far.
// The order is only a suggestion: the solver puts sides back in place whatever order they came in.
import { FACES, type FaceLetter } from './colors'
import type { Rgb } from './sides'

export type Step = { side: FaceLetter; title: string; help: string; turn: FaceLetter[] }

/** Each step is one simple turn from the last. `turn` is the 3D guide's path from the previous side. */
export const STEPS: Step[] = [
  {
    side: 'F',
    title: 'Front',
    help: 'Pick any side to be the front and hold it up anywhere in view. It gets captured by itself.',
    turn: ['F'],
  },
  { side: 'R', title: 'Right side', help: 'Keep the top on top. Turn the whole cube a quarter turn to the left, so its right side faces you.', turn: ['F', 'R'] },
  { side: 'B', title: 'Back', help: 'Same again: a quarter turn to the left, top still on top.', turn: ['R', 'B'] },
  { side: 'L', title: 'Left side', help: 'One more quarter turn to the left.', turn: ['B', 'L'] },
  {
    side: 'U',
    title: 'Top',
    help: 'One more quarter turn brings the front back. Then tip the cube towards you so the top faces the camera.',
    turn: ['L', 'F', 'U'],
  },
  { side: 'D', title: 'Bottom', help: 'Tip it the other way, so the bottom faces the camera.', turn: ['U', 'F', 'D'] },
]

/** One captured side: which step it answered, and the colours read, row by row. */
export type Capture = { step: number; colours: Rgb[] }

/** The step still to do: the first one with nothing captured. */
export function nextStep(captures: Capture[]): number {
  const done = new Set(captures.map((capture) => capture.step))
  return STEPS.findIndex((_, step) => !done.has(step))
}

/** All the colours in the solver's side order (U R F D L B). Needs all six sides. */
export function inCubeOrder(captures: Capture[]): Rgb[] {
  return FACES.flatMap((side) => captures.find((capture) => STEPS[capture.step].side === side)!.colours)
}

/** The step that scanned the side in this place of the solver's order. */
export function stepOf(place: number): number {
  return STEPS.findIndex((step) => step.side === FACES[place])
}
