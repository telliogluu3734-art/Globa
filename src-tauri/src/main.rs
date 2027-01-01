#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

const LATEST: &str = "https://api.github.com/repos/telliogluu3734-art/Globa/releases/latest";
const DOWNLOADS: &str = "https://github.com/telliogluu3734-art/Globa/releases/download/";

fn numbers(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

/// Asks GitHub for the latest release. Err means it could not be reached;
/// Ok(None) means there is nothing newer than this build.
fn newer() -> Result<Option<(String, String)>, ()> {
    let body = ureq::get(LATEST).set("User-Agent", "Globa").call().map_err(|_| ())?.into_string().map_err(|_| ())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|_| ())?;
    let tag = json["tag_name"].as_str().ok_or(())?;
    if numbers(tag) <= numbers(env!("CARGO_PKG_VERSION")) {
        return Ok(None);
    }
    let url = json["assets"].as_array()
        .and_then(|a| a.iter().find(|a| a["name"] == "Globa-Kurulum.exe"))
        .and_then(|a| a["browser_download_url"].as_str());
    Ok(url.filter(|u| u.starts_with(DOWNLOADS)).map(|u| (tag.to_string(), u.to_string())))
}

fn download(url: &str) -> Option<std::path::PathBuf> {
    let path = std::env::temp_dir().join("Globa-Kurulum.exe");
    let mut reader = ureq::get(url).set("User-Agent", "Globa").call().ok()?.into_reader();
    let mut file = std::fs::File::create(&path).ok()?;
    std::io::copy(&mut reader, &mut file).ok()?;
    Some(path)
}

#[tauri::command]
async fn update_info() -> serde_json::Value {
    let found = tauri::async_runtime::spawn_blocking(newer).await.unwrap_or(Err(()));
    serde_json::json!({
        "current": env!("CARGO_PKG_VERSION"),
        "reached": found.is_ok(),
        "latest": found.ok().flatten().map(|(version, _)| version),
    })
}

/// Installs over the running copy: the installer shows only a progress bar (/P),
/// keeps the existing install and its data (/UPDATE) and reopens the app (/R).
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (_, url) = newer().ok().flatten().ok_or("no update")?;
        let path = download(&url).ok_or("download failed")?;
        std::process::Command::new(path).args(["/P", "/R", "/UPDATE"]).spawn().map_err(|_| "start failed")?;
        Ok::<(), &str>(())
    })
    .await
    .map_err(|e| e.to_string())??;
    app.exit(0);
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![update_info, install_update])
        .run(tauri::generate_context!())
        .expect("Globa başlatılamadı");
}
