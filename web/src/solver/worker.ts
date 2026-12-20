// Runs the Rust solver (compiled to WebAssembly) off the main thread.
import init, { apply, check, layout, prepare, solve } from './pkg/cubesolver'

type Request = { id: number; kind: 'check' | 'solve' | 'layout' | 'apply'; n: number; state?: string; moves?: string }

const started = performance.now()
const loaded = init().then(() => {
  prepare()
  self.postMessage({ kind: 'ready', ms: performance.now() - started })
})
loaded.catch((error) => self.postMessage({ kind: 'failed', error: error instanceof Error ? error.message : String(error) }))

// Listen straight away: questions asked while the tables build wait for them.
self.onmessage = async ({ data }: MessageEvent<Request>) => {
  try {
    await loaded
    const value =
      data.kind === 'check' ? (check(data.n, data.state!) ?? null)
      : data.kind === 'solve' ? solve(data.n, data.state!)
      : data.kind === 'apply' ? apply(data.n, data.state!, data.moves!)
      : layout(data.n)
    self.postMessage({ id: data.id, ok: true, value })
  } catch (error) {
    self.postMessage({ id: data.id, ok: false, error: error instanceof Error ? error.message : String(error) })
  }
}
