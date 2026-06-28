# 🚀 快速入门指南

## 5 分钟决策

### 我需要...

1. **快速上线（1 天内完成）** → [选择 rust-i18n](#方案-rust-i18n)
2. **长期维护，功能完整** → [选择 fluent-rs](#方案-fluid-rs)
3. **热更新翻译（无需重启）** → [选择 i18n-embed](#方案-i18n-embed)

---

## 方案：rust-i18n

### ⏱️ 预计耗时：1-2 小时

### 步骤 1：添加依赖
```toml
# services/template-service/Cargo.toml
[dependencies]
rust-i18n = "4.1"
```

### 步骤 2：创建翻译文件
```bash
mkdir -p services/template-service/locales
```

**`locales/en.yml`**：
```yaml
en:
  template:
    not_found: "Template not found"
    create_success: "Template created successfully"
```

**`locales/zh.yml`**：
```yaml
zh:
  template:
    not_found: "模板不存在"
    create_success: "模板创建成功"
```

### 步骤 3：初始化
```rust
// services/template-service/src/lib.rs
rust_i18n::i18n!("locales");
```

### 步骤 4：使用
```rust
use rust_i18n::t;

// 简单翻译
let msg = t!("template.create_success");

// 指定语言
let msg = t!("template.create_success", locale = "en");

// 带参数
let msg = t!("errors.db_error", details = "timeout");
```

### ✅ 完成！

---

## 方案：Fluent-rs

### ⏱️ 预计耗时：1-2 天

### 步骤 1：添加依赖
```toml
[dependencies]
fluent = "0.16"
fluent-bundle = "0.16"
unic-langid = "0.9"
rust-embed = "8.2"  # 用于嵌入翻译文件
```

### 步骤 2：创建翻译文件
```bash
mkdir -p services/template-service/translations/{en-US,zh-CN}
```

**`translations/en-US/errors.ftl`**：
```
error-template-not-found = Template not found
success-template-created = Template created successfully
welcome = Welcome, {$name}!
```

**`translations/zh-CN/errors.ftl`**：
```
error-template-not-found = 模板不存在
success-template-created = 模板创建成功
welcome = 欢迎，{$name}！
```

### 步骤 3：创建 Translator
```rust
use fluent::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

pub struct Translator {
    bundles: HashMap<String, FluentBundle<FluentResource>>,
}

impl Translator {
    pub fn new() -> Self {
        let mut bundles = HashMap::new();
        
        // 加载英文
        let en_resource = FluentResource::try_new(
            include_str!("../translations/en-US/errors.ftl").to_string()
        ).unwrap();
        let mut en_bundle = FluentBundle::new(vec![]);
        en_bundle.add_resource(en_resource).unwrap();
        bundles.insert("en-US".to_string(), en_bundle);
        
        // 加载中文
        let zh_resource = FluentResource::try_new(
            include_str!("../translations/zh-CN/errors.ftl").to_string()
        ).unwrap();
        let mut zh_bundle = FluentBundle::new(vec![]);
        zh_bundle.add_resource(zh_resource).unwrap();
        bundles.insert("zh-CN".to_string(), zh_bundle);
        
        Self { bundles }
    }
    
    pub fn translate(&self, locale: &str, key: &str, params: &[(&str, &str)]) -> String {
        let bundle = self.bundles.get(locale).unwrap();
        let msg = bundle.get_message(key).unwrap();
        let pattern = msg.value().unwrap();
        let mut errors = vec![];
        bundle.format_pattern(pattern, None, &mut errors).to_string()
    }
}
```

### 步骤 4：使用
```rust
let translator = Translator::new();
let msg = translator.translate("en-US", "welcome", &[("name", "World")]);
```

### ✅ 完成！

---

## 方案：i18n-embed

### ⏱️ 预计耗时：2-3 天

### 步骤 1：添加依赖
```toml
[dependencies]
i18n-embed = "0.14"
fluent-langneg = "0.13"
rust-embed = "8.2"
notify = "6.1"  # 用于热更新
```

### 步骤 2：创建翻译文件
```bash
mkdir -p services/template-service/i18n/{en,zh}
```

### 步骤 3：实现热更新
参考 `i18n-embed-example/src/main.rs` 中的 `I18nManager`

### 步骤 4：使用
```rust
let i18n = I18nManager::new("i18n");
let msg = i18n.translate("en", "welcome", &[("name", "World")]).await;
```

### ✅ 完成！

---

## 🎯 在 template-service 中应用

### 修改 Service 层

**Before**（硬编码中文）：
```rust
pub async fn create(&self, data: CreateTemplateReq) -> Result<..., Error> {
    let result = self.template_dao.create(model).await.map_err(|err| {
        error!("添加模板失败, err: {:#?}", err);
        Error::DbAddError("添加模板失败".to_string())
    })?;
    Ok(result)
}
```

**After**（使用 i18n）：
```rust
pub async fn create(&self, data: CreateTemplateReq, locale: &str) -> Result<..., Error> {
    let result = self.template_dao.create(model).await.map_err(|err| {
        error!("Failed to create template, err: {:#?}", err);
        Error::DbAddError("template.create_failed".to_string())
    })?;
    Ok(result)
}
```

### 修改 Controller 层

```rust
pub async fn create(
    Extension(provider): Extension<AInjectProvider>,
    Extension(locale): Extension<String>,  // 从中间件获取
    Json(req): Json<CreateTemplateReq>,
) -> Responder<()> {
    let app_template_service: TemplateService = provider.provide();
    let _result = app_template_service.create(req, &locale).await?;
    
    // 翻译成功消息
    let msg = t!("template.create_success", locale = &locale);
    Ok(Response::ok().with_msg(&msg))
}
```

### 添加语言检测中间件

```rust
use axum::{extract::Request, middleware::Next};

pub async fn i18n_middleware(
    mut request: Request,
    next: Next,
) -> Response {
    // 从 Header 或 Query 检测语言
    let locale = detect_locale(&request);
    request.extensions_mut().insert(locale);
    next.run(request).await
}
```

---

## 📊 性能对比

| 方案 | 初始化耗时 | 翻译耗时 | 内存占用 |
|------|-----------|---------|---------|
| rust-i18n | 快（编译时） | 快（宏展开） | 低 |
| fluent-rs | 中等 | 中等 | 中等 |
| i18n-embed | 慢（运行时加载） | 中等 | 高（支持热更新） |

---

## 🐛 调试技巧

### rust-i18n
```rust
// 启用调试输出
rust_i18n::config::set_missing_translation_strategy(
    rust_i18n::config::MissingTranslationStrategy::Error
);
```

### fluent-rs
```rust
// 查看格式化错误
let mut errors = vec![];
let result = bundle.format_pattern(pattern, None, &mut errors);
for error in errors {
    eprintln!("Format error: {:?}", error);
}
```

---

## ✅ 检查清单

- [ ] 选择适合的方案
- [ ] 添加依赖到 `Cargo.toml`
- [ ] 创建翻译文件
- [ ] 实现语言检测中间件
- [ ] 修改 Service 层返回错误码
- [ ] 修改 Controller 层进行翻译
- [ ] 编写测试用例
- [ ] 更新文档

---

## 🚀 下一步

1. **运行示例**：先运行本目录下的三个示例，了解差异
2. **选择方案**：根据决策树选择合适的方案
3. **实施**：按照快速入门指南逐步实施
4. **测试**：编写测试用例确保翻译正确
5. **部署**：部署到测试环境验证

有问题？查看 `README.md` 或提 Issue！
