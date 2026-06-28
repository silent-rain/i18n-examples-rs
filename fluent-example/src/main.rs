use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::Json,
    routing::get,
    Router,
};
use fluent::{FluentBundle, FluentResource};
use fluent_bundle::FluentError;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use unic_langid::LanguageIdentifier;

// 全局翻译器（懒加载）
static TRANSLATIONS: Lazy<HashMap<String, String>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // 这里应该从 FTL 文件加载，为了简化示例，我们硬编码
    m.insert("en-US|error-template-not-found".to_string(), "Template not found".to_string());
    m.insert("zh-CN|error-template-not-found".to_string(), "模板不存在".to_string());
    m.insert("en-US|success-template-created".to_string(), "Template created successfully".to_string());
    m.insert("zh-CN|success-template-created".to_string(), "模板创建成功".to_string());
    m
});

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
    lang: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let state = AppState {
        default_locale: "zh-CN".to_string(),
    };

    let app = Router::new()
        .route("/template/:id", get(get_template))
        .route("/template/list", get(list_templates))
        .route("/hello", get(hello))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    println!("Fluent example server running on http://0.0.0.0:3001");
    println!("\n测试示例：");
    println!("  curl http://localhost:3001/hello?lang=en");
    println!("  curl http://localhost:3001/hello?lang=zh");
    
    axum::serve(listener, app).await.unwrap();
}

// 简化的翻译函数（实际应该使用 fluent-rs 的完整功能）
fn translate(locale: &str, key: &str, params: &[(&str, &str)]) -> String {
    let full_key = format!("{}|{}", locale, key);
    
    // 尝试从全局翻译表获取
    if let Some(msg) = TRANSLATIONS.get(&full_key) {
        let mut result = msg.clone();
        // 简单的参数替换
        for (k, v) in params {
            result = result.replace(&format!("{{${}}}", k), v);
        }
        return result;
    }
    
    // 降级：返回 key
    key.to_string()
}

// 从请求中检测语言
fn detect_locale(headers: &HeaderMap, query: &GetTemplateReq, default: &str) -> String {
    if let Some(lang) = &query.lang {
        return lang.clone();
    }

    if let Some(accept_language) = headers.get("Accept-Language") {
        if let Ok(lang_str) = accept_language.to_str() {
            if lang_str.starts_with("zh") {
                return "zh-CN".to_string();
            } else if lang_str.starts_with("en") {
                return "en-US".to_string();
            }
        }
    }

    default.to_string()
}

// 获取模板详情
async fn get_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<()>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    let template_id = req.id.unwrap_or(0);
    
    if template_id == 0 {
        let message = translate(&locale, "error-template-not-found", &[]);
        return Json(ApiResponse {
            code: 404,
            message,
            data: None,
        });
    }

    let message = translate(&locale, "success-template-created", &[]);
    Json(ApiResponse {
        code: 0,
        message,
        data: Some(()),
    })
}

// Hello 示例
async fn hello(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<String>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    // 带参数
    let welcome = translate(&locale, "welcome", &[("name", "World")]);
    
    // 复数
    let count = 5;
    let items = translate(&locale, "items-count", &[("count", &count.to_string())]);

    Json(ApiResponse {
        code: 0,
        message: format!("{} - {}", welcome, items),
        data: Some("ok".to_string()),
    })
}

// 获取模板列表
async fn list_templates(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<String>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    // 模拟错误
    let message = translate(&locale, "error-db", &[("details", "Connection timeout")]);
    
    Json(ApiResponse {
        code: 500,
        message,
        data: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_translate() {
        let msg = translate("en-US", "error-template-not-found", &[]);
        assert_eq!(msg, "Template not found");

        let msg = translate("zh-CN", "error-template-not-found", &[]);
        assert_eq!(msg, "模板不存在");
    }

    #[test]
    fn test_translate_with_params() {
        let msg = translate("en-US", "welcome", &[("name", "World")]);
        assert_eq!(msg, "Welcome, World!");
    }
}
