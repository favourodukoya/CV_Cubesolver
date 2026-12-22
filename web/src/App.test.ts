import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import App from './App.vue'
import type { Solution } from './solver/client'

const SOLVED = 'UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB'
const SOLVED4 = ['U', 'R', 'F', 'D', 'L', 'B'].map((f) => f.repeat(16)).join('')

// Held with green on top and red in front, unlike the usual white and green.
const SCANNED_NAMES = { U: 'green', R: 'white', F: 'red', D: 'blue', L: 'yellow', B: 'orange' }

function fakeClient(answer: Partial<Solution> = {}) {
  let markReady!: (ms: number) => void
  let finishPreparing!: (ms: number) => void
  return {
    ready: new Promise<number>((resolve) => (markReady = resolve)),
    markReady: () => markReady(5),
    check: vi.fn(async () => null),
    solve: vi.fn(async (_n: number, state: string) => ({ moves: [], states: [state], ...answer })),
    layout: vi.fn(async (n: number) => new Int32Array(6 * n * n * 6)),
    apply: vi.fn(async () => SOLVED),
    prepare: vi.fn(() => new Promise<number>((resolve) => (finishPreparing = resolve))),
    readFace: vi.fn(),
    readCube: vi.fn(async (colours: unknown[]) => ({
      state: colours.length === 96 ? SOLVED4 : SOLVED,
      names: { ...SCANNED_NAMES },
      doubtful: [10],
      sides: [[0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [5, 0]] as [number, number][],
      fixed: null as string | null,
      problem: null as string | null,
      suspect: null as number | null,
    })),
    finishPreparing: () => finishPreparing(9),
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

const ScanStub = { name: 'ScanView', props: ['n', 'captures'], template: '<div />', emits: ['done', 'cancel', 'update:captures'] }

/** Every side captured, in the order the steps ask for them. */
const allSides = (n = 3) => [0, 1, 2, 3, 4, 5].map((step) => ({ step, colours: Array(n * n).fill([step, 2, 3]) }))

/** Open the scan screen and pretend all six sides were captured. */
async function scan(client: ReturnType<typeof fakeClient>, n = 3) {
  client.markReady()
  const app = mount(App, { props: { client }, global: { stubs: { ScanView: ScanStub } } })
  await flushPromises()
  if (n === 4) {
    await app.find('[data-size="4"]').trigger('click')
    client.finishPreparing()
    await flushPromises()
  }
  await app.find('[data-test="scan"]').trigger('click')
  await flushPromises()
  const view = app.findComponent({ name: 'ScanView' })
  view.vm.$emit('update:captures', allSides(n))
  view.vm.$emit('done')
  await flushPromises()
  return app
}

beforeEach(() => localStorage.clear())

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

  it('switches to a blank 4x4 and waits for its solver', async () => {
    const client = fakeClient()
    client.markReady()
    const app = mount(App, { props: { client } })
    await flushPromises()
    await app.find('[data-size="4"]').trigger('click')
    await flushPromises()
    const stickers = app.findAll('[data-index]')
    expect(stickers).toHaveLength(96)
    expect(stickers.filter((s) => s.attributes('disabled') !== undefined)).toHaveLength(0)
    expect(app.text()).toContain('0/16')
    expect(solveButton(app).text()).toBe('Preparing 4x4 solver...')
    client.finishPreparing()
    await flushPromises()
    expect(solveButton(app).text()).toBe('Solve')
  })

  it('names the stage and leaves colours out of 4x4 moves', async () => {
    const solved4 = ['U', 'R', 'F', 'D', 'L', 'B'].map((f) => f.repeat(16)).join('')
    const client = fakeClient({ moves: ['r', 'R'], states: ['a', 'b', solved4], stages: [['Centres', 0], ['Edges', 1]] })
    client.markReady()
    const app = mount(App, { props: { client } })
    await flushPromises()
    await app.find('[data-size="4"]').trigger('click')
    client.finishPreparing()
    await flushPromises()
    client.apply.mockResolvedValue(solved4 as never)
    await app.find('[data-test="random"]').trigger('click')
    await flushPromises()
    await solveButton(app).trigger('click')
    await flushPromises()
    expect(app.find('[data-test="stage"]').text()).toBe('Solving the centres')
    expect(app.text()).toContain('Turn the inner layer next to the right side a quarter turn clockwise')
    await app.find('[data-test="next"]').trigger('click')
    await flushPromises()
    expect(app.find('[data-test="stage"]').text()).toBe('Pairing the edges')
  })

  it('fills in a scanned cube with its own colours and points out doubtful stickers', async () => {
    const app = await scan(fakeClient())
    expect(app.text()).toContain('green on top and red facing you')
    expect(app.find('[data-index="4"]').attributes('aria-label')).toBe('Top centre: green')
    expect(app.findAll('.doubtful').map((s) => s.attributes('data-index'))).toEqual(['10'])
    // Setting the sticker by hand settles the doubt.
    await app.find('[data-index="10"]').trigger('click')
    expect(app.findAll('.doubtful')).toHaveLength(0)
  })

  it('says when sides were put back in place', async () => {
    const client = fakeClient()
    client.readCube.mockResolvedValueOnce({ ...(await client.readCube([])), fixed: 'Some sides were put back in place.' })
    const app = await scan(client)
    expect(app.text()).toContain('Some sides were put back in place.')
    // The sides go to the solver in U R F D L B order: the top (step 4) first, then the right (step 1).
    const colours = client.readCube.mock.lastCall![0] as number[][]
    expect([colours[0][0], colours[9][0], colours[18][0]]).toEqual([4, 1, 0])
  })

  it('offers to scan just the misread side again', async () => {
    const client = fakeClient()
    client.readCube.mockResolvedValueOnce({ ...(await client.readCube([])), problem: 'One edge is flipped in place.', suspect: 5 })
    const app = await scan(client)
    expect(app.find('[role="alert"]').text()).toContain('One edge is flipped in place.')
    expect(app.text()).toContain('9/9')
    const rescan = app.find('[data-test="rescan"]')
    expect(rescan.text()).toBe('Scan the back side again')
    await rescan.trigger('click')
    await flushPromises()
    const view = app.findComponent({ name: 'ScanView' })
    expect((view.props('captures') as { step: number }[]).map((c) => c.step)).toEqual([0, 1, 3, 4, 5])
  })

  it('scans a 4x4 as well', async () => {
    const client = fakeClient()
    const app = await scan(client, 4)
    expect((client.readCube.mock.lastCall![0] as unknown[]).length).toBe(96)
    expect(app.text()).toContain('16/16')
  })

  it('picks up where it left off after a refresh', async () => {
    // A save is only trusted if it holds real cubes, so these states have to be proper ones.
    const client = fakeClient({ moves: ['R', "U'"], states: [SOLVED, SOLVED, SOLVED] })
    client.markReady()
    const first = mount(App, { props: { client } })
    await paint(first, SOLVED)
    await flushPromises()
    await solveButton(first).trigger('click')
    await flushPromises()
    await first.find('[data-test="next"]').trigger('click')
    await first.find('[data-speed="2"]').trigger('click')
    await flushPromises()
    first.unmount()

    const again = mount(App, { props: { client } })
    await flushPromises()
    expect(again.find('[data-test="current-move"]').text()).toBe("U'")
    expect(again.find('[data-speed="2"]').attributes('aria-pressed')).toBe('true')
    await again.find('[data-test="start-over"]').trigger('click')
    await flushPromises()
    expect(again.text()).toContain('white1/9') // only the fixed centre is left
    again.unmount()
    const fresh = mount(App, { props: { client } })
    await flushPromises()
    expect(fresh.find('[data-test="start-over"]').exists()).toBe(false)
  })

  it('carries on with a half-finished scan', async () => {
    const client = fakeClient()
    client.markReady()
    const app = mount(App, { props: { client }, global: { stubs: { ScanView: ScanStub } } })
    await flushPromises()
    await app.find('[data-test="scan"]').trigger('click')
    await flushPromises()
    app.findComponent({ name: 'ScanView' }).vm.$emit('update:captures', allSides().slice(0, 2))
    app.findComponent({ name: 'ScanView' }).vm.$emit('cancel')
    await flushPromises()
    const scanButton = app.find('[data-test="scan"]')
    expect(scanButton.text()).toBe('Carry on scanning')
    await scanButton.trigger('click')
    await flushPromises()
    expect(app.findComponent({ name: 'ScanView' }).props('captures')).toHaveLength(2)
  })
})
