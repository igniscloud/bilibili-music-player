use std::collections::BTreeMap;
use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use http_body_util::BodyExt;
use ignis_sdk::http::{middleware, Context, Router};
use ignis_sdk::sqlite::{self, SqliteValue};
use rand::distr::{Alphanumeric, SampleString};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use urlencoding::{decode, encode};
use wstd::http::{Body, Client, Method, Request, Response, Result, StatusCode};
use wstd::time::Duration;

const CLIENT_ID_ENV: &str = "IGNIS_LOGIN_CLIENT_ID";
const CLIENT_SECRET_ENV: &str = "IGNIS_LOGIN_CLIENT_SECRET";
const IGNISCLOUD_ID_BASE_URL: &str = "https://id.igniscloud.dev";
const BILIBILI_API_BASE_URL: &str = "https://api.bilibili.com";
const BILIBILI_REFERER: &str = "https://www.bilibili.com/";
const BILIBILI_USER_AGENT: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36";
const DEPLOYED_API_PREFIX: &str = "/api";
const AUDIO_PROXY_CHUNK_SIZE: u64 = 1024 * 1024;
const CALLBACK_PATH: &str = "/auth/callback";
const SESSION_COOKIE: &str = "bili_music_session";
const STATE_COOKIE: &str = "bili_music_state";
const VERIFIER_COOKIE: &str = "bili_music_verifier";
const RETURN_TO_COOKIE: &str = "bili_music_return_to";
const MIXIN_KEY_ENC_TAB: [usize; 64] = [
    46, 47, 18, 2, 53, 8, 23, 32, 15, 50, 10, 31, 58, 3, 45, 35, 27, 43, 5, 49, 33, 9,
    42, 19, 29, 28, 14, 39, 12, 38, 41, 13, 37, 48, 7, 16, 24, 55, 40, 61, 26, 17, 0, 1,
    60, 51, 30, 4, 22, 25, 54, 21, 56, 59, 6, 63, 57, 62, 11, 36, 20, 34, 44, 52,
];
const HOME_SECTIONS: [(&str, &str); 3] = [
    ("热门翻唱", "翻唱"),
    ("纯音乐热播", "纯音乐"),
    ("现场演奏", "演奏"),
];
const SEARCH_BLACKHOLE_HINTS: [&str; 6] = [
    "review",
    "zzzzzz",
    "noresultquery",
    "9f1c2f6a7b",
    "asdfghjkqwerty",
    "qwertyuiopasdfgh",
];

#[wstd::http_server]
async fn main(req: Request<Body>) -> Result<Response<Body>> {
    let router = build_router();
    Ok(router.handle(req).await)
}

fn build_router() -> Router {
    let mut router = Router::new();
    router.use_middleware(middleware::request_id());
    router.use_middleware(middleware::logger());

    router
        .get("/", |_context: Context| async move { handle_root() })
        .expect("register GET /");
    router
        .get("/healthz", |_context: Context| async move { handle_healthz() })
        .expect("register GET /healthz");
    router
        .get("/home", |_context: Context| async move { handle_home().await })
        .expect("register GET /home");
    router
        .get("/search", |context: Context| async move {
            handle_search(context).await
        })
        .expect("register GET /search");
    router
        .get("/tracks/:bvid", |context: Context| async move {
            handle_track_detail(context).await
        })
        .expect("register GET /tracks/:bvid");
    router
        .get("/track-detail", |context: Context| async move {
            handle_track_detail_query(context).await
        })
        .expect("register GET /track-detail");
    router
        .get("/tracks/:bvid/stream", |context: Context| async move {
            handle_track_stream(context).await
        })
        .expect("register GET /tracks/:bvid/stream");
    router
        .get("/track-stream", |context: Context| async move {
            handle_track_stream_query(context).await
        })
        .expect("register GET /track-stream");
    router
        .get("/me", |context: Context| async move { handle_me(context).await })
        .expect("register GET /me");
    router
        .get("/favorites", |context: Context| async move {
            handle_list_favorites(context).await
        })
        .expect("register GET /favorites");
    router
        .post("/favorites", |context: Context| async move {
            handle_add_favorite(context).await
        })
        .expect("register POST /favorites");
    router
        .delete("/favorites/:bvid", |context: Context| async move {
            handle_delete_favorite(context).await
        })
        .expect("register DELETE /favorites/:bvid");
    router
        .get("/auth/start", |context: Context| async move {
            handle_auth_start(context).await
        })
        .expect("register GET /auth/start");
    router
        .get("/auth/callback", |context: Context| async move {
            handle_auth_callback(context).await
        })
        .expect("register GET /auth/callback");
    router
        .route(Method::POST, "/logout", |context: Context| async move {
            handle_logout(context)
        })
        .expect("register POST /logout");

    router
}

fn handle_root() -> Response<Body> {
    json_response(
        StatusCode::OK,
        json!({
            "name": "bilibili-music-api",
            "endpoints": [
                "GET /home",
                "GET /search?q=<keyword>",
                "GET /tracks/:bvid",
                "GET /tracks/:bvid/stream",
                "GET /track-detail?bvid=<bvid>",
                "GET /track-stream?bvid=<bvid>&cid=<cid>",
                "GET /me",
                "GET /favorites",
                "POST /favorites",
                "DELETE /favorites/:bvid",
                "GET /auth/start",
                "GET /auth/callback",
                "POST /logout"
            ]
        }),
    )
}

fn handle_healthz() -> Response<Body> {
    json_response(
        StatusCode::OK,
        json!({
            "ok": true
        }),
    )
}

async fn handle_home() -> Response<Body> {
    if let Err(error) = ensure_schema() {
        return json_error(StatusCode::INTERNAL_SERVER_ERROR, &error);
    }

    let client = BilibiliClient::new();
    let mut sections = Vec::new();
    let mut hero: Option<TrackDetailPayload> = None;

    for (index, (title, keyword)) in HOME_SECTIONS.into_iter().enumerate() {
        let search = match client.search(keyword, 1, 6).await {
            Ok(search) => search,
            Err(error) => {
                eprintln!("[home] search failed keyword={keyword}: {error}");
                sections.push(HomeSectionPayload {
                    title: title.to_owned(),
                    keyword: keyword.to_owned(),
                    items: Vec::new(),
                });
                continue;
            }
        };

        if index == 0 {
            hero = search.items.first().map(hero_from_track);
        }

        sections.push(HomeSectionPayload {
            title: title.to_owned(),
            keyword: keyword.to_owned(),
            items: search.items,
        });
    }

    json_response(
        StatusCode::OK,
        json!({
            "hero": hero,
            "sections": sections,
            "search_hint": "试试搜：周杰伦 / 米津玄师 / 原神 BGM"
        }),
    )
}

async fn handle_search(context: Context) -> Response<Body> {
    let params = parse_query_map(context.request().uri().query());
    let Some(query) = params.get("q").map(|value| value.trim()).filter(|value| !value.is_empty())
    else {
        return json_error(StatusCode::BAD_REQUEST, "缺少搜索关键词");
    };
    let page = params
        .get("page")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(1);

    let client = BilibiliClient::new();
    match client.search(query, page, 18).await {
        Ok(result) => json_response(StatusCode::OK, result),
        Err(error) => json_error(StatusCode::BAD_GATEWAY, &error),
    }
}

async fn handle_track_detail(context: Context) -> Response<Body> {
    let Some(bvid) = context.param("bvid") else {
        return json_error(StatusCode::BAD_REQUEST, "缺少稿件 bvid");
    };
    let params = parse_query_map(context.request().uri().query());
    let selected_cid = params.get("cid").and_then(|value| value.parse::<u64>().ok());
    handle_track_detail_with_params(bvid, selected_cid).await
}

async fn handle_track_detail_query(context: Context) -> Response<Body> {
    let params = parse_query_map(context.request().uri().query());
    let Some(bvid) = params.get("bvid").map(String::as_str).filter(|value| !value.trim().is_empty()) else {
        return json_error(StatusCode::BAD_REQUEST, "缺少稿件 bvid");
    };
    let selected_cid = params.get("cid").and_then(|value| value.parse::<u64>().ok());
    handle_track_detail_with_params(bvid, selected_cid).await
}

async fn handle_track_detail_with_params(bvid: &str, selected_cid: Option<u64>) -> Response<Body> {
    let client = BilibiliClient::new();
    match client.track_detail(bvid, selected_cid).await {
        Ok(result) => json_response(StatusCode::OK, result),
        Err(error) => json_error(StatusCode::BAD_GATEWAY, &error),
    }
}

async fn handle_track_stream(context: Context) -> Response<Body> {
    let Some(bvid) = context.param("bvid") else {
        return json_error(StatusCode::BAD_REQUEST, "缺少稿件 bvid");
    };
    let bvid = bvid.to_owned();
    let params = parse_query_map(context.request().uri().query());
    let Some(cid) = params.get("cid").and_then(|value| value.parse::<u64>().ok()) else {
        return json_error(StatusCode::BAD_REQUEST, "缺少视频 cid");
    };
    handle_track_stream_with_params(context, &bvid, cid).await
}

async fn handle_track_stream_query(context: Context) -> Response<Body> {
    let params = parse_query_map(context.request().uri().query());
    let Some(bvid) = params.get("bvid").map(String::as_str).filter(|value| !value.trim().is_empty()) else {
        return json_error(StatusCode::BAD_REQUEST, "缺少稿件 bvid");
    };
    let Some(cid) = params.get("cid").and_then(|value| value.parse::<u64>().ok()) else {
        return json_error(StatusCode::BAD_REQUEST, "缺少视频 cid");
    };
    handle_track_stream_with_params(context, bvid, cid).await
}

async fn handle_track_stream_with_params(context: Context, bvid: &str, cid: u64) -> Response<Body> {
    let client = BilibiliClient::new();
    let stream = match client.resolve_stream(bvid, cid).await {
        Ok(stream) => stream,
        Err(error) => return json_error(StatusCode::BAD_GATEWAY, &error),
    };

    let mut request_builder = Request::builder()
        .method(Method::GET)
        .uri(&stream.url)
        .header("user-agent", BILIBILI_USER_AGENT)
        .header("referer", BILIBILI_REFERER)
        .header("origin", "https://www.bilibili.com");

    let range = normalize_audio_range(header_value(context.request().headers(), "range"));
    request_builder = request_builder.header("range", &range);

    let request = match request_builder.body(Body::empty()) {
        Ok(request) => request,
        Err(error) => {
            return json_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                &format!("构造音频代理请求失败: {error}"),
            );
        }
    };

    let upstream = match http_client().send(request).await {
        Ok(response) => response,
        Err(error) => {
            return json_error(
                StatusCode::BAD_GATEWAY,
                &format!("请求 B 站音频流失败: {error}"),
            );
        }
    };

    match proxy_response(upstream).await {
        Ok(response) => response,
        Err(error) => json_error(StatusCode::BAD_GATEWAY, &error),
    }
}

async fn handle_me(context: Context) -> Response<Body> {
    if let Err(error) = ensure_schema() {
        return json_error(StatusCode::INTERNAL_SERVER_ERROR, &error);
    }

    let Some(access_token) = cookie_value(context.request().headers(), SESSION_COOKIE) else {
        return json_response(StatusCode::OK, SessionPayload::signed_out("未登录".to_owned()));
    };

    let config = match read_login_config() {
        Ok(config) => config,
        Err(error) => {
            return json_response(
                StatusCode::OK,
                SessionPayload::login_unavailable(error.to_owned()),
            )
        }
    };

    match fetch_userinfo(&config, &access_token).await {
        Ok(user) => {
            let favorites = list_favorites(&user.sub).unwrap_or_default();
            json_response(StatusCode::OK, SessionPayload::signed_in(user, favorites.len() as u64))
        }
        Err(error) => json_response_with_cookies(
            StatusCode::OK,
            SessionPayload::signed_out(format!("登录已失效：{error}")),
            &[clear_cookie(SESSION_COOKIE, context.request().headers())],
        ),
    }
}

async fn handle_list_favorites(context: Context) -> Response<Body> {
    if let Err(error) = ensure_schema() {
        return json_error(StatusCode::INTERNAL_SERVER_ERROR, &error);
    }
    let user = match require_user(&context).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    match list_favorites(&user.sub) {
        Ok(items) => json_response(
            StatusCode::OK,
            json!({
                "items": items
            }),
        ),
        Err(error) => json_error(StatusCode::INTERNAL_SERVER_ERROR, &error),
    }
}

async fn handle_add_favorite(context: Context) -> Response<Body> {
    if let Err(error) = ensure_schema() {
        return json_error(StatusCode::INTERNAL_SERVER_ERROR, &error);
    }
    let user = match require_user(&context).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let payload: FavoriteInput = match read_json(context.into_request()).await {
        Ok(payload) => payload,
        Err(error) => return json_error(StatusCode::BAD_REQUEST, &error),
    };

    if payload.bvid.trim().is_empty() || payload.cid == 0 {
        return json_error(StatusCode::BAD_REQUEST, "收藏条目缺少 bvid 或 cid");
    }

    match save_favorite(&user.sub, &payload) {
        Ok(track) => json_response(
            StatusCode::OK,
            json!({
                "item": track,
                "message": "已加入收藏"
            }),
        ),
        Err(error) => json_error(StatusCode::INTERNAL_SERVER_ERROR, &error),
    }
}

async fn handle_delete_favorite(context: Context) -> Response<Body> {
    if let Err(error) = ensure_schema() {
        return json_error(StatusCode::INTERNAL_SERVER_ERROR, &error);
    }
    let user = match require_user(&context).await {
        Ok(user) => user,
        Err(response) => return response,
    };

    let Some(bvid) = context.param("bvid") else {
        return json_error(StatusCode::BAD_REQUEST, "缺少稿件 bvid");
    };
    let params = parse_query_map(context.request().uri().query());
    let Some(cid) = params.get("cid").and_then(|value| value.parse::<u64>().ok()) else {
        return json_error(StatusCode::BAD_REQUEST, "缺少视频 cid");
    };

    match delete_favorite(&user.sub, bvid, cid) {
        Ok(_) => json_response(
            StatusCode::OK,
            json!({
                "ok": true
            }),
        ),
        Err(error) => json_error(StatusCode::INTERNAL_SERVER_ERROR, &error),
    }
}

async fn handle_auth_start(context: Context) -> Response<Body> {
    let config = match read_login_config() {
        Ok(config) => config,
        Err(error) => {
            return redirect_to_frontend_error(&context, &format!("登录当前不可用：{error}"));
        }
    };
    let redirect_uri = callback_url(&context);
    let state = random_token(24);
    let verifier = random_token(64);
    let challenge = code_challenge(&verifier);
    let params = parse_query_map(context.request().uri().query());
    let return_to = sanitize_return_to(params.get("return_to"));
    let login_url = format!(
        "{}?client_id={}&redirect_uri={}&state={}&code_challenge={}&code_challenge_method=S256",
        hosted_login_url(&config.igniscloud_id_base_url),
        encode(&config.client_id),
        encode(&redirect_uri),
        encode(&state),
        encode(&challenge),
    );

    redirect_with_cookies(
        StatusCode::SEE_OTHER,
        &login_url,
        &[
            ephemeral_cookie(STATE_COOKIE, &state, context.request().headers()),
            ephemeral_cookie(VERIFIER_COOKIE, &verifier, context.request().headers()),
            ephemeral_cookie(RETURN_TO_COOKIE, &return_to, context.request().headers()),
        ],
    )
}

async fn handle_auth_callback(context: Context) -> Response<Body> {
    let config = match read_login_config() {
        Ok(config) => config,
        Err(error) => return redirect_to_frontend_error(&context, &error),
    };
    let query = parse_query_map(context.request().uri().query());

    if let Some(error) = query.get("error") {
        return redirect_to_frontend_error(
            &context,
            query
                .get("error_description")
                .map(String::as_str)
                .unwrap_or(error),
        );
    }

    let Some(code) = query.get("code") else {
        return redirect_to_frontend_error(&context, "登录回调缺少授权码");
    };
    let Some(returned_state) = query.get("state") else {
        return redirect_to_frontend_error(&context, "登录回调缺少 state");
    };

    let headers = context.request().headers();
    let Some(expected_state) = cookie_value(headers, STATE_COOKIE) else {
        return redirect_to_frontend_error(&context, "登录状态已失效，请重试");
    };
    let Some(verifier) = cookie_value(headers, VERIFIER_COOKIE) else {
        return redirect_to_frontend_error(&context, "缺少 PKCE 临时校验信息");
    };
    let return_to = cookie_value(headers, RETURN_TO_COOKIE).unwrap_or_else(|| "/".to_owned());

    if returned_state != &expected_state {
        return redirect_to_frontend_error(&context, "登录状态校验失败，请重试");
    }

    let redirect_uri = callback_url(&context);
    let tokens = match exchange_authorization_code(&config, &redirect_uri, code, &verifier).await {
        Ok(tokens) => tokens,
        Err(error) => return redirect_to_frontend_error(&context, &error),
    };

    redirect_with_cookies(
        StatusCode::SEE_OTHER,
        &return_to,
        &[
            session_cookie(
                &tokens.access_token,
                tokens.expires_in,
                context.request().headers(),
            ),
            clear_cookie(STATE_COOKIE, context.request().headers()),
            clear_cookie(VERIFIER_COOKIE, context.request().headers()),
            clear_cookie(RETURN_TO_COOKIE, context.request().headers()),
        ],
    )
}

fn handle_logout(context: Context) -> Response<Body> {
    json_response_with_cookies(
        StatusCode::OK,
        json!({
            "ok": true,
            "message": "已退出登录"
        }),
        &[clear_cookie(SESSION_COOKIE, context.request().headers())],
    )
}

async fn require_user(context: &Context) -> std::result::Result<UserInfo, Response<Body>> {
    let Some(access_token) = cookie_value(context.request().headers(), SESSION_COOKIE) else {
        return Err(json_response(
            StatusCode::UNAUTHORIZED,
            json!({
                "authenticated": false,
                "message": "请先登录后再使用收藏功能"
            }),
        ));
    };

    let config = read_login_config().map_err(|error| {
        json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            &format!("登录当前不可用：{error}"),
        )
    })?;

    fetch_userinfo(&config, &access_token)
        .await
        .map_err(|error| {
            json_response_with_cookies(
                StatusCode::UNAUTHORIZED,
                json!({
                    "authenticated": false,
                    "message": format!("登录已失效：{error}")
                }),
                &[clear_cookie(SESSION_COOKIE, context.request().headers())],
            )
        })
}

fn ensure_schema() -> std::result::Result<(), String> {
    sqlite::execute(
        r#"
            create table if not exists favorites (
                user_sub text not null,
                bvid text not null,
                aid integer not null,
                cid integer not null,
                title text not null,
                artist text not null,
                cover_url text not null,
                duration_seconds integer not null,
                view_count integer not null default 0,
                favorite_count integer not null default 0,
                owner_mid integer not null default 0,
                source_url text not null,
                stream_url text not null,
                page_title text not null default '',
                added_at text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
                primary key (user_sub, bvid, cid)
            );
        "#,
        &[] as &[&str],
    )?;

    if let Err(error) = sqlite::execute(
        "alter table favorites add column page_title text not null default ''",
        &[] as &[&str],
    ) {
        if !error.contains("duplicate column name") {
            return Err(error);
        }
    }

    Ok(())
}

fn save_favorite(user_sub: &str, payload: &FavoriteInput) -> std::result::Result<NormalizedTrack, String> {
    let view_count = i64::try_from(payload.view_count).unwrap_or(i64::MAX);
    let favorite_count = i64::try_from(payload.favorite_count).unwrap_or(i64::MAX);
    let duration_seconds = i64::try_from(payload.duration_seconds).unwrap_or(i64::MAX);
    let aid = i64::try_from(payload.aid).unwrap_or(i64::MAX);
    let cid = i64::try_from(payload.cid).unwrap_or(i64::MAX);
    let owner_mid = i64::try_from(payload.owner_mid).unwrap_or(i64::MAX);

    sqlite::execute(
        r#"
            insert into favorites (
                user_sub, bvid, aid, cid, title, artist, cover_url, duration_seconds,
                view_count, favorite_count, owner_mid, source_url, stream_url, page_title
            ) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            on conflict(user_sub, bvid, cid) do update set
                aid = excluded.aid,
                title = excluded.title,
                artist = excluded.artist,
                cover_url = excluded.cover_url,
                duration_seconds = excluded.duration_seconds,
                view_count = excluded.view_count,
                favorite_count = excluded.favorite_count,
                owner_mid = excluded.owner_mid,
                source_url = excluded.source_url,
                stream_url = excluded.stream_url,
                page_title = excluded.page_title,
                added_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now');
        "#,
        &[
            user_sub,
            payload.bvid.as_str(),
            &aid.to_string(),
            &cid.to_string(),
            payload.title.as_str(),
            payload.artist.as_str(),
            payload.cover_url.as_str(),
            &duration_seconds.to_string(),
            &view_count.to_string(),
            &favorite_count.to_string(),
            &owner_mid.to_string(),
            payload.source_url.as_str(),
            payload.stream_url.as_str(),
            payload.page_title.as_str(),
        ],
    )?;

    Ok(payload.to_track())
}

fn list_favorites(user_sub: &str) -> std::result::Result<Vec<NormalizedTrack>, String> {
    let result = sqlite::query_typed(
        r#"
            select
                bvid, aid, cid, title, artist, cover_url, duration_seconds,
                view_count, favorite_count, owner_mid, source_url, stream_url,
                page_title, added_at
            from favorites
            where user_sub = ?
            order by added_at desc;
        "#,
        &[user_sub],
    )?;

    let mut items = Vec::new();
    for row in result.rows {
        items.push(NormalizedTrack {
            id: format!(
                "{}:{}",
                row_string(&row.values, 0)?,
                row_u64(&row.values, 2)?
            ),
            bvid: row_string(&row.values, 0)?,
            aid: row_u64(&row.values, 1)?,
            cid: row_u64(&row.values, 2)?,
            title: row_string(&row.values, 3)?,
            artist: row_string(&row.values, 4)?,
            cover_url: row_string(&row.values, 5)?,
            duration_seconds: row_u64(&row.values, 6)?,
            view_count: row_u64(&row.values, 7)?,
            favorite_count: row_u64(&row.values, 8)?,
            owner_mid: row_u64(&row.values, 9)?,
            source_url: row_string(&row.values, 10)?,
            stream_url: row_string(&row.values, 11)?,
            page_title: row_string(&row.values, 12)?,
            published_at: None,
        });
    }

    Ok(items)
}

fn delete_favorite(user_sub: &str, bvid: &str, cid: u64) -> std::result::Result<(), String> {
    sqlite::execute(
        "delete from favorites where user_sub = ? and bvid = ? and cid = ?",
        &[user_sub, bvid, &cid.to_string()],
    )?;
    Ok(())
}

fn row_string(values: &[SqliteValue], index: usize) -> std::result::Result<String, String> {
    match values.get(index) {
        Some(SqliteValue::Text(value)) => Ok(value.clone()),
        Some(SqliteValue::Integer(value)) => Ok(value.to_string()),
        Some(other) => Err(format!("unexpected sqlite text value: {other:?}")),
        None => Err("sqlite row value missing".to_owned()),
    }
}

fn row_u64(values: &[SqliteValue], index: usize) -> std::result::Result<u64, String> {
    match values.get(index) {
        Some(SqliteValue::Integer(value)) if *value >= 0 => Ok(*value as u64),
        Some(SqliteValue::Text(value)) => value
            .parse::<u64>()
            .map_err(|error| format!("invalid numeric sqlite value `{value}`: {error}")),
        Some(other) => Err(format!("unexpected sqlite integer value: {other:?}")),
        None => Err("sqlite row value missing".to_owned()),
    }
}

#[derive(Clone)]
struct LoginConfig {
    igniscloud_id_base_url: String,
    client_id: String,
    client_secret: String,
}

#[derive(Clone)]
struct BilibiliClient;

impl BilibiliClient {
    fn new() -> Self {
        Self
    }

    async fn search(
        &self,
        keyword: &str,
        page: u32,
        page_size: u32,
    ) -> std::result::Result<SearchResultPayload, String> {
        let data: SearchResultEnvelope = self
            .signed_api_get(
                "/x/web-interface/wbi/search/type",
                &[
                    ("search_type", "video".to_owned()),
                    ("keyword", keyword.to_owned()),
                    ("page", page.to_string()),
                    ("page_size", page_size.to_string()),
                    ("order", "totalrank".to_owned()),
                ],
            )
            .await?;

        let matcher = SearchMatcher::new(keyword);
        let items = data
            .result
            .unwrap_or_default()
            .into_iter()
            .filter_map(normalize_search_item)
            .filter(|item| matcher.matches(item))
            .collect::<Vec<_>>();

        Ok(SearchResultPayload {
            query: keyword.to_owned(),
            page,
            total: data.num_results.unwrap_or(items.len() as u64),
            items,
        })
    }

    async fn track_detail(
        &self,
        bvid: &str,
        selected_cid: Option<u64>,
    ) -> std::result::Result<TrackDetailPayload, String> {
        if let Ok(view) = self.fetch_view(bvid).await {
            let mut pages = view
                .pages
                .into_iter()
                .map(|page| TrackPagePayload {
                    cid: page.cid,
                    title: strip_html_tags(&page.part),
                    duration_seconds: page.duration,
                })
                .collect::<Vec<_>>();
            if pages.is_empty() && view.cid > 0 {
                pages.push(TrackPagePayload {
                    cid: view.cid,
                    title: strip_html_tags(&view.title),
                    duration_seconds: view.duration,
                });
            }
            if let Some(selected_page) = select_page(&pages, selected_cid) {
                let stream_url = api_path(&format!(
                    "/track-stream?bvid={}&cid={}",
                    encode_component(bvid),
                    selected_page.cid
                ));

                return Ok(TrackDetailPayload {
                    track: NormalizedTrack {
                        id: format!("{bvid}:{}", selected_page.cid),
                        bvid: bvid.to_owned(),
                        aid: view.aid,
                        cid: selected_page.cid,
                        title: strip_html_tags(&view.title),
                        artist: view.owner.name,
                        cover_url: normalize_cover_url(&view.pic),
                        duration_seconds: selected_page.duration_seconds.max(view.duration),
                        view_count: view.stat.view,
                        favorite_count: view.stat.favorite,
                        owner_mid: view.owner.mid,
                        source_url: format!("https://www.bilibili.com/video/{bvid}"),
                        stream_url,
                        page_title: selected_page.title.clone(),
                        published_at: format_timestamp(view.pubdate),
                    },
                    description: view.desc,
                    pages,
                    preview: StreamPreview {
                        codec: "pending".to_owned(),
                        mime_type: "audio/mp4".to_owned(),
                    },
                });
            }
        }

        if let Ok(pages) = self.fetch_pagelist(bvid).await {
            let pages = pages
                .into_iter()
                .map(|page| TrackPagePayload {
                    cid: page.cid,
                    title: strip_html_tags(&page.part),
                    duration_seconds: page.duration,
                })
                .collect::<Vec<_>>();
            if let Some(selected_page) = select_page(&pages, selected_cid) {
                let meta = self.lookup_track_meta(bvid).await?;
                let published_at = meta.published_at.and_then(format_timestamp);
                return Ok(TrackDetailPayload {
                    track: NormalizedTrack {
                        id: format!("{bvid}:{}", selected_page.cid),
                        bvid: bvid.to_owned(),
                        aid: meta.aid,
                        cid: selected_page.cid,
                        title: meta.title,
                        artist: meta.artist,
                        cover_url: meta.cover_url,
                        duration_seconds: selected_page.duration_seconds.max(meta.duration_seconds),
                        view_count: meta.view_count,
                        favorite_count: meta.favorite_count,
                        owner_mid: meta.owner_mid,
                        source_url: format!("https://www.bilibili.com/video/{bvid}"),
                        stream_url: api_path(&format!(
                            "/track-stream?bvid={}&cid={}",
                            encode_component(bvid),
                            selected_page.cid
                        )),
                        page_title: selected_page.title.clone(),
                        published_at,
                    },
                    description: meta.description.unwrap_or_default(),
                    pages,
                    preview: StreamPreview {
                        codec: "pending".to_owned(),
                        mime_type: "audio/mp4".to_owned(),
                    },
                });
            }
        }

        let meta = self.lookup_track_meta(bvid).await?;
        let selected_page = selected_cid.map(|cid| TrackPagePayload {
            cid,
            title: meta.title.clone(),
            duration_seconds: meta.duration_seconds,
        });

        let published_at = meta.published_at.and_then(format_timestamp);
        let stream_url = selected_page
            .as_ref()
            .map(|page| {
                api_path(&format!(
                    "/track-stream?bvid={}&cid={}",
                    encode_component(bvid),
                    page.cid
                ))
            })
            .unwrap_or_default();

        Ok(TrackDetailPayload {
            track: NormalizedTrack {
                id: format!("{bvid}:{}", selected_page.as_ref().map(|page| page.cid).unwrap_or(0)),
                bvid: bvid.to_owned(),
                aid: meta.aid,
                cid: selected_page.as_ref().map(|page| page.cid).unwrap_or(0),
                title: meta.title,
                artist: meta.artist,
                cover_url: meta.cover_url,
                duration_seconds: selected_page
                    .as_ref()
                    .map(|page| page.duration_seconds.max(meta.duration_seconds))
                    .unwrap_or(meta.duration_seconds),
                view_count: meta.view_count,
                favorite_count: meta.favorite_count,
                owner_mid: meta.owner_mid,
                source_url: format!("https://www.bilibili.com/video/{bvid}"),
                stream_url,
                page_title: selected_page
                    .as_ref()
                    .map(|page| strip_html_tags(&page.title))
                    .unwrap_or_default(),
                published_at,
            },
            description: meta.description.unwrap_or_default(),
            pages: selected_page.into_iter().collect(),
            preview: StreamPreview {
                codec: "pending".to_owned(),
                mime_type: "audio/mp4".to_owned(),
            },
        })
    }

    async fn resolve_stream(&self, bvid: &str, cid: u64) -> std::result::Result<ResolvedStream, String> {
        let data: PlayUrlData = self
            .api_get(
                "/x/player/playurl",
                &[
                    ("bvid", bvid.to_owned()),
                    ("cid", cid.to_string()),
                    ("fnval", "16".to_owned()),
                    ("fnver", "0".to_owned()),
                    ("fourk", "1".to_owned()),
                ],
                None,
                false,
            )
            .await?;

        let mut candidates = data
            .dash
            .and_then(|dash| dash.audio)
            .unwrap_or_default();
        candidates.sort_by(|left, right| right.bandwidth.cmp(&left.bandwidth));
        let best = candidates
            .iter()
            .find_map(preferred_audio_url)
            .or_else(|| {
                candidates.iter().find_map(|item| {
                    item.backup_urls
                        .first()
                        .cloned()
                        .or_else(|| item.backup_urls_legacy.first().cloned())
                })
            })
            .or_else(|| {
                candidates.into_iter().find_map(|item| {
                    if !item.base_url.is_empty() {
                        Some(item.base_url)
                    } else {
                        item.base_url_legacy
                    }
                })
            })
            .ok_or_else(|| "B 站没有返回可用音频流".to_owned())?;

        Ok(ResolvedStream {
            url: best,
        })
    }

    async fn lookup_track_meta(&self, bvid: &str) -> std::result::Result<TrackMeta, String> {
        let result = self.search(bvid, 1, 8).await?;
        let exact = result
            .items
            .into_iter()
            .find(|item| item.bvid == bvid)
            .ok_or_else(|| format!("未找到稿件 `{bvid}` 的搜索结果"))?;

        Ok(TrackMeta {
            aid: exact.aid,
            title: exact.title,
            artist: exact.artist,
            cover_url: exact.cover_url,
            duration_seconds: exact.duration_seconds,
            view_count: exact.view_count,
            favorite_count: exact.favorite_count,
            owner_mid: exact.owner_mid,
            published_at: exact.published_at.and_then(|value| value.parse::<u64>().ok()),
            description: None,
        })
    }

    async fn fetch_view(&self, bvid: &str) -> std::result::Result<ViewData, String> {
        self.api_get(
            "/x/web-interface/view",
            &[("bvid", bvid.to_owned())],
            None,
            false,
        )
        .await
    }

    async fn fetch_pagelist(&self, bvid: &str) -> std::result::Result<Vec<PagelistPage>, String> {
        self.api_get(
            "/x/player/pagelist",
            &[("bvid", bvid.to_owned())],
            None,
            false,
        )
        .await
    }

    async fn signed_api_get<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> std::result::Result<T, String> {
        self.api_get(path, params, None, true).await
    }

    async fn api_get<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
        cookie: Option<String>,
        sign_with_wbi: bool,
    ) -> std::result::Result<T, String> {
        let signed_params = if sign_with_wbi {
            let keys = self.wbi_keys().await?;
            sign_wbi_params(params, &keys)?
        } else {
            params
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect()
        };

        let url = format!(
            "{BILIBILI_API_BASE_URL}{path}?{}",
            build_query_string(&signed_params)
        );
        let mut builder = Request::builder()
            .method(Method::GET)
            .uri(url)
            .header("user-agent", BILIBILI_USER_AGENT)
            .header("referer", BILIBILI_REFERER)
            .header("origin", "https://www.bilibili.com");

        if let Some(cookie) = cookie {
            builder = builder.header("cookie", cookie);
        }

        let request = builder
            .body(Body::empty())
            .map_err(|error| format!("构造 B 站请求失败: {error}"))?;
        let mut response = http_client()
            .send(request)
            .await
            .map_err(|error| format!("请求 B 站接口失败: {error}"))?;
        let status = response.status();
        let payload = response
            .body_mut()
            .str_contents()
            .await
            .map_err(|error| format!("读取 B 站响应失败: {error}"))?
            .to_owned();

        if !status.is_success() {
            return Err(format!("B 站接口返回非 2xx：{status}"));
        }

        let envelope: serde_json::Value = serde_json::from_str(&payload)
            .map_err(|error| format!("解析 B 站响应失败: {error}"))?;
        let code = envelope.get("code").and_then(|value| value.as_i64()).unwrap_or(-1);
        let message = envelope
            .get("message")
            .and_then(|value| value.as_str())
            .unwrap_or("unknown");
        if code != 0 {
            return Err(format!("B 站接口错误：code={code}, message={message}"));
        }

        let data = envelope
            .get("data")
            .cloned()
            .ok_or_else(|| "B 站响应缺少 data 字段".to_owned())?;
        serde_json::from_value(data).map_err(|error| format!("解析 B 站 data 失败: {error}"))
    }

    async fn wbi_keys(&self) -> std::result::Result<WbiKeys, String> {
        let request = Request::builder()
            .method(Method::GET)
            .uri(format!("{BILIBILI_API_BASE_URL}/x/web-interface/nav"))
            .header("user-agent", BILIBILI_USER_AGENT)
            .header("referer", BILIBILI_REFERER)
            .body(Body::empty())
            .map_err(|error| format!("构造 nav 请求失败: {error}"))?;
        let mut response = http_client()
            .send(request)
            .await
            .map_err(|error| format!("请求 nav 失败: {error}"))?;
        let payload = response
            .body_mut()
            .str_contents()
            .await
            .map_err(|error| format!("读取 nav 响应失败: {error}"))?
            .to_owned();
        let envelope: NavEnvelope = serde_json::from_str(&payload)
            .map_err(|error| format!("解析 nav 响应失败: {error}"))?;
        if envelope.code != 0 && envelope.code != -101 {
            return Err(format!(
                "nav 返回异常：code={}, message={}",
                envelope.code, envelope.message
            ));
        }
        let data = envelope
            .data
            .ok_or_else(|| "nav 响应缺少 data 字段".to_owned())?;

        let img_key = data
            .wbi_img
            .img_url
            .rsplit('/')
            .next()
            .and_then(|value| value.split('.').next())
            .ok_or_else(|| "无法解析 img_key".to_owned())?;
        let sub_key = data
            .wbi_img
            .sub_url
            .rsplit('/')
            .next()
            .and_then(|value| value.split('.').next())
            .ok_or_else(|| "无法解析 sub_key".to_owned())?;
        Ok(WbiKeys {
            img_key: img_key.to_owned(),
            sub_key: sub_key.to_owned(),
        })
    }
}

fn sign_wbi_params(
    params: &[(&str, String)],
    keys: &WbiKeys,
) -> std::result::Result<Vec<(String, String)>, String> {
    let mut sorted = BTreeMap::new();
    for (key, value) in params {
        sorted.insert((*key).to_owned(), sanitize_wbi_value(value));
    }
    sorted.insert("wts".to_owned(), unix_seconds().to_string());

    let mixin_key = mixin_key(&keys.img_key, &keys.sub_key);
    let signing_query = build_query_string(
        &sorted
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Vec<_>>(),
    );
    let signature = format!("{:x}", md5::compute(format!("{signing_query}{mixin_key}")));

    let mut final_params = sorted.into_iter().collect::<Vec<_>>();
    final_params.push(("w_rid".to_owned(), signature));
    Ok(final_params)
}

fn mixin_key(img_key: &str, sub_key: &str) -> String {
    let raw = format!("{img_key}{sub_key}");
    MIXIN_KEY_ENC_TAB
        .iter()
        .filter_map(|index| raw.as_bytes().get(*index).copied())
        .take(32)
        .map(char::from)
        .collect()
}

fn sanitize_wbi_value(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !"!'()*".contains(*ch))
        .collect()
}

fn build_query_string(params: &[(String, String)]) -> String {
    let mut ordered = params.to_vec();
    ordered.sort_by(|left, right| left.0.cmp(&right.0));
    ordered
        .into_iter()
        .map(|(key, value)| format!("{}={}", encode_component(&key), encode_component(&value)))
        .collect::<Vec<_>>()
        .join("&")
}

fn encode_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.as_bytes() {
        let ch = *byte as char;
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '~') {
            encoded.push(ch);
        } else {
            encoded.push_str(&format!("%{:02X}", byte));
        }
    }
    encoded
}

async fn exchange_authorization_code(
    config: &LoginConfig,
    redirect_uri: &str,
    code: &str,
    verifier: &str,
) -> std::result::Result<TokenResponseData, String> {
    let body = serde_json::to_string(&TokenExchangeRequest {
        grant_type: "authorization_code",
        client_id: &config.client_id,
        client_secret: Some(&config.client_secret),
        code: Some(code),
        redirect_uri: Some(redirect_uri),
        code_verifier: Some(verifier),
        refresh_token: None,
    })
    .map_err(|error| format!("序列化换码请求失败: {error}"))?;

    let request = Request::builder()
        .method(Method::POST)
        .uri(token_url(&config.igniscloud_id_base_url))
        .header("content-type", "application/json")
        .body(Body::from(body))
        .map_err(|error| format!("构造 token 请求失败: {error}"))?;

    let mut response = http_client()
        .send(request)
        .await
        .map_err(|error| format!("请求 /oauth2/token 失败: {error}"))?;
    let status = response.status();
    let payload = response
        .body_mut()
        .str_contents()
        .await
        .map_err(|error| format!("读取 token 响应失败: {error}"))?
        .to_owned();

    if !status.is_success() {
        return Err(api_error_message("token 交换失败", &payload, status));
    }

    let envelope: ApiEnvelope<TokenResponseData> = serde_json::from_str(&payload)
        .map_err(|error| format!("解析 token 响应失败: {error}"))?;
    Ok(envelope.data)
}

async fn fetch_userinfo(
    config: &LoginConfig,
    access_token: &str,
) -> std::result::Result<UserInfo, String> {
    let request = Request::builder()
        .method(Method::GET)
        .uri(userinfo_url(&config.igniscloud_id_base_url))
        .header("authorization", format!("Bearer {access_token}"))
        .body(Body::empty())
        .map_err(|error| format!("构造 userinfo 请求失败: {error}"))?;

    let mut response = http_client()
        .send(request)
        .await
        .map_err(|error| format!("请求 /oidc/userinfo 失败: {error}"))?;
    let status = response.status();
    let payload = response
        .body_mut()
        .str_contents()
        .await
        .map_err(|error| format!("读取 userinfo 响应失败: {error}"))?
        .to_owned();

    if !status.is_success() {
        return Err(api_error_message("userinfo 请求失败", &payload, status));
    }

    let envelope: ApiEnvelope<UserInfo> = serde_json::from_str(&payload)
        .map_err(|error| format!("解析 userinfo 响应失败: {error}"))?;
    Ok(envelope.data)
}

fn read_login_config() -> std::result::Result<LoginConfig, String> {
    Ok(LoginConfig {
        igniscloud_id_base_url: IGNISCLOUD_ID_BASE_URL.to_owned(),
        client_id: required_env(CLIENT_ID_ENV)?,
        client_secret: required_env(CLIENT_SECRET_ENV)?,
    })
}

fn required_env(name: &str) -> std::result::Result<String, String> {
    let value = env::var(name).map_err(|_| format!("缺少环境变量 `{name}`"))?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(format!("环境变量 `{name}` 不能为空"));
    }
    Ok(trimmed.to_owned())
}

async fn proxy_response(upstream: Response<Body>) -> std::result::Result<Response<Body>, String> {
    let status = upstream.status();
    let headers = upstream.headers().clone();
    let body = upstream
        .into_body()
        .into_boxed_body()
        .collect()
        .await
        .map_err(|error| format!("读取音频代理响应失败: {error}"))?
        .to_bytes();

    let mut builder = Response::builder().status(status);
    for name in [
        "content-type",
        "content-length",
        "content-range",
        "accept-ranges",
        "cache-control",
        "etag",
        "last-modified",
    ] {
        if let Some(value) = headers.get(name) {
            builder = builder.header(name, value);
        }
    }
    builder
        .body(Body::from(body.to_vec()))
        .map_err(|error| format!("构造音频代理响应失败: {error}"))
}

async fn read_json<T: DeserializeOwned>(request: Request<Body>) -> std::result::Result<T, String> {
    let body = request
        .into_body()
        .into_boxed_body()
        .collect()
        .await
        .map_err(|error| format!("读取请求体失败: {error}"))?;
    serde_json::from_slice(&body.to_bytes()).map_err(|error| format!("解析 JSON 请求失败: {error}"))
}

fn json_response<T: Serialize>(status: StatusCode, payload: T) -> Response<Body> {
    let body = serde_json::to_string(&payload).unwrap_or_else(|_| "{\"error\":\"序列化响应失败\"}".to_owned());
    Response::builder()
        .status(status)
        .header("content-type", "application/json; charset=utf-8")
        .body(Body::from(body))
        .expect("json response")
}

fn json_response_with_cookies<T: Serialize>(
    status: StatusCode,
    payload: T,
    cookies: &[String],
) -> Response<Body> {
    let mut response = json_response(status, payload);
    for cookie in cookies {
        response
            .headers_mut()
            .append("set-cookie", cookie.parse().expect("valid set-cookie"));
    }
    response
}

fn json_error(status: StatusCode, message: &str) -> Response<Body> {
    json_response(
        status,
        json!({
            "error": message
        }),
    )
}

fn request_origin(context: &Context) -> String {
    let headers = context.request().headers();
    let host = header_value(headers, "x-forwarded-host")
        .or_else(|| header_value(headers, "host"))
        .unwrap_or_else(|| "localhost".to_owned());
    let proto = header_value(headers, "x-forwarded-proto").unwrap_or_else(|| {
        if is_local_host(&host) {
            "http".to_owned()
        } else {
            "https".to_owned()
        }
    });
    format!("{proto}://{host}")
}

fn callback_url(context: &Context) -> String {
    format!(
        "{}{}{}",
        request_origin(context),
        deployed_api_prefix(context),
        CALLBACK_PATH
    )
}

fn deployed_api_prefix(context: &Context) -> &'static str {
    let host = header_value(context.request().headers(), "x-forwarded-host")
        .or_else(|| header_value(context.request().headers(), "host"))
        .unwrap_or_default();
    if is_local_host(&host) {
        ""
    } else {
        DEPLOYED_API_PREFIX
    }
}

fn sanitize_return_to(return_to: Option<&String>) -> String {
    let Some(return_to) = return_to else {
        return "/favorites".to_owned();
    };
    if return_to.starts_with('/') && !return_to.starts_with("//") {
        return_to.to_owned()
    } else {
        "/favorites".to_owned()
    }
}

fn header_value(headers: &wstd::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn cookie_value(headers: &wstd::http::HeaderMap, name: &str) -> Option<String> {
    headers
        .get("cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|raw| {
            raw.split(';').find_map(|part| {
                let (cookie_name, cookie_value) = part.trim().split_once('=')?;
                if cookie_name == name {
                    Some(cookie_value.to_owned())
                } else {
                    None
                }
            })
        })
}

fn hosted_login_url(base_url: &str) -> String {
    format!("{}/login", base_url.trim_end_matches('/'))
}

fn token_url(base_url: &str) -> String {
    format!("{}/oauth2/token", base_url.trim_end_matches('/'))
}

fn userinfo_url(base_url: &str) -> String {
    format!("{}/oidc/userinfo", base_url.trim_end_matches('/'))
}

fn parse_query_map(query: Option<&str>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(query) = query else {
        return map;
    };
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (raw_key, raw_value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = decode(raw_key)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| raw_key.to_owned());
        let value = decode(raw_value)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| raw_value.to_owned());
        map.insert(key, value);
    }
    map
}

fn random_token(length: usize) -> String {
    Alphanumeric.sample_string(&mut rand::rng(), length)
}

fn code_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(digest)
}

fn session_cookie(access_token: &str, expires_in: u64, headers: &wstd::http::HeaderMap) -> String {
    format!(
        "{SESSION_COOKIE}={access_token}; Path=/; Max-Age={expires_in}; HttpOnly; SameSite=Lax{}",
        secure_suffix(headers)
    )
}

fn ephemeral_cookie(name: &str, value: &str, headers: &wstd::http::HeaderMap) -> String {
    format!(
        "{name}={value}; Path=/; Max-Age=600; HttpOnly; SameSite=Lax{}",
        secure_suffix(headers)
    )
}

fn clear_cookie(name: &str, headers: &wstd::http::HeaderMap) -> String {
    format!(
        "{name}=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax{}",
        secure_suffix(headers)
    )
}

fn secure_suffix(headers: &wstd::http::HeaderMap) -> &'static str {
    let host = header_value(headers, "x-forwarded-host")
        .or_else(|| header_value(headers, "host"))
        .unwrap_or_default();
    if is_local_host(&host) {
        ""
    } else {
        "; Secure"
    }
}

fn is_local_host(host: &str) -> bool {
    host.starts_with("127.0.0.1") || host.starts_with("localhost")
}

fn redirect_with_cookies(status: StatusCode, location: &str, cookies: &[String]) -> Response<Body> {
    let mut response = Response::builder()
        .status(status)
        .header("location", location)
        .body(Body::empty())
        .expect("redirect response");
    for cookie in cookies {
        response
            .headers_mut()
            .append("set-cookie", cookie.parse().expect("valid set-cookie"));
    }
    response
}

fn redirect_to_frontend_error(context: &Context, message: &str) -> Response<Body> {
    let target = format!("/login?error={}", encode(message));
    redirect_with_cookies(
        StatusCode::SEE_OTHER,
        &target,
        &[
            clear_cookie(STATE_COOKIE, context.request().headers()),
            clear_cookie(VERIFIER_COOKIE, context.request().headers()),
            clear_cookie(RETURN_TO_COOKIE, context.request().headers()),
        ],
    )
}

fn http_client() -> Client {
    let mut client = Client::new();
    client.set_connect_timeout(Duration::from_secs(6));
    client.set_first_byte_timeout(Duration::from_secs(12));
    client.set_between_bytes_timeout(Duration::from_secs(12));
    client
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn api_error_message(prefix: &str, payload: &str, status: StatusCode) -> String {
    match serde_json::from_str::<ApiErrorEnvelope>(payload) {
        Ok(error) => format!("{prefix}（{status}）：{}", error.error),
        Err(_) => format!("{prefix}（{status}）：{payload}"),
    }
}

fn strip_html_tags(input: &str) -> String {
    let mut output = String::new();
    let mut inside_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => inside_tag = true,
            '>' => inside_tag = false,
            _ if !inside_tag => output.push(ch),
            _ => {}
        }
    }
    output.replace("&amp;", "&").replace("&quot;", "\"")
}

fn format_timestamp(timestamp: u64) -> Option<String> {
    if timestamp == 0 {
        None
    } else {
        Some(timestamp.to_string())
    }
}

fn api_path(path: &str) -> String {
    format!("{DEPLOYED_API_PREFIX}{path}")
}

fn normalize_cover_url(url: &str) -> String {
    if url.starts_with("//") {
        format!("https:{url}")
    } else if url.starts_with("http://") {
        url.replacen("http://", "https://", 1)
    } else {
        url.to_owned()
    }
}

fn parse_duration(input: &str) -> u64 {
    input
        .split(':')
        .fold(0_u64, |total, part| total * 60 + part.parse::<u64>().unwrap_or(0))
}

fn normalize_search_item(item: SearchItem) -> Option<NormalizedTrack> {
    let duration = parse_duration(&item.duration);
    let bvid = item.bvid.clone().unwrap_or_default();
    if bvid.is_empty() {
        return None;
    }
    let aid = item.aid.or(item.id).unwrap_or_default();
    Some(NormalizedTrack {
        id: if bvid.is_empty() {
            aid.to_string()
        } else {
            bvid.clone()
        },
        bvid: bvid.clone(),
        aid,
        cid: 0,
        title: strip_html_tags(&item.title),
        artist: item.author.unwrap_or_else(|| "B 站音源".to_owned()),
        cover_url: normalize_cover_url(&item.pic.unwrap_or_default()),
        duration_seconds: duration,
        view_count: item.play.unwrap_or(0),
        favorite_count: item.favorites.unwrap_or(0),
        owner_mid: item.mid.unwrap_or(0),
        source_url: item
            .arcurl
            .unwrap_or_else(|| format!("https://www.bilibili.com/video/{bvid}")),
        stream_url: String::new(),
        page_title: String::new(),
        published_at: item.pubdate.and_then(format_timestamp),
    })
}

fn hero_from_track(track: &NormalizedTrack) -> TrackDetailPayload {
    TrackDetailPayload {
        track: track.clone(),
        description: "从当前热门结果里直接开始播放。".to_owned(),
        pages: Vec::new(),
        preview: StreamPreview {
            codec: "pending".to_owned(),
            mime_type: "audio/mp4".to_owned(),
        },
    }
}

fn select_page<'a>(pages: &'a [TrackPagePayload], selected_cid: Option<u64>) -> Option<&'a TrackPagePayload> {
    if let Some(cid) = selected_cid {
        if let Some(page) = pages.iter().find(|page| page.cid == cid) {
            return Some(page);
        }
    }
    pages.first()
}

fn normalize_audio_range(range_header: Option<String>) -> String {
    let Some(raw_range) = range_header else {
        return format!("bytes=0-{}", AUDIO_PROXY_CHUNK_SIZE - 1);
    };
    let raw_range = raw_range.trim();
    if !raw_range.starts_with("bytes=") {
        return format!("bytes=0-{}", AUDIO_PROXY_CHUNK_SIZE - 1);
    }
    let Some((start, end)) = raw_range[6..].split_once('-') else {
        return format!("bytes=0-{}", AUDIO_PROXY_CHUNK_SIZE - 1);
    };
    if start.is_empty() {
        return format!("bytes=0-{}", AUDIO_PROXY_CHUNK_SIZE - 1);
    }
    let Ok(start) = start.parse::<u64>() else {
        return format!("bytes=0-{}", AUDIO_PROXY_CHUNK_SIZE - 1);
    };
    let capped_end = match end.trim().parse::<u64>() {
        Ok(explicit_end) if explicit_end >= start => explicit_end.min(start + AUDIO_PROXY_CHUNK_SIZE - 1),
        _ => start + AUDIO_PROXY_CHUNK_SIZE - 1,
    };
    format!("bytes={start}-{capped_end}")
}

fn preferred_audio_url(track: &AudioTrack) -> Option<String> {
    track
        .backup_urls
        .iter()
        .chain(track.backup_urls_legacy.iter())
        .find(|url| !url.contains(":8082"))
        .cloned()
        .or_else(|| {
            let base_url = if !track.base_url.is_empty() {
                track.base_url.as_str()
            } else {
                track.base_url_legacy.as_deref().unwrap_or("")
            };
            if base_url.is_empty() || base_url.contains(":8082") {
                None
            } else {
                Some(base_url.to_owned())
            }
        })
}

#[derive(Clone)]
struct SearchMatcher {
    compact_query: String,
    tokens: Vec<String>,
}

impl SearchMatcher {
    fn new(query: &str) -> Self {
        let compact_query = compact_text(query);
        let tokens = query
            .split_whitespace()
            .map(compact_text)
            .filter(|token| !token.is_empty())
            .collect::<Vec<_>>();

        Self {
            compact_query,
            tokens,
        }
    }

    fn matches(&self, item: &NormalizedTrack) -> bool {
        if self.compact_query.is_empty() {
            return true;
        }

        if SEARCH_BLACKHOLE_HINTS
            .iter()
            .any(|hint| self.compact_query.contains(hint))
        {
            return false;
        }

        let haystack = compact_text(&format!(
            "{} {} {} {}",
            item.title, item.artist, item.page_title, item.bvid
        ));

        if haystack.contains(&self.compact_query) {
            return true;
        }

        let token_matches = self
            .tokens
            .iter()
            .filter(|token| haystack.contains(token.as_str()))
            .count();

        if self.tokens.len() > 1 {
            token_matches >= (self.tokens.len() / 2).max(1)
        } else {
            false
        }
    }
}

fn compact_text(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || is_cjk(*ch))
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn is_cjk(ch: char) -> bool {
    matches!(ch as u32,
        0x4E00..=0x9FFF |
        0x3400..=0x4DBF |
        0x3040..=0x30FF |
        0xAC00..=0xD7AF
    )
}

#[derive(Serialize)]
struct HomeSectionPayload {
    title: String,
    keyword: String,
    items: Vec<NormalizedTrack>,
}

#[derive(Serialize)]
struct SearchResultPayload {
    query: String,
    page: u32,
    total: u64,
    items: Vec<NormalizedTrack>,
}

struct TrackMeta {
    aid: u64,
    title: String,
    artist: String,
    cover_url: String,
    duration_seconds: u64,
    view_count: u64,
    favorite_count: u64,
    owner_mid: u64,
    published_at: Option<u64>,
    description: Option<String>,
}

#[derive(Serialize, Clone)]
struct NormalizedTrack {
    id: String,
    bvid: String,
    aid: u64,
    cid: u64,
    title: String,
    artist: String,
    cover_url: String,
    duration_seconds: u64,
    view_count: u64,
    favorite_count: u64,
    owner_mid: u64,
    source_url: String,
    stream_url: String,
    page_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    published_at: Option<String>,
}

#[derive(Serialize)]
struct TrackDetailPayload {
    track: NormalizedTrack,
    description: String,
    pages: Vec<TrackPagePayload>,
    preview: StreamPreview,
}

#[derive(Serialize)]
struct TrackPagePayload {
    cid: u64,
    title: String,
    duration_seconds: u64,
}

#[derive(Serialize)]
struct StreamPreview {
    codec: String,
    mime_type: String,
}

#[derive(Serialize)]
struct SessionPayload {
    authenticated: bool,
    login_ready: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    nickname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    avatar_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    favorites_count: Option<u64>,
    message: String,
}

impl SessionPayload {
    fn signed_out(message: String) -> Self {
        Self {
            authenticated: false,
            login_ready: true,
            nickname: None,
            avatar_url: None,
            subject: None,
            favorites_count: None,
            message,
        }
    }

    fn login_unavailable(message: String) -> Self {
        Self {
            authenticated: false,
            login_ready: false,
            nickname: None,
            avatar_url: None,
            subject: None,
            favorites_count: None,
            message,
        }
    }

    fn signed_in(user: UserInfo, favorites_count: u64) -> Self {
        Self {
            authenticated: true,
            login_ready: true,
            nickname: Some(display_nickname(&user)),
            avatar_url: user.avatar_url,
            subject: Some(user.sub),
            favorites_count: Some(favorites_count),
            message: "已登录".to_owned(),
        }
    }
}

#[derive(Deserialize)]
struct FavoriteInput {
    bvid: String,
    aid: u64,
    cid: u64,
    title: String,
    artist: String,
    cover_url: String,
    duration_seconds: u64,
    view_count: u64,
    favorite_count: u64,
    owner_mid: u64,
    source_url: String,
    stream_url: String,
    #[serde(default)]
    page_title: String,
}

impl FavoriteInput {
    fn to_track(&self) -> NormalizedTrack {
        NormalizedTrack {
            id: format!("{}:{}", self.bvid, self.cid),
            bvid: self.bvid.clone(),
            aid: self.aid,
            cid: self.cid,
            title: self.title.clone(),
            artist: self.artist.clone(),
            cover_url: self.cover_url.clone(),
            duration_seconds: self.duration_seconds,
            view_count: self.view_count,
            favorite_count: self.favorite_count,
            owner_mid: self.owner_mid,
            source_url: self.source_url.clone(),
            stream_url: self.stream_url.clone(),
            page_title: self.page_title.clone(),
            published_at: None,
        }
    }
}

#[derive(Deserialize)]
struct ApiEnvelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct ApiErrorEnvelope {
    error: String,
}

#[derive(Deserialize)]
struct TokenResponseData {
    access_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
struct UserInfo {
    sub: String,
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    avatar_url: Option<String>,
}

fn display_nickname(user: &UserInfo) -> String {
    user.display_name
        .clone()
        .unwrap_or_else(|| "B 站音乐用户".to_owned())
}

#[derive(Serialize)]
struct TokenExchangeRequest<'a> {
    grant_type: &'a str,
    client_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_secret: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect_uri: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    code_verifier: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<&'a str>,
}

#[derive(Deserialize)]
struct NavData {
    wbi_img: WbiImage,
}

#[derive(Deserialize)]
struct NavEnvelope {
    code: i64,
    message: String,
    #[serde(default)]
    data: Option<NavData>,
}

#[derive(Deserialize)]
struct WbiImage {
    img_url: String,
    sub_url: String,
}

struct WbiKeys {
    img_key: String,
    sub_key: String,
}

#[derive(Deserialize)]
struct SearchResultEnvelope {
    #[serde(default)]
    result: Option<Vec<SearchItem>>,
    #[serde(default)]
    num_results: Option<u64>,
}

#[derive(Deserialize)]
struct SearchItem {
    #[serde(default)]
    id: Option<u64>,
    #[serde(default)]
    aid: Option<u64>,
    #[serde(default)]
    bvid: Option<String>,
    title: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    mid: Option<u64>,
    #[serde(default)]
    arcurl: Option<String>,
    #[serde(default)]
    pic: Option<String>,
    #[serde(default)]
    play: Option<u64>,
    #[serde(default)]
    favorites: Option<u64>,
    duration: String,
    #[serde(default)]
    pubdate: Option<u64>,
}

#[derive(Deserialize)]
struct ViewData {
    aid: u64,
    pic: String,
    title: String,
    pubdate: u64,
    desc: String,
    duration: u64,
    cid: u64,
    owner: ViewOwner,
    stat: ViewStat,
    #[serde(default)]
    pages: Vec<ViewPage>,
}

#[derive(Deserialize)]
struct ViewOwner {
    mid: u64,
    name: String,
}

#[derive(Deserialize)]
struct ViewStat {
    view: u64,
    favorite: u64,
}

#[derive(Deserialize)]
struct ViewPage {
    cid: u64,
    part: String,
    duration: u64,
}

#[derive(Deserialize)]
struct PagelistPage {
    cid: u64,
    part: String,
    duration: u64,
}

#[derive(Deserialize)]
struct PlayUrlData {
    #[serde(default)]
    dash: Option<DashData>,
}

#[derive(Deserialize)]
struct DashData {
    #[serde(default)]
    audio: Option<Vec<AudioTrack>>,
}

#[derive(Deserialize)]
struct AudioTrack {
    bandwidth: u64,
    #[serde(default, rename = "baseUrl")]
    base_url: String,
    #[serde(default, rename = "base_url")]
    base_url_legacy: Option<String>,
    #[serde(default, rename = "backupUrl")]
    backup_urls: Vec<String>,
    #[serde(default, rename = "backup_url")]
    backup_urls_legacy: Vec<String>,
}

struct ResolvedStream {
    url: String,
}
