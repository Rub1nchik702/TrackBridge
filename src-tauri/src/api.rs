use crate::profile::*;
use crate::proxy::SystemProxy;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use url::Url;
/// Deliberately neither Debug nor serializable: only the login window receives this.
pub struct DevicePrompt {
    pub code: String,
    pub expires: i64,
}
impl DevicePrompt {
    pub fn from_response(v: &Value) -> Result<Self> {
        let code = s(v, "user_code");
        let ttl = n(v, "expires_in");
        ensure!(!code.is_empty() && ttl > 0, "Invalid Twitch login response");
        Ok(Self {
            code: code.to_owned(),
            expires: now().saturating_add(ttl),
        })
    }
}
pub type Cancel = Arc<AtomicBool>;
pub fn check(c: &Cancel) -> Result<()> {
    ensure!(!c.load(Ordering::Relaxed), "Отменено / Canceled");
    Ok(())
}
pub fn wait(c: &Cancel, secs: u64) -> Result<()> {
    for _ in 0..secs * 10 {
        check(c)?;
        std::thread::sleep(Duration::from_millis(100))
    }
    check(c)
}
pub const SPOTIFY_REDIRECT_URI: &str = "http://127.0.0.1:43821/callback";

fn agent_builder() -> ureq::AgentBuilder {
    ureq::AgentBuilder::new()
        .tls_connector(Arc::new(native_tls::TlsConnector::new().unwrap()))
        .timeout(Duration::from_secs(20))
        .redirects(0)
        .user_agent(concat!("TrackBridge/", env!("TRACKBRIDGE_VERSION")))
}

pub struct HttpClient {
    direct: ureq::Agent,
    proxy_override: Option<SystemProxy>,
    proxy_agent: Mutex<Option<(Url, ureq::Agent)>>,
}

impl HttpClient {
    fn new(proxy_override: Option<SystemProxy>) -> Self {
        Self {
            direct: agent_builder().build(),
            proxy_override,
            proxy_agent: Mutex::default(),
        }
    }

    fn request(&self, method: &str, url: &str) -> Result<ureq::Request> {
        let target = Url::parse(url)?;
        let proxy = match &self.proxy_override {
            Some(settings) => settings.for_url(&target),
            None => SystemProxy::for_current_user(&target),
        }?;
        let Some(proxy) = proxy else {
            return Ok(self.direct.request(method, url));
        };
        // ureq 2 cannot parse an IPv6 literal as a proxy hostname.
        ensure!(
            !matches!(proxy.host(), Some(url::Host::Ipv6(_))),
            "Windows HTTP proxy requires a hostname or IPv4 address"
        );
        let mut cached = self.proxy_agent.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((address, agent)) = cached.as_ref()
            && address == &proxy
        {
            return Ok(agent.request(method, url));
        }
        let config = ureq::Proxy::new(proxy.as_str()).context("Invalid Windows HTTP proxy")?;
        let agent = agent_builder()
            .proxy(config)
            .max_idle_connections(0)
            .build();
        let request = agent.request(method, url);
        *cached = Some((proxy, agent));
        Ok(request)
    }

    pub fn get(&self, url: &str) -> Result<ureq::Request> {
        self.request("GET", url)
    }

    fn post(&self, url: &str) -> Result<ureq::Request> {
        self.request("POST", url)
    }
}

pub fn client() -> HttpClient {
    HttpClient::new(None)
}
pub fn enc(x: &str) -> String {
    url::form_urlencoded::byte_serialize(x.as_bytes()).collect()
}
pub fn open_url(u: &str) -> Result<()> {
    let url = Url::parse(u)?;
    ensure!(url.scheme() == "https", "HTTPS required");
    unsafe {
        let result = windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            wide("open".as_ref()).as_ptr(),
            wide(u.as_ref()).as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
        ensure!(result as usize > 32, "Cannot open browser");
    }
    Ok(())
}
#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
    pub retry_after: Option<i64>,
    pub auth_expired: bool,
    diagnostic: String,
}
impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for ApiError {}

fn parse_api_error(err: ureq::Error, is_oauth: bool, request: &str) -> anyhow::Error {
    match err {
        ureq::Error::Status(code, resp) => {
            let retry_after = resp.header("Retry-After").and_then(|x| x.parse().ok());
            let plain_text = resp.content_type() == "text/plain";
            let mut body = String::new();
            let _ = resp.into_reader().take(16_384).read_to_string(&mut body);
            let parsed = serde_json::from_str::<Value>(&body).ok();
            let reason = parsed
                .as_ref()
                .and_then(|v| v["error"]["reason"].as_str())
                .unwrap_or("");
            let oauth_err = parsed
                .as_ref()
                .and_then(|v| v["error"].as_str())
                .unwrap_or("");
            let detail = parsed
                .as_ref()
                .and_then(|v| {
                    v["error"]["message"]
                        .as_str()
                        .or_else(|| v["message"].as_str())
                })
                .unwrap_or("");
            let auth_expired = code == 401
                || (is_oauth
                    && code == 400
                    && matches!(oauth_err, "invalid_grant" | "invalid_token"));
            let message = if auth_expired {
                "Сессия истекла, подключите аккаунт заново / Session expired, please reconnect"
                    .into()
            } else if reason == "NO_ACTIVE_DEVICE"
                || (code == 404 && detail.to_ascii_lowercase().contains("no active device"))
            {
                "Нет активного плеера Spotify / No active Spotify device".into()
            } else if reason == "PREMIUM_REQUIRED"
                || (code == 403 && detail.to_ascii_lowercase().contains("premium"))
            {
                "Требуется Spotify Premium / Spotify Premium required".into()
            } else if reason == "RESTRICTED_DEVICE"
                || detail.to_ascii_lowercase().contains("restricted")
            {
                "Устройство Spotify не поддерживает управление / Spotify device is restricted"
                    .into()
            } else {
                format!("HTTP {code}")
            };
            let response_message = parsed
                .as_ref()
                .and_then(|v| v["error_description"].as_str())
                .filter(|text| !text.trim().is_empty())
                .unwrap_or(detail);
            let response_message = if response_message.trim().is_empty() && plain_text && !is_oauth
            {
                body.as_str()
            } else {
                response_message
            };
            let mut diagnostic = format!("{request}: HTTP {code}");
            for text in [response_message, reason, oauth_err] {
                let text: String = text
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(500)
                    .collect();
                if !text.is_empty() {
                    diagnostic.push_str(" — ");
                    diagnostic.push_str(&text);
                }
            }
            ApiError {
                status: code,
                message,
                retry_after,
                auth_expired,
                diagnostic,
            }
            .into()
        }
        other => other.into(),
    }
}

fn parse_web_api_error(err: ureq::Error, sp: bool, method: &str, path: &str) -> anyhow::Error {
    let service = if sp { "Spotify" } else { "Twitch" };
    let prefix = if sp { "/v1" } else { "/helix" };
    let path = path.split('?').next().unwrap_or(path);
    parse_api_error(err, false, &format!("{service} {method} {prefix}/{path}"))
}

pub fn status(err: &anyhow::Error) -> u16 {
    if let Some(api_err) = err.downcast_ref::<ApiError>() {
        return api_err.status;
    }
    match err.downcast_ref::<ureq::Error>() {
        Some(ureq::Error::Status(n, _)) => *n,
        _ => 0,
    }
}
pub fn auth_expired(err: &anyhow::Error) -> bool {
    err.downcast_ref::<ApiError>()
        .is_some_and(|e| e.auth_expired)
        || status(err) == 401
}
pub fn retry(err: &anyhow::Error) -> i64 {
    if let Some(api_err) = err.downcast_ref::<ApiError>() {
        return api_err.retry_after.unwrap_or(5);
    }
    match err.downcast_ref::<ureq::Error>() {
        Some(ureq::Error::Status(_, r)) => r
            .header("Retry-After")
            .and_then(|x| x.parse().ok())
            .unwrap_or(5),
        _ => 5,
    }
}
pub fn describe(e: &anyhow::Error) -> String {
    if let Some(api_err) = e.downcast_ref::<ApiError>() {
        return api_err.message.clone();
    }
    if let Some(err) = e.downcast_ref::<ureq::Error>() {
        match err {
            ureq::Error::Status(n, _) => format!("HTTP {n}"),
            _ => "Ошибка сети / Network error".into(),
        }
    } else {
        e.to_string()
    }
}
pub fn describe_for_log(e: &anyhow::Error) -> String {
    if let Some(api_err) = e.downcast_ref::<ApiError>() {
        return api_err.diagnostic.clone();
    }
    describe(e)
}
pub fn rows(v: &Value) -> Result<&Vec<Value>> {
    let list = v["data"].as_array().context("Invalid API data")?;
    ensure!(list.iter().all(Value::is_object), "Invalid API rows");
    Ok(list)
}
pub struct Api {
    pub http: HttpClient,
    fixture_port: Option<u16>,
}
impl Api {
    pub fn new() -> Self {
        Self {
            http: client(),
            fixture_port: None,
        }
    }
    pub(crate) fn loopback_fixture(port: u16) -> Self {
        Self {
            http: HttpClient::new(Some(SystemProxy::default())),
            fixture_port: Some(port),
        }
    }
    pub fn access(&self, p: &mut Profile, sp: bool) -> Result<String> {
        let key = if sp { "spotify" } else { "twitch" };
        ensure!(
            !s(&p.v[key], "access_token").is_empty(),
            "Подключите аккаунт / Connect {key}"
        );
        if n(&p.v[key], "expires") < now() + 90 {
            let url = if sp {
                "https://accounts.spotify.com/api/token"
            } else {
                "https://id.twitch.tv/oauth2/token"
            };
            let val = self
                .http
                .post(url)?
                .send_form(&[
                    ("grant_type", "refresh_token"),
                    ("refresh_token", s(&p.v[key], "refresh_token")),
                    ("client_id", s(&p.v, &format!("{key}Id"))),
                ])
                .map_err(|e| {
                    let request = if sp {
                        "Spotify POST /api/token (refresh)"
                    } else {
                        "Twitch POST /oauth2/token (refresh)"
                    };
                    parse_api_error(e, true, request)
                })?
                .into_json()?;
            self.token(p, key, val)?;
        }
        Ok(s(&p.v[key], "access_token").into())
    }
    fn token(&self, p: &mut Profile, key: &str, v: Value) -> Result<()> {
        ensure!(!s(&v, "access_token").is_empty(), "Token missing");
        p.v[key]["access_token"] = v["access_token"].clone();
        if v["refresh_token"].is_string() {
            p.v[key]["refresh_token"] = v["refresh_token"].clone()
        }
        p.v[key]["expires"] = json!(now() + n(&v, "expires_in"));
        p.save()
    }
    pub fn call_void(&self, p: &mut Profile, sp: bool, method: &str, path: &str) -> Result<()> {
        let token = self.access(p, sp)?;
        let base = if sp {
            "https://api.spotify.com/v1/"
        } else {
            "https://api.twitch.tv/helix/"
        };
        let url = match self.fixture_port {
            Some(port) => format!(
                "http://127.0.0.1:{port}/{}/{path}",
                if sp { "spotify" } else { "twitch" }
            ),
            None => format!("{base}{path}"),
        };
        let mut req = self
            .http
            .request(method, &url)?
            .set("Authorization", &format!("Bearer {token}"));
        if !sp {
            req = req.set("Client-Id", s(&p.v, "twitchId"))
        }
        let resp = if matches!(method, "POST" | "PUT" | "PATCH") {
            req.set("Content-Length", "0").send_bytes(&[])
        } else {
            req.call()
        }
        .map_err(|e| parse_web_api_error(e, sp, method, path))?;
        let _ = resp.into_string();
        Ok(())
    }
    pub fn call(
        &self,
        p: &mut Profile,
        sp: bool,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value> {
        let token = self.access(p, sp)?;
        let base = if sp {
            "https://api.spotify.com/v1/"
        } else {
            "https://api.twitch.tv/helix/"
        };
        let url = match self.fixture_port {
            Some(port) => format!(
                "http://127.0.0.1:{port}/{}/{path}",
                if sp { "spotify" } else { "twitch" }
            ),
            None => format!("{base}{path}"),
        };
        let mut req = self
            .http
            .request(method, &url)?
            .set("Authorization", &format!("Bearer {token}"));
        if !sp {
            req = req.set("Client-Id", s(&p.v, "twitchId"))
        }
        let resp = if let Some(v) = body {
            req.send_json(v)
        } else if matches!(method, "POST" | "PUT" | "PATCH") {
            req.set("Content-Length", "0").send_bytes(&[])
        } else {
            req.call()
        }
        .map_err(|e| parse_web_api_error(e, sp, method, path))?;
        let data = resp.into_string()?;
        if data.trim().is_empty() {
            Ok(json!({}))
        } else {
            Ok(serde_json::from_str(&data)?)
        }
    }
    pub fn validate(&self, p: &mut Profile) -> Result<()> {
        let t = self.access(p, false)?;
        let v: Value = self
            .http
            .get("https://id.twitch.tv/oauth2/validate")?
            .set("Authorization", &format!("OAuth {t}"))
            .call()?
            .into_json()?;
        ensure!(
            v["client_id"] == p.v["twitchId"],
            "Twitch Client ID mismatch"
        );
        let scopes = v["scopes"].as_array().context("scopes")?;
        p.v["chatAllowed"] = json!(scopes.contains(&json!("user:write:chat")));
        p.v["chatReadAllowed"] = json!(scopes.contains(&json!("user:read:chat")));
        p.v["broadcaster"] = v["user_id"].clone();
        p.save()
    }
    pub fn connect(
        &self,
        p: &mut Profile,
        sp: bool,
        c: &Cancel,
        prompt: &std::sync::mpsc::Sender<DevicePrompt>,
    ) -> Result<()> {
        check(c)?;
        let id = s(&p.v, if sp { "spotifyId" } else { "twitchId" }).to_owned();
        ensure!(!id.trim().is_empty(), "Введите Client ID / Enter Client ID");
        if !sp {
            let scopes = "channel:read:redemptions channel:manage:redemptions user:write:chat user:read:chat";
            let v: Value = self
                .http
                .post("https://id.twitch.tv/oauth2/device")?
                .send_form(&[("client_id", id.as_str()), ("scopes", scopes)])?
                .into_json()?;
            check(c)?;
            prompt
                .send(DevicePrompt::from_response(&v)?)
                .map_err(|_| anyhow::anyhow!("Отменено / Canceled"))?;
            open_url(s(&v, "verification_uri"))?;
            let mut interval = n(&v, "interval").max(1) as u64;
            let end = now() + n(&v, "expires_in");
            while now() < end {
                wait(c, interval)?;
                let reply = self
                    .http
                    .post("https://id.twitch.tv/oauth2/token")?
                    .send_form(&[
                        ("client_id", &id),
                        ("scopes", scopes),
                        ("device_code", s(&v, "device_code")),
                        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                    ]);
                match reply {
                    Ok(r) => {
                        check(c)?;
                        self.token(p, "twitch", r.into_json()?)?;
                        return self.validate(p);
                    }
                    Err(ureq::Error::Status(_, r)) => {
                        let err: Value = r.into_json()?;
                        match s(&err, "message") {
                            "authorization_pending" => (),
                            "slow_down" => interval += 5,
                            _ => bail!("Twitch login failed"),
                        }
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            bail!("Twitch login expired")
        }
        let listener = TcpListener::bind(("127.0.0.1", 43821))?;
        listener.set_nonblocking(true)?;
        let random = || URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
        let state = random();
        let verifier = random();
        let redirect = SPOTIFY_REDIRECT_URI;
        let mut url = Url::parse("https://accounts.spotify.com/authorize")?;
        url.query_pairs_mut().extend_pairs([
            ("client_id", id.as_str()),
            ("response_type", "code"),
            ("redirect_uri", redirect),
            (
                "scope",
                "user-modify-playback-state user-read-playback-state",
            ),
            ("state", &state),
            ("code_challenge_method", "S256"),
            (
                "code_challenge",
                &URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())),
            ),
        ]);
        open_url(url.as_str())?;
        let end = Instant::now() + Duration::from_secs(240);
        while Instant::now() < end {
            check(c)?;
            match listener.accept() {
                Ok((mut socket, _)) => {
                    socket.set_read_timeout(Some(Duration::from_millis(500)))?;
                    let start = Instant::now();
                    let mut line = Vec::new();
                    let mut byte = [0];
                    while line.len() < 8192 && start.elapsed() < Duration::from_secs(5) {
                        check(c)?;
                        if socket.read(&mut byte).unwrap_or(0) != 1 || byte[0] == 10 {
                            break;
                        }
                        line.push(byte[0]);
                    }
                    let line = String::from_utf8_lossy(&line);
                    let parts: Vec<_> = line.split_whitespace().collect();
                    let callback = parts
                        .get(1)
                        .and_then(|path| Url::parse(&format!("http://127.0.0.1{path}")).ok());
                    let valid = parts.len() == 3
                        && parts[0] == "GET"
                        && parts[2].starts_with("HTTP/1.")
                        && callback.as_ref().is_some_and(|u| {
                            u.path() == "/callback"
                                && u.query_pairs().any(|(k, v)| k == "state" && v == state)
                        });
                    let reply = if valid { "200 OK" } else { "400 Bad Request" };
                    let _ = write!(
                        socket,
                        "HTTP/1.1 {reply}\r\nConnection: close\r\n\r\nTrackBridge: {reply}"
                    );
                    if !valid {
                        continue;
                    }
                    let code = callback
                        .unwrap()
                        .query_pairs()
                        .find(|(k, _)| k == "code")
                        .map(|(_, v)| v.into_owned())
                        .context("Spotify login canceled")?;
                    let data = self
                        .http
                        .post("https://accounts.spotify.com/api/token")?
                        .send_form(&[
                            ("client_id", &id),
                            ("grant_type", "authorization_code"),
                            ("code", &code),
                            ("redirect_uri", redirect),
                            ("code_verifier", &verifier),
                        ])
                        .map_err(|e| parse_api_error(e, true, "Spotify POST /api/token (connect)"))?
                        .into_json()?;
                    check(c)?;
                    return self.token(p, "spotify", data);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100))
                }
                Err(e) => return Err(e.into()),
            }
        }
        bail!("Spotify login expired")
    }
    pub fn rewards(&self, p: &mut Profile) -> Result<Vec<Value>> {
        self.validate(p)?;
        let path = format!(
            "channel_points/custom_rewards?broadcaster_id={}&only_manageable_rewards=true",
            enc(s(&p.v, "broadcaster"))
        );
        Ok(rows(&self.call(p, false, "GET", &path, None)?)?.clone())
    }
    pub fn mark(&self, p: &mut Profile, o: &Value, success: bool) -> Result<()> {
        ensure!(
            o["broadcaster"] == p.v["broadcaster"],
            "Connect original Twitch account"
        );
        let path = format!(
            "channel_points/custom_rewards/redemptions?broadcaster_id={}&reward_id={}&id={}",
            enc(s(o, "broadcaster")),
            enc(s(o, "reward")),
            enc(s(o, "id"))
        );
        self.call(
            p,
            false,
            "PATCH",
            &path,
            Some(json!({"status":if success{"FULFILLED"}else{"CANCELED"}})),
        )?;
        Ok(())
    }
    pub fn chat(&self, p: &mut Profile, text: &str) -> Result<()> {
        let body = json!({"broadcaster_id":p.v["broadcaster"],"sender_id":p.v["broadcaster"],"message":text});
        let r = self.call(p, false, "POST", "chat/messages", Some(body))?;
        ensure!(
            rows(&r)?.first().is_some_and(|v| b(v, "is_sent")),
            "Chat message not delivered"
        );
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn serve_fixture(
    responses: Vec<(&'static str, u16, &'static str)>,
) -> Result<(Api, std::thread::JoinHandle<Result<()>>)> {
    use std::io::{BufRead, BufReader};
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let api = Api::loopback_fixture(listener.local_addr()?.port());
    let server = std::thread::spawn(move || -> Result<()> {
        for (path, code, body) in responses {
            let (mut stream, _) = listener.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&stream);
            let mut first = String::new();
            reader.read_line(&mut first)?;
            ensure!(first.starts_with(path), "Expected {path}, received {first}");
            let mut length = 0;
            loop {
                let mut header = String::new();
                ensure!(reader.read_line(&mut header)? > 0);
                if header == "\r\n" {
                    break;
                }
                if let Some((name, value)) = header.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse::<usize>()?;
                }
            }
            reader.read_exact(&mut vec![0; length])?;
            write!(
                stream,
                "HTTP/1.1 {code} Response\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )?;
        }
        Ok(())
    });
    Ok((api, server))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};

    #[test]
    fn spotify_requests_use_the_configured_http_proxy() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let settings = SystemProxy::new(listener.local_addr()?.to_string(), String::new());
        let api = Api {
            http: HttpClient::new(Some(settings)),
            fixture_port: None,
        };
        let server = std::thread::spawn(move || -> Result<()> {
            let (mut stream, _) = listener.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            assert_eq!(line, "CONNECT api.spotify.com:443 HTTP/1.1\r\n");
            loop {
                line.clear();
                ensure!(
                    reader.read_line(&mut line)? > 0,
                    "Incomplete CONNECT request"
                );
                if line == "\r\n" {
                    break;
                }
                assert!(!line.contains("test-access-token"));
            }
            stream.write_all(
                b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 0\r\n\r\n",
            )?;
            Ok(())
        });
        let mut p = Profile {
            dir: Default::default(),
            v: defaults(),
        };
        p.v["spotify"] = json!({"access_token": "test-access-token", "expires": now() + 3600});
        let error = api
            .call(&mut p, true, "GET", "tracks/test", None)
            .unwrap_err();
        assert_eq!(
            error.downcast_ref::<ureq::Error>().map(ureq::Error::kind),
            Some(ureq::ErrorKind::ProxyUnauthorized)
        );
        server.join().unwrap()
    }

    #[test]
    fn spotify_http_error_logs_request_and_response_details() -> Result<()> {
        let response = ureq::Response::new(
            403,
            "Forbidden",
            r#"{"error":{"status":403,"message":"Insufficient client scope","reason":"MISSING_SCOPE"}}"#,
        )?;
        let error = parse_web_api_error(
            ureq::Error::Status(403, response),
            true,
            "GET",
            "search?type=track&q=private-search",
        );
        assert_eq!(status(&error), 403);
        assert_eq!(describe(&error), "HTTP 403");
        assert_eq!(
            describe_for_log(&error),
            "Spotify GET /v1/search: HTTP 403 — Insufficient client scope — MISSING_SCOPE"
        );
        Ok(())
    }

    #[test]
    fn empty_post_sends_content_length_zero() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let api = Api::loopback_fixture(listener.local_addr()?.port());
        let server = std::thread::spawn(move || -> Result<()> {
            let (mut stream, _) = listener.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&stream);
            let mut first = String::new();
            reader.read_line(&mut first)?;
            ensure!(first.starts_with("POST /spotify/me/player/queue?uri="));
            let mut has_zero_content_length = false;
            loop {
                let mut header = String::new();
                ensure!(reader.read_line(&mut header)? > 0);
                if header == "\r\n" {
                    break;
                }
                if let Some((k, v)) = header.split_once(':')
                    && k.eq_ignore_ascii_case("content-length")
                    && v.trim() == "0"
                {
                    has_zero_content_length = true;
                }
            }
            ensure!(
                has_zero_content_length,
                "POST without body must send Content-Length: 0"
            );
            write!(
                stream,
                "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )?;
            Ok(())
        });
        let mut p = Profile {
            dir: Default::default(),
            v: defaults(),
        };
        p.v["spotify"] = json!({"access_token": "test", "expires": now() + 3600});
        api.call_void(
            &mut p,
            true,
            "POST",
            "me/player/queue?uri=spotify%3Atrack%3A4uLU6hMCjMI75M1A2tKUQC",
        )?;
        server.join().unwrap()
    }

    #[test]
    fn call_void_accepts_spotify_non_json_success_body() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let api = Api::loopback_fixture(listener.local_addr()?.port());
        let server = std::thread::spawn(move || -> Result<()> {
            let (mut stream, _) = listener.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&stream);
            loop {
                let mut line = String::new();
                ensure!(reader.read_line(&mut line)? > 0);
                if line == "\r\n" {
                    break;
                }
            }
            let body = "224b6a1234";
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )?;
            Ok(())
        });
        let mut p = Profile {
            dir: Default::default(),
            v: defaults(),
        };
        p.v["spotify"] = json!({"access_token": "test", "expires": now() + 3600});
        api.call_void(
            &mut p,
            true,
            "POST",
            "me/player/queue?uri=spotify%3Atrack%3A4uLU6hMCjMI75M1A2tKUQC",
        )?;
        server.join().unwrap()
    }
}
