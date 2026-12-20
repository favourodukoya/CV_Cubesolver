import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import Cube3D from './Cube3D.vue'

describe('Cube3D', () => {
  it('shows its fallback when the browser cannot draw 3D', async () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null)
    const view = mount(Cube3D, {
      props: { n: 3, layout: new Int32Array(54 * 6), state: 'U'.repeat(54), names: {} },
      slots: { default: '<p class="fallback">flat view</p>' },
    })
    await flushPromises()
    expect(view.find('.fallback').exists()).toBe(true)
    expect(view.find('canvas').exists()).toBe(false)
  })
})
