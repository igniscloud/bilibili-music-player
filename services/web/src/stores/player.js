import { computed, ref } from 'vue'
import { defineStore } from 'pinia'

import { api } from '@/lib/api'
import { trackKey } from '@/lib/format'
import { useUiStore } from '@/stores/ui'

const STORAGE_KEY = 'bilibili-music-player'

function normalizeStreamUrl(streamUrl) {
  if (!streamUrl) {
    return ''
  }
  if (streamUrl.startsWith('http://') || streamUrl.startsWith('https://')) {
    return streamUrl
  }
  if (streamUrl.startsWith('/api/')) {
    return streamUrl
  }
  if (streamUrl.startsWith('/')) {
    return `/api${streamUrl}`
  }
  return `/api/${streamUrl}`
}

function restoreState() {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY)
    if (!raw) {
      return { queue: [], currentIndex: -1 }
    }

    const parsed = JSON.parse(raw)
    return {
      queue: Array.isArray(parsed.queue) ? parsed.queue : [],
      currentIndex: Number.isInteger(parsed.currentIndex) ? parsed.currentIndex : -1,
    }
  } catch {
    return { queue: [], currentIndex: -1 }
  }
}

export const usePlayerStore = defineStore('player', () => {
  const restored = typeof window === 'undefined' ? { queue: [], currentIndex: -1 } : restoreState()
  const queue = ref(restored.queue)
  const currentIndex = ref(restored.currentIndex)
  const status = ref('idle')
  const currentTime = ref(0)
  const duration = ref(0)
  const queueOpen = ref(false)
  const loopMode = ref('queue')
  const errorMessage = ref('')
  const uiStore = useUiStore()

  let audioElement = null

  const currentTrack = computed(() => queue.value[currentIndex.value] || null)

  function persist() {
    window.localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        queue: queue.value,
        currentIndex: currentIndex.value,
      }),
    )
  }

  function bindAudio(element) {
    audioElement = element
    if (!audioElement) {
      return
    }

    audioElement.volume = 0.92
    audioElement.addEventListener('timeupdate', () => {
      currentTime.value = audioElement.currentTime || 0
      duration.value = audioElement.duration || currentTrack.value?.duration_seconds || 0
    })
    audioElement.addEventListener('play', () => {
      status.value = 'playing'
    })
    audioElement.addEventListener('pause', () => {
      if (status.value !== 'error') {
        status.value = 'paused'
      }
    })
    audioElement.addEventListener('ended', () => {
      handleEnded()
    })
    audioElement.addEventListener('error', () => {
      status.value = 'error'
      errorMessage.value = '当前音频暂时不可播放'
      uiStore.pushToast(errorMessage.value, 'error')
    })
  }

  async function resolveTrack(index) {
    const track = queue.value[index]
    if (!track || (track.cid && track.stream_url)) {
      return track
    }

    const detail = await api.getTrack(track.bvid, track.cid || undefined)
    queue.value.splice(index, 1, detail.track)
    persist()
    return detail.track
  }

  async function playCurrent() {
    if (!audioElement || currentIndex.value < 0 || !queue.value.length) {
      return
    }

    try {
      const track = await resolveTrack(currentIndex.value)
      if (!track) {
        return
      }

      errorMessage.value = ''
      status.value = 'loading'
      const nextStreamUrl = normalizeStreamUrl(track.stream_url)
      if (!nextStreamUrl) {
        throw new Error('当前稿件暂时没有可用音频流')
      }

      if (audioElement.src !== new URL(nextStreamUrl, window.location.origin).toString()) {
        audioElement.src = nextStreamUrl
        audioElement.load()
      }

      await audioElement.play()
      duration.value = track.duration_seconds || 0
      persist()
    } catch (error) {
      status.value = 'error'
      errorMessage.value = error.message || '当前音频暂时不可播放'
      uiStore.pushToast(errorMessage.value, 'error')
    }
  }

  async function playFromList(list, track) {
    queue.value = list.map((item) => ({ ...item }))
    const targetIndex = queue.value.findIndex((item) => trackKey(item) === trackKey(track) || item.bvid === track.bvid)
    currentIndex.value = targetIndex >= 0 ? targetIndex : 0
    currentTime.value = 0
    await playCurrent()
  }

  async function playTrack(track) {
    const existingIndex = queue.value.findIndex((item) => trackKey(item) === trackKey(track) || item.bvid === track.bvid)
    if (existingIndex >= 0) {
      currentIndex.value = existingIndex
    } else {
      const insertIndex = currentIndex.value >= 0 ? currentIndex.value + 1 : 0
      queue.value.splice(insertIndex, 0, { ...track })
      currentIndex.value = insertIndex
    }
    await playCurrent()
  }

  function enqueue(track) {
    const exists = queue.value.some((item) => trackKey(item) === trackKey(track) || item.bvid === track.bvid)
    if (!exists) {
      queue.value.push({ ...track })
      persist()
      uiStore.pushToast('已加入播放队列')
    }
  }

  function togglePlayback() {
    if (!audioElement) {
      return
    }
    if (audioElement.paused) {
      playCurrent()
    } else {
      audioElement.pause()
    }
  }

  async function nextTrack() {
    if (!queue.value.length) {
      return
    }
    if (loopMode.value === 'single') {
      await playCurrent()
      return
    }
    currentIndex.value = currentIndex.value < queue.value.length - 1 ? currentIndex.value + 1 : 0
    await playCurrent()
  }

  async function previousTrack() {
    if (!queue.value.length) {
      return
    }
    if (audioElement && audioElement.currentTime > 5) {
      audioElement.currentTime = 0
      return
    }
    currentIndex.value = currentIndex.value > 0 ? currentIndex.value - 1 : queue.value.length - 1
    await playCurrent()
  }

  async function jumpTo(index) {
    currentIndex.value = index
    await playCurrent()
  }

  function clearQueue() {
    queue.value = []
    currentIndex.value = -1
    currentTime.value = 0
    duration.value = 0
    status.value = 'idle'
    if (audioElement) {
      audioElement.pause()
      audioElement.removeAttribute('src')
      audioElement.load()
    }
    persist()
  }

  async function handleEnded() {
    await nextTrack()
  }

  function seekTo(value) {
    if (!audioElement) {
      return
    }
    audioElement.currentTime = value
    currentTime.value = value
  }

  function removeAt(index) {
    const removingCurrent = index === currentIndex.value
    queue.value.splice(index, 1)

    if (!queue.value.length) {
      clearQueue()
      return
    }

    if (index < currentIndex.value) {
      currentIndex.value -= 1
    } else if (removingCurrent) {
      currentIndex.value = Math.min(currentIndex.value, queue.value.length - 1)
      playCurrent()
    }

    persist()
  }

  function moveItem(index, direction) {
    const target = index + direction
    if (target < 0 || target >= queue.value.length) {
      return
    }
    const nextQueue = [...queue.value]
    const [item] = nextQueue.splice(index, 1)
    nextQueue.splice(target, 0, item)
    queue.value = nextQueue

    if (currentIndex.value === index) {
      currentIndex.value = target
    } else if (currentIndex.value === target) {
      currentIndex.value = index
    }

    persist()
  }

  function toggleLoopMode() {
    loopMode.value = loopMode.value === 'queue' ? 'single' : 'queue'
    uiStore.pushToast(loopMode.value === 'single' ? '单曲循环已开启' : '顺序循环已开启')
  }

  return {
    queue,
    currentIndex,
    currentTrack,
    status,
    currentTime,
    duration,
    queueOpen,
    loopMode,
    errorMessage,
    bindAudio,
    playFromList,
    playTrack,
    enqueue,
    togglePlayback,
    nextTrack,
    previousTrack,
    jumpTo,
    clearQueue,
    seekTo,
    removeAt,
    moveItem,
    toggleLoopMode,
  }
})
