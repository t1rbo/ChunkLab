use super::*;
use reqwest::{redirect::Policy, Client};
use uuid::Uuid;

fn client() -> Result<Client, String> {
    Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .timeout(std::time::Duration::from_secs(25))
        .build()
        .map_err(error)
}

pub async fn login(
    username: String,
    password: String,
    otp: String,
    require_2fa: bool,
) -> Result<Account, String> {
    let username = username.trim();
    if username.is_empty() || password.is_empty() {
        return Err("Введите логин и пароль Ely.by".into());
    }
    if otp.is_empty() {
        let account = authenticate(username, &password).await?;
        if require_2fa {
            let _ = invalidate(account).await;
            return Err("Включите двухфакторную авторизацию в настройках аккаунта Ely.by.".into());
        }
        return Ok(account);
    }
    if otp.len() != 6 || !otp.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Введите шесть цифр".into());
    }
    match authenticate(username, &password).await {
        Err(e) if e == "OTP_REQUIRED" => authenticate(username, &format!("{password}:{otp}")).await,
        Err(e) => Err(e),
        Ok(account) => {
            let _ = invalidate(account).await;
            Err("Ely.by не запросил второй фактор. Проверьте настройки аккаунта.".into())
        }
    }
}
async fn authenticate(username: &str, password: &str) -> Result<Account, String> {
    let token = Uuid::new_v4().to_string();
    let response = client()?
        .post("https://authserver.ely.by/auth/authenticate")
        .json(&json!({"username":username,"password":password,"clientToken":token}))
        .send()
        .await
        .map_err(|_| "Не удалось подключиться к Ely.by")?;
    let status = response.status().as_u16();
    let data = response.json::<Value>().await.unwrap_or(Value::Null);
    parse(status, &data, token)
}

fn parse(status: u16, data: &Value, client: String) -> Result<Account, String> {
    match status {
        200 => {}
        401 if data["errorMessage"] == "Account protected with two factor auth." => {
            return Err("OTP_REQUIRED".into())
        }
        401 | 403 => return Err("Проверьте логин, пароль и код подтверждения Ely.by".into()),
        429 => return Err("Слишком много попыток. Подождите и повторите вход.".into()),
        _ => return Err(format!("Сервис Ely.by вернул ошибку {status}")),
    }
    let profile = &data["selectedProfile"];
    let invalid = "Некорректный ответ Ely.by";
    if data["clientToken"] != client {
        return Err(invalid.into());
    }
    let id = Uuid::parse_str(profile["id"].as_str().ok_or(invalid)?).map_err(|_| invalid)?;
    let name = profile["name"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(invalid)?;
    let access = data["accessToken"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(invalid)?;
    Ok(Account {
        remember: true,
        client,
        uuid: id.simple().to_string(),
        name: name.into(),
        access: access.into(),
    })
}

#[tauri::command]
pub async fn skin(name: String) -> Result<String, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let http = client()?;
    let mut url = reqwest::Url::parse("https://skinsystem.ely.by/skins/").unwrap();
    url.path_segments_mut()
        .unwrap()
        .pop_if_empty()
        .push(&format!("{name}.png"));
    for _ in 0..5 {
        let mut response = http.get(url.clone()).send().await.map_err(error)?;
        if response.status().is_redirection() {
            let next = response
                .headers()
                .get("location")
                .and_then(|h| h.to_str().ok())
                .ok_or("Нет адреса скина")?;
            url = url.join(next).map_err(error)?;
            let host = url.host_str().unwrap_or("");
            if !(host == "ely.by" || host.ends_with(".ely.by") || host == "textures.minecraft.net")
            {
                return Err("Неизвестный источник скина".into());
            }
            url.set_scheme("https").map_err(|_| "Ошибка HTTPS")?;
            continue;
        }
        if !response.status().is_success() {
            return Err("Скин недоступен".into());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(error)? {
            if bytes.len() + chunk.len() > 1048576 {
                return Err("Слишком большой скин".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        if bytes.len() < 24
            || !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
            || bytes[16..20] != 64u32.to_be_bytes()
            || ![32u32.to_be_bytes(), 64u32.to_be_bytes()]
                .contains(&bytes[20..24].try_into().unwrap())
        {
            return Err("Неизвестный формат скина".into());
        }
        return Ok(format!("data:image/png;base64,{}", STANDARD.encode(bytes)));
    }
    Err("Слишком много перенаправлений".into())
}
#[test]
#[ignore = "requires public Ely.by service"]
fn public_skin() {
    let result = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(skin("erickskrauch".into()))
        .unwrap();
    assert!(result.starts_with("data:image/png;base64,iVBOR"));
}
pub async fn refresh(token: String, access: String) -> Result<Option<Account>, String> {
    let response = client()?
        .post("https://authserver.ely.by/auth/refresh")
        .json(&json!({"clientToken":token,"accessToken":access}))
        .send()
        .await
        .map_err(|_| {
            "Ely.by недоступен. Сохранённую сессию можно восстановить при следующем запуске."
        })?;
    let status = response.status().as_u16();
    let data = response
        .json::<Value>()
        .await
        .map_err(|_| "Нет ответа от Ely.by. Повторите позже.")?;
    if matches!(status, 401 | 403) && data["error"] == "ForbiddenOperationException" {
        return Ok(None);
    }
    parse(status, &data, token).map(Some)
}
pub async fn invalidate(account: Account) -> Result<(), String> {
    let response = client()?
        .post("https://authserver.ely.by/auth/invalidate")
        .json(&json!({"accessToken":account.access,"clientToken":account.client}))
        .send()
        .await;
    if response.is_ok_and(|r| r.status().is_success()) {
        Ok(())
    } else {
        Err("Локальный выход выполнен. Ely.by не подтвердил отзыв сессии.".into())
    }
}

#[test]
fn ely_responses() {
    let profile = json!({"selectedProfile":{"id":"00112233445566778899aabbccddeeff","name":"Player"},"clientToken":"test","accessToken":"sample"});
    assert_eq!(parse(200, &profile, "test".into()).unwrap().name, "Player");
    assert!(parse(200, &profile, "other".into()).is_err());
    assert!(parse(200, &json!({"clientToken":"test"}), "test".into()).is_err());
    let otp = json!({"errorMessage":"Account protected with two factor auth."});
    assert_eq!(
        parse(401, &otp, "test".into()).err().unwrap(),
        "OTP_REQUIRED"
    );
    assert!(parse(403, &profile, "test".into()).is_err());
}
