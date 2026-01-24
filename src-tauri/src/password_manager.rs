use tauri::{State};
use tokio::sync::Mutex;
use serde::{Deserialize, Serialize};
use crate::AppState;

// 账户信息结构体
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct AccountInfo {
    pub app_name: String,
    pub account: String,
    pub password: String,
}

// Tauri 命令：获取所有账户信息
#[tauri::command]
pub async fn get_all_accounts(state: State<'_, Mutex<AppState>>) -> Result<Vec<AccountInfo>, String> {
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
pub async fn add_account(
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
pub async fn update_account(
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
pub async fn delete_account(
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
