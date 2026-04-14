<script setup>
import { computed, ref, watch } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { storeToRefs } from 'pinia'
import { useI18n } from 'vue-i18n'

import { useSessionStore } from '@/stores/session'
import { useUiStore } from '@/stores/ui'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()
const sessionStore = useSessionStore()
const uiStore = useUiStore()
const { profile, loading } = storeToRefs(sessionStore)
const keyword = ref('')

watch(
  () => route.query.q,
  (value) => {
    keyword.value = typeof value === 'string' ? value : ''
  },
  { immediate: true },
)

const currentPath = computed(() => route.fullPath || '/')

function submitSearch() {
  const query = keyword.value.trim()
  if (!query) {
    return
  }
  router.push({ name: 'search', query: { q: query } })
}

function handleHomeClick(event) {
  if (route.name !== 'home') {
    return
  }
  event.preventDefault()
  uiStore.refreshHome()
}
</script>

<template>
  <header class="sticky top-0 z-40 border-b border-white/40 bg-white/72 backdrop-blur-xl">
    <div class="mx-auto flex max-w-[1280px] flex-col gap-4 px-4 py-4 sm:px-6 lg:px-8">
      <div class="flex items-center justify-between gap-4">
        <RouterLink
          :to="{ name: 'home' }"
          class="flex min-w-0 items-center gap-3"
        >
          <div class="flex h-12 w-12 items-center justify-center rounded-2xl bg-slate-950 text-lg font-black text-white">
            B
          </div>
          <div class="min-w-0">
            <div class="truncate text-lg font-black tracking-tight text-slate-950">
              {{ t('app.name') }}
            </div>
            <div class="truncate text-xs text-muted">
              {{ t('app.subtitle') }}
            </div>
          </div>
        </RouterLink>

        <nav class="hidden items-center gap-2 md:flex">
          <RouterLink
            :to="{ name: 'home' }"
            class="rounded-full px-4 py-2 text-sm font-semibold transition"
            :class="route.name === 'home' ? 'bg-white text-slate-950 ring-1 ring-slate-200 shadow-sm' : 'text-slate-600 hover:bg-slate-100'"
            @click="handleHomeClick"
          >
            {{ t('nav.home') }}
          </RouterLink>
          <RouterLink
            :to="{ name: 'favorites' }"
            class="rounded-full px-4 py-2 text-sm font-semibold transition"
            :class="route.name === 'favorites' ? 'bg-white text-slate-950 ring-1 ring-slate-200 shadow-sm' : 'text-slate-600 hover:bg-slate-100'"
          >
            {{ t('nav.favorites') }}
          </RouterLink>
          <a
            href="https://github.com/pleasewhy/bilibili-music"
            target="_blank"
            rel="noreferrer"
            class="rounded-full px-4 py-2 text-sm font-semibold text-slate-600 transition hover:bg-slate-100"
          >
            GitHub
          </a>
        </nav>

        <div class="hidden min-w-[220px] justify-end md:flex">
          <button
            v-if="!profile.authenticated"
            type="button"
            class="inline-flex h-11 items-center justify-center rounded-2xl bg-brand px-4 text-sm font-semibold text-white transition hover:bg-brand-strong"
            @click="sessionStore.startLogin(currentPath)"
          >
            {{ loading ? t('nav.loading') : t('nav.signIn') }}
          </button>
          <div
            v-else
            class="flex items-center gap-3 rounded-2xl border border-slate-200/80 bg-white/90 px-3 py-2"
          >
            <div class="flex h-10 w-10 items-center justify-center overflow-hidden rounded-2xl bg-slate-200 text-xs font-bold text-slate-700">
              <img
                v-if="profile.avatar_url"
                :src="profile.avatar_url"
                alt=""
                class="h-full w-full object-cover"
              />
              <span v-else>{{ profile.nickname?.slice(0, 1) || '我' }}</span>
            </div>
            <div class="min-w-0">
              <p class="truncate text-sm font-semibold text-slate-900">{{ profile.nickname }}</p>
              <p class="text-xs text-muted">{{ t('nav.signedIn') }}</p>
            </div>
            <button
              type="button"
              class="rounded-xl px-3 py-2 text-xs font-semibold text-slate-600 transition hover:bg-slate-100"
              @click="sessionStore.logout()"
            >
              {{ t('nav.logout') }}
            </button>
          </div>
        </div>
      </div>

      <div class="flex flex-col gap-3 sm:flex-row sm:items-center">
        <form
          class="surface-card flex h-14 flex-1 items-center gap-3 rounded-[20px] px-4"
          @submit.prevent="submitSearch"
        >
          <span class="shrink-0 text-lg text-brand">⌕</span>
          <input
            v-model="keyword"
            type="search"
            class="min-w-0 flex-1 bg-transparent text-sm text-slate-900 outline-none placeholder:text-slate-400"
            :placeholder="t('nav.searchPlaceholder')"
          />
          <button
            type="submit"
            class="inline-flex h-10 shrink-0 items-center justify-center whitespace-nowrap rounded-2xl bg-slate-950 px-5 text-sm font-semibold text-white transition hover:bg-slate-800"
          >
            搜索
          </button>
        </form>

        <div class="flex gap-2 md:hidden">
          <RouterLink
            :to="{ name: 'home' }"
            class="flex-1 rounded-2xl px-4 py-3 text-center text-sm font-semibold"
            :class="route.name === 'home' ? 'bg-white text-slate-950 ring-1 ring-slate-200 shadow-sm' : 'surface-card text-slate-700'"
            @click="handleHomeClick"
          >
            {{ t('nav.home') }}
          </RouterLink>
          <RouterLink
            :to="{ name: 'favorites' }"
            class="flex-1 rounded-2xl px-4 py-3 text-center text-sm font-semibold"
            :class="route.name === 'favorites' ? 'bg-white text-slate-950 ring-1 ring-slate-200 shadow-sm' : 'surface-card text-slate-700'"
          >
            {{ t('nav.favorites') }}
          </RouterLink>
          <a
            href="https://github.com/pleasewhy/bilibili-music"
            target="_blank"
            rel="noreferrer"
            class="surface-card flex-1 rounded-2xl px-4 py-3 text-center text-sm font-semibold text-slate-700"
          >
            GitHub
          </a>
        </div>
      </div>
    </div>
  </header>
</template>
