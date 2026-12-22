<script setup lang="ts">
// Three screens: scan the cube (if you like), enter or check the colours, then follow the moves.
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import ColorPalette from './components/ColorPalette.vue'
import CubeNet from './components/CubeNet.vue'
import MovePlayer from './components/MovePlayer.vue'
import { DEFAULT_NAMES, type FaceLetter } from './lib/colors'
import { blankState, countColors, isFixedCentre, randomScramble, setSticker, solvedState } from './lib/cube'
import { SolverClient, type Solution } from './solver/client'

// three.js is most of the download, and only the solve screen needs it.
const loadCube3D = () => import('./components/Cube3D.vue')
const Cube3D = defineAsyncComponent(loadCube3D)
const ScanView = defineAsyncComponent(() => import('./components/ScanView.vue'))

type Client = Pick<
  SolverClient,
  'ready' | 'check' | 'solve' | 'layout' | 'apply' | 'prepare' | 'readFace' | 'classify' | 'repair'
>
const props = defineProps<{ client?: Client }>()
const client: Client = props.client ?? new SolverClient()

const SIZES = [3, 4] as const
const n = ref<number>(3)
// A scanned cube is held however the person likes, so its sides can have any colours.
const names = ref(DEFAULT_NAMES)
const doubtful = ref<number[]>([])
const note = ref('')
const screen = ref<'scan' | 'enter' | 'solve'>('enter')
const state = ref(blankState(3))
const brush = ref<FaceLetter>('U')
const preparedSizes = ref<number[]>([])
const startupError = ref('')
const busy = ref(false)
const problem = ref('')
const layouts = shallowRef<Record<number, Int32Array>>({})
const solution = shallowRef<Solution>({ moves: [], states: [] })
const done = ref(0)
const playing = ref(false)
const cube = ref<{ animate: (move: string, next: string) => Promise<void>; finish: () => void }>()

const ready = computed(() => preparedSizes.value.includes(n.value))
const layout = computed(() => layouts.value[n.value] ?? null)
const counts = computed(() => countColors(state.value))
const complete = computed(() => Object.values(counts.value).every((count) => count === n.value * n.value))
const shown = computed(() => solution.value.states[done.value] ?? state.value)
// On a 4x4 the sides only get their colours at the very end, so moves are described by position alone.
const moveNames = computed(() => (n.value === 3 ? names.value : {}))

/** Get a size's solver tables and 3D layout ready. The 3x3's start as soon as the page loads. */
async function prepareSize(size: number) {
  await client.ready
  if (size !== 3) await client.prepare(size)
  layouts.value = { ...layouts.value, [size]: await client.layout(size) }
  preparedSizes.value = [...preparedSizes.value, size]
}

prepareSize(3)
  .then(() => loadCube3D())
  .catch(() => {
    startupError.value =
      "The solver couldn't start in this browser. Try an up-to-date Chrome, Edge, Firefox or Safari."
  })

function chooseSize(size: number) {
  if (size === n.value) return
  n.value = size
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
}

async function onScanned(colours: [number, number, number][]) {
  try {
    const scanned = await client.classify(colours)
    load(scanned.state)
    names.value = scanned.names
    doubtful.value = scanned.doubtful
    screen.value = 'enter'
    const result = await client.repair(n.value, scanned.state)
    if (!result.fixed) return
    state.value = result.state
    note.value = result.fixed
    if (result.swappedSides && n.value === 3) {
      // Right (stickers 9-17) and left (36-44) traded places, and so did their colours.
      const { R, L } = scanned.names
      names.value = { ...scanned.names, R: L, L: R }
      const moved: Record<number, number> = { 1: 27, 4: -27 }
      doubtful.value = scanned.doubtful.map((i) => i + (moved[Math.floor(i / 9)] ?? 0))
    } else {
      doubtful.value = [] // the stickers moved, and they now make a possible cube
    }
  } catch (error) {
    screen.value = 'enter'
    const reason = error instanceof Error ? error.message : String(error)
    problem.value = `Something doesn't add up: ${reason} Compare the colours with your cube.`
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
  await cube.value?.animate(moves[step], states[step + 1])
}

async function back() {
  playing.value = false
  const { moves, states } = solution.value
  if (done.value === 0) return
  const step = done.value - 1
  done.value = step
  await cube.value?.animate(inverse(moves[step]), states[step])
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
    await new Promise((resume) => setTimeout(resume, 450))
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

onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <header class="top">
    <h1 class="wordmark">Cube Solver</h1>
    <p class="tagline">Solve a 3x3 in about 20 moves, or a 4x4 in about 130. Everything runs in your browser.</p>
  </header>

  <ScanView v-if="screen === 'scan'" :n="n" :client="client" @done="onScanned" @cancel="screen = 'enter'" />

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
      <button type="button" class="primary" data-test="scan" :disabled="!ready" @click="screen = 'scan'">
        Scan with your camera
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
      <p v-if="doubtful.length" class="note">Outlined stickers were hard to read, so check those first.</p>
      <p v-if="note" class="note" role="status">{{ note }}</p>
      <p v-if="startupError" class="problem" role="alert">{{ startupError }}</p>
      <p v-if="problem" class="problem" role="alert">{{ problem }}</p>
      <button
        type="button"
        class="primary"
        data-test="solve"
        :disabled="!ready || !complete || busy"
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
        @next="next"
        @back="back"
        @play="togglePlay"
        @jump="jump"
      />
      <p class="hold">
        {{ n === 3 ? `Keep ${names.U} on top and ${names.F} facing you the whole time.` : 'Keep holding the cube the same way the whole time.' }}
        Arrow keys work too.
      </p>
      <button type="button" @click="editColours">Edit colours</button>
    </section>
  </main>
</template>

<style scoped>
.top {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 4px 18px;
  padding: 22px clamp(16px, 4vw, 40px) 0;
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

.stage-3d {
  place-items: stretch;
  min-height: 420px;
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

@media (max-width: 820px) {
  .stage-3d {
    min-height: 340px;
  }
}
</style>
