<script setup lang="ts">
// The cube in 3D, made of small pieces. It turns one layer at a time and only
// redraws while something moves, so it costs nothing while you read.
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  AmbientLight,
  DirectionalLight,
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
import { stickerHex, type ColorNames } from '../lib/colors'
import { parseMove } from '../lib/moves'

const props = defineProps<{ n: number; layout: Int32Array | null; state: string; names: ColorNames }>()

const NORMALS = { U: [0, 1, 0], R: [1, 0, 0], F: [0, 0, 1], D: [0, -1, 0], L: [-1, 0, 0], B: [0, 0, -1] } as const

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
})

onBeforeUnmount(() => {
  resizeObserver?.disconnect()
  renderer?.dispose()
})

watch(() => [props.n, props.layout], build)
// While a layer turns, the turn itself paints the new colours when it ends.
watch(() => [props.state, props.names], () => turning || paint(props.state))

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
  camera.position.set(0, 0, props.n * 8.2)
  paint(props.state)
}

function paint(state: string) {
  stickers.forEach((material, i) => material.color.set(stickerHex(state[i], props.names)))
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

/** Turn one layer. Resolves when the turn has finished and the colours show `next`. */
function animate(move: string, next: string): Promise<void> {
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
      duration: reduced ? 0 : turns === 2 ? 480 : 340,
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
  <div v-if="supported" ref="host" class="stage" role="img" aria-label="Your cube in 3D. Drag to look around it." />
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

.stage:active {
  cursor: grabbing;
}

.stage :deep(canvas) {
  display: block;
  width: 100%;
  height: 100%;
}
</style>
