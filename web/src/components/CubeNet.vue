<script setup lang="ts">
// The cube unfolded flat: top above, then left, front, right, back, and bottom below.
import { computed } from 'vue'
import { FACES, SIDE_WORDS, stickerHex, type ColorNames, type FaceLetter } from '../lib/colors'
import { isFixedCentre } from '../lib/cube'

const props = defineProps<{
  n: number
  state: string
  names: ColorNames
  editable?: boolean
  /** Stickers to outline because the scanner wasn't sure of them. */
  doubtful?: number[]
  /** Exact colours to show instead, where given (the scan screen shows what the camera saw). */
  colours?: (string | undefined)[]
}>()
const emit = defineEmits<{ pick: [index: number] }>()

// Grid column and row of each face in the unfolded picture.
const PLACE: Record<FaceLetter, [number, number]> = { U: [2, 1], L: [1, 2], F: [2, 2], R: [3, 2], B: [4, 2], D: [2, 3] }

const faces = computed(() =>
  FACES.map((face, f) => ({
    face,
    title: SIDE_WORDS[face][0].toUpperCase() + SIDE_WORDS[face].slice(1),
    stickers: Array.from({ length: props.n * props.n }, (_, i) => f * props.n * props.n + i),
  })),
)

function label(title: string, index: number): string {
  const letter = props.state[index] as FaceLetter
  const colour = props.names[letter] ?? 'not set'
  if (isFixedCentre(props.n, index)) return `${title} centre: ${colour}`
  const within = index % (props.n * props.n)
  return `${title}, row ${Math.floor(within / props.n) + 1}, column ${(within % props.n) + 1}: ${colour}${props.doubtful?.includes(index) ? ', please check' : ''}`
}
</script>

<template>
  <div class="net" :style="{ '--n': n }">
    <figure
      v-for="{ face, title, stickers } in faces"
      :key="face"
      class="face"
      :style="{ gridColumn: PLACE[face][0], gridRow: PLACE[face][1] }"
    >
      <div class="grid">
        <button
          v-for="index in stickers"
          :key="index"
          type="button"
          class="sticker"
          :class="{ doubtful: doubtful?.includes(index) }"
          :data-index="index"
          :aria-label="label(title, index)"
          :disabled="!editable || isFixedCentre(n, index)"
          :style="{ background: colours?.[index] ?? stickerHex(state[index], names) }"
          @click="emit('pick', index)"
        />
      </div>
      <figcaption>{{ title }}</figcaption>
    </figure>
  </div>
</template>

<style scoped>
.net {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: clamp(6px, 1.2vw, 12px);
  /* As big as the space allows: the net is 4 sides wide and 3 tall. */
  width: min(100%, 780px, calc(var(--stage-height, 600px) * 4 / 3));
}

.face {
  margin: 0;
}

.grid {
  display: grid;
  grid-template-columns: repeat(var(--n), 1fr);
  gap: 3px;
  padding: 4px;
  border-radius: 10px;
  background: var(--plastic);
}

.sticker {
  aspect-ratio: 1;
  border: 0;
  border-radius: 5px;
  padding: 0;
  cursor: pointer;
  transition:
    transform 80ms ease-out,
    background 200ms ease-out;
}

.sticker:not(:disabled):hover {
  transform: scale(0.92);
}

/* Fixed centres, and the read-only view, show their true colour. */
.sticker:disabled {
  cursor: default;
  opacity: 1;
}

.sticker.doubtful {
  box-shadow:
    0 0 0 3px var(--plastic),
    0 0 0 6px #fff;
  z-index: 1;
}

.sticker:focus-visible {
  outline: 3px solid var(--ink);
  outline-offset: 1px;
}

figcaption {
  margin-top: 4px;
  font-size: 0.75rem;
  color: var(--muted);
  text-align: center;
}
</style>
