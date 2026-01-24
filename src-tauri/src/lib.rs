use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite, SqlitePool};
use tauri::{Manager, State};
use tokio::sync::Mutex;

// 账户信息结构体
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AccountInfo {
    pub app_name: String,
    pub account: String,
    pub password: String,
}

// 应用状态，包含数据库连接池
pub struct AppState {
    pub db: Pool<Sqlite>,
}

// 初始化数据库
async fn init_database() -> Result<SqlitePool, sqlx::Error> {
    // 使用内存数据库进行演示，避免文件权限问题
    let db_url = "sqlite::memory:";

    println!("使用内存数据库: {}", db_url);

    let pool = SqlitePool::connect(db_url).await?;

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

    // 插入一些示例数据（仅在表为空时）
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM accounts")
        .fetch_one(&pool)
        .await?;

    if count.0 == 0 {
        let sample_accounts = vec![
            ("GitHub", "john_doe", "MySecurePassword123!"),
            ("Gmail", "john.doe@gmail.com", "AnotherPassword456@"),
            ("Stack Overflow", "johndoe", "StackOverflow789#"),
            ("LinkedIn", "john-doe", "LinkedIn2023$"),
            ("Amazon", "johndoe123", "Shopping987%"),
            ("Netflix", "john_doe_viewer", "NetflixPass321^"),
        ];

        for (app_name, account, password) in sample_accounts {
            sqlx::query(
                "INSERT INTO accounts (app_name, account, password) VALUES (?, ?, ?)"
            )
            .bind(app_name)
            .bind(account)
            .bind(password)
            .execute(&pool)
            .await?;
        }
    }

    Ok(pool)
}

// Tauri 命令：获取所有账户信息
#[tauri::command]
async fn get_all_accounts(state: State<'_, Mutex<AppState>>) -> Result<Vec<AccountInfo>, String> {
    let app_state = state.lock().await;

    let accounts = sqlx::query_as::<_, AccountInfo>(
        "SELECT app_name, account, password FROM accounts ORDER BY app_name"
    )
    .fetch_all(&app_state.db)
    .await
    .map_err(|e| format!("查询数据库失败: {}", e))?;

    Ok(accounts)
}

// Tauri 命令：添加新账户
#[tauri::command]
async fn add_account(
    app_name: String,
    account: String,
    password: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().await;

    sqlx::query(
        "INSERT OR REPLACE INTO accounts (app_name, account, password) VALUES (?, ?, ?)"
    )
    .bind(&app_name)
    .bind(&account)
    .bind(&password)
    .execute(&app_state.db)
    .await
    .map_err(|e| format!("插入数据失败: {}", e))?;

    Ok(())
}

// Tauri 命令：更新账户信息
#[tauri::command]
async fn update_account(
    old_app_name: String,
    old_account: String,
    new_app_name: String,
    new_account: String,
    password: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().await;

    // 首先检查是否需要更新主键
    if old_app_name != new_app_name || old_account != new_account {
        // 如果主键发生变化，先删除旧记录
        sqlx::query("DELETE FROM accounts WHERE app_name = ? AND account = ?")
            .bind(&old_app_name)
            .bind(&old_account)
            .execute(&app_state.db)
            .await
            .map_err(|e| format!("删除旧数据失败: {}", e))?;

        // 然后插入新记录
        sqlx::query("INSERT INTO accounts (app_name, account, password) VALUES (?, ?, ?)")
            .bind(&new_app_name)
            .bind(&new_account)
            .bind(&password)
            .execute(&app_state.db)
            .await
            .map_err(|e| format!("插入新数据失败: {}", e))?;
    } else {
        // 如果主键没有变化，直接更新密码
        sqlx::query("UPDATE accounts SET password = ? WHERE app_name = ? AND account = ?")
            .bind(&password)
            .bind(&old_app_name)
            .bind(&old_account)
            .execute(&app_state.db)
            .await
            .map_err(|e| format!("更新数据失败: {}", e))?;
    }

    Ok(())
}

// Tauri 命令：删除账户
#[tauri::command]
async fn delete_account(
    app_name: String,
    account: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().await;

    sqlx::query("DELETE FROM accounts WHERE app_name = ? AND account = ?")
        .bind(&app_name)
        .bind(&account)
        .execute(&app_state.db)
        .await
        .map_err(|e| format!("删除数据失败: {}", e))?;

    Ok(())
}

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// #[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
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
            greet,
            get_all_accounts,
            add_account,
            update_account,
            delete_account
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
