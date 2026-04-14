import { defineStore } from 'pinia'
import { ref } from 'vue'

let nextToastId = 1

export const useUiStore = defineStore('ui', () => {
  const toasts = ref([])
  const homeRefreshTick = ref(0)

  function pushToast(message, type = 'info') {
    const id = nextToastId++
    toasts.value.push({ id, message, type })
    window.setTimeout(() => {
      removeToast(id)
    }, 2600)
  }

  function removeToast(id) {
    toasts.value = toasts.value.filter((item) => item.id !== id)
  }

  function refreshHome() {
    homeRefreshTick.value += 1
  }

  return {
    homeRefreshTick,
    toasts,
    refreshHome,
    pushToast,
    removeToast,
  }
})
