<script setup lang="ts">
// Scan a 3x3 with the webcam, one side at a time.
import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import CubeNet from './CubeNet.vue'
import { cameraProblem, grabFrame, listCameras, openCamera, stopCamera, type Camera } from '../lib/camera'
import { FACES, SIDE_WORDS, type FaceLetter } from '../lib/colors'
import type { FaceReading, SolverClient } from '../solver/client'

type Rgb = [number, number, number]

const props = defineProps<{ client: Pick<SolverClient, 'readFace'> }>()
const emit = defineEmits<{ done: [colours: Rgb[]]; cancel: [] }>()

// Each step is one simple turn from the last.
const STEPS: { side: FaceLetter; title: string; help: string }[] = [
  { side: 'F', title: 'Front', help: 'Pick any side to be the front and show it to the camera. Remember which colour is on top.' },
  { side: 'R', title: 'Right side', help: 'Keep the top on top. Turn the whole cube a quarter turn clockwise, as seen from above.' },
  { side: 'B', title: 'Back', help: 'Same again: a quarter turn clockwise, top still on top.' },
  { side: 'L', title: 'Left side', help: 'One more quarter turn clockwise.' },
  {
    side: 'U',
    title: 'Top',
    help: 'One last quarter turn brings the front back. Now tip the cube so the top faces the camera and the front faces the floor.',
  },
  { side: 'D', title: 'Bottom', help: 'Tip it the other way: the bottom faces the camera and the front faces the ceiling.' },
]
const MS_BETWEEN_READINGS = 120
/** Two centres closer than this are probably the same side twice. */
const SAME_COLOUR = 15

const video = ref<HTMLVideoElement>()
const cameras = ref<Camera[]>([])
const cameraId = ref('')
const problem = ref('')
const warning = ref('')
const reading = shallowRef<FaceReading | null>(null)
const frame = ref({ width: 640, height: 480 })
const captured = ref<Rgb[][]>([]) // in STEPS order

const step = computed(() => STEPS[Math.min(captured.value.length, 5)])
const netColours = computed(() => {
  const bySide = new Map(captured.value.map((colours, i) => [STEPS[i].side, colours]))
  return FACES.flatMap((side) => bySide.get(side)?.map((rgb) => `rgb(${rgb.join()})`) ?? Array(9).fill(undefined))
})

let stream: MediaStream | undefined
/** Goes up whenever the camera changes or the screen closes, so older work knows to stop. */
let session = 0

async function start(id?: string) {
  stop()
  const current = session
  problem.value = ''
  try {
    const opened = await openCamera(id)
    if (current !== session) return stopCamera(opened) // closed or switched while it was starting
    stream = opened
    opened.getTracks().forEach((track) =>
      track.addEventListener('ended', () => current === session && fail('The camera stopped. Plug it back in and try again.')),
    )
    video.value!.srcObject = opened
    await video.value!.play()
    cameras.value = await listCameras()
    cameraId.value = id ?? opened.getVideoTracks?.()[0]?.getSettings().deviceId ?? cameras.value[0]?.id ?? ''
    await readPictures(current)
  } catch (error) {
    if (current === session) fail(cameraProblem(error))
  }
}

async function readPictures(current: number) {
  while (current === session) {
    const picture = grabFrame(video.value!)
    if (picture) {
      const { width, height } = picture
      const result = await props.client.readFace(3, picture)
      if (current !== session) return
      frame.value = { width, height }
      reading.value = result
    }
    await new Promise((resume) => setTimeout(resume, MS_BETWEEN_READINGS))
  }
}

function stop() {
  session++
  reading.value = null
  if (stream) stopCamera(stream)
  stream = undefined
}

function fail(message: string) {
  stop()
  problem.value = message
}

function capture() {
  if (!reading.value || captured.value.length === 6) return
  const colours = reading.value.colours
  const twin = captured.value.findIndex((other) => Math.hypot(...other[4].map((c, i) => c - colours[4][i])) < SAME_COLOUR)
  captured.value = [...captured.value, colours]
  warning.value =
    twin < 0 ? ''
    : `That centre looks the same as the ${SIDE_WORDS[STEPS[twin].side]} one. If you forgot to turn the cube, undo.`
  if (captured.value.length === 6) {
    emit('done', FACES.flatMap((side) => captured.value[STEPS.findIndex((s) => s.side === side)]))
  }
}

function undo() {
  captured.value = captured.value.slice(0, -1)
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
  <main class="layout">
    <section class="stage">
      <div class="view" :style="{ aspectRatio: `${frame.width} / ${frame.height}` }">
        <video ref="video" muted playsinline />
        <!-- Rings on the nine spots being read: solid when the cube is found, dashed for the guide. -->
        <svg v-if="reading" :viewBox="`0 0 ${frame.width} ${frame.height}`" :class="{ found: reading.detected }" aria-hidden="true">
          <g v-for="([x, y], i) in reading.centres" :key="i">
            <circle class="halo" :cx="x" :cy="y" :r="reading.pitch * 0.24" />
            <circle class="ring" :cx="x" :cy="y" :r="reading.pitch * 0.24" />
          </g>
        </svg>
        <p v-else-if="!problem" class="waiting">Starting the camera...</p>
      </div>
      <p class="privacy">The video stays on your device.</p>
    </section>

    <section class="panel">
      <div aria-live="polite" class="step">
        <p class="count">Side {{ Math.min(captured.length + 1, 6) }} of 6</p>
        <h2>{{ step.title }}</h2>
        <p>{{ step.help }}</p>
        <p v-if="reading" class="hint">
          {{ reading.detected ? 'Found your cube. Capture this side when it looks right.' : 'Line the stickers up with the dashed rings, or move closer.' }}
        </p>
      </div>
      <CubeNet class="progress" :n="3" :state="'?'.repeat(54)" :names="{}" :colours="netColours" aria-hidden="true" />
      <p v-if="problem || warning" class="problem" role="alert">{{ problem || warning }}</p>
      <button v-if="problem" type="button" class="primary" data-test="retry" @click="start(cameraId || undefined)">Try again</button>
      <button type="button" class="primary" data-test="capture" :disabled="!reading" @click="capture">Capture (Space)</button>
      <div class="secondary">
        <button type="button" data-test="undo" :disabled="!captured.length" @click="undo">Undo last side</button>
        <button type="button" data-test="by-hand" @click="emit('cancel')">Enter by hand</button>
      </div>
      <label v-if="cameras.length > 1" class="camera">
        Camera
        <select v-model="cameraId" @change="start(cameraId)">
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
  width: 100%;
  max-width: 860px;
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
.hint {
  margin: 0;
  color: var(--muted);
}

.step {
  display: grid;
  gap: 8px;
}

/* On a phone, the Capture button matters more than the picture of what's done. */
@media (max-width: 820px) {
  .progress {
    display: none;
  }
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
