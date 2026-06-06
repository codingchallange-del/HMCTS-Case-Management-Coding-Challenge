use crate::errors::AppError;

const TITLE_MAX_LEN: usize = 200;
const DESCRIPTION_MAX_LEN: usize = 2000;

pub fn validate_required_title(title: &str) -> Result<String, AppError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("title is required"));
    }
    if trimmed.len() > TITLE_MAX_LEN {
        return Err(AppError::bad_request("title must be <= 200 chars"));
    }
    Ok(trimmed.to_string())
}

pub fn validate_optional_title(title: Option<&str>) -> Result<Option<String>, AppError> {
    match title {
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Err(AppError::bad_request("title cannot be empty"));
            }
            if trimmed.len() > TITLE_MAX_LEN {
                return Err(AppError::bad_request("title must be <= 200 chars"));
            }
            Ok(Some(trimmed.to_string()))
        }
        None => Ok(None),
    }
}

pub fn validate_optional_description(desc: Option<&str>) -> Result<(), AppError> {
    if let Some(value) = desc
        && value.len() > DESCRIPTION_MAX_LEN
    {
        return Err(AppError::bad_request("description must be <= 2000 chars"));
    }
    Ok(())
}
