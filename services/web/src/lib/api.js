const API_BASE = '/api'

async function request(path, options = {}) {
  const response = await fetch(`${API_BASE}${path}`, {
    credentials: 'include',
    ...options,
    headers: {
      ...(options.body ? { 'content-type': 'application/json' } : {}),
      ...options.headers,
    },
  })

  const text = await response.text()
  const payload = text ? JSON.parse(text) : null

  if (!response.ok) {
    throw new Error(payload?.error || payload?.message || '请求失败')
  }

  return payload
}

export const api = {
  getHome() {
    return request('/home')
  },
  search(query, page = 1) {
    return request(`/search?q=${encodeURIComponent(query)}&page=${page}`)
  },
  getTrack(bvid, cid) {
    const cidQuery = cid ? `&cid=${cid}` : ''
    return request(`/track-detail?bvid=${encodeURIComponent(bvid)}${cidQuery}`)
  },
  getSession() {
    return request('/me')
  },
  getFavorites() {
    return request('/favorites')
  },
  addFavorite(track) {
    return request('/favorites', {
      method: 'POST',
      body: JSON.stringify(track),
    })
  },
  removeFavorite(bvid, cid) {
    return request(`/favorites/${encodeURIComponent(bvid)}?cid=${cid}`, {
      method: 'DELETE',
    })
  },
  logout() {
    return request('/logout', { method: 'POST' })
  },
  authStartUrl(returnTo = '/favorites') {
    return `${API_BASE}/auth/start?return_to=${encodeURIComponent(returnTo)}`
  },
}
