// Runs the Rust solver (compiled to WebAssembly) off the main thread.
import init, { apply, check, layout, prepare, solve } from './pkg/cubesolver'

type Request = { id: number; kind: 'check' | 'solve' | 'layout' | 'apply' | 'prepare'; n: number; state?: string; moves?: string }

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

// Listen straight away: questions asked while the tables build wait for them.
self.onmessage = async ({ data }: MessageEvent<Request>) => {
  try {
    await loaded
    const value =
      data.kind === 'check' ? (check(data.n, data.state!) ?? null)
      : data.kind === 'solve' ? solve(data.n, data.state!)
      : data.kind === 'apply' ? apply(data.n, data.state!, data.moves!)
      : data.kind === 'prepare' ? timed(() => prepare(data.n))
      : layout(data.n)
    self.postMessage({ id: data.id, ok: true, value })
  } catch (error) {
    self.postMessage({ id: data.id, ok: false, error: error instanceof Error ? error.message : String(error) })
  }
}
