project = {
  "name" = "bilibili-music-v2"
}
listeners = [
  {
    "name" = "public"
    "protocol" = "http"
  }
]
exposes = [
  {
    "name" = "api"
    "listener" = "public"
    "service" = "api"
    "binding" = "http"
    "path" = "/api"
  },
  {
    "name" = "web"
    "listener" = "public"
    "service" = "web"
    "binding" = "frontend"
    "path" = "/"
  }
]
services = [
  {
    "name" = "api"
    "kind" = "http"
    "path" = "services/api"
    "bindings" = [
      {
        "name" = "http"
        "kind" = "http"
      }
    ]
    "http" = {
      "component" = "target/wasm32-wasip2/release/api.wasm"
      "base_path" = "/"
    }
    "frontend" = null
    "ignis_login" = {
      "display_name" = "B 站音乐"
      "redirect_path" = "/auth/callback"
      "providers" = ["google"]
    }
    "sqlite" = {
      "enabled" = true
    }
    "resources" = {
      "cpu_time_limit_ms" = 5000
      "memory_limit_bytes" = 134217728
    }
  },
  {
    "name" = "web"
    "kind" = "frontend"
    "path" = "services/web"
    "bindings" = [
      {
        "name" = "frontend"
        "kind" = "frontend"
      }
    ]
    "http" = null
    "frontend" = {
      "build_command" = ["npm", "run", "build"]
      "output_dir" = "dist"
      "spa_fallback" = true
    }
    "ignis_login" = null
  }
]
