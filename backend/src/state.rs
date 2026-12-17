use sqlx::PgPool;

/// Dữ liệu dùng chung cho mọi handler. Thêm field mới ở đây khi cần (vd: storage client).
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}
