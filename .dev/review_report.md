# Review Report

## Findings

- 无关键 findings。
- 本次复审范围内，上次两个主要问题都已关闭，且未发现新的高严重度问题。

## Re-review Conclusion

- 不再发现阻塞性交付问题。
- 上次的核心阻塞项“播放链路不可用”已经关闭。
- 本次复审未发现新的 High severity 问题；当前剩余的是测试覆盖缺口，而不是已复现的交付阻塞。

## Closed Issues

### 1. Closed: 播放地址 `/api` 前缀问题已修复，正式站点播放链路恢复

- Previous status: High / blocking
- Current result:
  - 代码侧已经统一通过 `normalizeStreamUrl()` 归一化播放地址，避免遗漏 `/api` 前缀。
  - `track_detail` 现在返回 `stream_url: "/api/track-stream?..."`
  - Playwright 复测桌面端和移动端点击播放后，音频元素都进入可播放状态：`paused=false`、`readyState=4`、`networkState=1`、`errorCode=null`
  - 页面内对流地址发起 `fetch`，实测返回 `206`，`content-type: video/mp4`
- Code refs:
  - [services/web/src/stores/player.js](/home/hy/workplace/opensource/bilibili-music-v2/services/web/src/stores/player.js:8)
  - [services/web/src/stores/player.js](/home/hy/workplace/opensource/bilibili-music-v2/services/web/src/stores/player.js:94)
  - [services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/services/api/src/lib.rs:795)
  - [services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/services/api/src/lib.rs:1593)
- Deploy verification:
  - `GET /api/track-detail?bvid=BV1N8DLB1EdH&cid=37338611895` 返回 `200`
  - `GET /api/track-stream?bvid=BV1N8DLB1EdH&cid=37338611895` 在 `Range: bytes=0-0` 下返回 `206 video/mp4`
- Note:
  - 开发声明里提到的 `track_detail` / `track_stream` 仍 `502`，与当前正式部署结果不一致。
  - 旧路由 `/api/tracks/:bvid`、`/api/tracks/:bvid/stream` 仍可能返回 `502`，但当前前端实现已切换到 `/api/track-detail` 和 `/api/track-stream`，因此这不再构成当前交付阻塞。
- Playwright evidence:
  - `/tmp/bilibili-music-recheck-screens/desktop-play-attempt.png`
  - `/tmp/bilibili-music-recheck-screens/mobile-play-attempt.png`

### 2. Closed: 无搜索结果空状态已修复

- Previous status: Medium
- Current result:
  - `GET /api/search?q=__review_no_result_query_9f1c2f6a7b__` 现在返回 `{"total":0,"items":[]}`
  - Playwright 复测搜索该关键词后，页面成功出现 `还没有结果` 空状态，并显示 `回首页` 操作按钮。
- Code refs:
  - [services/web/src/pages/SearchPage.vue](/home/hy/workplace/opensource/bilibili-music-v2/services/web/src/pages/SearchPage.vue:91)
- Playwright evidence:
  - `/tmp/bilibili-music-recheck-screens/desktop-empty-state.png`

### 3. Closed: 仓库结构已从嵌套目录收敛到根目录，路径更合理

- Current result:
  - 项目主体现在直接位于仓库根目录，`ignis.hcl`、`README.md`、`services/api`、`services/web` 都在顶层。
  - 相比上次需要在 `bilibili-music-v2/` 子目录中继续深入，当前结构更符合 Ignis 双 service 项目的常规布局，也更利于构建、部署和审查。
- Code refs:
  - [ignis.hcl](/home/hy/workplace/opensource/bilibili-music-v2/ignis.hcl:1)
  - [README.md](/home/hy/workplace/opensource/bilibili-music-v2/README.md:1)

### 4. Closed: 收藏表初始化问题在当前复审范围内未再复现

- Current result:
  - `ensure_schema()` 已改为直接执行 `create table if not exists favorites`，并对补列的 `duplicate column` 做兼容处理。
  - 未登录访问 `GET /api/favorites` 现在稳定返回 `401`，而不是初始化失败导致的 `500`
  - Playwright 访问 `/favorites` 页面时，页面正常展示登录引导，不存在首屏报错或崩溃
- Code refs:
  - [services/api/src/lib.rs](/home/hy/workplace/opensource/bilibili-music-v2/services/api/src/lib.rs:562)
  - [services/web/src/pages/FavoritesPage.vue](/home/hy/workplace/opensource/bilibili-music-v2/services/web/src/pages/FavoritesPage.vue:28)
- Playwright evidence:
  - `/tmp/bilibili-music-recheck-screens/desktop-favorites-login.png`

## Verified

- 读取并复核了当前根目录结构、`ignis.hcl`、`README.md`、前端播放器/搜索/收藏相关实现，以及 API 路由实现。
- 复测了正式部署站点：
  - `GET /api/search?q=__review_no_result_query_9f1c2f6a7b__` -> `200` 且空列表
  - `GET /api/track-detail?...` -> `200`
  - `GET /api/track-stream?...` -> `206 video/mp4`
  - `GET /api/favorites`（未登录）-> `401`
- 使用 Playwright server `http://127.0.0.1:3900` 对正式站点进行了桌面端和移动端复核，并产出截图。
- Playwright 复核内容：
  - 首页进入并触发播放
  - 播放链路实际是否成功
  - 搜索无结果空状态
  - 收藏页初始化与登录提示

## Residual Risks / Gaps

- 本次没有 Google 测试账号或现成登录态，因此未复测“登录成功 -> 收藏写入 -> 刷新保持登录 -> 退出登录”完整闭环。
- 本次复审聚焦上次 findings 和开发声明的修复项，没有重新完整覆盖 `test_plan.md` 的所有非相关用例。

## Test Artifacts

- Playwright 结果摘要：`/tmp/bilibili-music-recheck-results.json`
- 截图：
  - `/tmp/bilibili-music-recheck-screens/desktop-home.png`
  - `/tmp/bilibili-music-recheck-screens/desktop-play-attempt.png`
  - `/tmp/bilibili-music-recheck-screens/desktop-empty-state.png`
  - `/tmp/bilibili-music-recheck-screens/desktop-favorites-login.png`
  - `/tmp/bilibili-music-recheck-screens/mobile-play-attempt.png`
