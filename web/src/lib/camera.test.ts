import { describe, expect, it } from 'vitest'
import { bestCamera } from './camera'

const named = (...labels: string[]) => labels.map((label, i) => ({ id: `id${i}`, label }))

describe('bestCamera', () => {
  it("picks an iPhone's main back camera over the ultra wide and the blended ones", () => {
    const cameras = named('Front Camera', 'Back Dual Wide Camera', 'Back Ultra Wide Camera', 'Back Camera', 'Back Telephoto Camera')
    expect(bestCamera(cameras)?.label).toBe('Back Camera')
  })

  it("picks Android's first back camera", () => {
    const cameras = named('camera2 1, facing front', 'camera2 2, facing back', 'camera2 0, facing back', 'camera2 3, facing back')
    expect(bestCamera(cameras)?.label).toBe('camera2 0, facing back')
  })

  it('leaves the choice to the browser on a computer', () => {
    expect(bestCamera(named('Integrated Webcam', 'OBS Virtual Camera'))).toBeUndefined()
  })
})
