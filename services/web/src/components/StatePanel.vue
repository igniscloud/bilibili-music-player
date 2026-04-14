<script setup>
defineProps({
  title: {
    type: String,
    required: true,
  },
  description: {
    type: String,
    required: true,
  },
  buttonText: {
    type: String,
    default: '',
  },
})

defineEmits(['action'])
</script>

<template>
  <div class="surface-card brand-gradient rounded-[28px] p-6 sm:p-8">
    <p class="text-xs font-semibold uppercase tracking-[0.3em] text-brand">State</p>
    <h3 class="mt-3 text-xl font-bold text-slate-900">{{ title }}</h3>
    <p class="mt-2 max-w-xl text-sm leading-6 text-muted">{{ description }}</p>
    <button
      v-if="buttonText"
      type="button"
      class="mt-5 inline-flex h-11 items-center justify-center rounded-2xl bg-brand px-5 text-sm font-semibold text-white transition hover:bg-brand-strong"
      @click="$emit('action')"
    >
      {{ buttonText }}
    </button>
  </div>
</template>
