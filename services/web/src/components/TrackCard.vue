<script setup>
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'

import { formatCount, formatDuration } from '@/lib/format'

const props = defineProps({
  track: {
    type: Object,
    required: true,
  },
  active: {
    type: Boolean,
    default: false,
  },
  favorite: {
    type: Boolean,
    default: false,
  },
})

defineEmits(['play', 'queue', 'favorite', 'open'])

const { t } = useI18n()

const meta = computed(() => [
  props.track.artist,
  props.track.page_title || null,
].filter(Boolean).join(' · '))
</script>

<template>
  <article
    class="surface-card group flex h-full flex-col rounded-[24px] p-4 transition duration-200 hover:-translate-y-0.5 hover:shadow-[0_24px_50px_rgba(15,23,42,0.12)]"
    :class="active ? 'border-brand' : ''"
  >
    <button
      type="button"
      class="relative overflow-hidden rounded-[20px]"
      @click="$emit('open')"
    >
      <img
        :src="track.cover_url"
        :alt="track.title"
        class="aspect-square w-full object-cover transition duration-300 group-hover:scale-[1.03]"
      />
      <div class="absolute inset-x-0 bottom-0 flex items-end justify-between bg-gradient-to-t from-slate-950/70 via-transparent to-transparent p-3 text-white">
        <span class="rounded-full bg-white/18 px-2.5 py-1 text-[11px] font-semibold backdrop-blur">
          {{ formatDuration(track.duration_seconds) }}
        </span>
        <span class="rounded-full bg-white/18 px-2.5 py-1 text-[11px] font-semibold backdrop-blur">
          {{ formatCount(track.view_count) }} 播放
        </span>
      </div>
    </button>

    <div class="mt-4 flex flex-1 flex-col">
      <button
        type="button"
        class="line-clamp-2 text-left text-base font-semibold leading-6 text-slate-900 transition hover:text-brand"
        @click="$emit('open')"
      >
        {{ track.title }}
      </button>
      <p class="mt-2 text-sm text-muted">{{ meta }}</p>
      <div class="mt-4 flex items-center gap-2">
        <button
          type="button"
          class="flex-1 rounded-2xl bg-slate-950 px-3 py-2.5 text-sm font-semibold text-white transition hover:bg-slate-800"
          @click="$emit('play')"
        >
          {{ t('actions.play') }}
        </button>
        <button
          type="button"
          class="rounded-2xl border border-slate-200 bg-white px-3 py-2.5 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
          @click="$emit('queue')"
        >
          ＋
        </button>
        <button
          type="button"
          class="rounded-2xl border px-3 py-2.5 text-sm font-semibold transition"
          :class="favorite ? 'border-orange-200 bg-orange-50 text-orange-600' : 'border-slate-200 bg-white text-slate-500 hover:bg-slate-50'"
          @click="$emit('favorite')"
        >
          ♥
        </button>
      </div>
    </div>
  </article>
</template>
