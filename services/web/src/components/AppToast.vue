<script setup>
import { storeToRefs } from 'pinia'

import { useUiStore } from '@/stores/ui'

const uiStore = useUiStore()
const { toasts } = storeToRefs(uiStore)
</script>

<template>
  <div class="pointer-events-none fixed inset-x-0 top-5 z-50 flex justify-center px-4">
    <div class="flex max-w-sm flex-col gap-2">
      <div
        v-for="toast in toasts"
        :key="toast.id"
        class="surface-card rounded-2xl px-4 py-3 text-sm shadow-[0_16px_40px_rgba(17,24,39,0.15)]"
        :class="toast.type === 'error' ? 'border-rose-200 text-rose-600' : 'text-slate-700'"
      >
        {{ toast.message }}
      </div>
    </div>
  </div>
</template>
