// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { SolverClient, type WorkerLike } from './client'

/** Answers like the real worker does, without WebAssembly. */
class FakeWorker implements WorkerLike {
  onmessage: ((event: MessageEvent) => void) | null = null
  sent: any[] = []

  postMessage(message: any) {
    this.sent.push(message)
  }

  reply(data: unknown) {
    this.onmessage?.({ data } as MessageEvent)
  }
}

describe('SolverClient', () => {
  it('is ready once the worker says so', async () => {
    const worker = new FakeWorker()
    const client = new SolverClient(worker)
    let ready = false
    client.ready.then(() => (ready = true))
    await Promise.resolve()
    expect(ready).toBe(false)
    worker.reply({ kind: 'ready', ms: 12 })
    await expect(client.ready).resolves.toBe(12)
  })

  it('matches each answer to its question', async () => {
    const worker = new FakeWorker()
    const client = new SolverClient(worker)
    const first = client.check(3, 'A')
    const second = client.solve(3, 'B')
    const [a, b] = worker.sent
    expect(a).toMatchObject({ kind: 'check', n: 3, state: 'A' })
    worker.reply({ id: b.id, ok: true, value: '{"moves":["R"],"states":["x","y"]}' })
    worker.reply({ id: a.id, ok: true, value: null })
    await expect(second).resolves.toEqual({ moves: ['R'], states: ['x', 'y'] })
    await expect(first).resolves.toBeNull()
  })

  it('turns worker errors into rejected promises', async () => {
    const worker = new FakeWorker()
    const client = new SolverClient(worker)
    const answer = client.solve(3, 'bad')
    worker.reply({ id: worker.sent[0].id, ok: false, error: 'One edge is flipped in place.' })
    await expect(answer).rejects.toThrow('One edge is flipped in place.')
  })

  it('reports a solver that fails to load', async () => {
    const worker = new FakeWorker()
    const client = new SolverClient(worker)
    worker.reply({ kind: 'failed', error: 'WebAssembly is not available' })
    await expect(client.ready).rejects.toThrow('WebAssembly is not available')
  })
})
