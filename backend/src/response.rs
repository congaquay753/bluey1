use axum::Json;
use serde::Serialize;

/// Vỏ chuẩn cho phản hồi thành công: `{ "data": ... }`.
/// Sau này có thể thêm `meta` (phân trang) mà không phá FE.
#[derive(Debug, Serialize)]
pub struct DataBody<T> {
    pub data: T,
}

pub fn ok<T: Serialize>(data: T) -> Json<DataBody<T>> {
    Json(DataBody { data })
}
