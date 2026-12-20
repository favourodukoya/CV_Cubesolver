<script setup lang="ts">
// Pick the colour you are painting with. Each button shows how many stickers have it.
import { FACES, stickerHex, type ColorNames, type FaceLetter } from '../lib/colors'

defineProps<{ names: ColorNames; counts: Record<FaceLetter, number>; perColor: number; selected: FaceLetter }>()
const emit = defineEmits<{ select: [face: FaceLetter] }>()
</script>

<template>
  <div class="palette" role="group" aria-label="Paint colour">
    <button
      v-for="face in FACES"
      :key="face"
      type="button"
      class="colour"
      :data-color="face"
      :aria-pressed="face === selected"
      @click="emit('select', face)"
    >
      <span class="swatch" :style="{ background: stickerHex(face, names) }" />
      <span class="name">{{ names[face] }}</span>
      <span class="count" :class="{ full: counts[face] === perColor, over: counts[face] > perColor }">
        {{ counts[face] }}/{{ perColor }}
      </span>
    </button>
  </div>
</template>

<style scoped>
.palette {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 8px;
}

.colour {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border: 2px solid transparent;
  border-radius: 10px;
  background: var(--surface);
  color: var(--ink);
  font: inherit;
  text-transform: capitalize;
  cursor: pointer;
}

.colour[aria-pressed='true'] {
  border-color: var(--ink);
}

.colour:focus-visible {
  outline: 3px solid var(--focus);
  outline-offset: 2px;
}

.swatch {
  width: 22px;
  height: 22px;
  border-radius: 6px;
  box-shadow: inset 0 0 0 1px rgb(29 39 51 / 0.18);
}

.count {
  margin-left: auto;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
}

.count.full {
  color: var(--ink);
  font-weight: 600;
}

.count.over {
  color: var(--danger);
  font-weight: 600;
}
</style>
