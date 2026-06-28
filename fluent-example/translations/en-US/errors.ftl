# Template related errors
error-template-not-found = Template not found
    .hint = Please check if the template ID is correct

error-template-create-failed = Failed to create template
    .hint = Please check your input and try again

error-template-update-failed = Failed to update template
    .hint = The template may have been deleted

error-template-delete-failed = Failed to delete template
    .hint = Please try again later

# Success messages
success-template-created = Template created successfully
success-template-updated = Template updated successfully
success-template-deleted = Template deleted successfully

# Generic errors
error-db = Database error: {$details}
error-validation = Validation error on field: {$field}
error-unauthorized = Unauthorized
error-forbidden = Forbidden

# Welcome message with parameter
welcome = Welcome, {$name}!

# Plural support
items-count = {$count ->
    [0] No items
    [1] {$count} item
    *[other] {$count} items
}

# Gender support (advanced)
user-greeting = { $gender ->
    [male] Welcome him
    [female] Welcome her
    *[other] Welcome them
}
