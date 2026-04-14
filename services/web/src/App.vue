<script setup>
import { onMounted, watch } from 'vue'
import { RouterView } from 'vue-router'
import { storeToRefs } from 'pinia'

import AppToast from '@/components/AppToast.vue'
import GlobalPlayer from '@/components/GlobalPlayer.vue'
import QueueDrawer from '@/components/QueueDrawer.vue'
import SiteHeader from '@/components/SiteHeader.vue'
import { useFavoritesStore } from '@/stores/favorites'
import { useSessionStore } from '@/stores/session'

const sessionStore = useSessionStore()
const favoritesStore = useFavoritesStore()
const { authenticated } = storeToRefs(sessionStore)

onMounted(async () => {
  await sessionStore.fetchSession()
  if (authenticated.value) {
    await favoritesStore.fetchFavorites()
  }
})

watch(authenticated, async (value) => {
  if (value) {
    await favoritesStore.fetchFavorites()
  } else {
    favoritesStore.reset()
  }
})
</script>

<template>
  <div class="relative min-h-screen pb-52">
    <div
      class="soft-grid pointer-events-none fixed inset-0 -z-20 opacity-60"
      aria-hidden="true"
    />
    <div
      class="pointer-events-none fixed inset-x-0 top-0 -z-10 h-[30rem] bg-[radial-gradient(circle_at_top,rgba(29,155,240,0.18),transparent_58%)]"
      aria-hidden="true"
    />

    <SiteHeader />

    <main class="mx-auto flex w-full max-w-[1280px] flex-col gap-8 px-4 pb-40 pt-6 sm:px-6 lg:px-8">
      <RouterView />
    </main>

    <QueueDrawer />
    <GlobalPlayer />
    <AppToast />
  </div>
</template>
