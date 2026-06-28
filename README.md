# Rust i18n 三方案对比示例

本目录包含三个主流 Rust i18n 方案的完整示例，翻译文件都是单独维护的。

## 📁 目录结构

```
i18n-examples/
├── README.md                    # 本文件
├── rust-i18n-example/          # 方案一：快速上线
├── fluent-example/             # 方案二：长期维护
└── i18n-embed-example/         # 方案三：热更新
```

## 🚀 方案一：rust-i18n（快速上线）

**适用场景**：快速原型、简单场景、Rails 背景团队

### 特点
- ✅ 极简 API：`t!()` 宏，一行代码完成翻译
- ✅ 编译时嵌入：YAML 文件在编译时嵌入，零运行时开销
- ✅ 快速上手：1 小时内可完成接入
- ✅ 活跃维护：2026 年 5 月还在更新

### 快速开始
```bash
cd rust-i18n-example
cargo run
```

### 测试
```bash
# 英文
curl "http://localhost:3000/hello?lang=en"

# 中文
curl "http://localhost:3000/hello?lang=zh"

# 通过 Header
curl -H "Accept-Language: en-US" "http://localhost:3000/hello"
```

### 翻译文件
```
locales/
├── en.yml          # 英文翻译
└── zh.yml          # 中文翻译
```

---

## 🔧 方案二：fluent-rs（长期维护）

**适用场景**：复杂多语言应用、长期维护的项目

### 特点
- ✅ **Mozilla 官方项目**，质量有保障
- ✅ **功能最完整**：支持复数、性别、上下文
- ✅ **生态最成熟**：下载量最高（1200 万+）
- ✅ **语法强大**：FTL 格式支持复杂逻辑
- ❌ **学习曲线陡峭**：需要学习 FTL 语法

### 快速开始
```bash
cd fluent-example
cargo run
```

### 测试
```bash
curl "http://localhost:3001/hello?lang=en"
curl "http://localhost:3001/hello?lang=zh"
```

### 翻译文件
```
translations/
├── en-US/
│   └── errors.ftl     # 英文 FTL 格式
└── zh-CN/
    └── errors.ftl     # 中文 FTL 格式
```

### FTL 语法示例
```
# 复数支持
items-count = {$count ->
    [0] No items
    [1] {$count} item
    *[other] {$count} items
}

# 性别支持
user-greeting = { $gender ->
    [male] Welcome him
    [female] Welcome her
    *[other] Welcome them
}
```

---

## 🔥 方案三：i18n-embed（热更新）

**适用场景**：桌面应用、需要热更新翻译的 Web 应用

### 特点
- ✅ **支持热更新**：翻译文件修改后自动重新加载
- ✅ **基于 Fluent**：功能完整
- ✅ **适合开发**：无需重启服务即可看到翻译变化
- ❌ **配置复杂**：需要理解 RustEmbed 机制

### 快速开始
```bash
cd i18n-embed-example
cargo run
```

### 测试
```bash
# 首次请求
curl "http://localhost:3002/hello?lang=en"

# 修改翻译文件
vim i18n/zh/translation.yml
# 将 welcome 改为 "欢迎您，%{name}！"

# 保存后再次请求（无需重启）
curl "http://localhost:3002/hello?lang=zh"
# 输出：欢迎您，World！
```

### 翻译文件
```
i18n/
├── en/
│   └── translation.yml
└── zh/
    └── translation.yml
```

---

## 📊 三方案对比

| 维度 | rust-i18n | fluent-rs | i18n-embed |
|------|-----------|-----------|------------|
| **易用性** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐ |
| **功能完整性** | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ |
| **性能** | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐ | ⭐⭐⭐ |
| **热更新** | ❌ | ❌ | ✅ |
| **学习曲线** | 平缓 | 陡峭 | 中等 |
| **社区生态** | 中等 | 最强 | 中等 |
| **下载量** | 200 万+ | 1200 万+ | 360 万+ |
| **推荐场景** | 快速上线 | 长期维护 | 热更新需求 |

---

## 🎯 如何选择？

### 决策树

```
开始
  │
  ├─ 需要热更新翻译？
  │   ├─ 是 → i18n-embed
  │   └─ 否 ↓
  │
  ├─ 团队熟悉 Rails / 需要快速上线？
  │   ├─ 是 → rust-i18n
  │   └─ 否 ↓
  │
  ├─ 需要复杂语法（复数、性别、上下文）？
  │   ├─ 是 → fluent-rs
  │   └─ 否 → rust-i18n
  │
  └─ 使用 fluent-rs（最通用方案）
```

### 我的建议

**对于您的 `template-service` 项目**：

1. **如果追求快速上线** → 选择 `rust-i18n`
   - 理由：API 简单，1 小时可完成接入
   - 代价：未来扩展可能受限

2. **如果考虑长期维护** → 选择 `fluent-rs`
   - 理由：功能最完整，生态最成熟
   - 代价：学习曲线陡峭，初期投入大

3. **如果需要热更新** → 选择 `i18n-embed`
   - 理由：支持动态加载翻译文件
   - 代价：配置复杂，性能略低

---

## 📝 在 template-service 中应用

### 步骤 1：添加依赖

**rust-i18n**：
```toml
# services/template-service/Cargo.toml
[dependencies]
rust-i18n = "4.1"
```

**fluent-rs**：
```toml
[dependencies]
fluent = "0.16"
fluent-bundle = "0.16"
unic-langid = "0.9"
```

**i18n-embed**：
```toml
[dependencies]
i18n-embed = "0.14"
fluent-langneg = "0.13"
rust-embed = "8.2"
```

### 步骤 2：创建翻译文件

参考对应示例的翻译文件结构

### 步骤 3：修改 Service 层

**rust-i18n**：
```rust
use rust_i18n::t;

impl TemplateService {
    pub async fn create(&self, req: CreateTemplateReq) -> Result<..., Error> {
        // 不再硬编码中文
        // Err(Error::DbAddError("添加模板失败".to_string()))
        
        // 改为返回错误码，在响应层翻译
        Err(Error::DbAddError("template.create_failed".to_string()))
    }
}
```

### 步骤 4：在 Controller 层翻译

```rust
pub async fn create(
    Extension(locale): Extension<String>,
    Json(req): Json<CreateTemplateReq>,
) -> Responder<()> {
    let result = app_template_service.create(req).await
        .map_err(|err| {
            let msg = t!(err.message(), locale = &locale);
            Error::from(err).with_message(msg)
        })?;
    
    Ok(Response::ok().with_msg(&t!("template.create_success", locale = &locale)))
}
```

---

## 🔗 参考资料

- **rust-i18n**: https://github.com/longbridgeapp/rust-i18n
- **fluent-rs**: https://github.com/projectfluent/fluent-rs
- **i18n-embed**: https://github.com/kellpossible/i18n-embed
- **Fluent 语法**: https://projectfluent.org/fluent/guide/

---

## 💡 最佳实践

1. **Key 命名规范**：使用点分隔符，如 `module.action.status`
2. **翻译文件组织**：按模块拆分，避免单个文件过大
3. **默认语言**：始终提供 `en-US` 作为后备
4. **参数验证**：确保翻译中的参数与实际传递的参数匹配
5. **测试**：为每个翻译 key 编写测试用例

---

## 🐛 常见问题

### Q1: 如何处理缺失的翻译？

**rust-i18n**：返回 key 本身（可配置）
```rust
rust_i18n::config::set_missing_translation_strategy(rust_i18n::config::MissingTranslationStrategy::ReturnKey);
```

**fluent-rs**：返回 AST 或默认值

### Q2: 如何支持 RTL 语言（阿拉伯语等）？

需要使用 `fluent-rs`，它支持双向文本

### Q3: 性能优化建议？

- 使用编译时嵌入（rust-i18n、i18n-embed）
- 缓存翻译结果
- 避免频繁创建 FluentBundle

---

## 📧 联系与反馈

如果您在接入过程中遇到问题，可以：
1. 查看示例代码的注释
2. 参考官方文档
3. 在项目中提 Issue

祝您接入顺利！🎉
