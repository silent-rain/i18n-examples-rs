use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::Json,
    routing::get,
    Router,
};
use rust_i18n::t;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tower_http::trace::TraceLayer;

// 初始化 i18n：指定翻译文件目录
rust_i18n::i18n!("locales");

// 应用状态
#[derive(Clone)]
struct AppState {
    default_locale: String,
}

// 响应结构
#[derive(Debug, Serialize, Deserialize)]
struct ApiResponse<T> {
    code: u16,
    message: String,
    data: Option<T>,
}

// 请求参数
#[derive(Debug, Deserialize)]
struct GetTemplateReq {
    id: Option<i64>,
    lang: Option<String>,  // 支持通过 Query 参数指定语言
}

#[tokio::main]
async fn main() {
    // 初始化日志
    tracing_subscriber::fmt::init();

    // 设置默认语言
    rust_i18n::set_locale("zh-CN");

    let state = AppState {
        default_locale: "zh-CN".to_string(),
    };

    // 构建路由
    let app = Router::new()
        .route("/template/:id", get(get_template))
        .route("/template/list", get(list_templates))
        .route("/hello", get(hello))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // 启动服务器
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://0.0.0.0:3000");
    println!("\n测试示例：");
    println!("  curl http://localhost:3000/hello?lang=en");
    println!("  curl http://localhost:3000/hello?lang=zh");
    println!("  curl http://localhost:3000/template/1?lang=en");
    println!("  curl -H 'Accept-Language: zh-CN' http://localhost:3000/hello");
    
    axum::serve(listener, app).await.unwrap();
}

// 从请求中检测语言
fn detect_locale(headers: &HeaderMap, query: &GetTemplateReq, default: &str) -> String {
    // 1. Query 参数优先级最高 (?lang=en)
    if let Some(lang) = &query.lang {
        return lang.clone();
    }

    // 2. Accept-Language Header
    if let Some(accept_language) = headers.get("Accept-Language") {
        if let Ok(lang_str) = accept_language.to_str() {
            if lang_str.starts_with("zh") {
                return "zh-CN".to_string();
            } else if lang_str.starts_with("en") {
                return "en-US".to_string();
            }
        }
    }

    // 3. 默认语言
    default.to_string()
}

// 获取模板详情
async fn get_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<()>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    // 模拟业务逻辑
    let template_id = req.id.unwrap_or(0);
    
    if template_id == 0 {
        // 使用 t! 宏进行翻译
        let message = t!("template.not_found", locale = &locale);
        return Json(ApiResponse {
            code: 404,
            message,
            data: None,
        });
    }

    // 成功情况
    let message = t!("template.create_success", locale = &locale);
    Json(ApiResponse {
        code: 0,
        message,
        data: Some(()),
    })
}

// 获取模板列表
async fn list_templates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<String>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    // 模拟数据库查询失败
    let db_error = true;
    
    if db_error {
        // 带参数的翻译
        let message = t!("errors.db_error", locale = &locale, details = "Connection timeout");
        return Json(ApiResponse {
            code: 500,
            message,
            data: None,
        });
    }

    let message = t!("template.list_failed", locale = &locale);
    Json(ApiResponse {
        code: 0,
        message,
        data: Some("list".to_string()),
    })
}

// Hello 示例（展示复数支持）
async fn hello(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<String>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    // 带参数和复数
    let count = 5;
    let message = if count == 1 {
        t!("messages.items_count", locale = &locale, count = 1)
    } else {
        t!("messages.items_count", locale = &locale, count = count)
    };
    
    // 带参数插值
    let welcome = t!("messages.welcome", locale = &locale, name = "World");

    Json(ApiResponse {
        code: 0,
        message: format!("{} - {}", welcome, message),
        data: Some("ok".to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_i18n::t;

    #[test]
    fn test_translation() {
        // 测试英文翻译
        let msg = t!("template.create_success", locale = "en");
        assert_eq!(msg, "Template created successfully");

        // 测试中文翻译
        let msg = t!("template.create_success", locale = "zh-CN");
        assert_eq!(msg, "模板创建成功");
    }

    #[test]
    fn test_interpolation() {
        // 测试参数插值
        let msg = t!("errors.db_error", locale = "en", details = "timeout");
        assert_eq!(msg, "Database error: timeout");

        let msg = t!("errors.db_error", locale = "zh-CN", details = "timeout");
        assert_eq!(msg, "数据库错误：timeout");
    }
}
