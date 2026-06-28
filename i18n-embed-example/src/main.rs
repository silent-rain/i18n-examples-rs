use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::Json,
    routing::get,
    Router,
};
use notify::{Watcher, RecursiveMode, RecommendedWatcher, Event, EventKind};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;
use tracing::info;

// 简化的 i18n 管理器（支持热更新）
struct I18nManager {
    translations: Arc<RwLock<HashMap<String, HashMap<String, String>>>>,
    i18n_dir: String,
}

impl I18nManager {
    fn new(i18n_dir: &str) -> Self {
        let manager = Self {
            translations: Arc::new(RwLock::new(HashMap::new())),
            i18n_dir: i18n_dir.to_string(),
        };
        
        // 初始加载
        manager.reload_translations();
        
        // 返回需要 move 的实例
        manager
    }
    
    // 重新加载翻译文件
    fn reload_translations(&self) {
        let mut translations = HashMap::new();
        
        // 遍历 i18n 目录
        if let Ok(entries) = fs::read_dir(&self.i18n_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let locale = path.file_name().unwrap().to_str().unwrap();
                    
                    // 读取该语言的所有 YAML 文件
                    let mut locale_translations = HashMap::new();
                    if let Ok(files) = fs::read_dir(&path) {
                        for file in files.flatten() {
                            if let Some(ext) = file.path().extension() {
                                if ext == "yml" || ext == "yaml" {
                                    if let Ok(content) = fs::read_to_string(file.path()) {
                                        // 简单解析 YAML（实际应该使用 serde_yaml）
                                        for line in content.lines() {
                                            if let Some((key, value)) = line.split_once(':') {
                                                let key = key.trim();
                                                let value = value.trim();
                                                if !value.is_empty() && !key.starts_with(' ') {
                                                    locale_translations.insert(
                                                        key.to_string(),
                                                        value.to_string()
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    translations.insert(locale.to_string(), locale_translations);
                }
            }
        }
        
        // 更新全局翻译表
        let mut guard = self.translations.blocking_write();
        *guard = translations;
        
        info!("Translations reloaded successfully");
    }
    
    // 翻译
    async fn translate(&self, locale: &str, key: &str, params: &[(&str, &str)]) -> String {
        let translations = self.translations.read().await;
        
        // 尝试获取指定语言的翻译
        if let Some(locale_translations) = translations.get(locale) {
            if let Some(msg) = locale_translations.get(key) {
                let mut result = msg.clone();
                // 简单的参数替换
                for (k, v) in params {
                    result = result.replace(&format!("%{{{}}}", k), v);
                }
                return result;
            }
        }
        
        // 降级：返回 key
        key.to_string()
    }
}

// 应用状态
#[derive(Clone)]
struct AppState {
    i18n: Arc<I18nManager>,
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

    let i18n_dir = "i18n".to_string();
    let i18n = Arc::new(I18nManager::new(&i18n_dir));
    
    // 启动文件监听（热更新）
    let i18n_clone = i18n.clone();
    let i18n_dir_clone = i18n_dir.clone();
    tokio::spawn(async move {
        start_file_watcher(&i18n_dir_clone, i18n_clone).await;
    });

    let state = AppState {
        i18n,
        default_locale: "zh".to_string(),
    };

    let app = Router::new()
        .route("/hello", get(hello))
        .route("/template/:id", get(get_template))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002").await.unwrap();
    println!("i18n-embed example server running on http://0.0.0.0:3002");
    println!("\n测试示例：");
    println!("  curl http://localhost:3002/hello?lang=en");
    println!("  curl http://localhost:3002/hello?lang=zh");
    println!("\n热更新测试：");
    println!("  1. 修改 i18n/zh/translation.yml 中的 welcome 消息");
    println!("  2. 保存文件");
    println!("  3. 再次请求 curl http://localhost:3002/hello?lang=zh");
    println!("  4. 看到更新后的消息（无需重启服务）");
    
    axum::serve(listener, app).await.unwrap();
}

// 启动文件监听器
async fn start_file_watcher(i18n_dir: &str, i18n: Arc<I18nManager>) {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    
    let mut watcher: RecommendedWatcher = Watcher::new(
        move |res| {
            let _ = tx.blocking_send(res);
        },
        notify::Config::default()
    ).unwrap();
    
    watcher.watch(Path::new(i18n_dir), RecursiveMode::Recursive).unwrap();
    
    info!("Started file watcher for i18n directory: {}", i18n_dir);
    
    while let Some(res) = rx.recv().await {
        match res {
            Ok(event) => {
                info!("File change detected: {:?}", event);
                // 重新加载翻译
                i18n.reload_translations();
            }
            Err(e) => eprintln!("Watch error: {:?}", e),
        }
    }
}

// 从请求中检测语言
fn detect_locale(headers: &HeaderMap, query: &GetTemplateReq, default: &str) -> String {
    if let Some(lang) = &query.lang {
        return lang.clone();
    }

    if let Some(accept_language) = headers.get("Accept-Language") {
        if let Ok(lang_str) = accept_language.to_str() {
            if lang_str.starts_with("zh") {
                return "zh".to_string();
            } else if lang_str.starts_with("en") {
                return "en".to_string();
            }
        }
    }

    default.to_string()
}

// Hello 示例
async fn hello(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(req): Query<GetTemplateReq>,
) -> Json<ApiResponse<String>> {
    let locale = detect_locale(&headers, &req, &state.default_locale);

    let welcome = state.i18n.translate(&locale, "messages.welcome", &[("name", "World")]).await;
    
    Json(ApiResponse {
        code: 0,
        message: welcome,
        data: Some("ok".to_string()),
    })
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
        let message = state.i18n.translate(&locale, "template.not_found", &[]).await;
        return Json(ApiResponse {
            code: 404,
            message,
            data: None,
        });
    }

    let message = state.i18n.translate(&locale, "template.create_success", &[]).await;
    Json(ApiResponse {
        code: 0,
        message,
        data: Some(()),
    })
}
