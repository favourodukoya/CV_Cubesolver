import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import type { Solution } from './solver/client'

const SOLVED = 'UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB'

function fakeClient(answer: Partial<Solution> = {}) {
  let markReady!: (ms: number) => void
  return {
    ready: new Promise<number>((resolve) => (markReady = resolve)),
    markReady: () => markReady(5),
    check: vi.fn(async () => null),
    solve: vi.fn(async (_n: number, state: string) => ({ moves: [], states: [state], ...answer })),
    layout: vi.fn(async () => new Int32Array(54 * 6)),
    apply: vi.fn(async () => SOLVED),
  }
}

/** Paint the whole net from a sticker string, as a person would by clicking. */
async function paint(app: ReturnType<typeof mount>, state: string) {
  for (const [i, letter] of [...state].entries()) {
    if (i % 9 === 4 || letter === '?') continue
    await app.find(`[data-color="${letter}"]`).trigger('click')
    await app.find(`[data-index="${i}"]`).trigger('click')
  }
}

const solveButton = (app: ReturnType<typeof mount>) => app.find('[data-test="solve"]')

describe('App', () => {
  it('waits for the solver before letting you solve', async () => {
    const client = fakeClient()
    const app = mount(App, { props: { client } })
    await paint(app, SOLVED)
    expect(solveButton(app).text()).toBe('Preparing solver...')
    expect(solveButton(app).attributes('disabled')).toBeDefined()
    client.markReady()
    await flushPromises()
    expect(solveButton(app).text()).toBe('Solve')
    expect(solveButton(app).attributes('disabled')).toBeUndefined()
  })

  it('keeps Solve off while any sticker is unset', async () => {
    const client = fakeClient()
    client.markReady()
    const app = mount(App, { props: { client } })
    await paint(app, '?' + SOLVED.slice(1))
    await flushPromises()
    expect(solveButton(app).attributes('disabled')).toBeDefined()
    expect(app.text()).toContain('8/9')
  })

  it('shows why an impossible cube cannot be solved', async () => {
    const client = fakeClient()
    client.check.mockResolvedValue('One edge is flipped in place.' as never)
    client.markReady()
    const app = mount(App, { props: { client } })
    await paint(app, SOLVED)
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    expect(app.find('[role="alert"]').text()).toContain('One edge is flipped in place.')
    expect(client.solve).not.toHaveBeenCalled()
  })

  it('says so when the cube is already solved', async () => {
    const client = fakeClient()
    client.markReady()
    const app = mount(App, { props: { client } })
    await paint(app, SOLVED)
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    expect(app.text()).toContain('No moves needed')
  })

  it('steps through the moves', async () => {
    const client = fakeClient({ moves: ['R', "U'"], states: ['a', 'b', SOLVED] })
    client.markReady()
    const app = mount(App, { props: { client } })
    await paint(app, SOLVED)
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    expect(app.find('[data-test="current-move"]').text()).toBe('R')
    await app.find('[data-test="next"]').trigger('click')
    await flushPromises()
    expect(app.find('[data-test="current-move"]').text()).toBe("U'")
    await app.find('[data-test="next"]').trigger('click')
    await flushPromises()
    expect(app.text()).toContain('Solved')
  })

  it('moves on with the arrow keys even after clicking a button', async () => {
    const client = fakeClient({ moves: ['R', "U'"], states: ['a', 'b', SOLVED] })
    client.markReady()
    const app = mount(App, { props: { client }, attachTo: document.body })
    await paint(app, SOLVED)
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    const next = app.find('[data-test="next"]')
    await next.trigger('click')
    await flushPromises()
    await next.trigger('keydown', { key: 'ArrowRight' })
    await flushPromises()
    expect(app.text()).toContain('Solved')
    app.unmount()
  })

  it('counts every press, even while a turn is still animating', async () => {
    const client = fakeClient({ moves: ['R', "U'"], states: ['a', 'b', SOLVED] })
    client.markReady()
    const app = mount(App, { props: { client } })
    await paint(app, SOLVED)
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    const next = app.find('[data-test="next"]')
    next.trigger('click')
    next.trigger('click')
    await flushPromises()
    expect(app.text()).toContain('Solved')
  })

  it('explains when the solver cannot start', async () => {
    const client = fakeClient()
    client.ready = Promise.reject(new Error('WebAssembly is not available'))
    const app = mount(App, { props: { client } })
    await flushPromises()
    expect(app.find('[role="alert"]').text()).toContain("The solver couldn't start in this browser")
    expect(solveButton(app).text()).toBe('Solver unavailable')
  })
})
