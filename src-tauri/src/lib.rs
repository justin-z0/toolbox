use sqlx::{Pool, Sqlite, SqlitePool};
use tauri::{Manager};
use tokio::sync::Mutex;

// 导入密码管理器模块
mod password_manager;

// 应用状态，包含数据库连接池
pub struct AppState {
    pub db: Pool<Sqlite>,
}

// 初始化数据库
async fn init_database() -> Result<SqlitePool, sqlx::Error> {
    // 使用文件数据库，存储在应用数据目录
    let mut db_path = std::env::current_dir().expect("Failed to get current directory");
    db_path.push("toolbox.db");
    let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

    println!("使用文件数据库: {}", db_url);

    let pool = SqlitePool::connect(&db_url).await?;

    // 创建账户表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
            app_name TEXT NOT NULL,
            account TEXT NOT NULL,
            password TEXT NOT NULL,
            PRIMARY KEY (app_name, account)
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

// #[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 同步初始化数据库
            let rt = tokio::runtime::Runtime::new().unwrap();
            match rt.block_on(init_database()) {
                Ok(pool) => {
                    println!("数据库初始化成功");
                    let app_state = AppState { db: pool };
                    app.manage(Mutex::new(app_state));
                }
                Err(e) => {
                    eprintln!("数据库初始化失败: {}", e);
                    return Err(Box::new(e));
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            password_manager::get_all_accounts,
            password_manager::add_account,
            password_manager::update_account,
            password_manager::delete_account
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
