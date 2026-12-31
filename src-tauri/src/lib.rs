use std::{fs, io::{Read, Write}, net::TcpListener, path::PathBuf, process::Command, time::Duration};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rand::{distributions::Alphanumeric, Rng};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, Manager};

// Public update manifest in the Appel Client GitHub repository.
// Users only see the normal update prompt, not this endpoint.
const UPDATE_MANIFEST_URL: &str = "https://raw.githubusercontent.com/AppeledMC/appel-client/main/update.json";
const LAUNCHER_VERSION: &str = "0.2.0";
// Microsoft Entra's consumer flow expects the standard offline_access scope
// alongside the Xbox sign-in scope. xboxlive.offline_access is not required
// for this desktop code-exchange flow.
const XBOX_SCOPE: &str = "offline_access XboxLive.signin";

fn profile_root(app: &AppHandle) -> Result<PathBuf, String> {
    let root = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not resolve Appel Client data folder: {error}"))?
        .join("instances");
    fs::create_dir_all(&root).map_err(|error| format!("Could not create profile folder: {error}"))?;
    Ok(root)
}

fn valid_profile_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
}

#[derive(Serialize)]
struct ProfileFolders {
    root: String,
    mods: String,
    saves: String,
    logs: String,
    config: String,
}

#[derive(Serialize)]
struct ProfileStatus {
    folders: ProfileFolders,
    java_executable: Option<String>,
    java_version: Option<String>,
    state: String,
    message: String,
}

fn find_java(explicit: &str) -> Option<PathBuf> {
    let requested = explicit.trim();
    if !requested.is_empty() {
        let path = PathBuf::from(requested);
        if path.is_file() { return Some(path); }
    }
    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        let path = PathBuf::from(java_home).join("bin").join("java.exe");
        if path.is_file() { return Some(path); }
    }
    let output = Command::new("where.exe").arg("java").output().ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .map(PathBuf::from)
        .find(|path| path.is_file())
}

#[tauri::command]
fn prepare_profile(
    app: AppHandle,
    profile_id: String,
    version: String,
    loader: String,
    java_path: String,
    ram: f32,
) -> Result<ProfileStatus, String> {
    if !valid_profile_id(&profile_id) { return Err("Invalid profile id.".to_string()); }
    if version.trim().is_empty() { return Err("Minecraft version is required.".to_string()); }
    if !(1.0..=16.0).contains(&ram) { return Err("RAM must be between 1 and 16 GB.".to_string()); }
    let folders = ensure_profile(app.clone(), profile_id.clone())?;
    let _ = app.emit("install-progress", serde_json::json!({"profileId": profile_id, "step": "folders", "progress": 20, "message": "Profile folders ready"}));
    let java = find_java(&java_path);
    let java_version = java.as_ref().and_then(|executable| {
        Command::new(executable).arg("-version").output().ok().map(|output| {
            let text = String::from_utf8_lossy(&output.stderr);
            text.lines().next().unwrap_or("Java detected").to_string()
        })
    });
    let _ = app.emit("install-progress", serde_json::json!({"profileId": profile_id, "step": "java", "progress": 60, "message": if java.is_some() { "Java detected" } else { "Java not found" }}));
    let state_file = PathBuf::from(&folders.root).join("appel-profile.json");
    let state = serde_json::json!({
        "profileId": profile_id,
        "minecraftVersion": version,
        "loader": loader,
        "javaExecutable": java.as_ref().map(|path| path.to_string_lossy().into_owned()),
        "javaVersion": java_version,
        "ramGb": ram,
        "prepared": true,
        "gameInstalled": false,
    });
    fs::write(&state_file, serde_json::to_vec_pretty(&state).map_err(|error| error.to_string())?)
        .map_err(|error| format!("Could not save profile state: {error}"))?;
    let message = if java.is_some() {
        "Profile prepared. Java is available; game files still need to be downloaded."
    } else {
        "Profile folders prepared, but Java was not found."
    };
    let _ = app.emit("install-progress", serde_json::json!({"profileId": profile_id, "step": "complete", "progress": 100, "message": message}));
    Ok(ProfileStatus { folders, java_executable: java.map(|path| path.to_string_lossy().into_owned()), java_version, state: "prepared".to_string(), message: message.to_string() })
}

#[tauri::command]
fn ensure_profile(app: AppHandle, profile_id: String) -> Result<ProfileFolders, String> {
    if !valid_profile_id(&profile_id) {
        return Err("Invalid profile id.".to_string());
    }
    let root = profile_root(&app)?.join(profile_id);
    let mods = root.join("mods");
    let saves = root.join("saves");
    let logs = root.join("logs");
    let config = root.join("config");
    for folder in [&root, &mods, &saves, &logs, &config] {
        fs::create_dir_all(folder).map_err(|error| format!("Could not create {}: {error}", folder.display()))?;
    }
    Ok(ProfileFolders {
        root: root.to_string_lossy().into_owned(),
        mods: mods.to_string_lossy().into_owned(),
        saves: saves.to_string_lossy().into_owned(),
        logs: logs.to_string_lossy().into_owned(),
        config: config.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
fn open_profile_folder(app: AppHandle, profile_id: String) -> Result<(), String> {
    let folders = ensure_profile(app, profile_id)?;
    Command::new("explorer.exe")
        .arg(folders.root)
        .spawn()
        .map_err(|error| format!("Could not open profile folder: {error}"))?;
    Ok(())
}

#[tauri::command]
fn launch_java(java_path: String, working_directory: String, args: Vec<String>) -> Result<u32, String> {
    let executable = PathBuf::from(java_path);
    let directory = PathBuf::from(working_directory);
    if !executable.is_file() {
        return Err("The selected Java executable was not found.".to_string());
    }
    if !directory.is_dir() {
        return Err("The selected profile directory was not found.".to_string());
    }
    let child = Command::new(executable)
        .args(args)
        .current_dir(directory)
        .spawn()
        .map_err(|error| format!("Minecraft could not be started: {error}"))?;
    Ok(child.id())
}

fn encode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut output, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            output.push(byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
        output
    })
}

fn random_string(length: usize) -> String {
    rand::thread_rng().sample_iter(&Alphanumeric).take(length).map(char::from).collect()
}

fn error_body(response: reqwest::blocking::Response, label: &str) -> String {
    let status = response.status();
    let body = response.text().unwrap_or_else(|_| "(response body unavailable)".to_string());
    format!("{label} ({status}): {body}")
}

#[derive(Serialize)]
struct MicrosoftAccount {
    id: String,
    name: String,
    access_token: String,
    refresh_token: String,
}

#[derive(Deserialize, Serialize)]
struct UpdateInfo {
    available: bool,
    version: String,
    notes: String,
    download_url: String,
    sha256: String,
}

fn version_parts(version: &str) -> Vec<u32> {
    version.split('.').map(|part| part.parse::<u32>().unwrap_or(0)).collect()
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let a = version_parts(candidate);
    let b = version_parts(current);
    (0..a.len().max(b.len())).map(|index| (a.get(index).copied().unwrap_or(0), b.get(index).copied().unwrap_or(0))).find(|(left, right)| left != right).map(|(left, right)| left > right).unwrap_or(false)
}

#[tauri::command]
fn check_for_update() -> Result<UpdateInfo, String> {
    let response = Client::new().get(UPDATE_MANIFEST_URL).timeout(Duration::from_secs(8)).send().map_err(|error| format!("Update check failed: {error}"))?;
    if !response.status().is_success() { return Err(format!("Update manifest returned {}", response.status())); }
    let manifest: Value = response.json().map_err(|error| format!("Invalid update manifest: {error}"))?;
    let version = manifest["version"].as_str().ok_or("Update manifest has no version.")?.to_string();
    let download_url = manifest["windows_x64_url"].as_str().ok_or("Update manifest has no Windows download URL.")?.to_string();
    let sha256 = manifest["windows_x64_sha256"].as_str().ok_or("Update manifest has no SHA-256.")?.to_string();
    Ok(UpdateInfo { available: is_newer(&version, LAUNCHER_VERSION), version, notes: manifest["notes"].as_str().unwrap_or("").to_string(), download_url, sha256 })
}

#[tauri::command]
fn install_update(app: AppHandle, update: UpdateInfo) -> Result<(), String> {
    if !update.available || update.download_url.is_empty() { return Err("No update is available.".to_string()); }
    if !update.download_url.starts_with("https://") { return Err("Updates must use HTTPS.".to_string()); }
    let bytes = Client::new().get(&update.download_url).timeout(Duration::from_secs(120)).send().map_err(|error| format!("Update download failed: {error}"))?.bytes().map_err(|error| format!("Could not read update download: {error}"))?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if !digest.eq_ignore_ascii_case(update.sha256.trim()) { return Err("Update verification failed: SHA-256 does not match.".to_string()); }
    let current = std::env::current_exe().map_err(|error| format!("Could not locate the launcher: {error}"))?;
    let temp = current.with_extension("new.exe");
    fs::write(&temp, &bytes).map_err(|error| format!("Could not stage the update: {error}"))?;
    let script = current.with_extension("update.cmd");
    let script_text = format!("@echo off\r\nsetlocal\r\ntimeout /t 2 /nobreak >nul\r\n:replace\r\nmove /Y \"{}\" \"{}\" >nul 2>&1\r\nif exist \"{}\" (timeout /t 1 /nobreak >nul & goto replace)\r\nstart \"\" \"{}\"\r\ndel \"%~f0\"\r\n", temp.display(), current.display(), temp.display(), current.display());
    fs::write(&script, script_text).map_err(|error| format!("Could not prepare the updater: {error}"))?;
    let script_path = script.to_string_lossy().to_string();
    Command::new("cmd").args(["/D", "/C", "start", "", "cmd.exe", "/D", "/C", "call", &script_path]).spawn().map_err(|error| format!("Could not start the updater: {error}"))?;
    app.exit(0);
    Ok(())
}

fn microsoft_login_blocking(app: AppHandle, client_id: String) -> Result<MicrosoftAccount, String> {
    if client_id.trim().is_empty() {
        return Err("Enter the Azure application client ID first.".to_string());
    }
    let redirect_uri = "http://localhost:18765/callback";
    let verifier = random_string(64);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_string(32);
    // Use Microsoft's current consumer-account OAuth endpoint. The old
    // login.live.com endpoint can return invalid_request for Entra app
    // registrations even when the Azure settings are correct.
    let login_url = format!(
        "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize?client_id={}&response_type=code&redirect_uri={}&response_mode=query&scope={}&state={}&code_challenge={}&code_challenge_method=S256&prompt=select_account",
        encode(client_id.trim()), encode(redirect_uri), encode(XBOX_SCOPE), encode(&state), encode(&challenge)
    );

    let listener = TcpListener::bind("localhost:18765").map_err(|error| format!("Could not open sign-in callback: {error}"))?;
    listener.set_nonblocking(true).map_err(|error| format!("Could not prepare callback: {error}"))?;
    // Bypass cmd.exe entirely. Shell parsing can turn the URL into a network
    // path or split it at '&', so use Windows' URL protocol handler directly.
    Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", &login_url]).spawn().map_err(|error| format!("Could not open Microsoft sign-in: {error}"))?;

    let deadline = std::time::Instant::now() + Duration::from_secs(300);
    let callback = loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false).map_err(|error| format!("Could not prepare sign-in callback socket: {error}"))?;
                let mut request = [0u8; 8192];
                let size = stream.read(&mut request).map_err(|error| format!("Could not read sign-in callback: {error}"))?;
                let request = String::from_utf8_lossy(&request[..size]);
                let target = request.split_whitespace().nth(1).unwrap_or("/").to_string();
                let body = "<h2>Appel Client sign-in complete</h2><p>You can close this tab.</p>";
                let reply = format!("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
                let _ = stream.write_all(reply.as_bytes());
                break target;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if std::time::Instant::now() >= deadline { return Err("Microsoft sign-in timed out.".to_string()); }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(format!("Sign-in callback failed: {error}")),
        }
    };

    let query = callback.split('?').nth(1).unwrap_or("");
    let mut code = None;
    let mut returned_state = None;
    let mut oauth_error = None;
    for pair in query.split('&') {
        let mut pieces = pair.splitn(2, '=');
        let key = pieces.next().unwrap_or("");
        let value = pieces.next().unwrap_or("").replace('+', " ");
        match key {
            "code" => code = Some(value),
            "state" => returned_state = Some(value),
            "error" => oauth_error = Some(value),
            _ => {}
        }
    }
    if let Some(error) = oauth_error { return Err(format!("Microsoft sign-in was declined: {error}")); }
    if returned_state.as_deref() != Some(state.as_str()) { return Err("Sign-in state did not match; try again.".to_string()); }
    let code = code.ok_or_else(|| "Microsoft did not return an authorization code.".to_string())?;

    let client = Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|error| format!("Could not prepare Microsoft sign-in requests: {error}"))?;
    let token_form = format!(
        "client_id={}&redirect_uri={}&grant_type=authorization_code&code={}&code_verifier={}&scope={}",
        encode(client_id.trim()), encode(redirect_uri), encode(&code), encode(&verifier), encode(XBOX_SCOPE)
    );
    let token_response = client.post("https://login.microsoftonline.com/consumers/oauth2/v2.0/token")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(token_form)
        .send().map_err(|error| format!("Token exchange request failed: {error}"))?;
    if !token_response.status().is_success() { return Err(error_body(token_response, "Microsoft token exchange failed")); }
    let token: Value = token_response.json().map_err(|error| format!("Invalid Microsoft token response: {error}"))?;
    let access_token = token.get("access_token").and_then(Value::as_str).ok_or_else(|| format!("Microsoft token response had no access_token: {token}"))?;

    let xbl = client.post("https://user.auth.xboxlive.com/user/authenticate").json(&json!({"Properties":{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":format!("d={access_token}")},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"})).send().map_err(|error| format!("Xbox Live authentication failed: {error}"))?;
    if !xbl.status().is_success() { return Err(error_body(xbl, "Xbox Live authentication failed")); }
    let xbl: Value = xbl.json().map_err(|error| format!("Invalid Xbox response: {error}"))?;
    let xbl_token = xbl.get("Token").and_then(Value::as_str).ok_or_else(|| format!("Xbox Live response had no token: {xbl}"))?;
    let uhs = xbl["DisplayClaims"]["xui"][0]["uhs"].as_str().ok_or("Xbox Live response had no user hash.")?;
    let xsts = client.post("https://xsts.auth.xboxlive.com/xsts/authorize").json(&json!({"Properties":{"SandboxId":"RETAIL","UserTokens":[xbl_token]},"RelyingParty":"rp://api.minecraftservices.com/","TokenType":"JWT"})).send().map_err(|error| format!("XSTS authentication failed: {error}"))?;
    if !xsts.status().is_success() { return Err(error_body(xsts, "XSTS authentication failed")); }
    let xsts: Value = xsts.json().map_err(|error| format!("Invalid XSTS response: {error}"))?;
    let xsts_token = xsts.get("Token").and_then(Value::as_str).ok_or_else(|| format!("XSTS response had no token: {xsts}"))?;
    let minecraft = client.post("https://api.minecraftservices.com/authentication/login_with_xbox").json(&json!({"identityToken":format!("XBL3.0 x={uhs};{xsts_token}")})).send().map_err(|error| format!("Minecraft authentication failed: {error}"))?;
    if !minecraft.status().is_success() { return Err(error_body(minecraft, "Minecraft authentication failed")); }
    let minecraft: Value = minecraft.json().map_err(|error| format!("Invalid Minecraft response: {error}"))?;
    let minecraft_token = minecraft.get("access_token").and_then(Value::as_str).ok_or_else(|| format!("Minecraft response had no access_token: {minecraft}"))?;
    let profile = client.get("https://api.minecraftservices.com/minecraft/profile").bearer_auth(minecraft_token).send().map_err(|error| format!("Minecraft profile request failed: {error}"))?;
    if !profile.status().is_success() { return Err(error_body(profile, "Minecraft profile request failed")); }
    let profile: Value = profile.json().map_err(|error| format!("Invalid Minecraft profile response: {error}"))?;
    let account = MicrosoftAccount { id: profile["id"].as_str().unwrap_or_default().to_string(), name: profile["name"].as_str().unwrap_or("Minecraft player").to_string(), access_token: minecraft_token.to_string(), refresh_token: token["refresh_token"].as_str().unwrap_or_default().to_string() };
    let data = app.path().app_data_dir().map_err(|error| format!("Could not resolve account storage: {error}"))?;
    fs::create_dir_all(&data).map_err(|error| format!("Could not create account storage: {error}"))?;
    fs::write(data.join("account.json"), serde_json::to_vec_pretty(&account).map_err(|error| error.to_string())?).map_err(|error| format!("Could not save account: {error}"))?;
    Ok(account)
}

// Never hold the Tauri command/runtime thread while waiting for the browser
// callback or remote Microsoft/Xbox requests. This keeps the window responsive
// when sign-in is slow, cancelled, or temporarily unavailable.
#[tauri::command]
async fn microsoft_login(app: AppHandle, client_id: String) -> Result<MicrosoftAccount, String> {
    tauri::async_runtime::spawn_blocking(move || microsoft_login_blocking(app, client_id))
        .await
        .map_err(|error| format!("Microsoft sign-in task failed: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ensure_profile, prepare_profile, open_profile_folder, launch_java, microsoft_login, check_for_update, install_update])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
