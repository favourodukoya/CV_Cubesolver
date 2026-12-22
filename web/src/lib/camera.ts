// The webcam: opening it, listing the choices, taking pictures, switching it off.
// Pictures stay on this device: they only go to our own background worker.

export type Camera = { id: string; label: string }

/** Pictures are shrunk to this width before reading, which is plenty and keeps it quick. */
const PICTURE_WIDTH = 640

export async function openCamera(id?: string): Promise<MediaStream> {
  // Browsers only offer the camera on https pages (and localhost).
  if (!navigator.mediaDevices) throw new DOMException('', 'NotSupportedError')
  return navigator.mediaDevices.getUserMedia({
    audio: false,
    video: {
      width: { ideal: 1280 },
      height: { ideal: 720 },
      ...(id ? { deviceId: { exact: id } } : { facingMode: 'environment' }),
    },
  })
}

/** Browsers only give camera names once one has been allowed, so call this after openCamera. */
export async function listCameras(): Promise<Camera[]> {
  const devices = await navigator.mediaDevices.enumerateDevices()
  return devices
    .filter((device) => device.kind === 'videoinput')
    .map((device, i) => ({ id: device.deviceId, label: device.label || `Camera ${i + 1}` }))
}

/** Lenses that are bad at reading a cube held close: they bend the picture or can't focus that near.
 * Phones that blend several lenses ("Dual Wide", "Triple") also jump to the ultra wide up close. */
const AWKWARD_LENS = /ultra|wide|tele|depth|macro|infrared|dual|triple/i
const BACK = /back|rear|environment/i

/** The phone's main back camera, if the names say which one that is. Computers usually have none. */
export function bestCamera(cameras: Camera[]): Camera | undefined {
  const back = cameras.filter((camera) => BACK.test(camera.label))
  const plain = back.filter((camera) => !AWKWARD_LENS.test(camera.label))
  // Android names its cameras "camera2 0, facing back", "camera2 2, facing back"..., and 0 is the main one.
  const number = (camera: Camera) => Number(/camera2? (\d+)/i.exec(camera.label)?.[1] ?? Infinity)
  return [...plain].sort((a, b) => number(a) - number(b))[0]
}

const CHOSEN = 'cube-solver:camera'

/** The camera picked by hand last time, if any. */
export function chosenCamera(): string | undefined {
  try {
    return localStorage.getItem(CHOSEN) ?? undefined
  } catch {
    return undefined
  }
}

export function rememberCamera(id: string) {
  try {
    localStorage.setItem(CHOSEN, id)
  } catch {
    // The choice just won't be remembered.
  }
}

export function stopCamera(stream: MediaStream) {
  stream.getTracks().forEach((track) => track.stop())
}

let canvas: HTMLCanvasElement | undefined

/** The picture showing now, or nothing if the video hasn't started. */
export function grabFrame(video: HTMLVideoElement): ImageData | null {
  if (video.readyState < HTMLMediaElement.HAVE_CURRENT_DATA || !video.videoWidth) return null
  canvas ??= document.createElement('canvas')
  const width = Math.min(PICTURE_WIDTH, video.videoWidth)
  const height = Math.round((width * video.videoHeight) / video.videoWidth)
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width
    canvas.height = height
  }
  const context = canvas.getContext('2d', { willReadFrequently: true })
  if (!context) return null
  context.drawImage(video, 0, 0, width, height)
  return context.getImageData(0, 0, width, height)
}

/** What went wrong with the camera, and what to do about it. */
export function cameraProblem(error: unknown): string {
  switch ((error as { name?: string } | null)?.name) {
    case 'NotAllowedError':
      return 'Camera access was blocked. Allow the camera for this site in your browser, then try again.'
    case 'NotFoundError':
    case 'OverconstrainedError':
      return 'No camera was found. Plug one in and try again, or enter the colours by hand.'
    case 'NotReadableError':
      return "The camera didn't start. Another app may be using it, so close that app and try again."
    case 'NotSupportedError':
      return "This browser can't use the camera here. Open the site over https, or enter the colours by hand."
    default:
      return "The camera didn't start. Try again, or enter the colours by hand."
  }
}
