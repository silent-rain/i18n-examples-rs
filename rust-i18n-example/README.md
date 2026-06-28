# rust-i18n 示例

## 特点
- ✅ 极简 API：`t!()` 宏
- ✅ 编译时嵌入：YAML 文件在编译时嵌入二进制
- ✅ 快速上手：1 小时内可完成接入
- ✅ 支持参数插值：`t!("key", name = "value")`
- ✅ 支持复数：通过 YAML 的 `key_plural` 语法

## 快速开始

### 1. 运行示例
```bash
cargo run
```

### 2. 测试 API

**英文响应**：
```bash
curl "http://localhost:3000/hello?lang=en"
# 输出: {"code":0,"message":"Welcome, World! - 5 items","data":"ok"}
```

**中文响应**：
```bash
curl "http://localhost:3000/hello?lang=zh"
# 输出: {"code":0,"message":"欢迎，World！ - 5 个项目","data":"ok"}
```

**通过 Header 指定语言**：
```bash
curl -H "Accept-Language: en-US" "http://localhost:3000/hello"
```

**模拟错误**：
```bash
curl "http://localhost:3000/template/list?lang=en"
# 输出: {"code":500,"message":"Database error: Connection timeout","data":null}
```

## 翻译文件结构

```
locales/
├── en.yml          # 英文翻译（默认）
├── zh.yml          # 中文翻译
├── en/             # 按模块拆分的英文翻译（可选）
│   ├── template.yml
│   └── errors.yml
└── zh/             # 按模块拆分的中文翻译（可选）
    ├── template.yml
    └── errors.yml
```

## 添加新语言

1. 在 `locales/` 目录下创建新的 YAML 文件，如 `ja.yml`
2. 在文件中添加翻译：
```yaml
ja:
  template:
    not_found: "テンプレートが見つかりません"
```
3. 在代码中使用：`t!("template.not_found", locale = "ja")`

## 最佳实践

1. **Key 命名规范**：使用点分隔符，如 `module.action.status`
2. **参数插值**：使用 `%{param}` 或 `{{param}}` 语法
3. **复数处理**：使用 `key_plural` 后缀
4. **默认值**：在 `t!()` 宏中使用 `default = "..."` 提供默认值

## 性能优化

- 翻译文件在编译时嵌入，运行时零 I/O
- `t!()` 宏在编译时展开，性能好
- 支持编译时检查（可选）

## 注意事项

- YAML 文件必须放在 `locales/` 目录下
- 在 `lib.rs` 或 `main.rs` 中调用 `rust_i18n::i18n!("locales")`
- 支持热重载（需要启用 `hot-reload` feature）
