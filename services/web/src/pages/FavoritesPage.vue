<script setup>
import { computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import StatePanel from '@/components/StatePanel.vue'
import TrackRow from '@/components/TrackRow.vue'
import { useFavoritesStore } from '@/stores/favorites'
import { usePlayerStore } from '@/stores/player'
import { useSessionStore } from '@/stores/session'

const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const sessionStore = useSessionStore()
const favoritesStore = useFavoritesStore()
const playerStore = usePlayerStore()

const { authenticated } = storeToRefs(sessionStore)
const { items, loading } = storeToRefs(favoritesStore)
const { currentTrack } = storeToRefs(playerStore)

const subtitle = computed(() =>
  authenticated.value ? t('favorites.subtitle') : t('login.subtitle'),
)

async function initPage() {
  await sessionStore.fetchSession()
  if (authenticated.value) {
    await favoritesStore.fetchFavorites(true)
  }
}

async function toggleFavorite(track) {
  await favoritesStore.toggleFavorite(track, route.fullPath)
}

onMounted(() => {
  initPage()
})
</script>

<template>
  <section class="flex flex-col gap-6">
    <div class="surface-card-strong rounded-[30px] px-6 py-6 sm:px-8">
      <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">{{ t('favorites.title') }}</p>
      <h1 class="mt-3 text-3xl font-black tracking-tight text-slate-950 sm:text-4xl">{{ t('favorites.title') }}</h1>
      <p class="mt-3 text-sm leading-7 text-muted">{{ subtitle }}</p>
    </div>

    <StatePanel
      v-if="!authenticated"
      :title="t('login.title')"
      :description="t('login.subtitle')"
      :button-text="t('actions.startLogin')"
      @action="router.push({ name: 'login', query: { redirect: route.fullPath } })"
    />

    <div
      v-else-if="loading"
      class="surface-card rounded-[30px] p-6"
    >
      <div class="space-y-3">
        <div class="h-20 animate-pulse rounded-[22px] bg-slate-200/80" />
        <div class="h-20 animate-pulse rounded-[22px] bg-slate-200/70" />
      </div>
    </div>

    <StatePanel
      v-else-if="!items.length"
      :title="t('favorites.emptyTitle')"
      :description="t('favorites.emptyDescription')"
      :button-text="t('actions.goHome')"
      @action="router.push({ name: 'home' })"
    />

    <div
      v-else
      class="flex flex-col gap-3"
    >
      <TrackRow
        v-for="track in items"
        :key="track.id"
        :track="track"
        :active="currentTrack?.bvid === track.bvid && currentTrack?.cid === track.cid"
        :favorite="favoritesStore.isFavorite(track)"
        @play="playerStore.playFromList(items, track)"
        @queue="playerStore.enqueue(track)"
        @favorite="toggleFavorite(track)"
        @open="router.push({ name: 'track', params: { bvid: track.bvid }, query: { cid: track.cid } })"
      />
    </div>
  </section>
</template>
