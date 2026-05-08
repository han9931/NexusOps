use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            message: "success".to_string(),
            data: Some(data),
        }
    }

    pub fn ok_msg(msg: impl Into<String>, data: T) -> Self {
        Self {
            code: 0,
            message: msg.into(),
            data: Some(data),
        }
    }

    pub fn err(code: i32, msg: impl Into<String>) -> Self {
        Self {
            code,
            message: msg.into(),
            data: None,
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::err(1001, msg)
    }

    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::err(1002, msg)
    }

    pub fn internal_error(msg: impl Into<String>) -> Self {
        Self::err(1003, msg)
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::err(1004, msg)
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, total: i64, page: i64, page_size: i64) -> Self {
        let total_pages = if page_size > 0 {
            (total + page_size - 1) / page_size
        } else {
            0
        };
        Self {
            items,
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct EmptyData;
