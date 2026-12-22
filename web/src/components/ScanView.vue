<script setup lang="ts">
// Scan a 3x3 or 4x4 with the webcam. Hold a side anywhere in view and it's captured by itself.
// The sides can come in any order and at any angle: the solver puts them in place afterwards.
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import Cube3D from './Cube3D.vue'
import {
  bestCamera,
  cameraProblem,
  chosenCamera,
  grabFrame,
  listCameras,
  openCamera,
  rememberCamera,
  stopCamera,
  type Camera,
} from '../lib/camera'
import { FACES, SIDE_WORDS, type FaceLetter } from '../lib/colors'
import { STEPS, nextStep, type Capture } from '../lib/scanning'
import { sameSide, type Rgb } from '../lib/sides'
import type { FaceReading, SolverClient } from '../solver/client'

const props = defineProps<{ n: number; layout: Int32Array | null; client: Pick<SolverClient, 'readFace'> }>()
const emit = defineEmits<{ done: []; cancel: [] }>()
/** The sides captured so far, in the order they were captured. */
const captures = defineModel<Capture[]>('captures', { required: true })

const MS_BETWEEN_READINGS = 120
/** Readings in a row that must agree before a side is captured by itself (about half a second). */
const STEADY_READINGS = 4
/** Readings in a row without a cube before the line-up rings appear as a way out (about six seconds). */
const LOST_READINGS = 45
/** Stickers the guide cube shows for sides not scanned yet, and for the one to scan next. */
const NOT_YET = '#5c6b7a'
const NEXT = '#c4cdd6'

const video = ref<HTMLVideoElement>()
const cameras = ref<Camera[]>([])
const cameraId = ref('')
const problem = ref('')
const warning = ref('')
const reading = shallowRef<FaceReading | null>(null)
const frame = ref({ width: 640, height: 480 })
const lost = ref(0) // readings in a row without a cube
const steady = ref(0) // readings in a row that show the same side, held still
const flash = ref(0) // goes up on every capture, to replay the flash
/** The side in view, if it's one we already have. */
const seen = ref<FaceLetter | null>(null)
/** A side just undone. It's left alone until it leaves the picture, so it isn't captured again at once. */
let undone: Rgb[] | null = null

const current = computed(() => nextStep(captures.value))
const step = computed(() => STEPS[Math.max(current.value, 0)])
/** A side asked for again, after later ones were already captured. */
const again = computed(() => captures.value.some((capture) => capture.step > current.value))
const help = computed(() =>
  again.value ? `Hold the ${SIDE_WORDS[step.value.side]} side up again. Any angle is fine.` : step.value.help,
)
const guide = computed(() => (again.value || !captures.value.length ? [step.value.side] : step.value.turn))
const showGuide = computed(() => lost.value >= LOST_READINGS)
const canCapture = computed(() => !!reading.value && (reading.value.detected || showGuide.value))
const hint = computed(() => {
  if (reading.value?.detected) {
    if (seen.value) return `Got the ${SIDE_WORDS[seen.value]} side. Now turn the cube to the next one.`
    return steady.value ? 'Hold still...' : 'Found your cube.'
  }
  if (showGuide.value) return "Can't find the cube. Try more light or a plainer background, or line it up with the dashed rings and press Capture."
  return 'Looking for your cube. Hold it anywhere in the picture.'
})
/** Each side's tile: what was captured for it, if anything. */
const tiles = computed(() =>
  STEPS.map((s, i) => ({ ...s, step: i, colours: captures.value.find((capture) => capture.step === i)?.colours })),
)
/** The guide cube's sticker colours, in the solver's side order. */
const guideColours = computed(() =>
  FACES.flatMap((side) => {
    const tile = tiles.value.find((t) => t.side === side)!
    if (tile.colours) return tile.colours.map(rgb)
    return Array<string>(props.n * props.n).fill(tile.step === current.value ? NEXT : NOT_YET)
  }),
)

function rgb(colour: Rgb): string {
  return `rgb(${colour.join()})`
}

let stream: MediaStream | undefined
/** Goes up whenever the camera changes or the screen closes, so older work knows to stop. */
let session = 0
let capturing = false

/** Open a camera: the one asked for, else the one picked last time, else the phone's main back camera. */
async function start(id = chosenCamera()) {
  stop()
  const mine = session
  problem.value = ''
  try {
    let opened: MediaStream
    try {
      opened = await openCamera(id)
    } catch (error) {
      // A camera picked last time may be gone. Let the browser choose instead.
      if (!id) throw error
      id = undefined
      opened = await openCamera()
    }
    if (mine !== session) return stopCamera(opened) // closed or switched while it was starting
    cameras.value = await listCameras()
    const using = opened.getVideoTracks?.()[0]?.getSettings().deviceId
    // Camera names only show once the camera is allowed, so the main back camera can only be found now.
    const best = id ? undefined : bestCamera(cameras.value)
    if (best && using && best.id !== using) {
      stopCamera(opened)
      if (mine === session) await start(best.id)
      return
    }
    stream = opened
    opened.getTracks().forEach((track) =>
      track.addEventListener('ended', () => mine === session && fail('The camera stopped. Plug it back in and try again.')),
    )
    video.value!.srcObject = opened
    await video.value!.play()
    cameraId.value = id ?? using ?? cameras.value[0]?.id ?? ''
    await readPictures(mine)
  } catch (error) {
    if (mine === session) fail(cameraProblem(error))
  }
}

function choose(id: string) {
  rememberCamera(id)
  start(id)
}

async function readPictures(mine: number) {
  while (mine === session) {
    const picture = grabFrame(video.value!)
    if (picture) {
      const { width, height } = picture
      const result = await props.client.readFace(props.n, picture)
      if (mine !== session) return
      frame.value = { width, height }
      watchSide(result)
    }
    await new Promise((resume) => setTimeout(resume, MS_BETWEEN_READINGS))
  }
}

/** Follow what's in view, and keep a new side once it has been held still for a moment. */
function watchSide(now: FaceReading) {
  const before = reading.value
  reading.value = now
  if (!now.detected) {
    lost.value++
    steady.value = 0
    seen.value = null
    undone = null
    return
  }
  lost.value = 0
  if (capturing || current.value < 0) return
  const known = captures.value.find((capture) => sameSide(capture.colours, now.colours))
  seen.value = known ? STEPS[known.step].side : null
  if (known || (undone && sameSide(undone, now.colours))) {
    steady.value = 0
    return
  }
  const held =
    !!before?.detected &&
    sameSide(before.colours, now.colours) &&
    now.centres.every(([x, y], i) => Math.hypot(x - before.centres[i][0], y - before.centres[i][1]) < now.pitch * 0.3)
  steady.value = held ? steady.value + 1 : 1
  if (steady.value >= STEADY_READINGS) keep(now.colours)
}

function stop() {
  session++
  reading.value = null
  lost.value = 0
  steady.value = 0
  seen.value = null
  if (stream) stopCamera(stream)
  stream = undefined
}

function fail(message: string) {
  stop()
  problem.value = message
}

/** Take a fresh picture and keep it. The rings can lag behind on a slow computer. */
async function capture() {
  if (!canCapture.value || capturing || current.value < 0) return
  const picture = grabFrame(video.value!)
  if (!picture) return
  const mine = session
  capturing = true
  try {
    const fresh = await props.client.readFace(props.n, picture)
    if (mine !== session) return // the camera changed or the screen closed meanwhile
    reading.value = fresh
    keep(fresh.colours)
  } catch (error) {
    if (mine === session) fail(cameraProblem(error))
  } finally {
    capturing = false
  }
}

function keep(colours: Rgb[]) {
  const twin = captures.value.find((capture) => sameSide(capture.colours, colours))
  const side = step.value.side
  // The new list comes back through the parent, so decide what's next from it here.
  const updated = [...captures.value, { step: current.value, colours }]
  captures.value = updated
  steady.value = 0
  undone = null
  seen.value = side
  flash.value++
  warning.value = twin ? `That looks the same as the ${SIDE_WORDS[STEPS[twin.step].side]} side. If you forgot to turn the cube, undo.` : ''
  if (nextStep(updated) < 0) emit('done')
}

function undo() {
  undone = captures.value.at(-1)?.colours ?? null
  seen.value = null
  captures.value = captures.value.slice(0, -1)
  warning.value = ''
}

/** Forget one side so it gets scanned again next. */
function redo(stepToRedo: number) {
  undone = captures.value.find((capture) => capture.step === stepToRedo)?.colours ?? null
  seen.value = null
  captures.value = captures.value.filter((capture) => capture.step !== stepToRedo)
  warning.value = ''
}

function onKey(event: KeyboardEvent) {
  // Space on a focused button or list already does something of its own.
  if (event.key !== ' ' || event.repeat || event.target instanceof HTMLButtonElement || event.target instanceof HTMLSelectElement) return
  event.preventDefault()
  capture()
}

onMounted(() => {
  window.addEventListener('keydown', onKey)
  start()
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey)
  stop()
})
</script>

<template>
  <main class="layout scan">
    <section class="stage">
      <div class="view" :style="{ '--ratio': frame.width / frame.height }">
        <video ref="video" muted playsinline />
        <!-- Rings on the stickers: solid when the cube is found, dashed to line it up by hand. -->
        <svg v-if="reading && (reading.detected || showGuide)" :viewBox="`0 0 ${frame.width} ${frame.height}`" :class="{ found: reading.detected, got: seen }" aria-hidden="true">
          <g v-for="([x, y], i) in reading.centres" :key="i">
            <circle class="halo" :cx="x" :cy="y" :r="reading.pitch * 0.24" />
            <circle class="ring" :cx="x" :cy="y" :r="reading.pitch * 0.24" />
          </g>
        </svg>
        <p v-else-if="!reading && !problem" class="waiting">Starting the camera...</p>
        <div v-if="flash" :key="flash" class="flash" aria-hidden="true" />
      </div>
      <p class="privacy">The video stays on your device.</p>
    </section>

    <section class="panel">
      <div class="lead">
        <div class="guide-cube">
          <Cube3D :n="n" :layout="layout" :state="'?'.repeat(6 * n * n)" :names="{}" :colours="guideColours" :guide="guide" />
        </div>
        <div aria-live="polite" class="step">
          <p class="count">{{ current < 0 ? 'All 6 sides' : again ? 'Scanning again' : `Side ${captures.length + 1} of 6` }}</p>
          <Transition name="swap" mode="out-in">
            <div :key="current">
              <h2>{{ step.title }}</h2>
              <p>{{ help }}</p>
            </div>
          </Transition>
        </div>
      </div>
      <p v-if="reading" class="hint" role="status" data-test="hint">{{ hint }}</p>

      <ol class="tiles" aria-label="Sides">
        <li v-for="tile in tiles" :key="tile.step">
          <button
            type="button"
            class="tile"
            :class="{ next: tile.step === current, got: tile.colours }"
            :style="{ '--n': n }"
            :disabled="!tile.colours"
            :data-step="tile.step"
            :aria-label="tile.colours ? `${tile.title}: captured. Press to scan it again.` : `${tile.title}: not scanned yet`"
            @click="redo(tile.step)"
          >
            <span v-for="i in n * n" :key="i" :style="tile.colours ? { background: rgb(tile.colours[i - 1]) } : undefined" />
          </button>
          <span class="label">{{ tile.title.replace(' side', '') }}</span>
        </li>
      </ol>

      <p v-if="problem || warning" class="problem" role="alert">{{ problem || warning }}</p>
      <div class="dock">
        <button v-if="problem" type="button" class="primary" data-test="retry" @click="start(cameraId || undefined)">Try again</button>
        <button type="button" class="primary" data-test="capture" :disabled="!canCapture" @click="capture">Capture now (Space)</button>
        <div class="secondary">
          <button type="button" data-test="undo" :disabled="!captures.length" @click="undo">Undo last side</button>
          <button type="button" data-test="by-hand" @click="emit('cancel')">Enter by hand</button>
        </div>
      </div>
      <p v-if="captures.length" class="tip">Tap a side above to scan it again.</p>
      <label v-if="cameras.length > 1" class="camera">
        Camera
        <select v-model="cameraId" @change="choose(cameraId)">
          <option v-for="camera in cameras" :key="camera.id" :value="camera.id">{{ camera.label }}</option>
        </select>
      </label>
    </section>
  </main>
</template>

<style scoped>
.stage {
  align-content: center;
  gap: 10px;
}

.view {
  position: relative;
  width: min(100%, calc(var(--stage-height) * var(--ratio)));
  aspect-ratio: var(--ratio);
  overflow: hidden;
  border-radius: 18px;
  background: var(--plastic);
}

video,
svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}

circle {
  fill: none;
  transition: stroke 160ms ease-out;
}

.halo {
  stroke: var(--plastic);
  stroke-width: 7;
}

.ring {
  stroke: #fff;
  stroke-width: 3;
  stroke-dasharray: 7 6;
}

.found .ring {
  stroke-width: 4;
  stroke-dasharray: none;
}

.got .ring {
  stroke: #4ade80;
}

/* A quick white flash, like a camera shutter, when a side is kept. */
.flash {
  position: absolute;
  inset: 0;
  background: #fff;
  opacity: 0;
  pointer-events: none;
  animation: flash 420ms ease-out;
}

@keyframes flash {
  from {
    opacity: 0.55;
  }
}

.waiting {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  margin: 0;
  color: var(--surface);
}

.privacy,
.count,
.hint,
.tip {
  margin: 0;
  color: var(--muted);
}

.lead {
  display: grid;
  grid-template-columns: clamp(110px, 36%, 168px) 1fr;
  align-items: center;
  gap: 16px;
}

.guide-cube {
  aspect-ratio: 1;
  border-radius: 14px;
  background: var(--mist);
}

.step {
  display: grid;
  gap: 6px;
}

.step h2 {
  margin-bottom: 6px;
}

.tiles {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.tiles li {
  display: grid;
  gap: 4px;
  justify-items: center;
}

.tile {
  display: grid;
  grid-template-columns: repeat(var(--n), 1fr);
  gap: 2px;
  width: 100%;
  aspect-ratio: 1;
  padding: 3px;
  border: 0;
  border-radius: 8px;
  background: var(--plastic);
  transition: transform 160ms ease-out;
}

.tile span {
  border-radius: 2px;
  background: var(--muted);
}

.tile.next {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.tile.next span {
  background: var(--line);
}

.tile.got {
  animation: pop 320ms cubic-bezier(0.2, 0.9, 0.3, 1.3);
}

.tile.got:hover {
  transform: scale(0.94);
}

.tile:disabled {
  opacity: 1;
  cursor: default;
}

@keyframes pop {
  from {
    transform: scale(0.6);
  }
}

.label {
  font-size: 0.75rem;
  color: var(--muted);
}

.dock {
  display: grid;
  gap: 10px;
}

.camera {
  display: flex;
  align-items: center;
  gap: 12px;
  color: var(--muted);
}

select {
  flex: 1;
  min-width: 0;
  padding: 10px 12px;
  border: 1px solid var(--line);
  border-radius: 10px;
  background: var(--surface);
  color: var(--ink);
  font: inherit;
}
</style>
