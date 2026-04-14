<script setup>
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { storeToRefs } from 'pinia'

import { useSessionStore } from '@/stores/session'

const route = useRoute()
const router = useRouter()
const { t } = useI18n()
const sessionStore = useSessionStore()
const { profile } = storeToRefs(sessionStore)

const redirectTarget = computed(() => {
  const value = route.query.redirect
  return typeof value === 'string' && value.startsWith('/') ? value : '/favorites'
})

const errorMessage = computed(() => {
  const value = route.query.error
  return typeof value === 'string' ? value : ''
})
</script>

<template>
  <section class="grid gap-6 xl:grid-cols-[1.1fr_0.9fr]">
    <div class="surface-card-strong brand-gradient rounded-[32px] p-6 sm:p-8">
      <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">Ignis Login</p>
      <h1 class="mt-3 text-3xl font-black tracking-tight text-slate-950 sm:text-4xl">{{ t('login.title') }}</h1>
      <p class="mt-4 max-w-2xl text-sm leading-7 text-muted sm:text-base">{{ t('login.subtitle') }}</p>

      <div
        v-if="errorMessage"
        class="mt-5 rounded-[24px] border border-rose-200 bg-rose-50 px-4 py-4 text-sm text-rose-600"
      >
        {{ errorMessage }}
      </div>

      <button
        type="button"
        class="mt-6 inline-flex h-12 items-center justify-center rounded-2xl bg-slate-950 px-5 text-sm font-semibold text-white transition hover:bg-slate-800"
        :disabled="!profile.login_ready"
        @click="sessionStore.startLogin(redirectTarget)"
      >
        {{ t('actions.startLogin') }}
      </button>

      <button
        type="button"
        class="mt-3 block rounded-2xl px-4 py-3 text-sm font-semibold text-slate-700 transition hover:bg-white/70"
        @click="router.push({ name: 'home' })"
      >
        {{ t('actions.goHome') }}
      </button>
    </div>

    <div class="flex flex-col gap-6">
      <div class="surface-card rounded-[30px] p-6">
        <h2 class="text-xl font-bold text-slate-900">{{ t('login.benefitTitle') }}</h2>
        <ul class="mt-4 space-y-3 text-sm leading-7 text-muted">
          <li>1. {{ t('login.benefit1') }}</li>
          <li>2. {{ t('login.benefit2') }}</li>
          <li>3. {{ t('login.benefit3') }}</li>
        </ul>
      </div>

      <div class="surface-card rounded-[30px] p-6">
        <h2 class="text-xl font-bold text-slate-900">当前状态</h2>
        <p class="mt-3 text-sm leading-7 text-muted">
          {{
            profile.login_ready
              ? '当前项目已经按 Ignis 官方登录链路接入 Google provider。部署后 control-plane 会托管 client_id 与 client_secret。'
              : t('login.unavailable')
          }}
        </p>
      </div>
    </div>
  </section>
</template>
