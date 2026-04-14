<script setup>
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import { formatDuration, trackKey } from '@/lib/format'
import { usePlayerStore } from '@/stores/player'

const playerStore = usePlayerStore()
const { queue, currentIndex, queueOpen } = storeToRefs(playerStore)
const { t } = useI18n()
</script>

<template>
  <Teleport to="body">
    <transition
      enter-active-class="transition duration-200 ease-out"
      enter-from-class="opacity-0"
      enter-to-class="opacity-100"
      leave-active-class="transition duration-150 ease-in"
      leave-from-class="opacity-100"
      leave-to-class="opacity-0"
    >
      <button
        v-if="queueOpen"
        type="button"
        class="fixed inset-0 z-40 bg-slate-950/30 backdrop-blur-sm"
        @click="playerStore.queueOpen = false"
      />
    </transition>

    <transition
      enter-active-class="transition duration-200 ease-out"
      enter-from-class="translate-y-full md:translate-x-full md:translate-y-0"
      enter-to-class="translate-y-0 md:translate-x-0"
      leave-active-class="transition duration-150 ease-in"
      leave-from-class="translate-y-0 md:translate-x-0"
      leave-to-class="translate-y-full md:translate-x-full md:translate-y-0"
    >
      <aside
        v-if="queueOpen"
        class="surface-card fixed inset-x-0 bottom-0 z-50 max-h-[78vh] rounded-t-[28px] p-5 md:inset-y-5 md:right-5 md:left-auto md:w-[420px] md:rounded-[28px]"
      >
        <div class="flex items-center justify-between">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.28em] text-brand">{{ t('actions.openQueue') }}</p>
            <h3 class="mt-2 text-xl font-bold text-slate-900">{{ queue.length }} 首待播</h3>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              class="rounded-2xl border border-slate-200 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
              @click="playerStore.clearQueue()"
            >
              {{ t('actions.clear') }}
            </button>
            <button
              type="button"
              class="rounded-2xl bg-slate-950 px-3 py-2 text-sm font-semibold text-white"
              @click="playerStore.queueOpen = false"
            >
              {{ t('actions.close') }}
            </button>
          </div>
        </div>

        <div
          v-if="queue.length"
          class="scrollbar-thin mt-5 flex max-h-[62vh] flex-col gap-3 overflow-y-auto pr-1"
        >
          <div
            v-for="(track, index) in queue"
            :key="trackKey(track)"
            class="rounded-[22px] border px-3 py-3"
            :class="index === currentIndex ? 'border-brand bg-brand/5' : 'border-slate-200 bg-white/80'"
          >
            <div class="flex gap-3">
              <img
                :src="track.cover_url"
                :alt="track.title"
                class="h-16 w-16 rounded-[16px] object-cover"
              />
              <div class="min-w-0 flex-1">
                <button
                  type="button"
                  class="line-clamp-2 text-left text-sm font-semibold leading-5 text-slate-900"
                  @click="playerStore.jumpTo(index)"
                >
                  {{ track.title }}
                </button>
                <p class="mt-1 text-xs text-muted">{{ track.artist }}</p>
                <p class="mt-2 text-xs text-weak">{{ formatDuration(track.duration_seconds) }}</p>
              </div>
            </div>
            <div class="mt-3 flex items-center justify-end gap-2 text-xs font-semibold">
              <button
                type="button"
                class="rounded-xl border border-slate-200 px-2.5 py-1.5 text-slate-600"
                @click="playerStore.moveItem(index, -1)"
              >
                ↑
              </button>
              <button
                type="button"
                class="rounded-xl border border-slate-200 px-2.5 py-1.5 text-slate-600"
                @click="playerStore.moveItem(index, 1)"
              >
                ↓
              </button>
              <button
                type="button"
                class="rounded-xl border border-slate-200 px-2.5 py-1.5 text-slate-600"
                @click="playerStore.removeAt(index)"
              >
                删除
              </button>
            </div>
          </div>
        </div>

        <div
          v-else
          class="mt-6 rounded-[24px] bg-slate-50 px-4 py-6 text-center text-sm text-muted"
        >
          {{ t('states.queueDescription') }}
        </div>
      </aside>
    </transition>
  </Teleport>
</template>
