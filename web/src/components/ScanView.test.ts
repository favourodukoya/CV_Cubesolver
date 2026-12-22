import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ScanView from './ScanView.vue'
import { inCubeOrder, type Capture } from '../lib/scanning'

/** Which side of the cube the pretend camera sees ('' for none), and how far the cube has moved. */
const scene = vi.hoisted(() => ({ inView: 'F', x: 320, moving: false }))

// Everything about the camera is real except the pixels, which jsdom has none of.
vi.mock('../lib/camera', async (original) => ({
  ...(await original<typeof import('../lib/camera')>()),
  grabFrame: () => ({ width: 640, height: 480, side: scene.inView, x: (scene.x += scene.moving ? 60 : 0) }),
}))

type Rgb = [number, number, number]
const SIDE_COLOURS: Record<string, Rgb> = {
  F: [30, 155, 85], R: [200, 35, 45], B: [35, 90, 200], L: [250, 125, 30], U: [242, 242, 238], D: [250, 210, 40],
}

const track = { stop: vi.fn(), addEventListener: vi.fn() }
const getUserMedia = vi.fn()
const client = {
  readFace: vi.fn(async (n: number, picture: ImageData) => {
    const { side, x } = picture as unknown as { side: string; x: number }
    return {
      centres: Array.from({ length: n * n }, () => [x, 240] as [number, number]),
      pitch: 80,
      colours: Array.from({ length: n * n }, () => SIDE_COLOURS[side] ?? [120, 120, 120]),
      detected: side !== '',
    }
  }),
}

beforeEach(() => {
  localStorage.clear()
  Object.assign(scene, { inView: 'F', x: 320, moving: false })
  client.readFace.mockClear()
  track.stop.mockClear()
  getUserMedia.mockReset().mockResolvedValue({ getTracks: () => [track] })
  vi.stubGlobal('navigator', {
    mediaDevices: {
      getUserMedia,
      enumerateDevices: async () => [
        { kind: 'videoinput', deviceId: 'a', label: 'Built-in' },
        { kind: 'audioinput', deviceId: 'm', label: 'Microphone' },
        { kind: 'videoinput', deviceId: 'b', label: 'USB camera' },
      ],
    },
  })
})
enableAutoUnmount(afterEach)
afterEach(() => vi.unstubAllGlobals())

type View = ReturnType<typeof open>
/** Open the scan screen, with its captured sides kept the way the app keeps them. */
function open(n = 3, captures: Capture[] = []) {
  const view = mount(ScanView, {
    props: { n, client, layout: null, captures, 'onUpdate:captures': (value: Capture[]) => view.setProps({ captures: value }) },
  })
  return view
}
const captured = (view: View) => view.props('captures') as Capture[]
const capture = (view: View) => view.find('[data-test="capture"]')

const sideNumber = (view: View) => Number(view.text().match(/Side (\d) of 6/)![1])

/** Let the camera take this many more pictures. */
async function pictures(count: number) {
  const calls = client.readFace.mock.calls.length
  await vi.waitFor(() => expect(client.readFace.mock.calls.length).toBeGreaterThan(calls + count), { timeout: 20000 })
  await flushPromises()
}

/** Hold a new side still until it's captured by itself. */
async function show(view: View, side: string) {
  const before = view.emitted('done') ? 6 : sideNumber(view)
  scene.inView = side
  await vi.waitFor(() => expect(view.emitted('done') || sideNumber(view) > before).toBeTruthy(), { timeout: 5000 })
}

describe('ScanView', { timeout: 30000 }, () => {
  it.each([3, 4])('captures all six sides of a %dx without a button, and says when it has them all', async (n) => {
    const view = open(n)
    for (const side of 'FRBLUD') await show(view, side)
    expect(view.emitted('done')).toHaveLength(1)
    const colours = inCubeOrder(captured(view))
    const area = n * n
    expect(colours).toHaveLength(6 * area)
    expect([0, 1, 2, 3, 4, 5].map((i) => colours[i * area])).toEqual([...'URFDLB'].map((side) => SIDE_COLOURS[side]))
  })

  it('scans one side again when you tap it, keeping the others', async () => {
    const view = open()
    await show(view, 'F')
    await show(view, 'R')
    await view.find('[data-step="0"]').trigger('click')
    expect(view.text()).toContain('Scanning again')
    expect(view.find('h2').text()).toBe('Front')
    scene.inView = ''
    await pictures(2)
    scene.inView = 'F'
    await vi.waitFor(() => expect(captured(view)).toHaveLength(2), { timeout: 5000 })
    expect(sideNumber(view)).toBe(3)
    expect(captured(view).map((c) => c.step)).toEqual([1, 0])
  })

  it('carries on from the sides captured before a refresh', async () => {
    const view = open(3, [{ step: 0, colours: Array(9).fill(SIDE_COLOURS.F) }])
    await flushPromises()
    expect(sideNumber(view)).toBe(2)
    expect(view.find('h2').text()).toBe('Right side')
  })

  it('ignores a side it already has, so you can turn past it', async () => {
    const view = open()
    await show(view, 'F')
    await pictures(8)
    expect(sideNumber(view)).toBe(2)
    expect(view.find('[data-test="hint"]').text()).toContain('Got the front side')
  })

  it('waits until the cube is held still', async () => {
    scene.moving = true
    const view = open()
    await pictures(8)
    expect(sideNumber(view)).toBe(1)
    scene.moving = false
    await show(view, 'F')
    expect(sideNumber(view)).toBe(2)
  })

  it('does not capture an undone side again until it has left the picture', async () => {
    const view = open()
    await show(view, 'F')
    await view.find('[data-test="undo"]').trigger('click')
    await pictures(8)
    expect(sideNumber(view)).toBe(1)
    scene.inView = ''
    await pictures(2)
    await show(view, 'F')
    expect(sideNumber(view)).toBe(2)
  })

  it('offers rings to line the cube up with when it cannot be found for a while', async () => {
    scene.inView = ''
    const view = open()
    await pictures(3)
    expect(view.find('.ring').exists()).toBe(false)
    expect(capture(view).attributes('disabled')).toBeDefined()
    await pictures(46)
    expect(view.find('.ring').exists()).toBe(true)
    await capture(view).trigger('click')
    await flushPromises()
    expect(sideNumber(view)).toBe(2)
  })

  it('captures what the camera sees at that moment when you press the button, and counts a double press once', async () => {
    const view = open()
    await show(view, 'F')
    scene.inView = 'R'
    capture(view).trigger('click')
    capture(view).trigger('click')
    await flushPromises()
    expect(view.find('[role="alert"]').exists()).toBe(false) // it would warn about seeing the front twice
    expect(sideNumber(view)).toBe(3)
  })

  it('warns when you capture the same side twice by hand, and lets you undo it', async () => {
    const view = open()
    await show(view, 'F')
    await capture(view).trigger('click')
    await flushPromises()
    expect(view.find('[role="alert"]').text()).toContain('looks the same as the front')
    await view.find('[data-test="undo"]').trigger('click')
    expect(sideNumber(view)).toBe(2)
    expect(view.find('[role="alert"]').exists()).toBe(false)
  })

  it.each([
    ['NotAllowedError', 'Camera access was blocked'],
    ['NotFoundError', 'No camera was found'],
    ['NotReadableError', 'Another app may be using it'],
  ])('explains %s and offers entering by hand', async (name, message) => {
    getUserMedia.mockRejectedValue(new DOMException('', name))
    const view = open()
    await flushPromises()
    expect(view.find('[role="alert"]').text()).toContain(message)
    expect(capture(view).attributes('disabled')).toBeDefined()
    await view.find('[data-test="by-hand"]').trigger('click')
    expect(view.emitted('cancel')).toHaveLength(1)
  })

  it('switches the camera off when you leave', async () => {
    const view = open()
    await flushPromises()
    view.unmount()
    expect(track.stop).toHaveBeenCalledOnce()
  })

  it('switches off a camera that only starts after you left', async () => {
    let start!: (stream: unknown) => void
    getUserMedia.mockReturnValue(new Promise((resolve) => (start = resolve)))
    const view = open()
    view.unmount()
    start({ getTracks: () => [track] })
    await flushPromises()
    expect(track.stop).toHaveBeenCalledOnce()
  })

  it("opens a phone's main back camera instead of the ultra wide the browser picked", async () => {
    vi.stubGlobal('navigator', {
      mediaDevices: {
        getUserMedia,
        enumerateDevices: async () => [
          { kind: 'videoinput', deviceId: 'wide', label: 'Back Ultra Wide Camera' },
          { kind: 'videoinput', deviceId: 'main', label: 'Back Camera' },
        ],
      },
    })
    const ultraWide = { getTracks: () => [track], getVideoTracks: () => [{ getSettings: () => ({ deviceId: 'wide' }) }] }
    getUserMedia.mockResolvedValueOnce(ultraWide)
    open()
    await vi.waitFor(() => expect(getUserMedia).toHaveBeenCalledTimes(2))
    expect(getUserMedia.mock.lastCall![0].video.deviceId).toEqual({ exact: 'main' })
  })

  it('remembers the camera you picked', async () => {
    const view = open()
    await flushPromises()
    await view.find('select').setValue('b')
    view.unmount()
    getUserMedia.mockClear()
    open()
    await flushPromises()
    expect(getUserMedia.mock.calls[0][0].video.deviceId).toEqual({ exact: 'b' })
  })

  it('switches camera and keeps the sides already captured', async () => {
    const view = open()
    await show(view, 'F')
    await view.find('select').setValue('b')
    await flushPromises()
    expect(track.stop).toHaveBeenCalledOnce()
    expect(getUserMedia.mock.lastCall![0].video.deviceId).toEqual({ exact: 'b' })
    expect(view.text()).toContain('Side 2 of 6')
  })
})
