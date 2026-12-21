import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import ScanView from './ScanView.vue'

// Everything about the camera is real except the pixels, which jsdom has none of.
vi.mock('../lib/camera', async (original) => ({
  ...(await original<typeof import('../lib/camera')>()),
  grabFrame: () => ({ width: 640, height: 480 }),
}))

type Rgb = [number, number, number]
const SIDE_COLOURS: Record<string, Rgb> = {
  F: [30, 155, 85], R: [200, 35, 45], B: [35, 90, 200], L: [250, 125, 30], U: [242, 242, 238], D: [250, 210, 40],
}

const track = { stop: vi.fn(), addEventListener: vi.fn() }
const getUserMedia = vi.fn()
let inView = 'F'
const client = {
  readFace: vi.fn(async () => ({
    centres: Array.from({ length: 9 }, () => [320, 240] as [number, number]),
    pitch: 80,
    colours: Array.from({ length: 9 }, () => SIDE_COLOURS[inView]),
    detected: true,
  })),
}

beforeEach(() => {
  inView = 'F'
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
afterEach(() => vi.unstubAllGlobals())

type View = ReturnType<typeof open>
const open = () => mount(ScanView, { props: { client } })
const capture = (view: View) => view.find('[data-test="capture"]')

/** Show a side, wait until a picture taken after that has been read, then capture it. */
async function show(view: View, side: string) {
  inView = side
  const calls = client.readFace.mock.calls.length
  await vi.waitFor(() => expect(client.readFace.mock.calls.length).toBeGreaterThan(calls + 1))
  await flushPromises()
  await capture(view).trigger('click')
}

describe('ScanView', () => {
  it('hands over all six sides in U R F D L B order, whatever order they were scanned in', async () => {
    const view = open()
    for (const side of 'FRBLUD') await show(view, side)
    const [[colours]] = view.emitted('done') as [Rgb[]][]
    expect(colours).toHaveLength(54)
    expect([0, 9, 18, 27, 36, 45].map((i) => colours[i])).toEqual([...'URFDLB'].map((side) => SIDE_COLOURS[side]))
  })

  it('warns when the same side is captured twice, and lets you undo it', async () => {
    const view = open()
    await show(view, 'F')
    expect(view.text()).toContain('Side 2 of 6')
    await show(view, 'F')
    expect(view.find('[role="alert"]').text()).toContain('looks the same as the front')
    await view.find('[data-test="undo"]').trigger('click')
    expect(view.text()).toContain('Side 2 of 6')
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
