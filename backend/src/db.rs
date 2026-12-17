use std::{str::FromStr, time::Duration};

use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};

/// Tạo pool kết nối "lười": chưa mở kết nối nào cho tới khi có query đầu tiên.
/// Chỉ lỗi khi DATABASE_URL sai cú pháp.
///
/// - `statement_cache_capacity(0)`: bắt buộc với Supabase Transaction Pooler (cổng 6543).
/// - `max_connections` nhỏ: phù hợp serverless.
pub fn lazy_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let options = PgConnectOptions::from_str(database_url)?.statement_cache_capacity(0);

    Ok(PgPoolOptions::new()
        .max_connections(3)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy_with(options))
}
