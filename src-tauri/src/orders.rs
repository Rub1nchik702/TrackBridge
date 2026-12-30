use crate::{api::*, profile::*};
use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use url::Url;

static SPOTIFY_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/(?:intl-[A-Za-z0-9-]+/)?track/([A-Za-z0-9]{22})/?$").unwrap());
static CLEAN_PRESENTATION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)[\[(]\s*(?:official (?:music )?(?:audio|video)|lyrics?(?: video)?|music video|visuali[sz]er|song|4k|hd)\s*[\])]").unwrap()
});
static CLEAN_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s*(?:\||[-–—])\s*(?:official (?:music )?(?:video|audio)|lyric[s]? video)\s*$")
        .unwrap()
});
static CHANNEL_SUFFIX_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:\s*-\s*Topic|\s*VEVO)$").unwrap());
static TITLE_DASH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.+?)\s+[-–—]\s+(.+)$").unwrap());
static SEARCH_DASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[-–—]\s+").unwrap());

fn link(raw: &str) -> Option<Url> {
    let u = Url::parse(raw.trim()).ok()?;
    (u.scheme() == "https"
        && u.port().is_none()
        && u.username().is_empty()
        && u.password().is_none())
    .then_some(u)
}
fn valid_id(id: &str) -> bool {
    id.len() == 22 && id.bytes().all(|c| c.is_ascii_alphanumeric())
}
pub fn spotify(raw: &str) -> Option<String> {
    if let Some(id) = raw.trim().strip_prefix("spotify:track:") {
        return valid_id(id).then(|| format!("spotify:track:{id}"));
    }
    let u = link(raw)?;
    if u.host_str() != Some("open.spotify.com") {
        return None;
    }
    Some(format!(
        "spotify:track:{}",
        &SPOTIFY_PATH_RE.captures(u.path())?[1]
    ))
}
pub fn youtube(raw: &str) -> Option<String> {
    let u = link(raw)?;
    let id = match u.host_str()? {
        "youtu.be" => u.path().trim_matches('/').into(),
        "youtube.com" | "music.youtube.com" | "www.youtube.com" | "m.youtube.com" => {
            if u.path() == "/watch" {
                u.query_pairs().find(|(k, _)| k == "v")?.1.into_owned()
            } else {
                u.path()
                    .strip_prefix("/shorts/")
                    .or_else(|| u.path().strip_prefix("/embed/"))
                    .or_else(|| u.path().strip_prefix("/live/"))?
                    .trim_end_matches('/')
                    .into()
            }
        }
        _ => return None,
    };
    let id: String = id;
    (id.len() == 11
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'))
    .then_some(id)
}
fn clean(raw: &str) -> String {
    // Preserve edition names like "(Live)" and "(Acoustic)".
    let stripped = CLEAN_PRESENTATION_RE.replace_all(raw, " ");
    CLEAN_SUFFIX_RE
        .replace(&stripped, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn channel(raw: &str) -> String {
    CHANNEL_SUFFIX_RE.replace(raw.trim(), "").trim().to_owned()
}

// A subtitle may appear before a dash on YouTube and in parentheses on Spotify.
fn title_forms(raw: &str) -> Vec<String> {
    let mut forms = vec![norm(raw)];
    if let Some(c) = TITLE_DASH_RE.captures(raw) {
        forms.push(norm(&format!("{} {}", &c[2], &c[1])))
    }
    forms
}

pub(crate) fn match_results(title: &str, author: &str, items: &[Value]) -> Result<Option<String>> {
    let forms = title_forms(title);
    let channel = norm(&channel(author));
    let mut found = None;
    for t in items {
        if t["is_playable"] == false || t["restrictions"].as_object().is_some_and(|v| !v.is_empty())
        {
            continue;
        }
        let Some(uri) = spotify(s(t, "uri")) else {
            continue;
        };
        let name = norm(s(t, "name"));
        let Some(rows) = t["artists"].as_array() else {
            continue;
        };
        let mut artists: Vec<_> = rows
            .iter()
            .map(|v| norm(s(v, "name")))
            .filter(|v| !v.is_empty())
            .collect();
        if artists.is_empty() || name.is_empty() {
            continue;
        }
        let full = &forms[0];
        let credited = artists
            .iter()
            .any(|a| *full == format!("{a} {name}") || *full == format!("{name} {a}"))
            || *full == format!("{} {name}", artists.join(" "));
        let from_artist = artists.contains(&channel) && forms.contains(&name);
        if !(credited || from_artist) {
            continue;
        }
        artists.sort();
        let group = (name, artists);
        if let Some((earlier, _)) = &found {
            if earlier != &group {
                return Err(NeedsTrack(Vec::new()).into());
            }
        } else {
            found = Some((group, uri))
        }
    }
    Ok(found.map(|(_, uri)| uri))
}
fn norm(s: &str) -> String {
    s.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn plausible_candidate(title_words: &str, channel_name: &str, t: &Value) -> bool {
    let name = norm(s(t, "name"));
    !name.is_empty()
        && title_words
            .split_whitespace()
            .any(|word| word.len() >= 3 && name.split_whitespace().any(|n| n == word))
        && t["artists"].as_array().is_some_and(|v| {
            v.iter()
                .any(|artist| norm(s(artist, "name")) == channel_name)
        })
}
#[derive(Debug)]
struct NeedsTrack(Vec<Value>);
impl std::fmt::Display for NeedsTrack {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Уточните ссылку на трек Spotify / Choose the Spotify track")
    }
}
impl std::error::Error for NeedsTrack {}
#[derive(Debug)]
struct Reject(&'static str);
impl std::fmt::Display for Reject {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Reject {}
fn track_cover(t: &Value) -> Option<&str> {
    let images = t["album"]["images"].as_array()?;
    images
        .get(1)
        .and_then(|img| img["url"].as_str())
        .filter(|url| !url.is_empty())
        .or_else(|| {
            images
                .first()
                .and_then(|img| img["url"].as_str())
                .filter(|url| !url.is_empty())
        })
}
fn candidate_summary(t: &Value) -> Option<Value> {
    if t["is_playable"] == false || t["restrictions"].as_object().is_some_and(|v| !v.is_empty()) {
        return None;
    }
    let uri = spotify(s(t, "uri"))?;
    let name = s(t, "name");
    if name.is_empty() {
        return None;
    }
    let artist = t["artists"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| s(v, "name"))
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    Some(json!({
        "uri": uri,
        "name": name,
        "artist": artist,
        "duration_ms": n(t, "duration_ms"),
        "cover": track_cover(t),
        "album": s(&t["album"], "name"),
        "explicit": b(t, "explicit"),
    }))
}
fn resolve(a: &Api, p: &mut Profile, raw: &str) -> Result<String> {
    if let Some(uri) = spotify(raw) {
        return Ok(uri);
    }
    let id = youtube(raw).ok_or(Reject(
        "Нужна ссылка Spotify или YouTube / Unsupported link",
    ))?;
    let meta: Value = match a
        .http
        .get(&format!(
            "https://www.youtube.com/oembed?format=json&url=https://www.youtube.com/watch?v={id}"
        ))?
        .call()
    {
        Ok(r) => r.into_json()?,
        Err(ureq::Error::Status(400 | 401 | 403 | 404, _)) => {
            return Err(Reject("Видео недоступно / Video unavailable").into());
        }
        Err(e) => return Err(e.into()),
    };
    let title = clean(s(&meta, "title"));
    if title.is_empty() {
        return Err(Reject("Нет названия / Missing title").into());
    }
    let author = channel(s(&meta, "author_name"));
    let mut queries = vec![title.clone()];
    if !author.is_empty() {
        queries.push(format!("{title} {author}"));
        if let Some((_, part)) = SEARCH_DASH_RE.find(&title).map(|m| title.split_at(m.end())) {
            queries.push(format!("{part} {author}"));
        }
    }
    let first = SEARCH_DASH_RE.split(&title).next().unwrap_or(&title);
    if first != title && !author.is_empty() {
        queries.push(format!(
            "{} {author}",
            first.split('(').next().unwrap_or(first).trim()
        ));
    }
    let title_words = norm(&title);
    let channel_name = norm(&author);
    let mut plausible = false;
    let mut candidates: Vec<Value> = Vec::new();
    let mut seen_uris = std::collections::HashSet::new();
    for query in queries {
        let result = a.call(
            p,
            true,
            "GET",
            &format!("search?type=track&limit=10&q={}", enc(&query)),
            None,
        )?;
        let items = result["tracks"]["items"]
            .as_array()
            .context("Invalid Spotify search response")?;
        for t in items {
            if plausible_candidate(&title_words, &channel_name, t) {
                plausible = true;
                if candidates.len() < 5
                    && let Some(summary) = candidate_summary(t)
                    && seen_uris.insert(s(&summary, "uri").to_owned())
                {
                    candidates.push(summary);
                }
            }
        }
        match match_results(&title, &author, items) {
            Ok(Some(uri)) => return Ok(uri),
            Ok(None) => {}
            Err(e) if e.is::<NeedsTrack>() => {
                for t in items {
                    if candidates.len() >= 5 {
                        break;
                    }
                    if let Some(summary) = candidate_summary(t)
                        && seen_uris.insert(s(&summary, "uri").to_owned())
                    {
                        candidates.push(summary);
                    }
                }
                return Err(NeedsTrack(candidates).into());
            }
            Err(e) => return Err(e),
        }
    }
    if plausible {
        return Err(NeedsTrack(candidates).into());
    }
    Err(Reject("Трек не найден / No matching track").into())
}
fn track_identity(title: &str, artist: &str) -> Option<(String, String)> {
    let t = norm(title);
    let a = norm(artist);
    (!t.is_empty() && !a.is_empty()).then_some((t, a))
}

fn item_artists(item: &Value) -> String {
    item["artists"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| s(v, "name"))
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn is_duplicate_track(
    p: &Value,
    current_item: Option<&Value>,
    broadcaster: &str,
    order_id: &str,
    uris: &[&str],
    identity: Option<&(String, String)>,
) -> bool {
    if let Some(item) = current_item {
        let playing_uri = s(item, "uri");
        if !playing_uri.is_empty() && uris.contains(&playing_uri) {
            return true;
        }
        if let Some(id) = identity
            && track_identity(s(item, "name"), &item_artists(item)).as_ref() == Some(id)
        {
            return true;
        }
    }
    p["orders"].as_array().into_iter().flatten().any(|o| {
        if s(o, "broadcaster") != broadcaster
            || s(o, "id") == order_id
            || !(matches!(s(o, "status"), "pending" | "sending" | "queued")
                || (s(o, "status") == "done" && !b(o, "played")))
        {
            return false;
        }
        if !s(o, "uri").is_empty() && uris.contains(&s(o, "uri")) {
            return true;
        }
        if let Some(id) = identity
            && track_identity(s(o, "trackTitle"), s(o, "trackArtist")).as_ref() == Some(id)
        {
            return true;
        }
        false
    })
}
fn policy(p: &Value, t: &Value, uri: &str) -> Result<()> {
    if n(p, "maxTrackMinutes") > 0 {
        ensure!(n(t, "duration_ms") > 0, "Missing duration");
        if n(t, "duration_ms") > 60_000 * n(p, "maxTrackMinutes") {
            return Err(Reject("Превышен лимит длительности / Track too long").into());
        }
    }
    if b(p, "blockExplicit") && t["explicit"].as_bool().context("Missing explicit flag")? {
        return Err(Reject("Explicit запрещён / Explicit track blocked").into());
    }
    for entry in s(p, "blockedTracks")
        .lines()
        .map(str::trim)
        .filter(|x| !x.is_empty())
    {
        if entry.to_lowercase() == s(t, "name").to_lowercase()
            || spotify(entry).is_some_and(|v| {
                [uri, s(t, "uri"), s(&t["linked_from"], "uri")].contains(&v.as_str())
            })
        {
            return Err(Reject("Трек запрещён / Blocked track").into());
        }
    }
    if !s(p, "blockedArtists").trim().is_empty() {
        let artists = t["artists"].as_array().context("Missing artists")?;
        if artists.iter().any(|v| {
            s(p, "blockedArtists")
                .lines()
                .any(|x| x.trim().to_lowercase() == s(v, "name").to_lowercase())
        }) {
            return Err(Reject("Исполнитель запрещён / Blocked artist").into());
        }
    }
    Ok(())
}
fn prepare(a: &Api, p: &mut Profile, i: usize, current_item: Option<&Value>) -> Result<String> {
    let (broadcaster, order_id, existing_uri, raw_input) = {
        let o = &p.v["orders"][i];
        (
            s(o, "broadcaster").to_owned(),
            s(o, "id").to_owned(),
            s(o, "uri").to_owned(),
            s(o, "input").to_owned(),
        )
    };
    let uri = if existing_uri.is_empty() {
        resolve(a, p, &raw_input)?
    } else {
        existing_uri
    };
    p.v["orders"][i]["uri"] = json!(uri);
    if b(&p.v, "blockDuplicates")
        && is_duplicate_track(
            &p.v,
            current_item,
            &broadcaster,
            &order_id,
            &[uri.as_str()],
            None,
        )
    {
        return Err(Reject(
            "Трек уже в очереди или играет сейчас / Track is already queued or playing",
        )
        .into());
    }
    let moderation_active = n(&p.v, "maxTrackMinutes") > 0
        || b(&p.v, "blockExplicit")
        || !s(&p.v, "blockedTracks").trim().is_empty()
        || !s(&p.v, "blockedArtists").trim().is_empty();
    let needs_metadata = s(&p.v["orders"][i], "trackTitle").is_empty();
    if moderation_active || needs_metadata {
        let track_id = uri.strip_prefix("spotify:track:").context("Invalid URI")?;
        match a.call(p, true, "GET", &format!("tracks/{track_id}"), None) {
            Ok(t) => {
                if moderation_active {
                    ensure!(
                        t["type"] == "track" && t["uri"].is_string(),
                        "Invalid metadata"
                    );
                    policy(&p.v, &t, &uri)?;
                }
                let artist_str = item_artists(&t);
                if b(&p.v, "blockDuplicates") {
                    let uris = [uri.as_str(), s(&t, "uri"), s(&t["linked_from"], "uri")];
                    let identity = track_identity(s(&t, "name"), &artist_str);
                    if is_duplicate_track(
                        &p.v,
                        current_item,
                        &broadcaster,
                        &order_id,
                        &uris,
                        identity.as_ref(),
                    ) {
                        return Err(Reject("Трек уже в очереди или играет сейчас / Track is already queued or playing").into());
                    }
                }
                if t["name"].is_string() {
                    p.v["orders"][i]["trackTitle"] = t["name"].clone();
                }
                if !artist_str.is_empty() {
                    p.v["orders"][i]["trackArtist"] = json!(artist_str);
                }
                if let Some(cover) = track_cover(&t) {
                    p.v["orders"][i]["trackCover"] = json!(cover);
                }
                let album_name = s(&t["album"], "name");
                if !album_name.is_empty() {
                    p.v["orders"][i]["trackAlbum"] = json!(album_name);
                }
                let duration_ms = n(&t, "duration_ms");
                if duration_ms > 0 {
                    p.v["orders"][i]["trackDurationMs"] = json!(duration_ms);
                }
                if let Some(explicit) = t["explicit"].as_bool() {
                    p.v["orders"][i]["trackExplicit"] = json!(explicit);
                }
            }
            Err(e) if moderation_active || status(&e) == 429 => return Err(e),
            Err(_) => {}
        }
    }
    Ok(uri)
}
pub fn process(a: &Api, p: &mut Profile, i: usize) -> Result<Option<String>> {
    process_with_playing(a, p, i, None, |_| {}, |_| {})
}
pub fn process_with_playing(
    a: &Api,
    p: &mut Profile,
    i: usize,
    current_item: Option<&Value>,
    progress: impl Fn(&Profile),
    log_failure: impl Fn(&anyhow::Error),
) -> Result<Option<String>> {
    let (broadcaster, order_id) = {
        let o = p.v["orders"]
            .as_array()
            .and_then(|rows| rows.get(i))
            .context("Order unavailable")?;
        (s(o, "broadcaster").to_owned(), s(o, "id").to_owned())
    };
    if p.order_index(&broadcaster, &order_id)
        .is_some_and(|idx| p.v["orders"][idx]["status"] == "pending")
    {
        let idx = p
            .order_index(&broadcaster, &order_id)
            .context("Order unavailable")?;
        progress(p);
        match prepare(a, p, idx, current_item) {
            Ok(uri) => {
                a.access(p, true)?;
                if let Some(o) = p.order_mut(&broadcaster, &order_id) {
                    o["status"] = json!("sending");
                }
                p.save()?;
                progress(p);
                let response = a.call_void(
                    p,
                    true,
                    "POST",
                    &format!("me/player/queue?uri={}", enc(&uri)),
                );
                let queued = if let Some(o) = p.order_mut(&broadcaster, &order_id) {
                    o["spotifyRetryAt"] = json!(0);
                    match response {
                        Ok(_) => {
                            o["status"] = json!("queued");
                            o["queuedAt"] = json!(chrono::Utc::now().timestamp_millis());
                            true
                        }
                        Err(e) => {
                            log_failure(&e);
                            let st = status(&e);
                            o["note"] = json!(describe(&e));
                            o["status"] = json!(match st {
                                429 => {
                                    o["spotifyRetryAt"] = json!(now() + retry(&e).max(1));
                                    "pending"
                                }
                                0 | 500..=599 => "uncertain",
                                _ => "reject",
                            });
                            false
                        }
                    }
                } else {
                    false
                };
                p.save()?;
                progress(p);
                if queued && b(&p.v, "requestSoundEnabled") {
                    let _ = crate::sound::play(p);
                }
            }
            Err(e) if status(&e) == 429 => {
                log_failure(&e);
                if let Some(o) = p.order_mut(&broadcaster, &order_id) {
                    o["spotifyRetryAt"] = json!(now() + retry(&e).max(1));
                }
                p.save()?;
            }
            Err(e) if e.is::<NeedsTrack>() => {
                let candidates = e
                    .downcast_ref::<NeedsTrack>()
                    .map(|n| n.0.clone())
                    .unwrap_or_default();
                if let Some(o) = p.order_mut(&broadcaster, &order_id) {
                    o["status"] = json!("needs_track");
                    o["choiceSince"] = json!(now());
                    o["note"] = json!(e.to_string());
                    if !candidates.is_empty() {
                        o["candidates"] = json!(candidates);
                    }
                }
                p.save()?
            }
            Err(e) if e.is::<Reject>() => {
                if let Some(o) = p.order_mut(&broadcaster, &order_id) {
                    o["status"] = json!("reject");
                    o["notify"] = json!(true);
                    o["note"] = json!(e.to_string());
                }
                p.save()?
            }
            Err(e) => return Err(e),
        }
    }
    let Some(idx) = p.order_index(&broadcaster, &order_id) else {
        return Ok(None);
    };
    let o = p.v["orders"][idx].clone();
    if matches!(s(&o, "status"), "queued" | "reject") {
        let added = o["status"] == "queued";
        if let Some(order) = p.order_mut(&broadcaster, &order_id) {
            order["refundPending"] = json!(!added);
        }
        match a.mark(p, &o, added) {
            Ok(()) => {
                if let Some(order) = p.order_mut(&broadcaster, &order_id) {
                    order["status"] = json!(if added { "done" } else { "canceled" });
                }
            }
            Err(e) if matches!(status(&e), 400 | 404) => {
                if let Some(order) = p.order_mut(&broadcaster, &order_id) {
                    order["status"] = json!("manual");
                }
            }
            Err(e) => return Err(e),
        }
        let notify = p.order_index(&broadcaster, &order_id).is_some_and(|idx| {
            let order = &p.v["orders"][idx];
            order["status"] == "canceled"
                && b(order, "notify")
                && !b(order, "notificationAttempted")
        });
        p.save()?;
        if added && b(&p.v, "notifyQueued") && b(&p.v, "chatAllowed") {
            let user: String = s(&o, "user")
                .chars()
                .filter(|x| x.is_alphanumeric() || *x == '_')
                .collect();
            let title = s(&o, "trackTitle");
            let artist = s(&o, "trackArtist");
            let label = match (artist.is_empty(), title.is_empty()) {
                (false, false) => format!("{artist} — {title}"),
                (true, false) => title.to_owned(),
                _ => s(&o, "uri").to_owned(),
            };
            let prefix = if s(&p.v, "language") == "en" {
                "Added to queue:"
            } else {
                "Добавлено в очередь:"
            };
            if let Err(error) = a.chat(
                p,
                &format!("@{user} {prefix} {label}")
                    .chars()
                    .take(450)
                    .collect::<String>(),
            ) {
                if error.is::<SaveError>() {
                    return Err(error);
                }
                return Ok(Some(format!(
                    "Уведомление о добавлении / Queue notification: {}",
                    describe_for_log(&error)
                )));
            }
        }
        // Completed orders may shift when saving trims the history.
        if !notify {
            return Ok(None);
        }
    }
    let Some(idx) = p.order_index(&broadcaster, &order_id) else {
        return Ok(None);
    };
    let o = p.v["orders"][idx].clone();
    if o["status"] == "canceled" && b(&o, "notify") && !b(&o, "notificationAttempted") {
        if let Some(order) = p.order_mut(&broadcaster, &order_id) {
            order["notificationAttempted"] = json!(true);
        }
        p.save()?;
        if b(&p.v, "chatAllowed") {
            let user: String = s(&o, "user")
                .chars()
                .filter(|x| x.is_alphanumeric() || *x == '_')
                .collect();
            let lang = s(&p.v, "language");
            let reason = p.refund_reason(&o, now())?;
            let refund = if lang == "en" {
                "Points refunded."
            } else {
                "Баллы возвращены."
            };
            if let Err(error) = a.chat(
                p,
                &format!("@{user} {refund} {reason}")
                    .chars()
                    .take(450)
                    .collect::<String>(),
            ) {
                if error.is::<SaveError>() {
                    return Err(error);
                }
                return Ok(Some(format!(
                    "Уведомление о возврате / Refund notification: {}",
                    describe_for_log(&error)
                )));
            }
        }
    }
    Ok(None)
}
pub fn defer(p: &mut Profile, i: usize, e: &anyhow::Error) -> Result<()> {
    if status(e) == 429 {
        p.v["orders"][i]["nextAttempt"] = json!(now().saturating_add(retry(e).max(1)));
        return p.save();
    }
    let o = &mut p.v["orders"][i];
    let attempts = n(o, "attempts") + 1;
    o["attempts"] = json!(attempts);
    o["nextAttempt"] = json!(now() + (15 * attempts).min(120));
    if o["status"] != "reject" {
        o["note"] = json!(describe(e));
    }
    if o["status"] == "sending" {
        o["status"] = json!("uncertain")
    } else if attempts >= 3 {
        if o["status"] == "pending" {
            o["status"] = json!("reject");
            o["notify"] = json!(true);
            o["attempts"] = json!(0)
        } else if matches!(s(o, "status"), "queued" | "reject") {
            o["status"] = json!("manual")
        }
    }
    p.save()
}
pub fn recover(a: &Api, p: &mut Profile) -> Result<()> {
    let mut cursor = String::new();
    let mut seen = std::collections::HashSet::new();
    loop {
        let path = format!(
            "channel_points/custom_rewards/redemptions?broadcaster_id={}&reward_id={}&status=UNFULFILLED&sort=OLDEST&first=50{}",
            enc(s(&p.v, "broadcaster")),
            enc(s(&p.v, "reward")),
            cursor
        );
        let v = a.call(p, false, "GET", &path, None)?;
        for e in rows(&v)? {
            p.accept(e)?;
        }
        let next = s(&v["pagination"], "cursor");
        if next.is_empty() || p.orders().iter().filter(|o| !finished(o)).count() >= 100 {
            break;
        }
        if !seen.insert(next.to_string()) {
            bail!("Repeated Twitch cursor")
        }
        cursor = format!("&after={}", enc(next));
    }
    Ok(())
}

pub(crate) fn check_matches() -> Result<usize> {
    let uri = "spotify:track:3qWjq3rURGmsWEfIpAo6IP";
    let row = |name: &str, artist: &str| json!({"uri":uri,"name":name,"artists":[{"name":artist}]});
    let title = clean("Lord Verity - Master of Humanity (song)");
    let official = row("Master of Humanity (Lord Verity)", "Horror Skunx");
    ensure!(
        match_results(&title, "Horror Skunx", std::slice::from_ref(&official))?.as_deref()
            == Some(uri)
    );
    ensure!(match_results(&title, "Other uploader", std::slice::from_ref(&official))?.is_none());
    ensure!(match_results(&clean("Song (Live)"), "Artist", &[row("Song", "Artist")])?.is_none());
    ensure!(
        match_results(
            &clean("Song [Official Video]"),
            "ArtistVEVO",
            &[row("Song", "Artist")]
        )?
        .is_some()
    );
    ensure!(match_results("Song", "Artist", &[row("Song (Remix)", "Artist")])?.is_none());
    ensure!(match_results(&title, "Horror Skunx", &[official.clone(), official])?.is_some());
    Ok(6)
}

#[cfg(test)]
mod history_audit {
    use super::*;
    fn candidate(title: &str, artist: &str) -> Value {
        json!({"name":title,"artists":[{"name":artist}],"uri":"spotify:track:6nxwpI2PRJSgDwSxOl0n8e"})
    }

    #[test]
    fn public_metadata_matches_and_review() -> Result<()> {
        // Exercise the release rules with individual candidates, independent of API ranking.
        for (video, uploader, song, artist, automatic, plausible) in [
            (
                "WINTER (Vivaldi) - The Four Seasons - Luca Stricagnoli - Fingerstyle Guitar",
                "Luca Stricagnoli",
                "Winter - The Four Seasons",
                "Luca Stricagnoli",
                false,
                true,
            ),
            (
                "LITTLE BIG - LollyBomb [Official Music Video]",
                "Little Big",
                "LollyBomb",
                "Little Big",
                true,
                true,
            ),
            (
                "Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)",
                "Rick Astley",
                "Never Gonna Give You Up",
                "Rick Astley",
                false,
                true,
            ),
            (
                "ЧИКИБАМБОНИ ПЕСНЯ | Все виды",
                "Amy Leeman",
                "Чикибамбони на гитаре",
                "Amy Leeman",
                false,
                true,
            ),
            (
                "Lord Verity - Master of Humanity (song)",
                "Horror Skunx",
                "Master of Humanity (Lord Verity)",
                "Horror Skunx",
                true,
                true,
            ),
        ] {
            let title = clean(video);
            let row = candidate(song, artist);
            assert_eq!(
                match_results(&title, uploader, std::slice::from_ref(&row))?.is_some(),
                automatic,
                "{video}"
            );
            assert_eq!(
                plausible_candidate(&norm(&title), &norm(&channel(uploader)), &row),
                plausible,
                "{video}"
            );
        }
        Ok(())
    }

    #[test]
    fn moderation_for_original_and_relinked_recordings() {
        let uri = "spotify:track:6nxwpI2PRJSgDwSxOl0n8e";
        let alternate = "spotify:track:4uLU6hMCjMI75M1A2tKUQC";
        let track = json!({"name":"Song","uri":alternate,"linked_from":{"uri":uri},"artists":[{"name":"Artist"}],"explicit":true,"duration_ms":120001});
        let mut prefs = json!({"maxTrackMinutes":2});
        assert!(policy(&prefs, &track, uri).unwrap_err().is::<Reject>());
        prefs = json!({"blockExplicit":true});
        assert!(policy(&prefs, &track, uri).unwrap_err().is::<Reject>());
        for entry in [uri, alternate, "sOnG"] {
            assert!(
                policy(&json!({"blockedTracks":entry}), &track, uri)
                    .unwrap_err()
                    .is::<Reject>()
            );
        }
        assert!(
            policy(&json!({"blockedArtists":"aRTist"}), &track, uri)
                .unwrap_err()
                .is::<Reject>()
        );
        assert!(policy(&json!({"maxTrackMinutes":3}), &track, uri).is_ok());
    }

    #[test]
    fn duplicate_track_detection_respects_playing_and_active_queue() {
        let uri = "spotify:track:6nxwpI2PRJSgDwSxOl0n8e";
        let other = "spotify:track:4uLU6hMCjMI75M1A2tKUQC";
        let alt_uri = "spotify:track:3qWjq3rURGmsWEfIpAo6IP";
        let prefs = json!({
            "orders": [
                {"id": "1", "broadcaster": "chan", "status": "done", "played": true, "uri": uri},
                {"id": "2", "broadcaster": "chan", "status": "done", "played": false, "uri": other, "trackTitle": "Сладко", "trackArtist": "SEREBRO"},
                {"id": "3", "broadcaster": "chan", "status": "canceled", "uri": uri},
                {"id": "4", "broadcaster": "other-chan", "status": "queued", "uri": uri}
            ]
        });
        let playing = json!({"uri": uri, "name": "СЛАДКО", "artists": [{"name": "SEREBRO"}]});
        let identity = track_identity("Сладко", "Serebro");
        assert!(!is_duplicate_track(
            &prefs,
            None,
            "chan",
            "new",
            &[uri],
            None
        ));
        assert!(is_duplicate_track(
            &prefs,
            Some(&playing),
            "chan",
            "new",
            &[uri],
            None
        ));
        assert!(is_duplicate_track(
            &prefs,
            Some(&playing),
            "chan",
            "new",
            &[alt_uri],
            identity.as_ref()
        ));
        assert!(is_duplicate_track(
            &prefs,
            None,
            "chan",
            "new",
            &[alt_uri],
            identity.as_ref()
        ));
        assert!(is_duplicate_track(
            &prefs,
            None,
            "chan",
            "new",
            &[other],
            None
        ));
        assert!(!is_duplicate_track(
            &prefs,
            None,
            "chan",
            "2",
            &[other],
            None
        ));
    }

    #[test]
    fn parses_extended_spotify_locales_and_youtube_live_links() {
        let id = "4uLU6hMCjMI75M1A2tKUQC";
        assert_eq!(
            spotify(&format!("https://open.spotify.com/intl-pt-BR/track/{id}")).as_deref(),
            Some("spotify:track:4uLU6hMCjMI75M1A2tKUQC")
        );
        assert_eq!(
            spotify(&format!(
                "https://open.spotify.com/intl-es-419/track/{id}?si=abc"
            ))
            .as_deref(),
            Some("spotify:track:4uLU6hMCjMI75M1A2tKUQC")
        );
        assert_eq!(
            youtube("https://www.youtube.com/live/dQw4w9WgXcQ?feature=share").as_deref(),
            Some("dQw4w9WgXcQ")
        );
    }
}
