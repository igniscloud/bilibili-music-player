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

const subtitle = computed(() => [props.track.artist, props.track.page_title].filter(Boolean).join(' · '))
</script>

<template>
  <div
    class="grid gap-3 rounded-[22px] border px-3 py-3 transition md:grid-cols-[88px_minmax(0,1fr)_auto] md:items-center"
    :class="active ? 'border-brand bg-brand/5' : 'border-slate-200/80 bg-white/70 hover:border-slate-300 hover:bg-white'"
  >
    <button
      type="button"
      class="overflow-hidden rounded-[18px] md:w-[88px]"
      @click="$emit('open')"
    >
      <img
        :src="track.cover_url"
        :alt="track.title"
        class="aspect-square w-full object-cover"
      />
    </button>

    <div class="min-w-0">
      <button
        type="button"
        class="line-clamp-2 text-left text-base font-semibold leading-6 text-slate-900 transition hover:text-brand"
        @click="$emit('open')"
      >
        {{ track.title }}
      </button>
      <p class="mt-1 text-sm text-muted">{{ subtitle }}</p>
      <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-weak">
        <span>{{ formatDuration(track.duration_seconds) }}</span>
        <span>·</span>
        <span>{{ formatCount(track.view_count) }} 播放</span>
      </div>
    </div>

    <div class="flex items-center gap-2 md:justify-end">
      <button
        type="button"
        class="rounded-2xl bg-slate-950 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-slate-800"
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
</template>
