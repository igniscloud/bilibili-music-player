# Review Report

## 结论

- 存在阻塞性交付问题。
- 主要阻塞点是核心播放链路在正式部署站点上不可用，直接导致首页快捷进入、搜索结果播放、详情页播放、全局播放器控制等核心能力无法通过验收。

## Findings

### 1. High: 正式站点的音频播放链路实际不可用，核心播放功能阻塞交付

- Severity: High
- Impact: 首页推荐播放、搜索结果播放、详情页播放、全局播放器的播放/暂停/上一首/下一首/拖动进度/循环模式都无法满足验收，因为音频资源没有被正确加载。
- Code refs:
  - [bilibili-music-v2/services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/bilibili-music-v2/services/api/src/lib.rs:745)
  - [bilibili-music-v2/services/web/src/stores/player.js](/home/hy/workplace/opensource/bilibili-music-v2/bilibili-music-v2/services/web/src/stores/player.js:94)
  - [bilibili-music-v2/services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/bilibili-music-v2/services/api/src/lib.rs:217)
- Why this is a bug:
  - `track_detail` 返回的 `stream_url` 是 `"/tracks/{bvid}/stream?cid=..."`，没有带部署时实际暴露的 `/api` 前缀。
  - 前端播放器直接把 `track.stream_url` 赋给 `audioElement.src`，因此浏览器实际请求的是 `https://prj-...igniscloud.app/tracks/...`，而不是 `https://prj-...igniscloud.app/api/tracks/...`。
  - Playwright 实测桌面端与移动端两次播放尝试都拿到了 `200 text/html`，同时 `audio.error.code = 4`、`networkState = 3`，说明播放器拿到的是站点 HTML 而不是音频流。
  - 即使手工改成正确的 `/api/tracks/.../stream`，线上接口当前仍返回 `502`，说明部署环境里的取流代理本身也还没打通。
- Repro:
  1. 打开 `https://prj-cc9a2da5d147cfb7.igniscloud.app`
  2. 点击首页 `立即开听`，或在搜索页点击任一 `播放`
  3. 观察全局播放器没有进入可播放状态
  4. 检查音频地址会落到 `/tracks/...`，返回 `200 text/html`
  5. 再请求 `/api/tracks/BV1N8DLB1EdH/stream?cid=37338611895`，线上返回 `502`
- Playwright evidence:
  - `/tmp/bilibili-music-review-screens/desktop-play-attempt.png`
  - `/tmp/bilibili-music-review-screens/mobile-play-attempt.png`
- Suggested fix direction:
  - 后端先把 `stream_url` 修正为 `/api/tracks/{bvid}/stream?cid=...`，或返回绝对 API URL。
  - 然后单独排查线上 `handle_track_stream` / `resolve_stream` 的 502，确认 Ignis 运行环境下 B 站音频代理能返回真实音频流后，再回归播放器。

### 2. Medium: “无搜索结果”验收场景在正式站点上不可达，空状态设计没有落到真实行为

- Severity: Medium
- Impact: 测试计划要求“输入无结果关键词时，应展示明确空状态，并提供返回首页或重新搜索入口”，但正式站点对明显无意义的关键词仍然展示 18 条无关结果，用户拿不到空状态反馈。
- Code refs:
  - [bilibili-music-v2/services/web/src/pages/SearchPage.vue](/home/hy/workplace/opensource/bilibili-music-v2/bilibili-music-v2/services/web/src/pages/SearchPage.vue:91)
  - [bilibili-music-v2/services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/bilibili-music-v2/services/api/src/lib.rs:185)
- Why this is a bug:
  - 前端只有在 `!result.items.length` 时才展示空状态。
  - 但正式部署的 `/api/search?q=__review_no_result_query_9f1c2f6a7b__` 仍返回 18 条明显不相关内容，导致空状态分支不可达。
- Repro:
  1. 打开搜索页
  2. 搜索 `__review_no_result_query_9f1c2f6a7b__`
  3. 页面继续显示 18 条结果，而不是 `还没有结果`
- Playwright evidence:
  - `/tmp/bilibili-music-review-screens/desktop-empty-search.png`
- Suggested fix direction:
  - 后端需要对上游搜索结果做最基本的相关性兜底，或在结果明显不匹配时主动返回空列表。
  - 如果业务上接受“B 站永远有兜底结果”，那 PRD、设计稿和测试计划都需要同步改掉“无结果空状态”这条承诺。

## Verified

- 使用 Playwright server `http://127.0.0.1:3900`，以兼容版本客户端连接并完成正式部署站点的桌面端与移动端回归。
- 首页可访问，品牌、搜索框、收藏入口、播放器入口在桌面端可见；移动端导航与搜索可见。
- 搜索 `周杰伦` 在桌面端与移动端都能展示结果列表。
- 队列管理在桌面端可用：加入两首、打开队列、调序、删除、清空都通过。
- 登录引导可见；Hosted Login 页面可打开，并能看到 Google 文案/入口。
- 已产出截图，目录为 `/tmp/bilibili-music-review-screens`。

## Testing Gaps

- 没有可用的 Google 测试账号或现成已登录会话，因此无法完成“登录成功 -> 刷新保持登录 -> 收藏持久化 -> 退出登录”的闭环验收。
- 由于核心播放链路阻塞，`test_plan.md` 中依赖真实音频播放成功的用例未能通过，包括播放控制、进度拖动、切页不中断、循环模式行为验证。

## Test Artifacts

- Playwright 结果摘要：`/tmp/bilibili-music-review-results.json`
- 截图：
  - `/tmp/bilibili-music-review-screens/desktop-home.png`
  - `/tmp/bilibili-music-review-screens/desktop-play-attempt.png`
  - `/tmp/bilibili-music-review-screens/desktop-after-reload.png`
  - `/tmp/bilibili-music-review-screens/desktop-search-results.png`
  - `/tmp/bilibili-music-review-screens/desktop-queue-before-move.png`
  - `/tmp/bilibili-music-review-screens/desktop-queue-cleared.png`
  - `/tmp/bilibili-music-review-screens/desktop-empty-search.png`
  - `/tmp/bilibili-music-review-screens/desktop-login-guide.png`
  - `/tmp/bilibili-music-review-screens/desktop-hosted-login.png`
  - `/tmp/bilibili-music-review-screens/mobile-home.png`
  - `/tmp/bilibili-music-review-screens/mobile-search-results.png`
  - `/tmp/bilibili-music-review-screens/mobile-play-attempt.png`
  - `/tmp/bilibili-music-review-screens/mobile-login-prompt.png`
