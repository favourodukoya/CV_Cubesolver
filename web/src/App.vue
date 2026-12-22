<script setup lang="ts">
// Three screens: scan the cube (if you like), enter or check the colours, then follow the moves.
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue'
import ColorPalette from './components/ColorPalette.vue'
import CubeNet from './components/CubeNet.vue'
import MovePlayer from './components/MovePlayer.vue'
import { DEFAULT_NAMES, type FaceLetter } from './lib/colors'
import { blankState, countColors, isFixedCentre, randomScramble, setSticker, solvedState } from './lib/cube'
import { forgetProgress, loadProgress, saveProgress } from './lib/saved'
import { STEPS, inCubeOrder, nextStep, stepOf, type Capture } from './lib/scanning'
import { SolverClient, type Solution } from './solver/client'

// three.js is most of the download, and only the solve screen needs it.
const loadCube3D = () => import('./components/Cube3D.vue')
const Cube3D = defineAsyncComponent(loadCube3D)
const ScanView = defineAsyncComponent(() => import('./components/ScanView.vue'))

type Client = Pick<
  SolverClient,
  'ready' | 'check' | 'solve' | 'layout' | 'apply' | 'prepare' | 'readFace' | 'readCube'
>
const props = defineProps<{ client?: Client }>()
const client: Client = props.client ?? new SolverClient()

const SIZES = [3, 4] as const
const PAUSE_BETWEEN_MOVES_MS = 450 // while playing, at normal speed
const n = ref<number>(3)
// A scanned cube is held however the person likes, so its sides can have any colours.
const names = ref<Record<string, string>>(DEFAULT_NAMES)
const doubtful = ref<number[]>([])
const note = ref('')
const screen = ref<'scan' | 'enter' | 'solve'>('enter')
const state = ref(blankState(3))
/** The sides scanned so far, kept so one side can be scanned again without redoing the rest. */
const captures = ref<Capture[]>([])
/** A side the solver thinks was misread, to offer scanning it again. */
const suspect = ref<number | null>(null)
const reading = ref(false)
const speed = ref(1)
const brush = ref<FaceLetter>('U')
const preparedSizes = ref<number[]>([])
const startupError = ref('')
const busy = ref(false)
const problem = ref('')
const layouts = shallowRef<Record<number, Int32Array>>({})
const solution = shallowRef<Solution>({ moves: [], states: [] })
const done = ref(0)
const playing = ref(false)
const cube = ref<{ animate: (move: string, next: string, speed?: number) => Promise<void>; finish: () => void }>()

// Pick up where a refresh left off.
const saved = loadProgress()
if (saved) {
  ;({ n: n.value, screen: screen.value, state: state.value, names: names.value, doubtful: doubtful.value } = saved)
  ;({ note: note.value, captures: captures.value, done: done.value, speed: speed.value } = saved)
  solution.value = saved.solution
  if (screen.value === 'solve' && !saved.solution.states.length) screen.value = 'enter'
}
watch(
  [n, screen, state, names, doubtful, note, captures, solution, done, speed],
  () =>
    saveProgress({
      n: n.value,
      screen: screen.value,
      state: state.value,
      names: names.value,
      doubtful: doubtful.value,
      note: note.value,
      captures: captures.value,
      solution: solution.value,
      done: done.value,
      speed: speed.value,
    }),
  { deep: true },
)

const ready = computed(() => preparedSizes.value.includes(n.value))
const layout = computed(() => layouts.value[n.value] ?? null)
const counts = computed(() => countColors(state.value))
const complete = computed(() => Object.values(counts.value).every((count) => count === n.value * n.value))
const shown = computed(() => solution.value.states[done.value] ?? state.value)
// On a 4x4 the sides only get their colours at the very end, so moves are described by position alone.
const moveNames = computed(() => (n.value === 3 ? names.value : {}))
const started = computed(() => screen.value !== 'enter' || captures.value.length > 0 || state.value !== blankState(n.value))

/** Get a size's solver tables and 3D layout ready. The 3x3's start as soon as the page loads. */
async function prepareSize(size: number) {
  await client.ready
  if (size !== 3) await client.prepare(size)
  layouts.value = { ...layouts.value, [size]: await client.layout(size) }
  preparedSizes.value = [...preparedSizes.value, size]
}

prepareSize(3)
  .then(() => (n.value === 3 ? undefined : prepareSize(n.value)))
  .then(() => loadCube3D())
  .catch(() => {
    startupError.value =
      "The solver couldn't start in this browser. Try an up-to-date Chrome, Edge, Firefox or Safari."
  })

function chooseSize(size: number) {
  if (size === n.value) return
  n.value = size
  captures.value = []
  load(blankState(size))
  if (size !== 3 && !preparedSizes.value.includes(size)) {
    prepareSize(size).catch((error) => (problem.value = error instanceof Error ? error.message : String(error)))
  }
}

/** Show a different cube, forgetting everything about the last one. */
function load(cube: string) {
  state.value = cube
  names.value = DEFAULT_NAMES
  doubtful.value = []
  note.value = ''
  problem.value = ''
  suspect.value = null
}

/** Open the camera. A finished scan starts over, a half-finished one carries on. */
function openScan() {
  if (nextStep(captures.value) < 0) captures.value = []
  screen.value = 'scan'
}

/** Scan just one side again, keeping the other five. */
function rescan(step: number) {
  captures.value = captures.value.filter((capture) => capture.step !== step)
  screen.value = 'scan'
}

function startOver() {
  forgetProgress()
  playing.value = false
  captures.value = []
  solution.value = { moves: [], states: [] }
  done.value = 0
  screen.value = 'enter'
  load(blankState(n.value))
}

/** All six sides are in: name the colours and put the sides in place. */
async function onScanned() {
  screen.value = 'enter'
  load(blankState(n.value))
  reading.value = true
  try {
    const scanned = await client.readCube(inCubeOrder(captures.value))
    load(scanned.state)
    names.value = scanned.names
    doubtful.value = scanned.doubtful
    note.value = scanned.fixed ?? ''
    if (scanned.problem) {
      problem.value = `These colours don't make a real cube yet: ${scanned.problem}`
      suspect.value = scanned.suspect === null ? null : stepOf(scanned.suspect)
    }
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error)
    problem.value = `Something doesn't add up: ${reason} Compare the colours with your cube.`
  } finally {
    reading.value = false
  }
}

function paint(index: number) {
  if (isFixedCentre(n.value, index)) return
  doubtful.value = doubtful.value.filter((i) => i !== index)
  state.value = setSticker(state.value, index, brush.value)
  problem.value = ''
}

async function randomCube() {
  load(await client.apply(n.value, solvedState(n.value), randomScramble(n.value)))
}

function clear() {
  load(blankState(n.value))
}

async function solve() {
  busy.value = true
  problem.value = ''
  try {
    const reason = await client.check(n.value, state.value)
    if (reason) {
      problem.value = `This cube can't exist: ${reason} Check the colours against your cube.`
      return
    }
    solution.value = await client.solve(n.value, state.value)
    done.value = 0
    screen.value = 'solve'
  } catch (error) {
    problem.value = error instanceof Error ? error.message : String(error)
  } finally {
    busy.value = false
  }
}

function inverse(move: string): string {
  return move.endsWith("'") ? move.slice(0, -1) : move.endsWith('2') ? move : `${move}'`
}

async function next() {
  const { moves, states } = solution.value
  if (done.value >= moves.length) return
  // Count the press now, so a quick second press moves on instead of repeating this move.
  const step = done.value
  done.value = step + 1
  await cube.value?.animate(moves[step], states[step + 1], speed.value)
}

async function back() {
  playing.value = false
  const { moves, states } = solution.value
  if (done.value === 0) return
  const step = done.value - 1
  done.value = step
  await cube.value?.animate(inverse(moves[step]), states[step], speed.value)
}

function jump(index: number) {
  playing.value = false
  cube.value?.finish()
  done.value = index
}

async function togglePlay() {
  playing.value = !playing.value
  while (playing.value && done.value < solution.value.moves.length) {
    await next()
    await new Promise((resume) => setTimeout(resume, PAUSE_BETWEEN_MOVES_MS / speed.value))
  }
  playing.value = false
}

function editColours() {
  playing.value = false
  state.value = solution.value.states[0] ?? state.value
  screen.value = 'enter'
}

function onKey(event: KeyboardEvent) {
  if (screen.value !== 'solve') return
  // Space on a focused button already presses that button.
  const onButton = event.target instanceof HTMLButtonElement
  if (event.key === 'ArrowRight' || (event.key === ' ' && !onButton)) next()
  else if (event.key === 'ArrowLeft') back()
  else return
  event.preventDefault()
}

onMounted(() => {
  window.addEventListener('keydown', onKey)
  // A refresh right after the last side was captured: carry on as if the scan had just finished.
  if (screen.value !== 'solve' && nextStep(captures.value) < 0 && state.value === blankState(n.value)) onScanned()
})
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <header class="top">
    <h1 class="wordmark">Cube Solver</h1>
    <p class="tagline">Solve a 3x3 in about 20 moves, or a 4x4 in about 130. Everything runs in your browser.</p>
    <button v-if="started" type="button" class="start-over" data-test="start-over" @click="startOver">Start over</button>
  </header>

  <Transition name="screen" mode="out-in">
    <ScanView
      v-if="screen === 'scan'"
      v-model:captures="captures"
      :n="n"
      :layout="layout"
      :client="client"
      @done="onScanned"
      @cancel="screen = 'enter'"
    />

    <main v-else-if="screen === 'enter'" class="layout">
      <section class="stage">
        <CubeNet :n="n" :state="state" :names="names" :doubtful="doubtful" editable @pick="paint" />
      </section>
      <section class="panel">
        <div class="sizes" role="group" aria-label="Cube size">
          <button
            v-for="size in SIZES"
            :key="size"
            type="button"
            :data-size="size"
            :aria-pressed="size === n"
            @click="chooseSize(size)"
          >
            {{ size }}x{{ size }}
          </button>
        </div>
        <h2>Enter your cube's colours</h2>
        <button type="button" class="primary" data-test="scan" :disabled="!ready" @click="openScan">
          {{ captures.length && captures.length < 6 ? 'Carry on scanning' : 'Scan with your camera' }}
        </button>
        <p v-if="n === 3">
          Hold the cube with {{ names.U }} on top and {{ names.F }} facing you. Pick a colour, then click every sticker that has it.
          The picture is your cube unfolded flat.
        </p>
        <p v-else>
          Hold the cube any way you like and keep holding it that way. Pick a colour, then click every sticker that has
          it. The picture is your cube unfolded flat. When it's solved, white will be on top and green in front.
        </p>
        <ColorPalette :names="names" :counts="counts" :per-color="n * n" :selected="brush" @select="brush = $event" />
        <p v-if="reading" class="note" role="status">Putting your cube together...</p>
        <p v-if="doubtful.length" class="note">Outlined stickers were hard to read, so check those first.</p>
        <p v-if="note" class="note" role="status">{{ note }}</p>
        <p v-if="startupError" class="problem" role="alert">{{ startupError }}</p>
        <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
        <div class="dock">
          <button v-if="suspect !== null" type="button" class="primary" data-test="rescan" @click="rescan(suspect)">
            Scan the {{ STEPS[suspect].title.toLowerCase().replace(' side', '') }} side again
          </button>
          <button
            type="button"
            :class="{ primary: suspect === null }"
            data-test="solve"
            :disabled="!ready || !complete || busy || reading"
            @click="solve"
          >
            {{
              startupError ? 'Solver unavailable'
              : !ready ? (n === 3 ? 'Preparing solver...' : `Preparing ${n}x${n} solver...`)
              : busy ? 'Solving...'
              : 'Solve'
            }}
          </button>
          <div class="secondary">
            <button type="button" data-test="random" :disabled="!ready" @click="randomCube">Try a random cube</button>
            <button type="button" @click="clear">Clear</button>
          </div>
        </div>
      </section>
    </main>

    <main v-else class="layout">
      <section class="stage stage-3d">
        <Cube3D ref="cube" :n="n" :layout="layout" :state="shown" :names="names">
          <CubeNet :n="n" :state="shown" :names="names" />
        </Cube3D>
      </section>
      <section class="panel">
        <MovePlayer
          :moves="solution.moves"
          :done="done"
          :names="moveNames"
          :stages="solution.stages"
          :playing="playing"
          :speed="speed"
          @next="next"
          @back="back"
          @play="togglePlay"
          @jump="jump"
          @speed="speed = $event"
        />
        <p class="hold">
          {{ n === 3 ? `Keep ${names.U} on top and ${names.F} facing you the whole time.` : 'Keep holding the cube the same way the whole time.' }}
          Arrow keys work too.
        </p>
        <button type="button" @click="editColours">Edit colours</button>
      </section>
    </main>
  </Transition>
</template>

<style scoped>
.top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 18px;
  max-width: 1480px;
  margin: 0 auto;
  padding: 20px clamp(16px, 4vw, 40px) 0;
}

.wordmark {
  margin: 0;
  font-size: 1.5rem;
  font-weight: 700;
  letter-spacing: -0.01em;
}

.tagline {
  margin: 0;
  color: var(--muted);
}

.start-over {
  margin-left: auto;
  padding: 8px 14px;
}

.stage-3d {
  place-items: stretch;
  height: var(--stage-height);
  min-height: 300px;
}

.note {
  font-weight: 600;
}

.sizes {
  display: grid;
  grid-template-columns: 1fr 1fr;
  padding: 4px;
  border-radius: 12px;
  background: var(--mist);
}

.sizes button {
  border-color: transparent;
  background: transparent;
  font-weight: 600;
}

.sizes button[aria-pressed='true'] {
  background: var(--surface);
  border-color: var(--line);
}

.hold {
  color: var(--muted);
}

/* On narrower screens the name and Start over share the first line, with the tagline below. */
@media (max-width: 1100px) {
  .tagline {
    order: 3;
    flex-basis: 100%;
  }
}

@media (max-width: 820px) {
  .top {
    padding-top: 14px;
  }

  .stage-3d {
    height: 44svh;
    min-height: 260px;
  }
}

@media (max-width: 560px) {
  .tagline {
    display: none;
  }
}
</style>
