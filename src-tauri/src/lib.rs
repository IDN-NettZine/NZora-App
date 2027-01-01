use serde_json::{json, Value};
use std::{fs, path::PathBuf, time::Duration};
use tauri::{AppHandle, Manager};

// Kunci disimpan di folder data aplikasi pada perangkat ini, tidak ikut di build.
fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("gemini.json"))
}

#[tauri::command]
fn save_key(app: AppHandle, key: String, model: String) -> Result<(), String> {
    let data = json!({ "key": key.trim(), "model": model.trim() });
    fs::write(config_path(&app)?, data.to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn ask_gemini(app: AppHandle, prompt: String, as_json: bool) -> Result<String, String> {
    let raw = fs::read_to_string(config_path(&app)?)
        .map_err(|_| "Isi API key Gemini di menu Atur.".to_string())?;
    let cfg: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        cfg["model"].as_str().unwrap_or("gemini-3.8-flash")
    );
    let mut body = json!({ "contents": [{ "role": "user", "parts": [{ "text": prompt }] }] });
    if as_json {
        body["generationConfig"] = json!({ "responseMimeType": "application/json" });
    }
    let res = reqwest::Client::new()
        .post(url)
        .header("x-goog-api-key", cfg["key"].as_str().unwrap_or(""))
        .timeout(Duration::from_secs(60))
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = res.status();
    let data: Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(data["error"]["message"].as_str().unwrap_or("Gemini menolak permintaan.").to_string());
    }
    let text: String = data["candidates"][0]["content"]["parts"]
        .as_array()
        .map(|parts| {
            parts.iter()
                .filter(|p| p["thought"] != true)
                .filter_map(|p| p["text"].as_str())
                .collect()
        })
        .unwrap_or_default();
    if text.is_empty() { Err("Gemini tidak mengirim jawaban.".into()) } else { Ok(text) }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![save_key, ask_gemini])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan NZora");
}
