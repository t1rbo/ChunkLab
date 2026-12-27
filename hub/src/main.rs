#![windows_subsystem = "windows"]
use serde_json::{json, Value};
use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command, sync::Mutex};
use std::{io::Write, process::Stdio};
use tauri::Manager;
mod auth;
mod install;
mod pc;
mod runtime;
mod session;
use install::Edition;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Account {
    remember: bool,
    client: String,
    name: String,
    uuid: String,
    access: String,
}
use session::Accounts;
static ACCOUNTS: std::sync::LazyLock<Mutex<Accounts>> = std::sync::LazyLock::new(Default::default);
static PROGRESS: Mutex<(String, usize)> = Mutex::new((String::new(), 0));
static TASK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static LOGIN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
fn root(app: &tauri::AppHandle) -> PathBuf {
    app.path().app_local_data_dir().unwrap().join("1.12.2")
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn report(root: &std::path::Path, name: &str) -> Value {
    let text = fs::read_to_string(root.join(format!("game/logs/chunklab/{name}.properties")))
        .unwrap_or_default();
    let mut report = json!({});
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            report[key] = json!(value)
        }
    }
    report
}
#[tauri::command]
fn state(app: tauri::AppHandle, edition: Edition) -> Value {
    let path = root(&app);
    let accounts = ACCOUNTS.lock().unwrap();
    let users: Vec<_> = accounts
        .users
        .iter()
        .map(|a| json!({"name":a.name,"id":a.uuid,"remember":a.remember}))
        .collect();
    json!({"name":accounts.current().map(|a|&a.name),"active":accounts.active,"users":users,"progress":*PROGRESS.lock().unwrap(),
 "path":path.join(edition.folder()),"ready":edition.ready(&path),
 "rust":report(&path,"rust"),"java":report(&path,"java"),"startup":report(&path,"startup"),
 "adaptive":report(&path,"adaptive")})
}
#[tauri::command]
async fn login(
    app: tauri::AppHandle,
    username: String,
    password: String,
    otp: String,
    remember: bool,
    require_2fa: bool,
) -> Result<(), String> {
    let _guard = LOGIN.try_lock().map_err(|_| "Вход уже выполняется")?;
    let store = session::Store::open(root(&app))?;
    let mut account = auth::login(username, password, otp, require_2fa).await?;
    account.remember = remember && !require_2fa;
    let mut accounts = load(&store)?;
    let previous = accounts.remove(&account.uuid).ok();
    accounts.select(account);
    commit(&store, accounts)?;
    if let Some(old) = previous {
        let _ = auth::invalidate(old).await;
    }
    Ok(())
}
fn load(store: &session::Store) -> Result<Accounts, String> {
    let mut saved = store.read()?;
    let local = ACCOUNTS.lock().unwrap();
    for user in local.users.iter().filter(|u| !u.remember) {
        if !saved.users.iter().any(|other| other.uuid == user.uuid) {
            saved.users.push(user.clone())
        }
    }
    saved.active = local.active.clone();
    Ok(saved)
}
fn commit(store: &session::Store, accounts: Accounts) -> Result<(), String> {
    store.save(&accounts)?;
    *ACCOUNTS.lock().unwrap() = accounts;
    Ok(())
}
#[tauri::command]
async fn restore(app: tauri::AppHandle, id: Option<String>) -> Result<bool, String> {
    let _guard = LOGIN.try_lock().map_err(|_| "Вход уже выполняется")?;
    let store = session::Store::open(root(&app))?;
    let mut accounts = if id.is_some() {
        load(&store)?
    } else {
        store.read()?
    };
    let Some(target) = id.or_else(|| accounts.active.take()) else {
        return Ok(false);
    };
    *ACCOUNTS.lock().unwrap() = accounts.clone();
    let old = accounts
        .users
        .iter()
        .find(|u| u.uuid == target)
        .ok_or("Аккаунт не найден")?;
    let Some(mut user) = auth::refresh(old.client.clone(), old.access.clone()).await? else {
        accounts.remove(&target)?;
        commit(&store, accounts)?;
        return Err("Сессия истекла. Добавьте аккаунт заново.".into());
    };
    if target != "legacy" && user.uuid != target {
        return Err("Ely.by вернул другой профиль".into());
    }
    user.remember = old.remember;
    if target == "legacy" {
        accounts.remove(&target)?;
    }
    accounts.select(user);
    commit(&store, accounts)?;
    Ok(true)
}
#[tauri::command]
async fn logout(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let _guard = LOGIN.try_lock().map_err(|_| "Вход ещё выполняется")?;
    let store = session::Store::open(root(&app))?;
    let mut accounts = load(&store)?;
    let user = accounts.remove(&id)?;
    commit(&store, accounts)?;
    auth::invalidate(user).await
}
#[tauri::command]
fn open(app: tauri::AppHandle, place: String, edition: Edition) -> Result<(), String> {
    let path = root(&app);
    let path = path.join(edition.folder());
    let destination = match place.as_str() {
        "register" => PathBuf::from("https://account.ely.by/register"),
        "mods" => path.join("mods"),
        "logs" => path.join("logs"),
        "root" => path,
        _ => return Err("Неверный путь".into()),
    };
    if place != "register" {
        fs::create_dir_all(&destination).map_err(error)?
    }
    Command::new("explorer.exe")
        .arg(destination)
        .spawn()
        .map_err(error)?;
    Ok(())
}
#[tauri::command]
async fn run(
    app: tauri::AppHandle,
    play: bool,
    fps: u32,
    auto: bool,
    apply_graphics: bool,
    ram: u32,
    rust: bool,
    edition: Edition,
    frustum: bool,
    lazy: bool,
) -> Result<(), String> {
    let _guard = TASK.try_lock().map_err(|_| "Задача уже выполняется")?;
    let path = root(&app);
    let progress = |text: &str, pct: usize| *PROGRESS.lock().unwrap() = (text.to_string(), pct);
    fs::create_dir_all(&path).map_err(error)?;
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.join("install.lock"))
        .map_err(error)?;
    lock.try_lock()
        .map_err(|_| "Сборка уже открыта в другом окне")?;
    let java = runtime::ensure(&path, progress).await?;
    let mut files = install::prepare(&path, edition, progress)
        .await
        .map_err(error)?;
    let game = path.join(edition.folder());
    let plan = pc::recommended();
    let ram = if auto { plan.ram * 1024 } else { ram };
    if auto || apply_graphics {
        pc::tune(&game, &plan, apply_graphics)?;
    }
    if edition == Edition::Chunklab {
        let flag = game.join("config/chunklab-java.flag");
        if !rust {
            install::save(&flag, b"").map_err(error)?
        } else if flag.exists() {
            fs::remove_file(flag).map_err(error)?
        }
    }
    if !play {
        return Ok(());
    }
    let vanilla = edition == Edition::Vanilla;
    let bootstrap = tempfile::tempdir_in(&path).map_err(error)?;
    fs::write(
        bootstrap.path().join("ChunkLabStart.class"),
        include_bytes!("../../build/bootstrap/ChunkLabStart.class"),
    )
    .map_err(error)?;
    files.insert(0, bootstrap.path().to_owned());
    let mut command = Command::new(java);
    if edition == Edition::Chunklab {
        command.arg(format!("-Dchunklab.fps={}", fps_target(fps)));
    }
    command
        .creation_flags(0x08000000)
        .current_dir(&game)
        .arg(format!("-Dchunklab.frustum={frustum}"))
        .arg(format!("-Dchunklab.lazy={lazy}"))
        .arg("-javaagent:../authlib-injector-1.2.8.jar=ely.by")
        .arg(format!("-Xmx{}M", ram.clamp(1024, 16384)))
        .arg(format!(
            "-Djava.library.path={}",
            path.join("natives").display()
        ))
        .arg(format!(
            "-Dlog4j.configurationFile={}",
            path.join("assets/log_configs/client-1.12.xml").display()
        ))
        .arg("-Dlog4j2.formatMsgNoLookups=true")
        .arg("-cp")
        .arg(std::env::join_paths(files).map_err(error)?)
        .stdin(Stdio::piped())
        .arg("ChunkLabStart")
        .args([
            if vanilla {
                "net.minecraft.client.main.Main"
            } else {
                "net.minecraft.launchwrapper.Launch"
            },
            "--version",
            if vanilla { "1.12.2" } else { install::VERSION },
            "--gameDir",
        ])
        .arg(&game)
        .arg("--assetsDir")
        .arg(path.join("assets"))
        .args([
            "--assetIndex",
            "1.12",
            "--userType",
            "mojang",
            "--versionType",
            if vanilla { "release" } else { "Forge" },
        ]);
    if !vanilla {
        command.args([
            "--tweakClass",
            "net.minecraftforge.fml.common.launcher.FMLTweaker",
        ]);
    }
    let token = {
        let account = ACCOUNTS.lock().unwrap();
        let user = account.current().ok_or("Войдите в Ely.by")?;
        command.args(["--username", &user.name, "--uuid", &user.uuid]);
        user.access.clone()
    };
    if !(1..=65536).contains(&token.len()) {
        return Err("Некорректная сессия Ely.by".into());
    }
    let mut child = command.spawn().map_err(error)?;
    let sent = send_session(&mut child, &token);
    drop(token);
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
        return Err("Не удалось передать сессию игре".into());
    }
    progress("Игра запущена", 100);
    let status = tauri::async_runtime::spawn_blocking(move || child.wait())
        .await
        .map_err(error)?
        .map_err(error)?;
    if !status.success() {
        return Err(format!(
            "Игра завершилась с кодом {status}. Откройте журналы."
        ));
    }
    Ok(())
}
fn send_session(child: &mut std::process::Child, token: &str) -> bool {
    child.stdin.take().is_some_and(|mut pipe| {
        pipe.write_all(&(token.len() as u32).to_be_bytes())
            .and_then(|_| pipe.write_all(token.as_bytes()))
            .is_ok()
    })
}

#[test]
fn java_session_pipe() {
    for complete in [true, false] {
        let mut java = Command::new("java")
            .args([
                "-cp",
                "../build/bootstrap",
                "ChunkLabStart",
                "CheckSession",
                "--version",
                "test",
            ])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if complete {
            assert!(send_session(&mut java, "sample-token"));
        } else {
            java.stdin
                .take()
                .unwrap()
                .write_all(&[0, 0, 0, 2, 65])
                .unwrap();
        }
        let result = java.wait_with_output().unwrap();
        assert_eq!(
            result.status.success(),
            complete,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if !complete {
            assert!(String::from_utf8_lossy(&result.stderr).contains("EOFException"));
        }
    }
}

fn fps_target(fps: u32) -> u32 {
    match fps {
        60 | 120 | 144 => fps,
        _ => 0,
    }
}

#[tauri::command]
async fn official(
    app: tauri::AppHandle,
    fps: u32,
    ram: u32,
    rust: bool,
    frustum: bool,
    lazy: bool,
) -> Result<(), String> {
    let mc = app.path().data_dir().map_err(error)?.join(".minecraft");
    run(
        app.clone(),
        false,
        fps,
        false,
        false,
        ram,
        rust,
        Edition::Chunklab,
        frustum,
        lazy,
    )
    .await?;
    install::profile(&root(&app), &mc, ram, frustum, lazy, fps_target(fps)).map_err(error)
}
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            state,
            open,
            login,
            restore,
            logout,
            run,
            official,
            pc::diagnose,
            auth::skin
        ])
        .run(tauri::generate_context!())
        .expect("ChunkLab startup");
}
