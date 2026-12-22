// Telling whether two pictures show the same side of the cube, so scanning can run by itself.

export type Rgb = [number, number, number]

/** Below this, two readings are the same side seen again; different sides are well above it. */
const SAME_SIDE = 0.12

/** Each channel's share of the total: the colour without how brightly it was lit. */
function tint([r, g, b]: Rgb): Rgb {
  const total = r + g + b + 1
  return [r / total, g / total, b / total]
}

/** Where sticker `i` comes from when an n×n side is turned a quarter clockwise. */
function quarterTurn(n: number, i: number): number {
  return (n - 1 - (i % n)) * n + Math.floor(i / n)
}

/** Whether both readings show the same side, even if the cube was held at another angle. */
export function sameSide(a: Rgb[], b: Rgb[]): boolean {
  const n = Math.sqrt(a.length)
  const first = a.map(tint)
  let second = b.map(tint)
  for (let turns = 0; turns < 4; turns++) {
    const total = first.reduce((sum, colour, i) => sum + Math.hypot(...colour.map((c, k) => c - second[i][k])), 0)
    if (total / a.length < SAME_SIDE) return true
    second = second.map((_, i) => second[quarterTurn(n, i)])
  }
  return false
}
