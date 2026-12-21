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
  stages?: [string, number][]
}>()
const emit = defineEmits<{ next: []; back: []; play: []; jump: [index: number] }>()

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
        <span class="tile" :style="{ background: tile, color: textOn(tile) }" data-test="current-move">{{ current }}</span>
        <p class="words">{{ describeMove(current, names) }}</p>
      </div>
    </template>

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

    <div class="controls">
      <button type="button" data-test="back" :disabled="done === 0" @click="emit('back')">Back</button>
      <button type="button" data-test="play" :disabled="finished" @click="emit('play')">
        {{ playing ? 'Pause' : 'Play' }}
      </button>
      <button type="button" class="primary" data-test="next" :disabled="finished" @click="emit('next')">Next move</button>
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
</style>
