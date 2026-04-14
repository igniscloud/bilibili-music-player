import { ref } from 'vue'
import { defineStore } from 'pinia'

import { api } from '@/lib/api'

function createInitialState() {
  return {
    hero: null,
    sections: [],
    search_hint: '',
  }
}

export const useHomeStore = defineStore('home', () => {
  const loading = ref(false)
  const loaded = ref(false)
  const error = ref('')
  const data = ref(createInitialState())

  async function fetchHome(force = false) {
    if (loading.value) {
      return
    }
    if (loaded.value && !force) {
      return
    }

    loading.value = true
    error.value = ''
    try {
      data.value = await api.getHome()
      loaded.value = true
    } catch (loadError) {
      error.value = loadError.message
      if (!loaded.value) {
        data.value = createInitialState()
      }
    } finally {
      loading.value = false
    }
  }

  return {
    loading,
    loaded,
    error,
    data,
    fetchHome,
  }
})
