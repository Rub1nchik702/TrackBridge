use anyhow::{Context, Result, ensure};
use regex::Regex;
use std::{
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    ptr::null_mut,
    sync::Mutex,
    time::{Duration, Instant},
};
use url::{Host, Url};
use windows_sys::{
    Win32::{
        Foundation::GlobalFree,
        Globalization::lstrlenW,
        Networking::WinHttp::{
            WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WinHttpGetIEProxyConfigForCurrentUser,
        },
    },
    core::PWSTR,
};

#[derive(Default)]
pub(crate) struct SystemProxy {
    servers: String,
    bypass_source: String,
    bypass: Vec<Regex>,
    bypass_local: bool,
}

impl SystemProxy {
    pub(crate) fn for_current_user(url: &Url) -> Result<Option<Url>> {
        static SETTINGS: Mutex<Option<SystemProxy>> = Mutex::new(None);

        let mut config = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG {
            fAutoDetect: 0,
            lpszAutoConfigUrl: null_mut(),
            lpszProxy: null_mut(),
            lpszProxyBypass: null_mut(),
        };
        // WinHTTP allocates each returned string with GlobalAlloc.
        let configured = unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut config) != 0 };
        let servers = take_string(config.lpszProxy);
        let bypass = take_string(config.lpszProxyBypass);
        let _ = take_string(config.lpszAutoConfigUrl);
        if !configured || servers.is_empty() {
            return Ok(None);
        }

        let mut settings = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        match settings.as_ref() {
            Some(rules) if rules.servers == servers && rules.bypass_source == bypass => {
                rules.for_url(url)
            }
            _ => settings.insert(Self::new(servers, bypass)).for_url(url),
        }
    }

    pub(super) fn new(servers: String, bypass_source: String) -> Self {
        let mut rules = Self {
            servers,
            bypass_source,
            ..Self::default()
        };
        for rule in rules
            .bypass_source
            .split(|ch: char| ch == ';' || ch.is_whitespace())
        {
            if rule.eq_ignore_ascii_case("<local>") {
                rules.bypass_local = true;
            } else if !rule.is_empty() {
                let pattern = regex::escape(rule).replace(r"\*", ".*");
                if let Ok(pattern) = Regex::new(&format!(r"(?i)\A{pattern}\z")) {
                    rules.bypass.push(pattern);
                }
            }
        }
        rules
    }

    pub(crate) fn for_url(&self, url: &Url) -> Result<Option<Url>> {
        let scheme = match url.scheme() {
            "http" | "ws" => "http",
            "https" | "wss" => "https",
            _ => return Ok(None),
        };
        let Some(host) = url.host() else {
            return Ok(None);
        };
        let bypass = match host {
            Host::Domain(name) => {
                name.eq_ignore_ascii_case("localhost")
                    || name.to_ascii_lowercase().ends_with(".localhost")
                    || (self.bypass_local && !name.contains('.'))
            }
            Host::Ipv4(addr) => addr.is_loopback(),
            Host::Ipv6(addr) => addr.is_loopback(),
        };
        if bypass {
            return Ok(None);
        }
        let host = host.to_string();
        let authority = format!("{host}:{}", url.port_or_known_default().unwrap_or(80));
        if self
            .bypass
            .iter()
            .any(|rule| rule.is_match(&host) || rule.is_match(&authority))
        {
            return Ok(None);
        }
        let entries = || {
            self.servers
                .split(|ch: char| ch == ';' || ch.is_whitespace())
                .filter(|entry| !entry.is_empty())
        };
        let server = entries()
            .filter_map(|entry| entry.split_once('='))
            .find_map(|(protocol, server)| protocol.eq_ignore_ascii_case(scheme).then_some(server))
            .or_else(|| entries().find(|entry| !entry.contains('=')));
        server.map(parse_server).transpose()
    }
}

fn take_string(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // The pointer is a null-terminated string returned by WinHTTP.
    unsafe {
        let value =
            String::from_utf16_lossy(std::slice::from_raw_parts(ptr, lstrlenW(ptr) as usize));
        GlobalFree(ptr.cast());
        value
    }
}

fn parse_server(server: &str) -> Result<Url> {
    let proxy = if server.contains("://") {
        Url::parse(server)
    } else {
        Url::parse(&format!("http://{server}"))
    }
    .context("Invalid Windows proxy address")?;
    ensure!(
        proxy.scheme() == "http"
            && proxy.has_host()
            && proxy.username().is_empty()
            && proxy.password().is_none()
            && proxy.path() == "/"
            && proxy.query().is_none()
            && proxy.fragment().is_none(),
        "Windows proxy must be an HTTP proxy address"
    );
    Ok(proxy)
}

pub(crate) fn connect_tcp(host: &str, port: u16) -> Result<TcpStream> {
    let stream = (host, port)
        .to_socket_addrs()?
        .find_map(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(8)).ok())
        .context("TCP connection failed")?;
    stream.set_read_timeout(Some(Duration::from_secs(12)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    Ok(stream)
}

pub(crate) fn connect_tunnel(proxy: &Url, host: &str, port: u16) -> Result<TcpStream> {
    let proxy_host = proxy.host_str().context("Windows proxy host is missing")?;
    let mut stream = connect_tcp(
        proxy_host.trim_start_matches('[').trim_end_matches(']'),
        proxy.port_or_known_default().unwrap_or(80),
    )
    .context("Windows proxy connection failed")?;
    let target = format!("{host}:{port}");
    write!(
        stream,
        "CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n"
    )?;
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut headers = Vec::new();
    while !headers.ends_with(b"\r\n\r\n") {
        ensure!(
            headers.len() < 16_384 && Instant::now() < deadline,
            "Incomplete Windows proxy response"
        );
        let mut byte = [0];
        stream
            .read_exact(&mut byte)
            .context("Incomplete Windows proxy response")?;
        headers.push(byte[0]);
    }
    let status = headers
        .split(|&byte| byte == b'\n')
        .next()
        .and_then(|line| std::str::from_utf8(line).ok())
        .and_then(|line| {
            line.strip_prefix("HTTP/1.0 ")
                .or_else(|| line.strip_prefix("HTTP/1.1 "))
        })
        .and_then(|line| line.split_ascii_whitespace().next())
        .and_then(|code| code.parse::<u16>().ok())
        .context("Invalid Windows proxy CONNECT response")?;
    ensure!(
        (200..300).contains(&status),
        "Windows proxy CONNECT failed: HTTP {status}"
    );
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    #[test]
    fn selects_http_proxy_by_scheme_and_applies_bypass() -> Result<()> {
        let settings = SystemProxy::new(
            "http=127.0.0.1:8080;https=127.0.0.1:8081".into(),
            "<local>;*.example.org;direct.example.com:8443".into(),
        );
        for (url, port) in [
            ("https://api.spotify.com/v1/me", Some(8081)),
            ("wss://eventsub.wss.twitch.tv/ws", Some(8081)),
            ("http://example.com", Some(8080)),
            ("https://site.example.org", None),
            ("https://direct.example.com:8443", None),
            ("https://direct.example.com", Some(8081)),
            ("http://intranet", None),
            ("http://[::1]:43821", None),
            ("http://127.0.0.1:43821", None),
        ] {
            let proxy = settings.for_url(&Url::parse(url)?)?;
            assert_eq!(proxy.and_then(|proxy| proxy.port()), port, "{url}");
        }
        assert!(
            SystemProxy::new("socks5://127.0.0.1:1080".into(), String::new())
                .for_url(&Url::parse("https://api.spotify.com")?)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn establishes_eventsub_tunnel_through_http_proxy() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let proxy = Url::parse(&format!("http://{}", listener.local_addr()?))?;
        let server = std::thread::spawn(move || -> Result<()> {
            let (mut stream, _) = listener.accept()?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            let mut reader = BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            assert_eq!(line, "CONNECT eventsub.wss.twitch.tv:443 HTTP/1.1\r\n");
            loop {
                line.clear();
                ensure!(
                    reader.read_line(&mut line)? > 0,
                    "Incomplete CONNECT request"
                );
                if line == "\r\n" {
                    break;
                }
            }
            stream.write_all(b"HTTP/1.1 200 Connection established\r\n\r\nfirst bytes")?;
            Ok(())
        });
        let mut stream = connect_tunnel(&proxy, "eventsub.wss.twitch.tv", 443)?;
        let mut data = [0; 11];
        stream.read_exact(&mut data)?;
        assert_eq!(&data, b"first bytes");
        server.join().unwrap()
    }
}
