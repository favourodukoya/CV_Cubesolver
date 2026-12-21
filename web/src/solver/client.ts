// Talks to the solver running in a background worker, so the page never freezes.

/** `stages` lists each stage's name and the index of its first move (4x4 only). */
export type Solution = { moves: string[]; states: string[]; stages?: [string, number][] }

/** The part of a Worker this client uses, so tests can pass a fake one. */
export interface WorkerLike {
  postMessage(message: unknown): void
  onmessage: ((event: MessageEvent) => void) | null
  onerror?: ((event: ErrorEvent) => void) | null
}

type Kind = 'check' | 'solve' | 'layout' | 'apply' | 'prepare'
type Pending = { resolve: (value: any) => void; reject: (error: Error) => void }

export function createSolverWorker(): Worker {
  return new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' })
}

export class SolverClient {
  /** Resolves with how long the lookup tables took to build, in milliseconds. Rejects if the solver cannot start. */
  readonly ready: Promise<number>
  private nextId = 1
  private pending = new Map<number, Pending>()
  private worker: WorkerLike

  constructor(worker: WorkerLike = createSolverWorker()) {
    this.worker = worker
    let markReady: (ms: number) => void
    let markFailed: (error: Error) => void
    this.ready = new Promise((resolve, reject) => ((markReady = resolve), (markFailed = reject)))
    worker.onerror = (event) => markFailed(new Error(event.message || 'The solver could not load.'))
    worker.onmessage = ({ data }) => {
      if (data.kind === 'ready') return markReady(data.ms)
      if (data.kind === 'failed') return markFailed(new Error(data.error))
      const request = this.pending.get(data.id)
      this.pending.delete(data.id)
      if (data.ok) request?.resolve(data.value)
      else request?.reject(new Error(data.error))
    }
  }

  /** Build the tables for a size now. Resolves with how long it took, in milliseconds. */
  prepare(n: number): Promise<number> {
    return this.ask('prepare', n)
  }

  check(n: number, state: string): Promise<string | null> {
    return this.ask('check', n, state)
  }

  async solve(n: number, state: string): Promise<Solution> {
    return JSON.parse(await this.ask('solve', n, state))
  }

  layout(n: number): Promise<Int32Array> {
    return this.ask('layout', n)
  }

  apply(n: number, state: string, moves: string): Promise<string> {
    return this.ask('apply', n, state, moves)
  }

  private ask(kind: Kind, n: number, state?: string, moves?: string): Promise<any> {
    const id = this.nextId++
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject })
      this.worker.postMessage({ id, kind, n, state, moves })
    })
  }
}
