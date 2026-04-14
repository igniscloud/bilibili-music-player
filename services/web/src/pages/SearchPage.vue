<script setup>
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import StatePanel from '@/components/StatePanel.vue'
import TrackRow from '@/components/TrackRow.vue'
import { api } from '@/lib/api'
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
const result = ref({
  query: '',
  items: [],
  total: 0,
})

const query = computed(() => (typeof route.query.q === 'string' ? route.query.q.trim() : ''))
const suggestionKeywords = ['翻唱', '纯音乐', '演奏', '动漫 OST', '钢琴 cover']

async function loadSearch() {
  if (!query.value) {
    result.value = { query: '', items: [], total: 0 }
    return
  }

  loading.value = true
  error.value = ''
  try {
    result.value = await api.search(query.value)
  } catch (loadError) {
    error.value = loadError.message
  } finally {
    loading.value = false
  }
}

async function favoriteTrack(track) {
  const toggleResult = await favoritesStore.toggleFavorite(track, route.fullPath)
  if (toggleResult.requiresAuth) {
    router.push({ name: 'login', query: { redirect: route.fullPath } })
  }
}

watch(query, () => {
  loadSearch()
}, { immediate: true })
</script>

<template>
  <section class="flex flex-col gap-6">
    <div class="surface-card-strong rounded-[30px] px-6 py-6 sm:px-8">
      <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">{{ t('search.title') }}</p>
      <h1 class="mt-3 text-3xl font-black tracking-tight text-slate-950 sm:text-4xl">
        {{ query ? `“${query}”` : '输入关键词开始搜索' }}
      </h1>
      <p class="mt-3 text-sm leading-7 text-muted">
        {{ query ? `${result.total || 0} 条可播放条目` : t('search.emptyDescription') }}
      </p>
      <div class="mt-5 flex flex-wrap gap-2">
        <button
          v-for="item in suggestionKeywords"
          :key="item"
          type="button"
          class="rounded-full border border-slate-200 bg-white/80 px-3 py-2 text-sm font-semibold text-slate-700 transition hover:border-brand hover:text-brand"
          @click="router.push({ name: 'search', query: { q: item } })"
        >
          {{ item }}
        </button>
      </div>
    </div>

    <StatePanel
      v-if="error"
      :title="t('states.networkError')"
      :description="error"
      :button-text="t('actions.retry')"
      @action="loadSearch"
    />

    <StatePanel
      v-else-if="!loading && query && !result.items.length"
      :title="t('search.emptyTitle')"
      :description="t('search.emptyDescription')"
      :button-text="t('actions.goHome')"
      @action="router.push({ name: 'home' })"
    />

    <div
      v-else
      class="flex flex-col gap-3"
    >
      <div
        v-if="loading"
        class="surface-card rounded-[28px] p-6"
      >
        <div class="space-y-3">
          <div class="h-20 animate-pulse rounded-[22px] bg-slate-200/80" />
          <div class="h-20 animate-pulse rounded-[22px] bg-slate-200/70" />
          <div class="h-20 animate-pulse rounded-[22px] bg-slate-200/60" />
        </div>
      </div>

      <TrackRow
        v-for="track in result.items"
        v-else
        :key="track.id"
        :track="track"
        :active="currentTrack?.bvid === track.bvid"
        :favorite="favoritesStore.isFavorite(track)"
        @play="playerStore.playFromList(result.items, track)"
        @queue="playerStore.enqueue(track)"
        @favorite="favoriteTrack(track)"
        @open="router.push({ name: 'track', params: { bvid: track.bvid }, query: track.cid ? { cid: track.cid } : {} })"
      />
    </div>
  </section>
</template>
