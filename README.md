# Bilibili Music

An Ignis-based dual-service music website powered by Bilibili audio sources, with Google login and frontend copy organized for Chinese and English support.

## Live URLs

- Web: `https://bilibili-music-player.igniscloud.app`
- API: `https://bilibili-music-player.igniscloud.app/api`

For the Chinese version, see [README.zh-CN.md](./README.zh-CN.md).

## Stack

- `services/web`: Vue 3 + Vite + vue-router + Pinia + vue-i18n + Tailwind CSS v4
- `services/api`: Ignis `http` service for Bilibili search, track detail, favorites, login, and audio proxy

## Development Workflow

- This project is developed with the IgnisCloud `web-fullstack-workflow` skill workflow:
  `https://github.com/igniscloud/web-fullstack-workflow`
- The deployment platform is Ignis:
  `https://github.com/igniscloud/ignis`

## Features

- Search, play, and continuously listen using Bilibili-powered audio sources
- Google login and favorites support
- Frontend copy organized with `vue-i18n` for Chinese / English support
- Full-stack build and deployment through an Ignis dual-service architecture

## Local Build

Run these commands from the project root:

```bash
ignis service check --service api
ignis service build --service api
ignis service build --service web
```

Extra validation:

```bash
cargo check --manifest-path services/api/Cargo.toml --target wasm32-wasip2
npm install --prefix services/web
npm run build --prefix services/web
```

## Notes

- Login secrets are injected by the Ignis deployment environment; local development does not automatically provide `IGNIS_LOGIN_CLIENT_ID` or `IGNIS_LOGIN_CLIENT_SECRET`
- Web and API share the same host, with the API exposed under `/api`
