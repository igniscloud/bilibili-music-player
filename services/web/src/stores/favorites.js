import { computed, ref } from 'vue'
import { defineStore } from 'pinia'

import { api } from '@/lib/api'
import { trackKey } from '@/lib/format'
import { useSessionStore } from '@/stores/session'
import { useUiStore } from '@/stores/ui'

export const useFavoritesStore = defineStore('favorites', () => {
  const items = ref([])
  const loading = ref(false)
  const loaded = ref(false)
  const sessionStore = useSessionStore()
  const uiStore = useUiStore()

  const favoriteKeys = computed(() => new Set(items.value.map((item) => trackKey(item))))

  function reset() {
    items.value = []
    loaded.value = false
  }

  async function fetchFavorites(force = false) {
    await sessionStore.fetchSession()
    if (!sessionStore.authenticated) {
      reset()
      return
    }
    if ((loading.value || loaded.value) && !force) {
      return
    }

    loading.value = true
    try {
      const response = await api.getFavorites()
      items.value = response.items || []
      loaded.value = true
    } finally {
      loading.value = false
    }
  }

  async function resolveTrack(track) {
    if (track.cid && track.stream_url) {
      return track
    }

    const detail = await api.getTrack(track.bvid, track.cid || undefined)
    return detail.track
  }

  function isFavorite(track) {
    return favoriteKeys.value.has(trackKey(track))
  }

  async function toggleFavorite(track, returnTo = '/favorites') {
    await sessionStore.fetchSession()
    if (!sessionStore.authenticated) {
      return { requiresAuth: true, returnTo }
    }

    const playableTrack = await resolveTrack(track)
    const exists = isFavorite(playableTrack)

    if (exists) {
      await api.removeFavorite(playableTrack.bvid, playableTrack.cid)
      items.value = items.value.filter((item) => trackKey(item) !== trackKey(playableTrack))
      uiStore.pushToast('已从收藏移除')
      return { requiresAuth: false, favorite: false, track: playableTrack }
    }

    const response = await api.addFavorite(playableTrack)
    const nextTrack = response.item || playableTrack
    items.value = [nextTrack, ...items.value.filter((item) => trackKey(item) !== trackKey(nextTrack))]
    uiStore.pushToast('已加入收藏')
    return { requiresAuth: false, favorite: true, track: nextTrack }
  }

  return {
    items,
    loading,
    loaded,
    favoriteKeys,
    reset,
    fetchFavorites,
    isFavorite,
    toggleFavorite,
  }
})
