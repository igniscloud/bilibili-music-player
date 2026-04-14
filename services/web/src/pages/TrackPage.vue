<script setup>
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import StatePanel from '@/components/StatePanel.vue'
import TrackRow from '@/components/TrackRow.vue'
import { api } from '@/lib/api'
import { formatDuration } from '@/lib/format'
import { useFavoritesStore } from '@/stores/favorites'
import { usePlayerStore } from '@/stores/player'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()
const playerStore = usePlayerStore()
const favoritesStore = useFavoritesStore()
const { currentTrack } = storeToRefs(playerStore)

const loading = ref(false)
const error = ref('')
const detail = ref(null)

const selectedCid = computed(() => {
  const value = route.query.cid
  return typeof value === 'string' ? Number(value) : undefined
})

async function loadTrack() {
  loading.value = true
  error.value = ''
  try {
    detail.value = await api.getTrack(route.params.bvid, selectedCid.value)
  } catch (loadError) {
    error.value = loadError.message
  } finally {
    loading.value = false
  }
}

async function favoriteTrack(track) {
  const result = await favoritesStore.toggleFavorite(track, route.fullPath)
  if (result.requiresAuth) {
    router.push({ name: 'login', query: { redirect: route.fullPath } })
  }
}

watch(
  () => [route.params.bvid, route.query.cid],
  () => {
    loadTrack()
  },
  { immediate: true },
)
</script>

<template>
  <section class="flex flex-col gap-6">
    <StatePanel
      v-if="error"
      :title="t('states.networkError')"
      :description="error"
      :button-text="t('actions.retry')"
      @action="loadTrack"
    />

    <div
      v-else-if="loading"
      class="surface-card rounded-[30px] p-6"
    >
      <div class="grid gap-6 lg:grid-cols-[320px_minmax(0,1fr)]">
        <div class="aspect-square animate-pulse rounded-[28px] bg-slate-200" />
        <div class="space-y-4">
          <div class="h-6 w-24 animate-pulse rounded-full bg-slate-200" />
          <div class="h-10 w-3/4 animate-pulse rounded-full bg-slate-200" />
          <div class="h-28 animate-pulse rounded-[28px] bg-slate-200" />
        </div>
      </div>
    </div>

    <template v-else-if="detail">
      <section class="surface-card-strong brand-gradient rounded-[32px] p-6 sm:p-8">
        <div class="grid gap-6 lg:grid-cols-[320px_minmax(0,1fr)] lg:items-end">
          <div class="overflow-hidden rounded-[28px]">
            <img
              :src="detail.track.cover_url"
              :alt="detail.track.title"
              class="aspect-square w-full object-cover"
            />
          </div>

          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">{{ t('track.title') }}</p>
            <h1 class="mt-3 text-3xl font-black tracking-tight text-slate-950 sm:text-4xl">
              {{ detail.track.title }}
            </h1>
            <p class="mt-3 text-base text-muted">{{ detail.track.artist }}</p>

            <div class="mt-5 flex flex-wrap gap-2 text-sm text-slate-600">
              <span class="rounded-full bg-white/80 px-3 py-2">{{ formatDuration(detail.track.duration_seconds) }}</span>
              <span class="rounded-full bg-white/80 px-3 py-2">{{ detail.preview.codec }}</span>
              <span class="rounded-full bg-white/80 px-3 py-2">{{ detail.preview.mime_type }}</span>
            </div>

            <div class="mt-6 flex flex-wrap gap-3">
              <button
                type="button"
                class="rounded-2xl bg-slate-950 px-5 py-3 text-sm font-semibold text-white transition hover:bg-slate-800"
                @click="playerStore.playFromList([detail.track], detail.track)"
              >
                {{ t('actions.play') }}
              </button>
              <button
                type="button"
                class="rounded-2xl border border-slate-200 bg-white px-5 py-3 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
                @click="playerStore.enqueue(detail.track)"
              >
                {{ t('actions.queue') }}
              </button>
              <button
                type="button"
                class="rounded-2xl border px-5 py-3 text-sm font-semibold transition"
                :class="favoritesStore.isFavorite(detail.track) ? 'border-orange-200 bg-orange-50 text-orange-600' : 'border-slate-200 bg-white text-slate-700 hover:bg-slate-50'"
                @click="favoriteTrack(detail.track)"
              >
                {{ favoritesStore.isFavorite(detail.track) ? t('actions.unfavorite') : t('actions.favorite') }}
              </button>
              <a
                :href="detail.track.source_url"
                target="_blank"
                rel="noreferrer"
                class="rounded-2xl border border-slate-200 bg-white px-5 py-3 text-sm font-semibold text-slate-700 transition hover:bg-slate-50"
              >
                {{ t('track.source') }}
              </a>
            </div>
          </div>
        </div>
      </section>

      <section class="grid gap-6 xl:grid-cols-[minmax(0,1.3fr)_minmax(320px,0.7fr)]">
        <div class="surface-card rounded-[30px] p-6">
          <div class="flex items-center justify-between gap-4">
            <div>
              <h2 class="text-xl font-bold text-slate-900">{{ t('track.pages') }}</h2>
              <p class="mt-1 text-sm text-muted">选择分 P 后会切换到对应的 B 站音频流。</p>
            </div>
          </div>

          <div class="mt-5 flex flex-col gap-3">
            <TrackRow
              v-for="page in detail.pages"
              :key="page.cid"
              :track="{
                ...detail.track,
                cid: page.cid,
                page_title: page.title,
                duration_seconds: page.duration_seconds
              }"
              :active="(detail.track.cid || 0) === page.cid || currentTrack?.cid === page.cid"
              :favorite="favoritesStore.isFavorite({
                ...detail.track,
                cid: page.cid,
                page_title: page.title,
                duration_seconds: page.duration_seconds
              })"
              @play="router.push({ name: 'track', params: { bvid: detail.track.bvid }, query: { cid: page.cid } })"
              @queue="playerStore.enqueue({
                ...detail.track,
                cid: page.cid,
                page_title: page.title,
                duration_seconds: page.duration_seconds
              })"
              @favorite="favoriteTrack({
                ...detail.track,
                cid: page.cid,
                page_title: page.title,
                duration_seconds: page.duration_seconds
              })"
              @open="router.push({ name: 'track', params: { bvid: detail.track.bvid }, query: { cid: page.cid } })"
            />
          </div>
        </div>

        <div class="flex flex-col gap-6">
          <div class="surface-card rounded-[30px] p-6">
            <h2 class="text-xl font-bold text-slate-900">{{ t('track.details') }}</h2>
            <p class="mt-3 whitespace-pre-wrap text-sm leading-7 text-muted">
              {{ detail.description || '源站没有提供更多说明。' }}
            </p>
          </div>

          <div class="surface-card rounded-[30px] p-6">
            <h2 class="text-xl font-bold text-slate-900">{{ t('track.suggestions') }}</h2>
            <div class="mt-4 flex flex-wrap gap-2">
              <button
                type="button"
                class="rounded-full border border-slate-200 bg-white/80 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:border-brand hover:text-brand"
                @click="router.push({ name: 'search', query: { q: detail.track.artist } })"
              >
                搜索 {{ detail.track.artist }}
              </button>
              <button
                type="button"
                class="rounded-full border border-slate-200 bg-white/80 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:border-brand hover:text-brand"
                @click="router.push({ name: 'search', query: { q: detail.track.title } })"
              >
                搜索作品标题
              </button>
            </div>
          </div>
        </div>
      </section>
    </template>
  </section>
</template>
