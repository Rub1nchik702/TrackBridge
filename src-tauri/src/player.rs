use crate::{api::*, orders, profile::*};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::collections::{HashSet, VecDeque};
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        time::Duration,
    };

    #[test]
    fn duplicate_vote_and_skip_retries() -> Result<()> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let api = Api::loopback_fixture(listener.local_addr()?.port());
        let track = r#"{"is_playing":true,"item":{"uri":"spotify:track:one","type":"track"}}"#;
        let server = std::thread::spawn(move || -> Result<()> {
            for (path, code, body) in [
                ("GET /spotify/me/player ", 200, track),
                ("POST /spotify/me/player/next ", 429, ""),
                ("GET /spotify/me/player ", 200, track),
                ("POST /spotify/me/player/next ", 204, ""),
                (
                    "POST /twitch/chat/messages ",
                    200,
                    r#"{"data":[{"is_sent":true}]}"#,
                ),
                ("GET /spotify/me/player ", 200, track),
                ("POST /spotify/me/player/next ", 503, ""),
            ] {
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
                    if let Some((key, value)) = header.split_once(':')
                        && key.eq_ignore_ascii_case("content-length")
                    {
                        length = value.trim().parse()?
                    }
                }
                reader.read_exact(&mut vec![0; length])?;
                write!(
                    stream,
                    "HTTP/1.1 {code} Response\r\nContent-Length: {}\r\nRetry-After: 60\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )?;
            }
            Ok(())
        });
        let mut p = Profile {
            dir: Default::default(),
            v: defaults(),
        };
        p.v["broadcaster"] = json!("owner");
        for provider in ["twitch", "spotify"] {
            p.v[provider] = json!({"access_token":"test","expires":now()+3600});
        }
        let mut player = Player {
            data: serde_json::from_str(track)?,
            threshold: 2,
            last_player_read: now(),
            ..Player::default()
        };
        player.voters.insert("a".into());
        let vote = |id, user| json!({"message_id":id,"chatter_user_id":user,"broadcaster_user_id":"owner","message":{"text":"!skip"}});
        player.command(&api, &mut p, &vote("1", "a"))?;
        assert_eq!(player.voters.len(), 1);
        assert!(player.command(&api, &mut p, &vote("2", "b")).is_err());
        assert!(!player.latched && player.skip_retry_at > now());
        assert!(player.skip(&api, &mut p).is_err());
        player.skip_retry_at = 0;
        player.command(&api, &mut p, &vote("3", "b"))?;
        assert!(player.latched);
        player.latched = false;
        player.skip_retry_at = 0;
        assert!(player.skip(&api, &mut p).is_err());
        assert!(player.latched);
        server.join().unwrap()
    }

    #[test]
    fn seeking_back_within_a_track_keeps_the_request_and_votes() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("tb-seek-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["spotify"] = json!({"access_token":"test","expires":now()+3600});
        p.v["orders"] = json!([{
            "id":"current", "broadcaster":"owner", "status":"done", "uri":"spotify:track:one"
        }]);
        let (api, server) = serve_fixture(vec![
            (
                "GET /spotify/me/player ",
                200,
                r#"{"is_playing":true,"progress_ms":92000,"item":{"uri":"spotify:track:one","type":"track"}}"#,
            ),
            (
                "GET /spotify/me/player ",
                200,
                r#"{"is_playing":true,"progress_ms":45000,"item":{"uri":"spotify:track:one","type":"track"}}"#,
            ),
            (
                "GET /spotify/me/player ",
                200,
                r#"{"is_playing":false,"progress_ms":null,"item":{"uri":"spotify:track:one","type":"track"}}"#,
            ),
        ])?;
        let mut player = Player::default();
        player.refresh(&api, &mut p)?;
        player.voters.insert("viewer".into());
        for _ in 0..2 {
            player.refresh(&api, &mut p)?;
            assert_eq!(player.observed, "current");
            assert!(!b(&p.orders()[0], "played"));
            assert!(player.voters.contains("viewer"));
        }
        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn playback_completion_requires_confirmed_playback_and_allows_manual_mark_played() -> Result<()>
    {
        let dir = std::env::temp_dir().join(format!("tb-player-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["spotify"] = json!({"access_token":"test","expires":now()+3600});
        let old_ts = chrono::Utc::now().timestamp_millis() - 60_000;
        let fresh_ts = chrono::Utc::now().timestamp_millis();
        p.v["orders"] = json!([
            {
                "id": "removed",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:2222222222222222222222",
                "trackTitle": "Gone Song",
                "trackArtist": "Some Artist",
                "queuedAt": old_ts
            },
            {
                "id": "confirmed",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:1111111111111111111111",
                "trackTitle": "Played Track",
                "trackArtist": "Confirmed Artist",
                "queuedAt": old_ts + 1000
            },
            {
                "id": "restarted",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:3333333333333333333333",
                "trackTitle": "Restarted Track",
                "trackArtist": "Later Artist",
                "queuedAt": fresh_ts
            }
        ]);
        p.save()?;

        let unrelated_a = r#"{"is_playing":true,"progress_ms":10000,"item":{"uri":"spotify:track:8888888888888888888888","type":"track","name":"Unrelated A","artists":[{"name":"Other"}]}}"#;
        let unrelated_b = r#"{"is_playing":true,"progress_ms":20000,"item":{"uri":"spotify:track:9999999999999999999999","type":"track","name":"Unrelated B","artists":[{"name":"Other"}]}}"#;
        let confirmed_playing = r#"{"is_playing":true,"progress_ms":15000,"item":{"uri":"spotify:track:1111111111111111111111","type":"track","name":"Played Track","artists":[{"name":"Confirmed Artist"}]}}"#;
        let restarted_playing = r#"{"is_playing":true,"progress_ms":10000,"item":{"uri":"spotify:track:3333333333333333333333","type":"track","name":"Restarted Track","artists":[{"name":"Later Artist"}]}}"#;
        let restarted_again = r#"{"is_playing":true,"progress_ms":1000,"item":{"uri":"spotify:track:3333333333333333333333","type":"track","name":"Restarted Track","artists":[{"name":"Later Artist"}]}}"#;
        let (api, server) = serve_fixture(vec![
            ("GET /spotify/me/player ", 200, unrelated_a),
            ("GET /spotify/me/player ", 200, unrelated_b),
            ("GET /spotify/me/player ", 200, confirmed_playing),
            ("GET /spotify/me/player ", 200, restarted_playing),
            ("GET /spotify/me/player ", 200, restarted_again),
            ("GET /spotify/me/player ", 204, ""),
        ])?;

        let mut player = Player::default();
        // Absence from Spotify's queue / playing unrelated tracks never auto-marks orders played.
        player.refresh(&api, &mut p)?;
        player.refresh(&api, &mut p)?;
        assert!(player.observed.is_empty());
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][1], "played"));
        assert!(!b(&p.v["orders"][2], "played"));

        // Orders that disappear from Spotify remain available for manual mark_played.
        player.mark_played(&mut p, "removed")?;
        assert!(b(&p.v["orders"][0], "played"));

        // Confirmed playback binds the order, and switching tracks marks it played.
        player.refresh(&api, &mut p)?;
        assert_eq!(player.observed, "confirmed");
        assert!(!b(&p.v["orders"][1], "played"));

        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][1], "played"));
        assert_eq!(player.observed, "restarted");
        assert!(!b(&p.v["orders"][2], "played"));

        // Restarting the observed track marks it played, while clean() keeps it visible until stopped.
        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][2], "played"));
        assert!(player.observed.is_empty());
        player.clean(&mut p)?;
        assert!(b(&p.v["orders"][0], "historyHidden"));
        assert!(b(&p.v["orders"][1], "historyHidden"));
        assert!(!b(&p.v["orders"][2], "historyHidden"));

        // Once playback stops, clean() hides the finished order too.
        player.refresh(&api, &mut p)?;
        player.clean(&mut p)?;
        assert!(b(&p.v["orders"][2], "historyHidden"));

        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn exact_uri_and_linked_from_beat_older_title_artist_match() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("tb-player-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["autoHidePlayed"] = json!(true);
        p.v["spotify"] = json!({"access_token":"test","expires":now()+3600});
        p.v["orders"] = json!([
            {
                "id": "older_same_title",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:1111111111111111111111",
                "trackTitle": "Same Song",
                "trackArtist": "Same Artist",
                "queuedAt": 1000
            },
            {
                "id": "newer_exact_uri_second",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:2222222222222222222222",
                "trackTitle": "Same Song",
                "trackArtist": "Same Artist",
                "queuedAt": 2500
            },
            {
                "id": "newer_exact_uri_first",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:2222222222222222222222",
                "trackTitle": "Same Song",
                "trackArtist": "Same Artist",
                "queuedAt": 2000
            },
            {
                "id": "newer_linked_from",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:3333333333333333333333",
                "trackTitle": "Same Song",
                "trackArtist": "Same Artist",
                "queuedAt": 3000
            }
        ]);
        p.save()?;

        let exact_playing = r#"{"is_playing":true,"progress_ms":5000,"item":{"uri":"spotify:track:2222222222222222222222","type":"track","name":"Same Song","artists":[{"name":"Same Artist"}]}}"#;
        let linked_playing = r#"{"is_playing":true,"progress_ms":5000,"item":{"uri":"spotify:track:9999999999999999999999","linked_from":{"uri":"spotify:track:3333333333333333333333"},"type":"track","name":"Same Song","artists":[{"name":"Same Artist"}]}}"#;
        let (api, server) = serve_fixture(vec![
            ("GET /spotify/me/player ", 200, exact_playing),
            ("GET /spotify/me/player ", 200, linked_playing),
            ("GET /spotify/me/player ", 204, ""),
        ])?;

        let mut player = Player::default();
        // Exact URI beats older title+artist match, picking earliest queuedAt among exact matches.
        player.refresh(&api, &mut p)?;
        assert_eq!(player.observed, "newer_exact_uri_first");
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][2], "played"));

        // linked_from.uri also beats the older title+artist match; the finished order is hidden
        // while the currently playing order stays visible.
        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][2], "played"));
        assert!(b(&p.v["orders"][2], "historyHidden"));
        assert_eq!(player.observed, "newer_linked_from");
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][1], "played"));
        assert!(!b(&p.v["orders"][3], "played"));
        assert!(!b(&p.v["orders"][3], "historyHidden"));

        // Stopping playback marks the linked_from order played and leaves unplayed orders intact.
        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][3], "played"));
        assert!(b(&p.v["orders"][3], "historyHidden"));
        assert!(player.observed.is_empty());
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][1], "played"));

        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn identity_fallback_skips_ambiguous_matches_and_binds_unambiguous_relinked_track() -> Result<()>
    {
        let dir = std::env::temp_dir().join(format!("tb-player-{:x}", rand::random::<u128>()));
        let mut p = Profile::open(dir.clone())?;
        p.v["broadcaster"] = json!("owner");
        p.v["spotify"] = json!({"access_token":"test","expires":now()+3600});
        p.v["orders"] = json!([
            {
                "id": "dup_a",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:1111111111111111111111",
                "trackTitle": "Ахегао",
                "trackArtist": "Мэйби Бэйби",
                "queuedAt": 1000
            },
            {
                "id": "dup_b",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:2222222222222222222222",
                "trackTitle": "Ахегао",
                "trackArtist": "Мэйби Бэйби",
                "queuedAt": 2000
            },
            {
                "id": "unique_relinked",
                "broadcaster": "owner",
                "status": "done",
                "uri": "spotify:track:3333333333333333333333",
                "trackTitle": "Unique Song",
                "trackArtist": "Unique Artist",
                "queuedAt": 3000
            }
        ]);
        p.save()?;

        let ambiguous_playing = r#"{"is_playing":true,"progress_ms":10000,"item":{"uri":"spotify:track:9999999999999999999999","type":"track","name":"Ахегао","artists":[{"name":"Мэйби Бэйби"}]}}"#;
        let unique_playing = r#"{"is_playing":true,"progress_ms":10000,"item":{"uri":"spotify:track:8888888888888888888888","type":"track","name":"Unique Song","artists":[{"name":"Unique Artist"}]}}"#;
        let (api, server) = serve_fixture(vec![
            ("GET /spotify/me/player ", 200, ambiguous_playing),
            ("GET /spotify/me/player ", 200, unique_playing),
            ("GET /spotify/me/player ", 204, ""),
            ("GET /spotify/me/player ", 200, ambiguous_playing),
            ("GET /spotify/me/player ", 204, ""),
        ])?;

        let mut player = Player::default();
        // Two waiting orders share title+artist with non-matching URIs -> do not guess.
        player.refresh(&api, &mut p)?;
        assert!(player.observed.is_empty());

        // Switching away must not mark either ambiguous order played, while a single
        // unambiguous title+artist relinked match binds normally.
        player.refresh(&api, &mut p)?;
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][1], "played"));
        assert_eq!(player.observed, "unique_relinked");
        assert!(!b(&p.v["orders"][2], "played"));

        // Finishing confirmed playback marks the unambiguous relinked order played.
        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][2], "played"));
        assert!(player.observed.is_empty());
        assert!(!b(&p.v["orders"][0], "played"));
        assert!(!b(&p.v["orders"][1], "played"));

        // Once one duplicate is manually marked played, the remaining single candidate becomes
        // unambiguous and binds + completes normally.
        player.mark_played(&mut p, "dup_a")?;
        player.refresh(&api, &mut p)?;
        assert_eq!(player.observed, "dup_b");
        player.refresh(&api, &mut p)?;
        assert!(b(&p.v["orders"][1], "played"));
        assert!(player.observed.is_empty());

        server.join().unwrap()?;
        std::fs::remove_file(dir.join("settings.bin"))?;
        std::fs::remove_dir(dir)?;
        Ok(())
    }
}
fn find_waiting_order<'a>(
    orders: &'a [Value],
    broadcaster: &str,
    item: &Value,
) -> Option<&'a Value> {
    if broadcaster.is_empty() || !item.is_object() {
        return None;
    }
    let waiting = orders.iter().filter(|o| {
        s(o, "broadcaster") == broadcaster
            && !b(o, "played")
            && !b(o, "historyHidden")
            && matches!(s(o, "status"), "done" | "queued")
    });
    if let Some(exact) = waiting
        .clone()
        .filter(|o| orders::matches_spotify_uri(o, item))
        .min_by_key(|o| n(o, "queuedAt"))
    {
        return Some(exact);
    }
    let mut identity_matches = waiting.filter(|o| orders::matches_spotify_identity(o, item));
    let first = identity_matches.next()?;
    identity_matches.next().is_none().then_some(first)
}

#[derive(Default)]
pub struct Player {
    pub data: Value,
    pub viewers: Option<i64>,
    pub threshold: i64,
    pub voters: HashSet<String>,
    latched: bool,
    skip_retry_at: i64,
    last_player_read: i64,
    last_viewer_read: i64,
    pub(crate) observed: String,
    observed_uri: String,
    last_song: i64,
    last_unavailable: i64,
    seen: VecDeque<String>,
}
impl Player {
    pub fn uri(&self) -> &str {
        s(&self.data["item"], "uri")
    }
    fn playing(&self) -> bool {
        b(&self.data, "is_playing") && self.data["item"]["type"] == "track"
    }
    pub fn refresh(&mut self, a: &Api, p: &mut Profile) -> Result<()> {
        self.last_player_read = now();
        let data = a.call(p, true, "GET", "me/player", None)?;
        let uri = s(&data["item"], "uri");
        // A restart should land near the beginning within one player poll plus jitter.
        let restart = self.uri() == uri
            && b(&data, "is_playing")
            && data["progress_ms"].as_u64().is_some_and(|position| {
                position <= 5_000
                    && position + 3_000 < self.data["progress_ms"].as_u64().unwrap_or(0)
            });
        if self.uri() != uri || restart {
            self.voters.clear();
            self.threshold = 0;
            self.latched = false
        }
        let broadcaster = s(&p.v, "broadcaster").to_owned();
        let mut dirty = false;
        if !self.observed.is_empty() && (uri.is_empty() || uri != self.observed_uri || restart) {
            if let Some(o) = p.order_mut(&broadcaster, &self.observed)
                && !b(o, "played")
            {
                o["played"] = json!(true);
                dirty = true
            }
            self.observed.clear();
            self.observed_uri.clear();
        }
        if !uri.is_empty()
            && data["item"]["type"] == "track"
            && b(&data, "is_playing")
            && self.observed.is_empty()
            && let Some(o) = find_waiting_order(p.orders(), &broadcaster, &data["item"])
        {
            self.observed = s(o, "id").to_owned();
            self.observed_uri = uri.into()
        }
        if dirty {
            p.save()?
        }
        self.data = data;
        if b(&p.v, "autoHidePlayed") {
            self.clean(p)?
        }
        Ok(())
    }
    pub fn mark_played(&mut self, p: &mut Profile, order_id: &str) -> Result<()> {
        let broadcaster = s(&p.v, "broadcaster").to_owned();
        let mut dirty = false;
        if let Some(o) = p.order_mut(&broadcaster, order_id)
            && matches!(s(o, "status"), "done" | "queued")
            && !b(o, "played")
        {
            o["played"] = json!(true);
            dirty = true;
        }
        if self.observed == order_id {
            self.observed.clear();
            self.observed_uri.clear();
        }
        if dirty {
            p.save()?;
            if b(&p.v, "autoHidePlayed") {
                self.clean(p)?;
            }
        }
        Ok(())
    }
    pub fn clean(&self, p: &mut Profile) -> Result<()> {
        let mut dirty = false;
        let item = &self.data["item"];
        let has_current = !self.uri().is_empty() && item.is_object();
        let has_exact_uri_match = has_current
            && self.observed.is_empty()
            && p.orders()
                .iter()
                .any(|o| orders::matches_spotify_uri(o, item));
        for o in p.orders_mut()? {
            if o["status"] != "done" || !b(o, "played") || b(o, "historyHidden") {
                continue;
            }
            let is_current = (!self.observed.is_empty() && s(o, "id") == self.observed)
                || (has_current
                    && (orders::matches_spotify_uri(o, item)
                        || (self.observed.is_empty()
                            && !has_exact_uri_match
                            && orders::matches_spotify_identity(o, item))));
            if !is_current {
                o["historyHidden"] = json!(true);
                dirty = true
            }
        }
        if dirty {
            p.save()?
        }
        Ok(())
    }
    pub fn count(&mut self, a: &Api, p: &mut Profile) -> Result<()> {
        self.last_viewer_read = now();
        self.viewers = None;
        let r = a.call(
            p,
            false,
            "GET",
            &format!("streams?user_id={}", enc(s(&p.v, "broadcaster"))),
            None,
        )?;
        self.viewers = Some(match rows(&r)?.first() {
            None => 0,
            Some(v) => v["viewer_count"]
                .as_i64()
                .filter(|n| *n >= 0)
                .ok_or_else(|| anyhow::anyhow!("Invalid viewer count"))?,
        });
        Ok(())
    }
    fn submit_skip(&mut self, a: &Api, p: &mut Profile) -> Result<()> {
        ensure!(
            self.playing() && !self.latched,
            "Нет доступного трека / No track to skip"
        );
        match a.call_void(p, true, "POST", "me/player/next") {
            Ok(_) => {
                self.latched = true;
                Ok(())
            }
            Err(error) => {
                match status(&error) {
                    429 => {
                        let seconds = retry(&error).max(1);
                        self.skip_retry_at = now().saturating_add(seconds);
                        anyhow::bail!("Повтор через {seconds} с / Retry in {seconds} s")
                    }
                    400..=499 => self.voters.clear(),
                    _ => self.latched = true,
                }
                Err(error)
            }
        }
    }
    pub fn skip(&mut self, a: &Api, p: &mut Profile) -> Result<()> {
        let wait = self.skip_retry_at.saturating_sub(now());
        ensure!(wait <= 0, "Повтор через {wait} с / Retry in {wait} s");
        self.refresh(a, p)?;
        self.submit_skip(a, p)
    }
    pub fn command(&mut self, a: &Api, p: &mut Profile, m: &Value) -> Result<()> {
        let cmd = s(&m["message"], "text").trim().to_lowercase();
        let id = s(m, "message_id");
        let user = s(m, "chatter_user_id");
        if m["broadcaster_user_id"] != p.v["broadcaster"]
            || id.is_empty()
            || user.is_empty()
            || !matches!(&*cmd, "!song" | "!nowplaying" | "!skip" | "!voteskip")
            || self.seen.iter().any(|x| x == id)
        {
            return Ok(());
        }
        self.seen.push_back(id.into());
        if self.seen.len() > 1000 {
            self.seen.pop_front();
        }
        let en = p.v["language"] == "en";
        if matches!(&*cmd, "!song" | "!nowplaying") {
            if now() - self.last_song < 5 {
                return Ok(());
            }
            self.last_song = now();
            self.refresh(a, p)?;
            let item = &self.data["item"];
            let text = if let Some(track) = self.uri().strip_prefix("spotify:track:") {
                let artists = item["artists"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|v| s(v, "name"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let label = format!("{} — {artists}", s(item, "name"))
                    .chars()
                    .map(|c| if c.is_control() { ' ' } else { c })
                    .take(350)
                    .collect::<String>();
                format!(
                    "{} {label} https://open.spotify.com/track/{track}",
                    if en {
                        "Now playing:"
                    } else {
                        "Сейчас играет:"
                    }
                )
            } else {
                if en {
                    "No current Spotify track"
                } else {
                    "Текущий трек недоступен"
                }
                .into()
            };
            return a.chat(p, &text);
        }
        if !b(&p.v, "votingEnabled") || now() < self.skip_retry_at {
            return Ok(());
        }
        if now() - self.last_player_read >= 3 {
            self.refresh(a, p)?;
        }
        if !self.playing() || self.latched {
            return Ok(());
        }
        if self.threshold == 0 {
            if now() - self.last_viewer_read >= 30 {
                self.count(a, p)?;
            }
            let viewers = self.viewers.unwrap_or(0);
            if viewers <= 0 {
                if now() - self.last_unavailable >= 10 {
                    self.last_unavailable = now();
                    a.chat(
                        p,
                        if en {
                            "No live viewer count"
                        } else {
                            "Нет данных о зрителях эфира"
                        },
                    )?
                }
                return Ok(());
            }
            self.threshold = if b(&p.v, "skipAutomatic") || viewers >= 100 {
                (viewers + 1) / 2
            } else {
                n(&p.v, "skipManualVotes").clamp(1, 99)
            }
        }
        if !self.voters.insert(user.into()) && (self.voters.len() as i64) < self.threshold {
            return Ok(());
        }
        if (self.voters.len() as i64) < self.threshold {
            return a.chat(
                p,
                &format!(
                    "{} {}/{}",
                    if en {
                        "Skip votes:"
                    } else {
                        "Голоса за пропуск:"
                    },
                    self.voters.len(),
                    self.threshold
                ),
            );
        }
        self.skip_retry_at = now() + 2;
        let uri = self.uri().to_owned();
        self.refresh(a, p)?;
        if self.uri() == uri && self.playing() && !self.voters.is_empty() {
            self.submit_skip(a, p)?;
            a.chat(
                p,
                if en {
                    "Skipping the track"
                } else {
                    "Пропускаем трек"
                },
            )?
        }
        Ok(())
    }
}
