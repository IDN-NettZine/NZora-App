use serde_json::{json, Value};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

// Kunci disimpan di folder data aplikasi pada perangkat ini, tidak ikut di build.
fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("gemini.json"))
}

fn oauth_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("google_oauth.json"))
}

#[tauri::command]
fn save_key(app: AppHandle, key: String, model: String) -> Result<(), String> {
    let data = json!({ "key": key.trim(), "model": model.trim() });
    fs::write(config_path(&app)?, data.to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_gemini_model(app: AppHandle, model: String) -> Result<(), String> {
    let path = config_path(&app)?;
    let raw = fs::read_to_string(&path)
        .map_err(|_| "Isi API key Gemini terlebih dahulu.".to_string())?;
    let mut cfg: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    cfg["model"] = json!(model.trim());
    fs::write(path, cfg.to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_gemini_models(app: AppHandle, key: Option<String>) -> Result<Vec<Value>, String> {
    let api_key = match key.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(k) => k.to_string(),
        None => {
            let raw = fs::read_to_string(config_path(&app)?)
                .map_err(|_| "Isi API key Gemini terlebih dahulu.".to_string())?;
            let cfg: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            cfg["key"].as_str().unwrap_or("").trim().to_string()
        }
    };
    if api_key.is_empty() {
        return Err("API key Gemini kosong.".into());
    }
    let res = reqwest::Client::new()
        .get("https://generativelanguage.googleapis.com/v1beta/models?pageSize=100")
        .header("x-goog-api-key", api_key)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = res.status();
    let data: Value = res.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(
            data["error"]["message"]
                .as_str()
                .unwrap_or("Gagal mengambil daftar model Gemini.")
                .to_string(),
        );
    }
    let mut list: Vec<Value> = data["models"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter(|m| {
                    m["supportedGenerationMethods"]
                        .as_array()
                        .map(|methods| methods.iter().any(|x| x.as_str() == Some("generateContent")))
                        .unwrap_or(false)
                })
                .filter_map(|m| {
                    let full = m["name"].as_str()?;
                    let id = full.strip_prefix("models/").unwrap_or(full);
                    if !id.contains("gemini") {
                        return None;
                    }
                    let label = m["displayName"].as_str().unwrap_or(id);
                    Some(json!({ "id": id, "name": label }))
                })
                .collect()
        })
        .unwrap_or_default();
    list.reverse();
    Ok(list)
}

#[tauri::command]
fn save_google_oauth(app: AppHandle, client_id: String, client_secret: String) -> Result<(), String> {
    let cid = client_id.trim();
    if cid.is_empty() {
        return Err("Client ID Google Cloud tidak boleh kosong.".into());
    }
    let data = json!({ "client_id": cid, "client_secret": client_secret.trim() });
    fs::write(oauth_path(&app)?, data.to_string()).map_err(|e| e.to_string())
}

fn resolve_google_oauth(app: &AppHandle) -> Option<(String, String)> {
    if let Some((cid, csec)) = oauth_path(app)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|v| {
            let cid = v["client_id"].as_str().unwrap_or("").trim().to_string();
            let csec = v["client_secret"].as_str().unwrap_or("").trim().to_string();
            if cid.is_empty() { None } else { Some((cid, csec)) }
        })
    {
        return Some((cid, csec));
    }
    let cid = option_env!("NZORA_GOOGLE_CLIENT_ID").unwrap_or("").trim().to_string();
    let csec = option_env!("NZORA_GOOGLE_CLIENT_SECRET").unwrap_or("").trim().to_string();
    if cid.is_empty() { None } else { Some((cid, csec)) }
}

#[tauri::command]
fn has_google_oauth(app: AppHandle) -> bool {
    resolve_google_oauth(&app).is_some()
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

fn base64url(data: &[u8]) -> String {
    const TBL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
        if i + 1 < data.len() {
            out.push(TBL[((n >> 6) & 63) as usize] as char);
        }
        if i + 2 < data.len() {
            out.push(TBL[(n & 63) as usize] as char);
        }
        i += 3;
    }
    out
}

fn sha256(input: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = input.to_vec();
    let bit_len = (input.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let vals = [a, b, c, d, e, f, g, hh];
        for i in 0..8 {
            h[i] = h[i].wrapping_add(vals[i]);
        }
    }
    let mut digest = [0u8; 32];
    for (i, val) in h.iter().enumerate() {
        digest[4 * i..4 * i + 4].copy_from_slice(&val.to_be_bytes());
    }
    digest
}

fn gen_token(seed_extra: u64) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(123456789);
    let raw = format!("nzora-{}-{}-{}", nanos, std::process::id(), seed_extra);
    let d1 = sha256(raw.as_bytes());
    let d2 = sha256(&d1);
    let mut combined = [0u8; 48];
    combined[..32].copy_from_slice(&d1);
    combined[32..].copy_from_slice(&d2[..16]);
    base64url(&combined)
}

fn open_browser(app: &AppHandle, url: &str) -> Result<(), String> {
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("Gagal membuka browser: {}", e))
}

#[tauri::command]
async fn google_oauth_login(app: AppHandle) -> Result<Value, String> {
    let (client_id, client_secret) = resolve_google_oauth(&app)
        .ok_or_else(|| "Google Cloud OAuth Client ID belum diatur.".to_string())?;

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Gagal membuka port lokal untuk OAuth: {}", e))?;
    let port = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{}", port);

    let verifier = gen_token(1);
    let challenge = base64url(&sha256(verifier.as_bytes()));
    let state = gen_token(2);

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}&prompt=select_account",
        url_encode(&client_id),
        url_encode(&redirect_uri),
        url_encode("openid email profile"),
        url_encode(&challenge),
        url_encode(&state),
    );

    open_browser(&app, &auth_url)?;

    let expected_state = state.clone();
    let code = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        listener.set_nonblocking(false).ok();
        let start = std::time::Instant::now();
        loop {
            if start.elapsed() > Duration::from_secs(120) {
                return Err("Waktu tunggu login Google habis (120 detik).".into());
            }
            let (mut stream, _) = listener.accept().map_err(|e| e.to_string())?;
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let path = first_line.split_whitespace().nth(1).unwrap_or("/");
            if path.starts_with("/favicon.ico") {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                continue;
            }
            let query = path.splitn(2, '?').nth(1).unwrap_or("");
            let mut got_code = String::new();
            let mut got_state = String::new();
            let mut got_err = String::new();
            for pair in query.split('&') {
                let mut kv = pair.splitn(2, '=');
                let k = kv.next().unwrap_or("");
                let v = url_decode(kv.next().unwrap_or(""));
                match k {
                    "code" => got_code = v,
                    "state" => got_state = v,
                    "error" => got_err = v,
                    _ => {}
                }
            }
            let html = if !got_err.is_empty() || got_code.is_empty() || got_state != expected_state {
                "<!doctype html><html><body style='font-family:sans-serif;text-align:center;padding:48px'><h2>Login Google dibatalkan atau gagal</h2><p>Silakan tutup tab ini dan coba lagi di NZora.</p></body></html>"
            } else {
                "<!doctype html><html><body style='font-family:sans-serif;text-align:center;padding:48px;background:#f1f3f1;color:#111816'><h2>Login Google Berhasil!</h2><p>Kamu bisa menutup tab browser ini dan kembali ke aplikasi NZora.</p></body></html>"
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
            let _ = stream.write_all(resp.as_bytes());
            let _ = stream.flush();

            if !got_err.is_empty() {
                return Err(format!("Login Google dibatalkan: {}", got_err));
            }
            if got_state != expected_state || got_code.is_empty() {
                return Err("Respons OAuth Google tidak valid.".into());
            }
            return Ok(got_code);
        }
    })
    .await
    .map_err(|e| e.to_string())??;

    let mut form_body = format!(
        "code={}&client_id={}&redirect_uri={}&code_verifier={}&grant_type=authorization_code",
        url_encode(&code),
        url_encode(&client_id),
        url_encode(&redirect_uri),
        url_encode(&verifier),
    );
    if !client_secret.is_empty() {
        form_body.push_str("&client_secret=");
        form_body.push_str(&url_encode(&client_secret));
    }

    let client = reqwest::Client::new();
    let token_res = client
        .post("https://oauth2.googleapis.com/token")
        .header("content-type", "application/x-www-form-urlencoded")
        .timeout(Duration::from_secs(30))
        .body(form_body)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let token_status = token_res.status();
    let token_data: Value = token_res.json().await.map_err(|e| e.to_string())?;
    if !token_status.is_success() {
        return Err(
            token_data["error_description"]
                .as_str()
                .or_else(|| token_data["error"].as_str())
                .unwrap_or("Gagal menukar token OAuth Google.")
                .to_string(),
        );
    }

    let access_token = token_data["access_token"]
        .as_str()
        .ok_or_else(|| "Access token Google tidak ditemukan.".to_string())?;

    let user_res = client
        .get("https://www.googleapis.com/oauth2/v3/userinfo")
        .bearer_auth(access_token)
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let user_status = user_res.status();
    let user_data: Value = user_res.json().await.map_err(|e| e.to_string())?;
    if !user_status.is_success() {
        return Err("Gagal mengambil profil Google.".into());
    }

    Ok(json!({
        "name": user_data["name"].as_str().or_else(|| user_data["given_name"].as_str()).unwrap_or("Pengguna Google"),
        "email": user_data["email"].as_str().unwrap_or(""),
        "picture": user_data["picture"].as_str().unwrap_or("")
    }))
}

#[tauri::command]
async fn detect_ip_location() -> Result<Value, String> {
    let res = reqwest::Client::new()
        .get("http://ip-api.com/json/?fields=status,message,country,regionName,city,lat,lon,timezone")
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| format!("Gagal mendeteksi lokasi: {}", e))?;
    let data: Value = res.json().await.map_err(|e| e.to_string())?;
    if data["status"].as_str() != Some("success") {
        return Err(data["message"].as_str().unwrap_or("Gagal membaca lokasi IP.").to_string());
    }
    Ok(json!({
        "lat": data["lat"],
        "lon": data["lon"],
        "city": data["city"].as_str().or_else(|| data["regionName"].as_str()).unwrap_or("Lokasi Terdeteksi"),
        "country": data["country"].as_str().unwrap_or(""),
        "timezone": data["timezone"].as_str().unwrap_or("")
    }))
}

#[tauri::command]
async fn reverse_geocode(lat: f64, lon: f64) -> Result<Value, String> {
    let url = format!(
        "https://api.bigdatacloud.net/data/reverse-geocode-client?latitude={}&longitude={}&localityLanguage=id",
        lat, lon
    );
    let res = reqwest::Client::new()
        .get(url)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let data: Value = res.json().await.map_err(|e| e.to_string())?;
    let city = data["city"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or_else(|| data["locality"].as_str().filter(|s| !s.is_empty()))
        .or_else(|| data["principalSubdivision"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or("Lokasi GPS");
    let country = data["countryName"].as_str().unwrap_or("");
    Ok(json!({ "lat": lat, "lon": lon, "city": city, "country": country }))
}

#[tauri::command]
async fn fetch_prayer_times(lat: f64, lon: f64) -> Result<Value, String> {
    // Method 20 = Kementerian Agama Republik Indonesia (KEMENAG)
    let url = format!(
        "https://api.aladhan.com/v1/timings?latitude={}&longitude={}&method=20",
        lat, lon
    );
    let res = reqwest::Client::new()
        .get(url)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("Gagal mengambil jadwal adzan: {}", e))?;
    let data: Value = res.json().await.map_err(|e| e.to_string())?;
    let t = &data["data"]["timings"];
    if t.is_null() {
        return Err("Jadwal adzan tidak ditemukan untuk lokasi ini.".into());
    }
    Ok(json!({
        "Fajr": t["Fajr"].as_str().unwrap_or("04:45"),
        "Dhuhr": t["Dhuhr"].as_str().unwrap_or("12:00"),
        "Asr": t["Asr"].as_str().unwrap_or("15:15"),
        "Maghrib": t["Maghrib"].as_str().unwrap_or("18:00"),
        "Isha": t["Isha"].as_str().unwrap_or("19:15")
    }))
}

#[tauri::command]
fn send_native_notif(app: AppHandle, title: String, body: String) -> Result<(), String> {
    app.notification()
        .builder()
        .title(title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_mini_mode(app: AppHandle, enable: bool) -> Result<(), String> {
    #[cfg(desktop)]
    {
        if let Some(win) = app.get_webview_window("main") {
            win.set_always_on_top(enable).map_err(|e| e.to_string())?;
            if enable {
                win.set_size(tauri::LogicalSize::new(380.0, 290.0))
                    .map_err(|e| e.to_string())?;
            } else {
                win.set_size(tauri::LogicalSize::new(1100.0, 780.0))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    #[cfg(not(desktop))]
    {
        let _ = (app, enable);
    }
    Ok(())
}

#[tauri::command]
async fn ask_gemini(app: AppHandle, prompt: String, as_json: bool) -> Result<String, String> {
    let raw = fs::read_to_string(config_path(&app)?)
        .map_err(|_| "Isi API key Gemini di menu Atur.".to_string())?;
    let cfg: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        cfg["model"].as_str().unwrap_or("gemini-2.5-flash")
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
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            save_key,
            set_gemini_model,
            list_gemini_models,
            detect_ip_location,
            reverse_geocode,
            fetch_prayer_times,
            send_native_notif,
            set_mini_mode,
            ask_gemini,
            save_google_oauth,
            has_google_oauth,
            google_oauth_login
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan NZora");
}
