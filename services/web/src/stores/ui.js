import { defineStore } from 'pinia'
import { ref } from 'vue'

let nextToastId = 1

export const useUiStore = defineStore('ui', () => {
  const toasts = ref([])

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

  return {
    toasts,
    pushToast,
    removeToast,
  }
})
