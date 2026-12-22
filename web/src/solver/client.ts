// Talks to the solver running in a background worker, so the page never freezes.
import type { FaceLetter } from '../lib/colors'

/** `stages` lists each stage's name and the index of its first move (4x4 only). */
export type Solution = { moves: string[]; states: string[]; stages?: [string, number][] }

/** One side of the cube as read from one camera picture. */
export type FaceReading = {
  centres: [number, number][]
  pitch: number
  colours: [number, number, number][]
  detected: boolean
}

export type ScannedCube = { state: string; names: Record<FaceLetter, string>; doubtful: number[] }
export type Repair = { state: string; fixed: string | null; swappedSides: boolean }

/** The part of a Worker this client uses, so tests can pass a fake one. */
export interface WorkerLike {
  postMessage(message: unknown, transfer?: Transferable[]): void
  onmessage: ((event: MessageEvent) => void) | null
  onerror?: ((event: ErrorEvent) => void) | null
}

/** A question for the worker. Each kind uses only the fields it needs. */
export type Question = {
  kind: 'check' | 'solve' | 'layout' | 'apply' | 'prepare' | 'readFace' | 'classify' | 'repair'
  n?: number
  state?: string
  moves?: string
  pixels?: Uint8Array
  width?: number
  height?: number
}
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
    return this.ask({ kind: 'prepare', n })
  }

  check(n: number, state: string): Promise<string | null> {
    return this.ask({ kind: 'check', n, state })
  }

  async solve(n: number, state: string): Promise<Solution> {
    return JSON.parse(await this.ask({ kind: 'solve', n, state }))
  }

  layout(n: number): Promise<Int32Array> {
    return this.ask({ kind: 'layout', n })
  }

  apply(n: number, state: string, moves: string): Promise<string> {
    return this.ask({ kind: 'apply', n, state, moves })
  }

  /** Read one side from a camera picture. Hands the pixels over to the worker, so `picture` is empty afterwards. */
  async readFace(n: number, picture: ImageData): Promise<FaceReading> {
    const pixels = new Uint8Array(picture.data.buffer)
    const { width, height } = picture
    return JSON.parse(await this.ask({ kind: 'readFace', n, pixels, width, height }, [pixels.buffer]))
  }

  /** Name the colours of a whole scanned cube: 54 colours for a 3x3, 96 for a 4x4, sides in U R F D L B order. */
  async classify(colours: [number, number, number][]): Promise<ScannedCube> {
    return JSON.parse(await this.ask({ kind: 'classify', pixels: new Uint8Array(colours.flat()) }))
  }

  /** Undo a side held sideways or a cube turned the wrong way. Rejects if the cube still can't exist. */
  async repair(n: number, state: string): Promise<Repair> {
    return JSON.parse(await this.ask({ kind: 'repair', n, state }))
  }

  private ask(question: Question, transfer: Transferable[] = []): Promise<any> {
    const id = this.nextId++
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject })
      this.worker.postMessage({ id, ...question }, transfer)
    })
  }
}
