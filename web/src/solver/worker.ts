// Runs the Rust solver (compiled to WebAssembly) off the main thread.
import init, { apply, check, classify, layout, prepare, read_face, repair, solve } from './pkg/cubesolver'
import type { Question } from './client'

type Request = Question & { id: number }

const started = performance.now()
const loaded = init().then(() => {
  prepare(3)
  self.postMessage({ kind: 'ready', ms: performance.now() - started })
})
loaded.catch((error) => self.postMessage({ kind: 'failed', error: error instanceof Error ? error.message : String(error) }))

function timed(work: () => void): number {
  const start = performance.now()
  work()
  return performance.now() - start
}

function answer({ kind, n, state, moves, pixels, width, height }: Request) {
  switch (kind) {
    case 'check':
      return check(n!, state!) ?? null
    case 'solve':
      return solve(n!, state!)
    case 'apply':
      return apply(n!, state!, moves!)
    case 'prepare':
      return timed(() => prepare(n!))
    case 'layout':
      return layout(n!)
    case 'readFace':
      return read_face(n!, pixels!, width!, height!)
    case 'classify':
      return classify(pixels!)
    case 'repair':
      return repair(n!, state!)
  }
}

// Listen straight away: questions asked while the tables build wait for them.
self.onmessage = async ({ data }: MessageEvent<Request>) => {
  try {
    await loaded
    self.postMessage({ id: data.id, ok: true, value: answer(data) })
  } catch (error) {
    self.postMessage({ id: data.id, ok: false, error: error instanceof Error ? error.message : String(error) })
  }
}
