# 模板相关错误
error-template-not-found = 模板不存在
    .hint = 请检查模板 ID 是否正确

error-template-create-failed = 创建模板失败
    .hint = 请检查输入并重试

error-template-update-failed = 更新模板失败
    .hint = 模板可能已被删除

error-template-delete-failed = 删除模板失败
    .hint = 请稍后重试

# 成功消息
success-template-created = 模板创建成功
success-template-updated = 模板更新成功
success-template-deleted = 模板删除成功

# 通用错误
error-db = 数据库错误：{$details}
error-validation = 字段验证错误：{$field}
error-unauthorized = 未授权
error-forbidden = 禁止访问

# 欢迎消息（带参数）
welcome = 欢迎，{$name}！

# 复数支持
items-count = {$count ->
    [0] 没有项目
    [1] {$count} 个项目
    *[other] {$count} 个项目
}

# 性别支持（高级功能）
user-greeting = { $gender ->
    [male] 欢迎他
    [female] 欢迎她
    *[other] 欢迎他们
}
