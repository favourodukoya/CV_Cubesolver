import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import CubeNet from './CubeNet.vue'
import { blankState } from '../lib/cube'
import { DEFAULT_NAMES } from '../lib/colors'

const props = { n: 3, state: blankState(3), names: DEFAULT_NAMES, editable: true }

describe('CubeNet', () => {
  it('shows one button per sticker', () => {
    expect(mount(CubeNet, { props }).findAll('button')).toHaveLength(54)
  })

  it('reports which sticker was clicked', async () => {
    const net = mount(CubeNet, { props })
    await net.find('[data-index="21"]').trigger('click')
    expect(net.emitted('pick')).toEqual([[21]])
  })

  it('does not let you change a fixed centre', async () => {
    const net = mount(CubeNet, { props })
    const centre = net.find('[data-index="22"]')
    expect(centre.attributes('disabled')).toBeDefined()
    expect(centre.attributes('aria-label')).toBe('Front centre: green')
  })

  it('names each sticker for screen readers', () => {
    const label = mount(CubeNet, { props }).find('[data-index="0"]').attributes('aria-label')
    expect(label).toBe('Top, row 1, column 1: not set')
  })
})
