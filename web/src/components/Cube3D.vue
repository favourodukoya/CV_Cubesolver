<script setup lang="ts">
// The cube in 3D, made of small pieces. It turns one layer at a time and only
// redraws while something moves, so it costs nothing while you read.
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  AmbientLight,
  DirectionalLight,
  Euler,
  Group,
  Mesh,
  MeshStandardMaterial,
  PerspectiveCamera,
  Quaternion,
  Scene,
  Shape,
  ShapeGeometry,
  Vector3,
  WebGLRenderer,
} from 'three'
import { RoundedBoxGeometry } from 'three/examples/jsm/geometries/RoundedBoxGeometry.js'
import { stickerHex, type ColorNames, type FaceLetter } from '../lib/colors'
import { parseMove } from '../lib/moves'

const props = defineProps<{
  n: number
  layout: Int32Array | null
  state: string
  names: ColorNames
  /** Exact colours to show instead, where given (the scan screen shows what the camera saw). */
  colours?: (string | undefined)[]
  /** Show how to turn the whole cube: it faces each side in turn, then starts again. Dragging is off. */
  guide?: FaceLetter[]
}>()

const NORMALS = { U: [0, 1, 0], R: [1, 0, 0], F: [0, 0, 1], D: [0, -1, 0], L: [-1, 0, 0], B: [0, 0, -1] } as const

/** How the whole cube is held so each side faces you, still showing a little of the top and right. */
const FACING: Record<FaceLetter, [number, number]> = {
  F: [0, 0],
  R: [0, -Math.PI / 2],
  B: [0, -Math.PI],
  L: [0, (-3 * Math.PI) / 2],
  U: [Math.PI / 2, 0],
  D: [-Math.PI / 2, 0],
}
const TILT = new Quaternion().setFromEuler(new Euler(0.32, -0.42, 0))
const GUIDE_TURN_MS = 750
const GUIDE_PAUSE_MS = 900

const host = ref<HTMLDivElement>()
const supported = ref(true)

type Piece = { group: Group; centre: Vector3 }
let renderer: WebGLRenderer | undefined
let scene: Scene
let camera: PerspectiveCamera
let root: Group
let pivot: Group
let pieces: Piece[] = []
let stickers: MeshStandardMaterial[] = []
/** Geometry and materials to free when the cube is rebuilt for another size. */
let resources: { dispose: () => void }[] = []
let resizeObserver: ResizeObserver | undefined
let turning: { pieces: Piece[]; axis: Vector3; angle: number; start: number; duration: number; next: string; done: () => void } | null = null
let drag: { x: number; y: number } | null = null
/** The guide's animation: which leg of the path it's on, and the timer for the next one. */
let guiding: { leg: number; timer: number; frame: number } | null = null

onMounted(() => {
  const canvas = document.createElement('canvas')
  const context = canvas.getContext('webgl2') ?? canvas.getContext('webgl')
  if (!context) {
    supported.value = false
    return
  }
  renderer = new WebGLRenderer({ canvas, context, antialias: true, alpha: true })
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2))
  host.value!.appendChild(canvas)

  scene = new Scene()
  camera = new PerspectiveCamera(30, 1, 0.1, 200)
  root = new Group()
  root.rotation.set(0.5, -0.62, 0)
  pivot = new Group()
  root.add(pivot)
  scene.add(root, new AmbientLight(0xffffff, 1.6))
  const sun = new DirectionalLight(0xffffff, 2.2)
  sun.position.set(4, 9, 7)
  scene.add(sun)

  resizeObserver = new ResizeObserver(() => resize())
  resizeObserver.observe(host.value!)
  canvas.addEventListener('pointerdown', startDrag)
  build()
  startGuide()
})

onBeforeUnmount(() => {
  stopGuide()
  resizeObserver?.disconnect()
  renderer?.dispose()
})

watch(() => [props.n, props.layout], build)
// While a layer turns, the turn itself paints the new colours when it ends.
watch(() => [props.state, props.names, props.colours], () => turning || paint(props.state))
watch(() => props.guide?.join(), startGuide)

/** The whole cube's rotation with this side facing you. */
function facing(side: FaceLetter): Quaternion {
  const [x, y] = FACING[side]
  return TILT.clone().multiply(new Quaternion().setFromEuler(new Euler(x, y, 0, 'YXZ')))
}

function stopGuide() {
  if (!guiding) return
  clearTimeout(guiding.timer)
  cancelAnimationFrame(guiding.frame)
  guiding = null
}

/** Play the guide's path: start at its first side, turn to each next one, pause, repeat. */
function startGuide() {
  stopGuide()
  const path = props.guide
  if (!renderer || !path?.length) return
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  root.quaternion.copy(facing(reduced ? path.at(-1)! : path[0]))
  draw()
  if (reduced || path.length < 2) return
  guiding = { leg: 1, timer: 0, frame: 0 }
  const turnLeg = () => {
    if (!guiding) return
    const from = facing(path[guiding.leg - 1])
    const to = facing(path[guiding.leg])
    const start = performance.now()
    const step = (now: number) => {
      if (!guiding) return
      const progress = Math.min(1, (now - start) / GUIDE_TURN_MS)
      const eased = progress < 0.5 ? 4 * progress ** 3 : 1 - (-2 * progress + 2) ** 3 / 2
      root.quaternion.slerpQuaternions(from, to, eased)
      draw()
      if (progress < 1) {
        guiding.frame = requestAnimationFrame(step)
        return
      }
      const last = guiding.leg === path.length - 1
      guiding.leg = last ? 1 : guiding.leg + 1
      guiding.timer = window.setTimeout(() => {
        if (last) root.quaternion.copy(facing(path[0]))
        draw()
        guiding!.timer = window.setTimeout(turnLeg, last ? GUIDE_PAUSE_MS / 2 : 0)
      }, last ? GUIDE_PAUSE_MS * 1.6 : GUIDE_PAUSE_MS / 3)
    }
    guiding.frame = requestAnimationFrame(step)
  }
  guiding.timer = window.setTimeout(turnLeg, GUIDE_PAUSE_MS)
}

/** Make one rounded square sticker, facing +z. */
function stickerShape(size: number, radius: number): Shape {
  const h = size / 2
  const shape = new Shape()
  shape.moveTo(-h + radius, -h)
  shape.lineTo(h - radius, -h)
  shape.quadraticCurveTo(h, -h, h, -h + radius)
  shape.lineTo(h, h - radius)
  shape.quadraticCurveTo(h, h, h - radius, h)
  shape.lineTo(-h + radius, h)
  shape.quadraticCurveTo(-h, h, -h, h - radius)
  shape.lineTo(-h, -h + radius)
  shape.quadraticCurveTo(-h, -h, -h + radius, -h)
  return shape
}

function build() {
  if (!renderer || !props.layout) return
  finish()
  for (const piece of pieces) root.remove(piece.group)
  for (const resource of resources) resource.dispose()
  pieces = []
  stickers = []

  const body = new RoundedBoxGeometry(1.94, 1.94, 1.94, 3, 0.22)
  const plastic = new MeshStandardMaterial({ color: 0x1d2733, roughness: 0.55 })
  const face = new ShapeGeometry(stickerShape(1.62, 0.26), 4)
  resources = [body, plastic, face]
  const byCentre = new Map<string, Piece>()
  const forward = new Vector3(0, 0, 1)

  for (let i = 0; i < props.layout.length / 6; i++) {
    const [x, y, z, nx, ny, nz] = props.layout.slice(i * 6, i * 6 + 6)
    const normal = new Vector3(nx, ny, nz)
    const centre = new Vector3(x - nx, y - ny, z - nz)
    const key = centre.toArray().join()
    let piece = byCentre.get(key)
    if (!piece) {
      piece = { group: new Group(), centre }
      piece.group.position.copy(centre)
      piece.group.add(new Mesh(body, plastic))
      byCentre.set(key, piece)
      pieces.push(piece)
      root.add(piece.group)
    }
    const material = new MeshStandardMaterial({ roughness: 0.4 })
    resources.push(material)
    const sticker = new Mesh(face, material)
    sticker.position.copy(normal).multiplyScalar(0.975)
    sticker.quaternion.copy(new Quaternion().setFromUnitVectors(forward, normal))
    piece.group.add(sticker)
    stickers.push(material)
  }
  // The guide sits in a small box, so it comes closer to fill it.
  camera.position.set(0, 0, props.n * (props.guide ? 6.6 : 8.2))
  paint(props.state)
}

function paint(state: string) {
  stickers.forEach((material, i) => material.color.set(props.colours?.[i] ?? stickerHex(state[i], props.names)))
  draw()
}

function resize() {
  const { clientWidth: width, clientHeight: height } = host.value!
  renderer!.setSize(width, height, false)
  camera.aspect = width / Math.max(height, 1)
  camera.updateProjectionMatrix()
  draw()
}

function draw() {
  renderer?.render(scene, camera)
}

/** Turn one layer. Resolves when the turn has finished and the colours show `next`.
 * `speed` 2 turns twice as fast. */
function animate(move: string, next: string, speed = 1): Promise<void> {
  finish()
  if (!renderer) return Promise.resolve()
  const { face, layers, turns } = parseMove(move)
  const axis = new Vector3(...NORMALS[face])
  const turningPieces = pieces.filter(({ centre }) => {
    const layer = (props.n - 1 - centre.dot(axis)) / 2 + 1
    return layer >= layers[0] && layer <= layers[1]
  })
  turningPieces.forEach(({ group }) => pivot.add(group))
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
  return new Promise((done) => {
    turning = {
      pieces: turningPieces,
      axis,
      angle: turns === 3 ? Math.PI / 2 : -turns * (Math.PI / 2),
      start: performance.now(),
      duration: reduced ? 0 : (turns === 2 ? 480 : 340) / speed,
      next,
      done,
    }
    requestAnimationFrame(tick)
  })
}

function tick(now: number) {
  if (!turning) return
  const progress = Math.min(1, (now - turning.start) / Math.max(turning.duration, 1))
  const eased = 1 - Math.pow(1 - progress, 3)
  pivot.setRotationFromAxisAngle(turning.axis, turning.angle * eased)
  draw()
  if (progress < 1) requestAnimationFrame(tick)
  else finish()
}

/** Jump to the end of any turn in progress. */
function finish() {
  if (!turning) return
  const { pieces: moved, next, done } = turning
  turning = null
  pivot.rotation.set(0, 0, 0)
  moved.forEach(({ group }) => root.add(group))
  paint(next)
  done()
}

function startDrag(event: PointerEvent) {
  if (props.guide) return
  drag = { x: event.clientX, y: event.clientY }
  const canvas = event.target as HTMLCanvasElement
  canvas.setPointerCapture(event.pointerId)
  const move = (e: PointerEvent) => {
    root.rotation.y += (e.clientX - drag!.x) * 0.01
    root.rotation.x = Math.max(-1.4, Math.min(1.4, root.rotation.x + (e.clientY - drag!.y) * 0.01))
    drag = { x: e.clientX, y: e.clientY }
    draw()
  }
  const stop = () => {
    canvas.removeEventListener('pointermove', move)
    drag = null
  }
  canvas.addEventListener('pointermove', move)
  canvas.addEventListener('pointerup', stop, { once: true })
  canvas.addEventListener('pointercancel', stop, { once: true })
}

defineExpose({ animate, finish })
</script>

<template>
  <div
    v-if="supported"
    ref="host"
    class="stage"
    :class="{ guide }"
    role="img"
    :aria-label="guide ? 'How to turn your cube to the next side.' : 'Your cube in 3D. Drag to look around it.'"
  />
  <slot v-else />
</template>

<style scoped>
.stage {
  width: 100%;
  height: 100%;
  min-height: 320px;
  cursor: grab;
  touch-action: none;
}

.guide {
  min-height: 0;
  cursor: default;
}

.stage:not(.guide):active {
  cursor: grabbing;
}

.stage :deep(canvas) {
  display: block;
  width: 100%;
  height: 100%;
}
</style>
