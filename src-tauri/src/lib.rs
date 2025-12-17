use serde::{Deserialize, Serialize};
use sqlx::{Pool, Sqlite, SqlitePool};
use tauri::{Manager, State};
use tokio::sync::Mutex;

// 账户信息结构体
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AccountInfo {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub password: String,
}

// 应用状态，包含数据库连接池
pub struct AppState {
    pub db: Pool<Sqlite>,
}

// 初始化数据库
async fn init_database() -> Result<SqlitePool, sqlx::Error> {
    // 使用内存数据库进行测试
    let db_url = "sqlite::memory:";
    
    println!("使用内存数据库: {}", db_url);
    
    let pool = SqlitePool::connect(db_url).await?;
    
    // 创建账户表
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS accounts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            website TEXT NOT NULL,
            username TEXT NOT NULL,
            password TEXT NOT NULL,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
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
            ("https://github.com", "john_doe", "MySecurePassword123!"),
            ("https://gmail.com", "john.doe@gmail.com", "AnotherPassword456@"),
            ("https://stackoverflow.com", "johndoe", "StackOverflow789#"),
            ("https://linkedin.com", "john-doe", "LinkedIn2023$"),
            ("https://amazon.com", "johndoe123", "Shopping987%"),
            ("https://netflix.com", "john_doe_viewer", "NetflixPass321^"),
        ];
        
        for (website, username, password) in sample_accounts {
            sqlx::query(
                "INSERT INTO accounts (website, username, password) VALUES (?, ?, ?)"
            )
            .bind(website)
            .bind(username)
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
        "SELECT id, website, username, password FROM accounts ORDER BY website"
    )
    .fetch_all(&app_state.db)
    .await
    .map_err(|e| format!("查询数据库失败: {}", e))?;
    
    Ok(accounts)
}

// Tauri 命令：添加新账户
#[tauri::command]
async fn add_account(
    website: String,
    username: String,
    password: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<i64, String> {
    let app_state = state.lock().await;
    
    let result = sqlx::query(
        "INSERT INTO accounts (website, username, password) VALUES (?, ?, ?)"
    )
    .bind(&website)
    .bind(&username)
    .bind(&password)
    .execute(&app_state.db)
    .await
    .map_err(|e| format!("插入数据失败: {}", e))?;
    
    Ok(result.last_insert_rowid())
}

// Tauri 命令：更新账户信息
#[tauri::command]
async fn update_account(
    id: i64,
    website: String,
    username: String,
    password: String,
    state: State<'_, Mutex<AppState>>,
) -> Result<(), String> {
    let app_state = state.lock().await;
    
    sqlx::query(
        "UPDATE accounts SET website = ?, username = ?, password = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?"
    )
    .bind(&website)
    .bind(&username)
    .bind(&password)
    .bind(id)
    .execute(&app_state.db)
    .await
    .map_err(|e| format!("更新数据失败: {}", e))?;
    
    Ok(())
}

// Tauri 命令：删除账户
#[tauri::command]
async fn delete_account(id: i64, state: State<'_, Mutex<AppState>>) -> Result<(), String> {
    let app_state = state.lock().await;
    
    sqlx::query("DELETE FROM accounts WHERE id = ?")
        .bind(id)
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
