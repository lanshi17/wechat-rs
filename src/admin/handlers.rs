//! 管理后台 API 处理器

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use bcrypt::{hash, DEFAULT_COST};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use super::{auth, make_token, mask, verify as bcrypt_verify};
use crate::{save_config, storage, write_back_toml, AppState, PageParams};
use storage::CodeInfo;

// ── 请求 / 响应结构 ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct LoginReq {
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResp {
    pub token: String,
}

#[derive(Deserialize)]
pub struct UpdateConfigReq {
    pub wechat_token: Option<String>,
    pub wechat_appid: Option<String>,
    pub wechat_appsecret: Option<String>,
    pub wechat_encoding_aes_key: Option<String>,
    pub welcome_message: Option<String>,
    pub new_password: Option<String>,
    pub site_name: Option<String>,
    pub domain: Option<String>,
}

#[derive(Serialize)]
pub struct ConfigResp {
    pub wechat_token: String,
    pub wechat_appid: String,
    pub wechat_appsecret_masked: String,
    pub wechat_encoding_aes_key: String,
    pub welcome_message: String,
    pub has_password: bool,
    pub site_name: String,
    pub domain: String,
}

#[derive(Serialize)]
pub struct StatsResp {
    pub total_subscribers: i64,
}

#[derive(Serialize)]
pub struct DetailedStats {
    pub total_subscribers: i64,
    pub total_users: i64,
    pub today_new_users: i64,
    pub today_codes: i64,
    pub used_codes: i64,
    pub expired_codes: i64,
    pub total_codes: i64,
}

#[derive(Serialize)]
pub struct CodesResponse {
    pub codes: Vec<CodeInfo>,
    pub total: i64,
}

#[derive(Deserialize)]
pub struct SearchParams {
    pub q: Option<String>,
}

// ── 处理器 ────────────────────────────────────────────────────────────────────

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginReq>,
) -> impl IntoResponse {
    let hash_stored = state.config.read().await.admin_password_hash.clone();

    let ok = if hash_stored.is_empty() {
        body.password == state.admin_password
    } else {
        bcrypt_verify(&body.password, &hash_stored).unwrap_or(false)
    };

    if !ok {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error":"wrong password"})),
        )
            .into_response();
    }

    if hash_stored.is_empty() {
        let h = hash(&body.password, DEFAULT_COST).unwrap();
        let mut cfg = state.config.write().await;
        cfg.admin_password_hash = h;
        let _ = save_config(&*state.db, &cfg).await;
    }

    Json(LoginResp {
        token: make_token(&state.admin_secret),
    })
    .into_response()
}

pub async fn get_config(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    auth!(state, headers);
    let cfg = state.config.read().await;
    Json(ConfigResp {
        wechat_token: cfg.wechat_token.clone(),
        wechat_appid: cfg.wechat_appid.clone(),
        wechat_appsecret_masked: mask(&cfg.wechat_appsecret),
        wechat_encoding_aes_key: mask(&cfg.wechat_encoding_aes_key),
        welcome_message: cfg.welcome_message.clone(),
        has_password: !cfg.admin_password_hash.is_empty(),
        site_name: cfg.site_name.clone(),
        domain: cfg.domain.clone(),
    })
    .into_response()
}

pub async fn update_config(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<UpdateConfigReq>,
) -> impl IntoResponse {
    auth!(state, headers);
    let mut cfg = state.config.write().await;
    if let Some(v) = body.wechat_token {
        cfg.wechat_token = v.trim().to_string();
    }
    if let Some(v) = body.wechat_appid {
        cfg.wechat_appid = v.trim().to_string();
    }
    if let Some(v) = body.wechat_appsecret {
        cfg.wechat_appsecret = v.trim().to_string();
    }
    if let Some(v) = body.wechat_encoding_aes_key {
        cfg.wechat_encoding_aes_key = v.trim().to_string();
    }
    if let Some(v) = body.welcome_message {
        cfg.welcome_message = v;
    }
    if let Some(v) = body.site_name {
        cfg.site_name = v.trim().to_string();
    }
    if let Some(v) = body.domain {
        cfg.domain = v.trim().to_string();
    }
    if let Some(pw) = body.new_password {
        if !pw.is_empty() {
            cfg.admin_password_hash = hash(&pw, DEFAULT_COST).unwrap();
        }
    }
    if let Err(e) = save_config(&*state.db, &cfg).await {
        tracing::error!("save config: {e}");
        return (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response();
    }
    // 同步写回 TOML 配置文件
    if let Err(e) = write_back_toml(&state.config_path, &cfg) {
        tracing::error!("write back toml: {e}");
    }
    Json(serde_json::json!({"ok": true})).into_response()
}

pub async fn stats(State(state): State<Arc<AppState>>, headers: HeaderMap) -> impl IntoResponse {
    auth!(state, headers);
    match state.db.count_subscribers().await {
        Ok(n) => Json(StatsResp {
            total_subscribers: n,
        })
        .into_response(),
        Err(e) => {
            tracing::error!("{e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response()
        }
    }
}

pub async fn users(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(p): Query<PageParams>,
) -> impl IntoResponse {
    auth!(state, headers);
    let p = p.normalized();
    match state.db.list_users(p.page, p.size).await {
        Ok(u) => Json(u).into_response(),
        Err(e) => {
            tracing::error!("{e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response()
        }
    }
}

pub async fn stats_detailed(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    auth!(state, headers);
    let db = &state.db;
    let stats = async {
        Ok::<_, storage::StorageError>(DetailedStats {
            total_subscribers: db.count_subscribers().await?,
            total_users: db.count_total_users().await?,
            today_new_users: db.count_today_new_users().await?,
            today_codes: db.count_today_codes().await?,
            used_codes: db.count_used_codes().await?,
            expired_codes: db.count_expired_codes().await?,
            total_codes: db.count_codes().await?,
        })
    }
    .await;
    match stats {
        Ok(stats) => Json(stats).into_response(),
        Err(e) => {
            tracing::error!("admin detailed stats: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response()
        }
    }
}

pub async fn codes_list(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(p): Query<PageParams>,
) -> impl IntoResponse {
    auth!(state, headers);
    let p = p.normalized();
    let codes = match state.db.list_codes(p.page, p.size).await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("list_codes error: {e}");
            return (StatusCode::INTERNAL_SERVER_ERROR, format!("db error: {e}")).into_response();
        }
    };
    let total = state.db.count_codes().await.unwrap_or(0);
    Json(CodesResponse { codes, total }).into_response()
}

pub async fn users_search(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(params): Query<SearchParams>,
) -> impl IntoResponse {
    auth!(state, headers);
    let q = params.q.unwrap_or_default();
    if q.is_empty() {
        return Json(Vec::<storage::UserInfo>::new()).into_response();
    }
    match state.db.search_users(&q).await {
        Ok(u) => Json(u).into_response(),
        Err(e) => {
            tracing::error!("{e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response()
        }
    }
}

pub async fn user_codes(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(openid): Path<String>,
) -> impl IntoResponse {
    auth!(state, headers);
    match state.db.get_user_codes(&openid).await {
        Ok(c) => Json(c).into_response(),
        Err(e) => {
            tracing::error!("{e}");
            (StatusCode::INTERNAL_SERVER_ERROR, "db error").into_response()
        }
    }
}

pub async fn health(State(state): State<Arc<AppState>>, headers: HeaderMap) -> impl IntoResponse {
    auth!(state, headers);
    let uptime_secs = state.started_at.elapsed().as_secs();
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    let db_ok = state.db.health_check().await;
    let db_conns = state.db.connection_count().await;
    Json(serde_json::json!({
        "uptime_seconds": uptime_secs,
        "memory_total_mb": sys.total_memory() / 1024 / 1024,
        "memory_used_mb": sys.used_memory() / 1024 / 1024,
        "db_connected": db_ok,
        "db_connections": db_conns,
    }))
    .into_response()
}

// ── 监控相关端点 ──────────────────────────────────────────────────────────────

pub async fn monitor_status(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    auth!(state, headers);
    let system = state.monitor.system_snapshot().await;
    let requests = state.monitor.metrics().snapshot().await;
    let recent_events = state.monitor.recent_events(100).await;
    Json(serde_json::json!({
        "system": system,
        "requests": requests,
        "recent_events": recent_events,
    }))
    .into_response()
}

pub async fn test_alert(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    auth!(state, headers);
    use crate::notify::AlertLevel;
    state
        .monitor
        .event(
            AlertLevel::Error,
            "test",
            "这是一条管理后台触发的测试告警消息",
            serde_json::json!({"triggered_by": "admin_test", "test": true}),
        )
        .await;
    Json(serde_json::json!({
        "success": true,
        "message": "测试告警已触发，请检查配置的通知通道"
    }))
    .into_response()
}
