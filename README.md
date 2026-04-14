# B 站音乐

基于 Ignis 的双 service 项目：

- `services/web`：Vue 3 + Vite + vue-router + Pinia + vue-i18n + Tailwind CSS v4
- `services/api`：Ignis `http` service，负责 B 站搜索聚合、详情、收藏、登录与音频代理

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

## 已发布版本

- 前端：`v1776153281385-8597f9bda65c`
- API：`v1776153789935-a3b8e8007ed6`

## 已部署地址

- Web: `https://prj-cc9a2da5d147cfb7.igniscloud.app`
- API: `https://prj-cc9a2da5d147cfb7.igniscloud.app/api`

## 当前已确认

- 首页聚合：`GET /api/home` 可用
- 搜索：`GET /api/search?q=...` 可用
- 登录入口：`GET /api/auth/start` 可跳转到 IgnisCloud ID Hosted Login
- 收藏持久化：已接入 SQLite 与 Google 登录链路

## 当前风险

- `GET /api/tracks/:bvid` 与 `/api/tracks/:bvid/stream` 在线上仍会返回 `502`，说明 B 站详情/取流链路在当前 Ignis 运行环境下还需要继续排查。
- 本地环境不会自动注入 `IGNIS_LOGIN_CLIENT_ID` / `IGNIS_LOGIN_CLIENT_SECRET`；Google 登录以部署环境为准。
