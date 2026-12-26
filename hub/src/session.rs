use super::*;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
};

fn protect(data: &mut [u8], encrypt: bool) -> Result<Vec<u8>, String> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len().try_into().map_err(error)?,
        pbData: data.as_mut_ptr(),
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    // DPAPI allocates the output with LocalAlloc. Copy it before releasing it.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err("Windows не удалось обработать сессию Ely.by. Войдите заново.".into());
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}

pub struct Store {
    path: PathBuf,
    _lock: fs::File,
}
impl Store {
    pub fn open(dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&dir).map_err(error)?;
        let lock = fs::File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("ely.lock"))
            .map_err(error)?;
        lock.try_lock()
            .map_err(|_| "Сессия занята. Закройте второе окно ChunkLab.")?;
        Ok(Self {
            path: dir.join("ely.dpapi"),
            _lock: lock,
        })
    }
    pub fn clear(&self) -> Result<(), String> {
        match fs::remove_file(&self.path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(error(e)),
            _ => Ok(()),
        }
    }
    pub fn save(&self, accounts: &Accounts) -> Result<(), String> {
        let mut saved = accounts.clone();
        saved.users.retain(|u| u.remember);
        if saved.users.is_empty() {
            return self.clear();
        }
        if saved.current().is_none() {
            saved.active = Some(saved.users[0].uuid.clone())
        }
        let mut data = serde_json::to_vec(&saved).map_err(error)?;
        install::save(&self.path, &protect(&mut data, true)?).map_err(error)
    }
    pub fn read(&self) -> Result<Accounts, String> {
        let mut bytes = match fs::read(&self.path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Accounts::default()),
            Err(e) => return Err(error(e)),
        };
        let data = protect(&mut bytes, false)?;
        if let Ok((client, access)) = serde_json::from_slice::<(String, String)>(&data) {
            let mut accounts = Accounts::default();
            accounts.select(Account {
                client,
                access,
                name: "Сохранённый аккаунт".into(),
                uuid: "legacy".into(),
                remember: true,
            });
            return Ok(accounts);
        }
        serde_json::from_slice(&data).map_err(error)
    }
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Accounts {
    pub users: Vec<Account>,
    pub active: Option<String>,
}
impl Accounts {
    pub fn current(&self) -> Option<&Account> {
        self.users
            .iter()
            .find(|u| Some(&u.uuid) == self.active.as_ref())
    }
    pub fn select(&mut self, user: Account) {
        self.active = Some(user.uuid.clone());
        if let Some(old) = self.users.iter_mut().find(|u| u.uuid == user.uuid) {
            *old = user
        } else {
            self.users.push(user)
        }
    }
    pub fn remove(&mut self, id: &str) -> Result<Account, String> {
        let index = self
            .users
            .iter()
            .position(|u| u.uuid == id)
            .ok_or("Аккаунт не найден")?;
        if self.active.as_deref() == Some(id) {
            self.active = None
        }
        Ok(self.users.remove(index))
    }
}
#[test]
fn migrate_switch_and_logout() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path().to_owned()).unwrap();
    assert!(Store::open(dir.path().to_owned()).is_err());
    let mut legacy = serde_json::to_vec(&("test", "sample-token")).unwrap();
    fs::write(&store.path, protect(&mut legacy, true).unwrap()).unwrap();
    let mut accounts = store.read().unwrap();
    let mut first = accounts.remove("legacy").unwrap();
    first.uuid = "a".into();
    accounts.select(first.clone());
    let mut second = first.clone();
    second.uuid = "b".into();
    accounts.select(second.clone());
    store.save(&accounts).unwrap();
    assert_eq!(store.read().unwrap().current().unwrap().uuid, "b");
    first.access = "renewed".into();
    accounts.select(first);
    store.save(&accounts).unwrap();
    let restored = store.read().unwrap();
    assert_eq!(restored.users.len(), 2);
    assert_eq!(restored.current().unwrap().access, "renewed");
    assert!(!String::from_utf8_lossy(&fs::read(&store.path).unwrap()).contains("sample-token"));
    accounts.remove("a").unwrap();
    store.save(&accounts).unwrap();
    assert_eq!(store.read().unwrap().current().unwrap().uuid, "b");
    second.remember = false;
    accounts.select(second);
    store.save(&accounts).unwrap();
    assert!(!store.path.exists());
}
