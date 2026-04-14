<script setup>
import { computed, onMounted, ref } from 'vue'
import { RouterLink } from 'vue-router'
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import { formatDuration } from '@/lib/format'
import { usePlayerStore } from '@/stores/player'

const { t } = useI18n()
const playerStore = usePlayerStore()
const { currentTrack, currentTime, duration, queue, status, loopMode } = storeToRefs(playerStore)
const audioRef = ref(null)

const progressMax = computed(() => duration.value || currentTrack.value?.duration_seconds || 0)
const hasTrack = computed(() => Boolean(currentTrack.value))

onMounted(() => {
  playerStore.bindAudio(audioRef.value)
})
</script>

<template>
  <div class="fixed inset-x-0 bottom-0 z-40 px-3 pb-3 sm:px-6">
    <audio ref="audioRef" preload="none" />

    <div class="surface-card-strong mx-auto max-w-[1280px] rounded-[28px] border border-white/80 px-4 py-4 shadow-[0_24px_70px_rgba(15,23,42,0.18)] sm:px-6">
      <div
        v-if="hasTrack"
        class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_420px]"
      >
        <div class="flex min-w-0 items-center gap-4">
          <img
            :src="currentTrack.cover_url"
            :alt="currentTrack.title"
            class="h-16 w-16 rounded-[20px] object-cover sm:h-20 sm:w-20"
          />
          <div class="min-w-0 flex-1">
            <RouterLink
              :to="{ name: 'track', params: { bvid: currentTrack.bvid }, query: currentTrack.cid ? { cid: currentTrack.cid } : {} }"
              class="line-clamp-2 text-base font-semibold leading-6 text-slate-900 transition hover:text-brand"
            >
              {{ currentTrack.title }}
            </RouterLink>
            <p class="mt-1 text-sm text-muted">{{ currentTrack.artist }}</p>
            <div class="mt-3 flex items-center gap-2 text-xs text-weak">
              <span>{{ formatDuration(currentTime) }}</span>
              <input
                type="range"
                min="0"
                :max="progressMax"
                :value="currentTime"
                class="h-1.5 flex-1 accent-[var(--brand)]"
                @input="playerStore.seekTo(Number($event.target.value))"
              />
              <span>{{ formatDuration(progressMax) }}</span>
            </div>
          </div>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-3 lg:justify-end">
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded-2xl border border-slate-200 bg-white px-3 py-2.5 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
              @click="playerStore.previousTrack()"
            >
              {{ t('actions.previous') }}
            </button>
            <button
              type="button"
              class="rounded-2xl bg-slate-950 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-slate-800"
              @click="playerStore.togglePlayback()"
            >
              {{ status === 'playing' ? t('actions.pause') : t('actions.play') }}
            </button>
            <button
              type="button"
              class="rounded-2xl border border-slate-200 bg-white px-3 py-2.5 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
              @click="playerStore.nextTrack()"
            >
              {{ t('actions.next') }}
            </button>
          </div>

          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded-2xl border px-3 py-2.5 text-xs font-semibold transition"
              :class="loopMode === 'single' ? 'border-brand bg-brand/5 text-brand' : 'border-slate-200 bg-white text-slate-600 hover:bg-slate-50'"
              @click="playerStore.toggleLoopMode()"
            >
              {{ loopMode === 'single' ? '单曲循环' : '顺序循环' }}
            </button>
            <button
              type="button"
              class="rounded-2xl border border-slate-200 bg-white px-3 py-2.5 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
              @click="playerStore.queueOpen = true"
            >
              {{ t('actions.openQueue') }} · {{ queue.length }}
            </button>
          </div>
        </div>
      </div>

      <div
        v-else
        class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
      >
        <div>
          <p class="text-sm font-semibold text-slate-900">{{ t('states.playerIdle') }}</p>
          <p class="mt-1 text-sm text-muted">{{ t('states.queueDescription') }}</p>
        </div>
        <button
          type="button"
          class="inline-flex h-11 items-center justify-center rounded-2xl bg-slate-950 px-4 text-sm font-semibold text-white"
          @click="playerStore.queueOpen = true"
        >
          {{ t('actions.openQueue') }}
        </button>
      </div>
    </div>
  </div>
</template>
