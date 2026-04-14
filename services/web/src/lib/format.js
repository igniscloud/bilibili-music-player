export function formatDuration(value) {
  const total = Math.max(0, Math.floor(Number(value || 0)))
  const hours = Math.floor(total / 3600)
  const minutes = Math.floor((total % 3600) / 60)
  const seconds = total % 60

  if (hours > 0) {
    return [hours, minutes, seconds]
      .map((item) => String(item).padStart(2, '0'))
      .join(':')
  }

  return [minutes, seconds].map((item) => String(item).padStart(2, '0')).join(':')
}

export function formatCount(value) {
  const count = Number(value || 0)
  if (count >= 100000000) {
    return `${(count / 100000000).toFixed(1)} 亿`
  }
  if (count >= 10000) {
    return `${(count / 10000).toFixed(1)} 万`
  }
  return `${count}`
}

export function trackKey(track) {
  return `${track.bvid}:${track.cid || 0}`
}
