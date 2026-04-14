<script setup>
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'

import StatePanel from '@/components/StatePanel.vue'

const router = useRouter()
const { t } = useI18n()
</script>

<template>
  <StatePanel
    title="页面不存在"
    description="你访问的页面可能已经移动，或者这个链接本来就不存在。"
    :button-text="t('actions.goHome')"
    @action="router.push({ name: 'home' })"
  />
</template>
