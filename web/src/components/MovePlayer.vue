<script setup lang="ts">
// The current move, in words, with buttons to go forwards and back.
import { computed, nextTick, ref, watch } from 'vue'
import { stickerHex, textOn, type ColorNames } from '../lib/colors'
import { describeMove, parseMove } from '../lib/moves'

const props = defineProps<{
  moves: string[]
  done: number
  names: ColorNames
  playing: boolean
  /** How fast Play goes: 1 is normal, 2 twice as fast. */
  speed: number
  stages?: [string, number][]
}>()
const emit = defineEmits<{ next: []; back: []; play: []; jump: [index: number]; speed: [speed: number] }>()

const SPEEDS = [0.5, 1, 2, 4]

// What each stage of a 4x4 solve is called on screen.
const STAGE_TITLES: Record<string, string> = {
  Centres: 'Solving the centres',
  Edges: 'Pairing the edges',
  Parity: 'Fixing parity',
  'Finish as a 3x3': 'Finishing like a 3x3',
}

const list = ref<HTMLOListElement>()
watch(
  () => props.done,
  async () => {
    await nextTick()
    list.value?.querySelector('[aria-current]')?.scrollIntoView?.({ block: 'nearest' })
  },
)

const finished = computed(() => props.done === props.moves.length)
const current = computed(() => props.moves[props.done])
// The tile takes the colour of the side being turned. On a 4x4 the sides have no colour yet, so it stays white.
const tile = computed(() => {
  const face = current.value ? parseMove(current.value).face : undefined
  return face && props.names[face] ? stickerHex(face, props.names) : '#F9FBFC'
})
const stage = computed(() => {
  const started = (props.stages ?? []).filter(([, first]) => first <= props.done)
  const name = started.at(-1)?.[0]
  return name ? (STAGE_TITLES[name] ?? name) : ''
})
</script>

<template>
  <section class="player" aria-live="polite">
    <template v-if="finished">
      <p class="step">{{ moves.length ? `${moves.length} of ${moves.length} moves done` : 'No moves needed' }}</p>
      <h2 class="title">Solved</h2>
      <p>Every side should now be one colour.</p>
    </template>
    <template v-else>
      <p v-if="stage" class="stage" data-test="stage">{{ stage }}</p>
      <p class="step">Move {{ done + 1 }} of {{ moves.length }}</p>
      <div class="move">
        <Transition name="tile" mode="out-in">
          <span :key="done" class="tile" :style="{ background: tile, color: textOn(tile) }" data-test="current-move">{{ current }}</span>
        </Transition>
        <p class="words">{{ describeMove(current, names) }}</p>
      </div>
    </template>
    <div class="progress" role="progressbar" aria-label="Moves done" :aria-valuenow="done" aria-valuemin="0" :aria-valuemax="moves.length">
      <span :style="{ transform: `scaleX(${moves.length ? done / moves.length : 1})` }" />
    </div>

    <ol ref="list" class="chips" aria-label="All moves">
      <li v-for="(move, i) in moves" :key="i">
        <button
          type="button"
          :class="{ past: i < done, now: i === done }"
          :aria-current="i === done ? 'step' : undefined"
          @click="emit('jump', i)"
        >
          {{ move }}
        </button>
      </li>
    </ol>

    <div class="dock">
    <div class="controls">
      <button type="button" data-test="back" :disabled="done === 0" @click="emit('back')">Back</button>
      <button type="button" data-test="play" :disabled="finished" @click="emit('play')">
        {{ playing ? 'Pause' : 'Play' }}
      </button>
      <button type="button" class="primary" data-test="next" :disabled="finished" @click="emit('next')">Next move</button>
    </div>
    <div class="speeds" role="group" aria-label="Play speed">
      <span>Speed</span>
      <button
        v-for="option in SPEEDS"
        :key="option"
        type="button"
        :data-speed="option"
        :aria-pressed="option === speed"
        @click="emit('speed', option)"
      >
        {{ option }}x
      </button>
    </div>
    </div>
  </section>
</template>

<style scoped>
.player {
  display: grid;
  gap: 14px;
}

.stage {
  margin: 0;
  font-size: 1.15rem;
  font-weight: 600;
}

.step {
  margin: 0;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}

.title {
  margin: 0;
  font-size: 2.4rem;
  font-weight: 700;
}

.move {
  display: grid;
  grid-template-columns: auto 1fr;
  align-items: center;
  gap: 18px;
}

.tile {
  display: grid;
  place-items: center;
  min-width: 112px;
  height: 112px;
  padding: 0 14px;
  border-radius: 22px;
  font-size: 3.6rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  box-shadow: inset 0 0 0 6px rgb(29 39 51 / 0.9);
}

.words {
  margin: 0;
  font-size: 1.05rem;
  line-height: 1.45;
}

/* A 4x4 solution is long, so the move list scrolls instead of pushing the buttons away. */
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  max-height: 168px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}

.chips button {
  transition:
    background 160ms ease-out,
    color 160ms ease-out;
  min-width: 44px;
  padding: 6px 8px;
  border: 1px solid var(--line);
  border-radius: 8px;
  background: var(--surface);
  color: var(--ink);
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}

.chips .past {
  color: var(--muted);
  background: transparent;
}

.chips .now {
  border-color: var(--ink);
  background: var(--ink);
  color: var(--surface);
}

.controls {
  display: grid;
  grid-template-columns: 1fr 1fr 1.6fr;
  gap: 8px;
}

.progress {
  height: 6px;
  overflow: hidden;
  border-radius: 3px;
  background: var(--line);
}

.progress span {
  display: block;
  height: 100%;
  background: var(--ink);
  transform-origin: left;
  transition: transform 260ms cubic-bezier(0.2, 0.8, 0.2, 1);
}

.speeds {
  display: flex;
  align-items: center;
  gap: 4px;
  color: var(--muted);
}

.speeds span {
  margin-right: auto;
}

.speeds button {
  min-width: 52px;
  padding: 6px 10px;
  border-color: transparent;
  background: transparent;
  font-variant-numeric: tabular-nums;
}

.speeds button[aria-pressed='true'] {
  border-color: var(--line);
  background: var(--surface);
  color: var(--ink);
  font-weight: 600;
}

/* The new move drops into place as the old one leaves. */
.tile-enter-active {
  transition:
    transform 220ms cubic-bezier(0.2, 0.9, 0.3, 1.25),
    opacity 160ms ease-out;
}

.tile-leave-active {
  transition:
    transform 110ms ease-in,
    opacity 110ms ease-in;
}

.tile-enter-from {
  transform: translateY(10px) scale(0.86);
  opacity: 0;
}

.tile-leave-to {
  transform: translateY(-6px) scale(0.94);
  opacity: 0;
}
</style>
