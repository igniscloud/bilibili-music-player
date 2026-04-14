# B 站音乐

基于 Ignis 的双 service 音乐播放网站，使用 B 站音源，支持 Google 登录，并按中英双语方向组织前端文案。

## 在线地址

- Web: `https://bilibili-music-player.igniscloud.app`
- API: `https://bilibili-music-player.igniscloud.app/api`

英文说明见 [README.md](./README.md)。

## 技术栈

- `services/web`: Vue 3 + Vite + vue-router + Pinia + vue-i18n + Tailwind CSS v4
- `services/api`: Ignis `http` service，负责 B 站搜索、详情、收藏、登录与音频代理

## 开发工作流

- 本项目按 IgnisCloud 的 `web-fullstack-workflow` skill 工作流开发：
  `https://github.com/igniscloud/web-fullstack-workflow`
- 部署平台使用 Ignis：
  `https://github.com/igniscloud/ignis`

## 功能特性

- 使用 B 站音源进行搜索、播放和连续收听
- 支持 Google 登录与收藏能力
- 前端使用 `vue-i18n`，按中文 / English 双语方向组织文案
- 使用 Ignis 双 service 结构进行前后端构建与部署

## 本地构建

在项目目录执行：

```bash
ignis service check --service api
ignis service build --service api
ignis service build --service web
```

单独验证：

```bash
cargo check --manifest-path services/api/Cargo.toml --target wasm32-wasip2
npm install --prefix services/web
npm run build --prefix services/web
```

## 当前说明

- 登录相关密钥由 Ignis 部署环境注入，本地环境不会自动提供 `IGNIS_LOGIN_CLIENT_ID` / `IGNIS_LOGIN_CLIENT_SECRET`
- Web 与 API 统一挂载在同一个域名下，API 前缀为 `/api`
