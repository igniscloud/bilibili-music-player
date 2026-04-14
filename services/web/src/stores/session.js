import { computed, ref } from 'vue'
import { defineStore } from 'pinia'

import { api } from '@/lib/api'
import { useUiStore } from '@/stores/ui'

export const useSessionStore = defineStore('session', () => {
  const profile = ref({
    authenticated: false,
    login_ready: true,
    message: '',
    nickname: null,
    avatar_url: null,
    favorites_count: null,
  })
  const loading = ref(false)
  const fetched = ref(false)
  const uiStore = useUiStore()

  const authenticated = computed(() => profile.value.authenticated)

  async function fetchSession(force = false) {
    if ((loading.value || fetched.value) && !force) {
      return profile.value
    }

    loading.value = true
    try {
      profile.value = await api.getSession()
    } catch (error) {
      profile.value = {
        authenticated: false,
        login_ready: false,
        message: error.message,
        nickname: null,
        avatar_url: null,
        favorites_count: null,
      }
    } finally {
      loading.value = false
      fetched.value = true
    }

    return profile.value
  }

  function startLogin(returnTo = '/favorites') {
    window.location.href = api.authStartUrl(returnTo)
  }

  async function logout() {
    await api.logout()
    fetched.value = false
    await fetchSession(true)
    uiStore.pushToast('已退出登录')
  }

  return {
    profile,
    loading,
    fetched,
    authenticated,
    fetchSession,
    startLogin,
    logout,
  }
})
