<script setup>
import { onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { storeToRefs } from 'pinia'

import StatePanel from '@/components/StatePanel.vue'
import TrackCard from '@/components/TrackCard.vue'
import { useFavoritesStore } from '@/stores/favorites'
import { useHomeStore } from '@/stores/home'
import { usePlayerStore } from '@/stores/player'
import { useUiStore } from '@/stores/ui'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const playerStore = usePlayerStore()
const favoritesStore = useFavoritesStore()
const homeStore = useHomeStore()
const uiStore = useUiStore()
const { currentTrack } = storeToRefs(playerStore)
const { data: homeData, error, loading } = storeToRefs(homeStore)
const { homeRefreshTick } = storeToRefs(uiStore)

const quickKeywords = ['周杰伦', '米津玄师', '原神 BGM', '洛天依', 'Live 现场']

async function favoriteTrack(track) {
  const result = await favoritesStore.toggleFavorite(track, route.fullPath)
  if (result.requiresAuth) {
    router.push({ name: 'login', query: { redirect: route.fullPath } })
  }
}

function openSearch(keyword) {
  router.push({ name: 'search', query: { q: keyword } })
}

onMounted(() => {
  homeStore.fetchHome()
})

watch(homeRefreshTick, (value, previousValue) => {
  if (value !== previousValue) {
    homeStore.fetchHome(true)
  }
})
</script>

<template>
  <section class="flex flex-col gap-8">
    <div
      class="brand-gradient surface-card-strong relative overflow-hidden rounded-[32px] px-6 py-7 sm:px-8 sm:py-9"
    >
      <div
        class="pointer-events-none absolute right-[-64px] top-[-64px] h-40 w-40 rounded-full bg-[radial-gradient(circle,rgba(29,155,240,0.22),transparent_70%)]"
        aria-hidden="true"
      />
      <div class="grid gap-6 lg:grid-cols-[1.2fr_0.8fr] lg:items-end">
        <div class="max-w-2xl">
          <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">{{ t('home.heroLabel') }}</p>
          <h1 class="mt-3 text-3xl font-black tracking-tight text-slate-950 sm:text-4xl">{{ t('home.title') }}</h1>
          <p class="mt-3 text-sm leading-7 text-muted sm:text-base">{{ t('home.subtitle') }}</p>
          <div class="mt-6 flex flex-wrap gap-2">
            <button
              v-for="keyword in quickKeywords"
              :key="keyword"
              type="button"
              class="rounded-full border border-white/60 bg-white/80 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:border-brand hover:text-brand"
              @click="openSearch(keyword)"
            >
              {{ keyword }}
            </button>
          </div>
        </div>

        <div class="surface-card rounded-[28px] p-4 sm:p-5">
          <div v-if="loading" class="space-y-3">
            <div class="h-5 w-24 animate-pulse rounded-full bg-slate-200" />
            <div class="h-8 w-3/4 animate-pulse rounded-full bg-slate-200" />
            <div class="h-20 animate-pulse rounded-[24px] bg-slate-200" />
          </div>

          <template v-else-if="homeData.hero">
            <p class="text-xs font-semibold uppercase tracking-[0.24em] text-brand">{{ t('home.heroLabel') }}</p>
            <h2 class="mt-2 line-clamp-2 text-2xl font-bold text-slate-950">{{ homeData.hero.track.title }}</h2>
            <p class="mt-2 text-sm text-muted">{{ homeData.hero.track.artist }}</p>
            <div class="mt-4 flex items-center gap-3 rounded-[24px] bg-slate-950 px-4 py-3 text-white">
              <img
                :src="homeData.hero.track.cover_url"
                :alt="homeData.hero.track.title"
                class="h-16 w-16 rounded-[18px] object-cover"
              />
              <div class="min-w-0 flex-1">
                <p class="truncate text-sm font-semibold">{{ homeData.hero.track.page_title || homeData.hero.track.title }}</p>
                <p class="mt-1 text-xs text-white/70">{{ t('home.queueHint') }}</p>
              </div>
              <button
                type="button"
                class="rounded-2xl bg-white px-4 py-2 text-sm font-semibold text-slate-950 transition hover:bg-slate-100"
                @click="playerStore.playFromList([homeData.hero.track], homeData.hero.track)"
              >
                {{ t('home.explore') }}
              </button>
            </div>
          </template>
        </div>
      </div>
    </div>

    <StatePanel
      v-if="error"
      :title="t('states.networkError')"
      :description="error"
      :button-text="t('actions.retry')"
      @action="homeStore.fetchHome(true)"
    />

    <template v-else-if="!loading">
      <section
        v-for="section in homeData.sections"
        :key="section.keyword"
        class="flex flex-col gap-4"
      >
        <div class="flex items-end justify-between gap-4">
          <div>
            <h2 class="text-2xl font-bold tracking-tight text-slate-950">{{ section.title }}</h2>
            <p class="mt-1 text-sm text-muted">围绕「{{ section.keyword }}」挑几首就能直接开始。</p>
          </div>
          <button
            type="button"
            class="rounded-full border border-slate-200 bg-white/80 px-4 py-2 text-sm font-semibold text-slate-700 transition hover:border-brand hover:text-brand"
            @click="openSearch(section.keyword)"
          >
            查看更多
          </button>
        </div>

        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
          <TrackCard
            v-for="track in section.items"
            :key="track.id"
            :track="track"
            :active="currentTrack?.bvid === track.bvid"
            :favorite="favoritesStore.isFavorite(track)"
            @play="playerStore.playFromList(section.items, track)"
            @queue="playerStore.enqueue(track)"
            @favorite="favoriteTrack(track)"
            @open="router.push({ name: 'track', params: { bvid: track.bvid }, query: track.cid ? { cid: track.cid } : {} })"
          />
        </div>
      </section>
    </template>
  </section>
</template>
