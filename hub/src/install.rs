use super::*;
use reqwest::Client;
use sha1::{Digest, Sha1};
use std::{
    collections::HashSet,
    io::{Read, Write},
    path::Path,
};
use tokio::task::JoinSet;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const CORE: &[u8] = include_bytes!("../../ChunkLab-1.12.2.jar");
pub const MOD: &str = "game/mods/ChunkLab-1.12.2.jar";
pub const VERSION: &str = "1.12.2-forge-14.23.5.2860";

#[derive(Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    Vanilla,
    Forge,
    Chunklab,
}

impl Edition {
    pub fn folder(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Forge => "forge",
            Self::Chunklab => "game",
        }
    }
    pub fn marker(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla-ready.json",
            Self::Forge => "forge-ready.json",
            Self::Chunklab => "ready.json",
        }
    }
    pub fn ready(self, root: &Path) -> bool {
        root.join(self.marker()).is_file()
            && root.join(self.folder()).is_dir()
            && root.join("versions/1.12.2/1.12.2.jar").is_file()
            && (self != Self::Chunklab || root.join(MOD).is_file())
    }
}

pub fn profile(root: &Path, minecraft: &Path, ram: u32, frustum: bool, lazy: bool, fps: u32) -> Result<()> {
    let file = [
        "launcher_profiles_microsoft_store.json",
        "launcher_profiles.json",
    ]
    .iter()
    .map(|name| minecraft.join(name))
    .find(|path| path.is_file())
    .ok_or("Сначала запустите официальный Minecraft Launcher и закройте его.")?;
    let original = fs::read(&file)?;
    let mut config: Value = serde_json::from_slice(&original)?;
    let profiles = config["profiles"]
        .as_object_mut()
        .ok_or("Неизвестный формат профилей")?;
    let version = format!("versions/{VERSION}/{VERSION}.json");
    let library = format!(
        "libraries/net/minecraftforge/forge/1.12.2-14.23.5.2860/forge-1.12.2-14.23.5.2860.jar"
    );
    for relative in [library, version] {
        let bytes = fs::read(root.join(&relative))?;
        let target = minecraft.join(relative);
        if target.exists() {
            if fs::read(&target)? != bytes {
                return Err("Уже установлена другая сборка Forge с тем же именем".into());
            }
        } else {
            save(&target, &bytes)?
        }
    }
    let key = "chunklab-1122";
    let game = root.join("game");
    if profiles.contains_key(key) && profiles[key]["gameDir"] != json!(game) {
        return Err("Имя профиля занято".into());
    }
    profiles.insert(key.into(),json!({"type":"custom","name":"ChunkLab","lastVersionId":VERSION,
        "gameDir":game,"javaDir":runtime::find(root).ok_or("Java 8 x64 не найдена")?.0,"javaArgs":format!("-Xmx{}M -Dlog4j2.formatMsgNoLookups=true -Dchunklab.frustum={frustum} -Dchunklab.lazy={lazy} -Dchunklab.fps={fps}",ram.clamp(1024,16384))}));
    if fs::read(&file)? != original {
        return Err("Закройте официальный лаунчер и повторите".into());
    }
    let backup = file.with_extension("json.chunklab-backup");
    if !backup.exists() {
        save(&backup, &original)?
    }
    save(&file, &serde_json::to_vec_pretty(&config)?)
}
pub fn save(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or("Нет каталога")?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.persist(path)?;
    Ok(())
}
fn matches(data: &[u8], expected: &str) -> bool {
    format!("{:x}", Sha1::digest(data)) == expected
}
async fn fetch(client: &Client, path: &Path, url: &str, hash: &str) -> Result<()> {
    if fs::read(path).is_ok_and(|data| matches(&data, hash)) {
        return Ok(());
    }
    let mut error = String::new();
    for _ in 0..3 {
        let response = async {
            client
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await
        }
        .await;
        match response {
            Ok(bytes) if matches(&bytes, hash) => return save(path, &bytes),
            Ok(_) => error = "Контрольная сумма не совпала".into(),
            Err(e) => error = e.to_string(),
        }
    }
    Err(format!(
        "{} — {}",
        path.file_name().unwrap().to_string_lossy(),
        error
    )
    .into())
}
struct Download {
    path: PathBuf,
    url: String,
    hash: String,
}
fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("Нет поля {key}").into())
}
fn artifact(path: PathBuf, value: &Value) -> Result<Download> {
    let mut url = field(value, "url")?.to_string();
    if url.is_empty() {
        url="https://maven.minecraftforge.net/net/minecraftforge/forge/1.12.2-14.23.5.2860/forge-1.12.2-14.23.5.2860-universal.jar".into()
    }
    Ok(Download {
        path,
        url,
        hash: field(value, "sha1")?.to_owned(),
    })
}
fn archive(path: &Path) -> Result<zip::ZipArchive<fs::File>> {
    Ok(zip::ZipArchive::new(fs::File::open(path)?)?)
}
fn save_changed(path: &Path, data: &[u8]) -> Result<()> {
    if fs::read(path).is_ok_and(|old| old == data) {
        return Ok(());
    }
    save(path, data)
}

pub async fn prepare(
    root: &Path,
    edition: Edition,
    progress: impl Fn(&str, usize),
) -> Result<Vec<PathBuf>> {
    let client = Client::builder()
        .https_only(true)
        .timeout(std::time::Duration::from_secs(90))
        .build()?;
    progress("Манифест Minecraft", 1);
    let meta = root.join("versions/1.12.2/1.12.2.json");
    fetch(&client,&meta,"https://piston-meta.mojang.com/v1/packages/832d95b9f40699d4961394dcf6cf549e65f15dc5/1.12.2.json","832d95b9f40699d4961394dcf6cf549e65f15dc5").await?;
    let mc: Value = serde_json::from_slice(&fs::read(meta)?)?;
    progress("Подключение Ely.by", 2);
    fetch(&client,&root.join("authlib-injector-1.2.8.jar"),
          "https://github.com/yushijinhun/authlib-injector/releases/download/v1.2.8/authlib-injector-1.2.8.jar",
          "0e0e66d8a4f91a26f33b9c09f5cdffce4a11f0b8").await?;
    let forge = if edition != Edition::Vanilla {
        let installer = root.join("forge-installer.jar");
        progress("Forge 14.23.5.2860", 3);
        fetch(&client,&installer,"https://maven.minecraftforge.net/net/minecraftforge/forge/1.12.2-14.23.5.2860/forge-1.12.2-14.23.5.2860-installer.jar","5e8a91f71ef3d1f77de3f8d3261aedcc2f551c9d").await?;
        let mut version = String::new();
        archive(&installer)?
            .by_name("version.json")?
            .read_to_string(&mut version)?;
        let forge: Value = serde_json::from_str(&version)?;
        save_changed(
            &root.join(format!("versions/{VERSION}/{VERSION}.json")),
            version.as_bytes(),
        )?;
        Some(forge)
    } else {
        None
    };
    let jar = root.join("versions/1.12.2/1.12.2.jar");
    let mut files = vec![
        artifact(jar.clone(), &mc["downloads"]["client"])?,
        artifact(
            root.join("assets/log_configs/client-1.12.xml"),
            &mc["logging"]["client"]["file"],
        )?,
    ];
    let mut classpath = Vec::new();
    let mut natives = Vec::new();
    let mut names = HashSet::new();
    for doc in forge.iter().chain(std::iter::once(&mc)) {
        for lib in doc["libraries"].as_array().ok_or("Нет библиотек")? {
            if let Some(rules) = lib["rules"].as_array() {
                let mut allowed = false;
                for rule in rules {
                    if rule["os"].is_null() || rule["os"]["name"] == "windows" {
                        allowed = rule["action"] == "allow"
                    }
                }
                if !allowed {
                    continue;
                }
            }
            let downloads = &lib["downloads"];
            let name = field(lib, "name")?
                .rsplit_once(':')
                .ok_or("Формат Maven")?
                .0;
            for (kind, info) in [
                ("jar", &downloads["artifact"]),
                ("dll", &downloads["classifiers"]["natives-windows"]),
            ] {
                if info.is_null() || !names.insert((name, kind)) {
                    continue;
                }
                let path = root.join("libraries").join(field(info, "path")?);
                if kind == "jar" {
                    classpath.push(path.clone())
                } else {
                    natives.push(path.clone())
                }
                files.push(artifact(path, info)?);
            }
        }
    }
    classpath.push(jar);
    let index = &mc["assetIndex"];
    let index_path = root.join(format!("assets/indexes/{}.json", field(index, "id")?));
    fetch(
        &client,
        &index_path,
        field(index, "url")?,
        field(index, "sha1")?,
    )
    .await?;
    let assets: Value = serde_json::from_slice(&fs::read(index_path)?)?;
    let mut hashes = HashSet::new();
    for obj in assets["objects"]
        .as_object()
        .ok_or("Нет ресурсов")?
        .values()
    {
        let hash = field(obj, "hash")?;
        if !hashes.insert(hash) {
            continue;
        }
        let key = format!("{}/{}", &hash[..2], hash);
        files.push(Download {
            path: root.join("assets/objects").join(&key),
            url: format!("https://resources.download.minecraft.net/{key}"),
            hash: hash.into(),
        });
    }
    let total = files.len();
    let mut tasks = JoinSet::new();
    let mut queue = files.into_iter();
    for done in 0..total {
        while tasks.len() < 12 {
            let Some(item) = queue.next() else { break };
            let http = client.clone();
            tasks.spawn(async move { fetch(&http, &item.path, &item.url, &item.hash).await });
        }
        tasks.join_next().await.unwrap()??;
        if done % 10 == 0 {
            progress(
                &format!("Файлы игры · {} / {total}", done + 1),
                5 + done * 92 / total,
            )
        }
    }
    progress("Библиотеки Windows", 98);
    for path in natives {
        let mut zip = archive(&path)?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            if entry.name().ends_with(".dll") && !entry.name().contains(['/', '\\']) {
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes)?;
                save_changed(&root.join("natives").join(entry.name()), &bytes)?;
            }
        }
    }
    fs::create_dir_all(root.join(edition.folder()))?;
    if edition != Edition::Vanilla {
        fs::create_dir_all(root.join(edition.folder()).join("mods"))?;
    }
    if edition == Edition::Chunklab {
        progress("Установка ChunkLab Core", 99);
        save_changed(&root.join(MOD), CORE)?;
    }
    save_changed(
        &root.join(edition.marker()),
        &serde_json::to_vec(&classpath)?,
    )?;
    progress("Готово к запуску", 100);
    Ok(classpath)
}
