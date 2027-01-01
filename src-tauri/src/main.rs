#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
use std::sync::atomic::{AtomicBool, Ordering};

const LATEST: &str = "https://api.github.com/repos/telliogluu3734-art/Globa/releases/latest";
const DOWNLOADS: &str = "https://github.com/telliogluu3734-art/Globa/releases/download/";

fn numbers(v: &str) -> Vec<u32> {
    v.trim_start_matches('v').split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

/// Returns the version and installer address when a newer release exists.
/// Offline, or while the repository is private, there is nothing to report.
fn newer() -> Option<(String, String)> {
    let body = ureq::get(LATEST).set("User-Agent", "Globa").call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    let tag = json["tag_name"].as_str()?;
    if numbers(tag) <= numbers(env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let url = json["assets"].as_array()?.iter()
        .find(|a| a["name"] == "Globa-Kurulum.exe")?["browser_download_url"].as_str()?;
    url.starts_with(DOWNLOADS).then(|| (tag.to_string(), url.to_string()))
}

fn download(url: &str) -> Option<std::path::PathBuf> {
    let path = std::env::temp_dir().join("Globa-Kurulum.exe");
    let mut reader = ureq::get(url).set("User-Agent", "Globa").call().ok()?.into_reader();
    let mut file = std::fs::File::create(&path).ok()?;
    std::io::copy(&mut reader, &mut file).ok()?;
    Some(path)
}

#[tauri::command]
fn check_update(app: tauri::AppHandle, lang: String) {
    static CHECKED: AtomicBool = AtomicBool::new(false);
    if CHECKED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let Some((version, url)) = newer() else { return };
        let (question, failed) = match lang.as_str() {
            "en" => (format!("A new version of Globa is available ({version}). Update now?"), "The update couldn't be downloaded."),
            "es" => (format!("Hay una versión nueva de Globa ({version}). ¿Actualizar ahora?"), "No se pudo descargar la actualización."),
            _ => (format!("Globa'nın yeni sürümü var ({version}). Şimdi güncellensin mi?"), "Güncelleme indirilemedi."),
        };
        let answer = MessageDialog::new().set_title("Globa").set_description(question)
            .set_buttons(MessageButtons::YesNo).show();
        if answer != MessageDialogResult::Yes {
            return;
        }
        match download(&url).and_then(|p| std::process::Command::new(p).spawn().ok()) {
            Some(_) => app.exit(0),
            None => {
                MessageDialog::new().set_title("Globa").set_description(failed).show();
            }
        }
    });
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![check_update])
        .run(tauri::generate_context!())
        .expect("Globa başlatılamadı");
}
