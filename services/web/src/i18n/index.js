import { createI18n } from 'vue-i18n'

const messages = {
  'zh-CN': {
    app: {
      name: 'B 站音乐',
      subtitle: '基于 B 站音源的连续播放站点',
    },
    nav: {
      home: '首页',
      favorites: '收藏',
      searchPlaceholder: '搜歌曲、投稿标题、UP 主',
      loading: '读取中',
      signIn: 'Google 登录',
      logout: '退出',
      signedIn: '已登录',
    },
    actions: {
      play: '播放',
      pause: '暂停',
      next: '下一首',
      previous: '上一首',
      queue: '加入队列',
      queued: '已加入队列',
      favorite: '收藏',
      unfavorite: '取消收藏',
      retry: '重试',
      clear: '清空',
      goHome: '回首页',
      viewDetail: '查看详情',
      startLogin: '继续登录',
      openQueue: '播放队列',
      close: '关闭',
    },
    home: {
      title: '现在听什么',
      subtitle: '从 B 站热门音源里直接开始',
      heroLabel: '今日主推',
      explore: '立即开听',
      queueHint: '支持加入队列，边找边播',
      suggestions: '常用搜索',
    },
    search: {
      title: '搜索结果',
      emptyTitle: '还没有结果',
      emptyDescription: '换一个歌名、UP 主或作品关键词试试。',
      recent: '试试这些方向',
    },
    track: {
      title: '播放详情',
      pages: '分 P 列表',
      source: '源站打开',
      preview: '音频规格',
      details: '作品说明',
      suggestions: '继续发现',
    },
    favorites: {
      title: '我的收藏',
      subtitle: '登录后快速回听喜欢的 B 站音源',
      emptyTitle: '收藏夹还是空的',
      emptyDescription: '先去首页或搜索里找几首喜欢的，之后就能随时回来继续听。',
    },
    login: {
      title: '登录后解锁收藏',
      subtitle: '使用 Ignis 托管的 Google 登录，站点只接入官方支持的 ignis_login 链路。',
      benefitTitle: '登录后你能做什么',
      benefit1: '收藏喜欢的音源并在任意设备回听',
      benefit2: '在跳页后继续保持当前上下文',
      benefit3: '后续可扩展更多个性化能力',
      unavailable: '当前环境未注入 Ignis 登录密钥，部署后即可生效。',
    },
    states: {
      loading: '正在加载',
      noQueue: '还没有加入任何音源',
      queueDescription: '从首页推荐或搜索结果里加入队列，播放器会一直跟着你。',
      playerIdle: '还没有开始播放',
      networkError: '请求失败，请稍后重试',
      authRequired: '请先登录后再收藏',
      authError: '登录过程出现问题',
    },
  },
}

export default createI18n({
  legacy: false,
  locale: 'zh-CN',
  fallbackLocale: 'zh-CN',
  messages,
})
