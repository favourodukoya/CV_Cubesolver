// Sticker colours and the words used for each side.

export const FACES = ['U', 'R', 'F', 'D', 'L', 'B'] as const
export type FaceLetter = (typeof FACES)[number]

/** Which colour each side has, as you hold the cube. */
export type ColorNames = Partial<Record<FaceLetter, string>>

export const DEFAULT_NAMES: Record<FaceLetter, string> = {
  U: 'white',
  R: 'red',
  F: 'green',
  D: 'yellow',
  L: 'orange',
  B: 'blue',
}

export const COLOR_HEX: Record<string, string> = {
  white: '#F4F6F8',
  yellow: '#FFD23F',
  red: '#D7263D',
  orange: '#FF8C1A',
  green: '#169B5B',
  blue: '#1F5FD1',
}

export const UNSET_HEX = '#B9C3CE'

export const SIDE_WORDS: Record<FaceLetter, string> = {
  U: 'top',
  R: 'right',
  F: 'front',
  D: 'bottom',
  L: 'left',
  B: 'back',
}

export function stickerHex(letter: string, names: ColorNames): string {
  const name = names[letter as FaceLetter]
  return name ? COLOR_HEX[name] : UNSET_HEX
}

/** Dark or light text, whichever reads better on this background colour. */
export function textOn(hex: string): string {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
  const light = [r, g, b].map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  const luminance = 0.2126 * light[0] + 0.7152 * light[1] + 0.0722 * light[2]
  return luminance > 0.25 ? '#1d2733' : '#ffffff'
}
