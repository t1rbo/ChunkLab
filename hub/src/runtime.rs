use super::*;
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::Path, time::Duration};

const URL:&str="https://github.com/adoptium/temurin8-binaries/releases/download/jdk8u514-b01/OpenJDK8U-jre_x64_windows_hotspot_8u514b01.zip";
const HASH: &str = "24c1162da5716dc261a57544a9a97ab302f5b3bd425ebea68769a39a29af3efe";
const DIR: &str = "jdk8u514-b01-jre";
const SIZE: usize = 40149424;

fn probe(path: &Path) -> Option<String> {
    if !path.is_absolute() || !path.is_file() {
        return None;
    }
    let out = Command::new(path)
        .creation_flags(0x08000000)
        .arg("-version")
        .output()
        .ok()?;
    let version = String::from_utf8_lossy(&out.stderr);
    let number = version.lines().next()?.split('"').nth(1)?;
    (out.status.success() && number.starts_with("1.8.") && version.contains("64-Bit"))
        .then(|| number.to_owned())
}

pub fn find(root: &Path) -> Option<(PathBuf, String)> {
    let local = root.join(DIR).join("bin/java.exe");
    if let Some(v) = probe(&local) {
        return Some((local, format!("Temurin {v} · ChunkLab")));
    }
    let home = std::env::var_os("JAVA_HOME").map(|p| PathBuf::from(p).join("bin"));
    let paths = std::env::var_os("PATH").unwrap_or_default();
    for dir in home.into_iter().chain(std::env::split_paths(&paths)) {
        let exe = dir.join("java.exe");
        if let Some(v) = probe(&exe) {
            return Some((exe, format!("Java {v} · система")));
        }
    }
    None
}

fn unpack(root: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    if bytes.len() != SIZE
        || Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
            != HASH
    {
        return Err("Архив Java не прошёл проверку SHA-256. Повторите установку.".into());
    }
    let stage = tempfile::tempdir_in(root).map_err(error)?;
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(error)?;
    zip.extract(stage.path()).map_err(error)?;
    let source = stage.path().join(DIR);
    if probe(&source.join("bin/java.exe")).is_none() {
        return Err("Не удалось запустить Temurin 8 x64".into());
    }
    let dest = root.join(DIR);
    let old = stage.path().join("previous");
    if dest.exists() {
        fs::rename(&dest, &old).map_err(error)?
    }
    if let Err(e) = fs::rename(source, &dest) {
        if old.exists() {
            fs::rename(old, &dest).map_err(error)?
        }
        return Err(error(e));
    }
    Ok(dest.join("bin/java.exe"))
}

pub async fn ensure(root: &Path, progress: impl Fn(&str, usize)) -> Result<PathBuf, String> {
    progress("Проверка Java 8 x64", 0);
    let base = root.to_owned();
    if let Some((exe, _)) = tokio::task::spawn_blocking(move || find(&base))
        .await
        .map_err(error)?
    {
        return Ok(exe);
    }
    download(root, progress).await
}

async fn download(root: &Path, progress: impl Fn(&str, usize)) -> Result<PathBuf, String> {
    progress("Загрузка Temurin 8 x64 · 38 МБ", 0);
    let mut response = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(240))
        .build()
        .map_err(error)?
        .get(URL)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| "Не удалось скачать Java 8. Проверьте доступ к GitHub.")?;
    let mut data = Vec::with_capacity(SIZE);
    while let Some(part) = response
        .chunk()
        .await
        .map_err(|_| "Загрузка Java прервана. Повторите установку.")?
    {
        if data.len() + part.len() > SIZE {
            return Err("Неверный размер архива Java".into());
        }
        data.extend_from_slice(&part);
        progress(&format!("Загрузка Java · {}%", data.len() * 100 / SIZE), 0);
    }
    progress("Проверка и установка Java", 0);
    let base = root.to_owned();
    tokio::task::spawn_blocking(move || unpack(&base, &data))
        .await
        .map_err(error)?
}

#[test]
#[ignore = "downloads the official Java runtime"]
fn download_temurin() {
    let tmp = tempfile::tempdir().unwrap();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let path = rt.block_on(download(tmp.path(), |_, _| {})).unwrap();
    assert_eq!(rt.block_on(ensure(tmp.path(), |_, _| {})).unwrap(), path);
}

#[test]
fn reject_invalid_archive() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(unpack(tmp.path(), b"invalid").is_err());
    assert!(!tmp.path().join(DIR).exists());
}
#[test]
#[ignore = "needs the official Temurin archive in build"]
fn install_temurin() {
    let tmp = tempfile::tempdir().unwrap();
    let exe = unpack(tmp.path(), &fs::read("../build/temurin.zip").unwrap()).unwrap();
    assert_eq!(find(tmp.path()).unwrap().0, exe);
    assert!(probe(&exe).unwrap().starts_with("1.8.0_514"));
}
