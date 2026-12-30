use crate::{api::*, profile::*};
use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use serde_json::{Value, json};
use std::sync::LazyLock;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use url::Url;

static SPOTIFY_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/(?:intl-[A-Za-z0-9-]+/)?track/([A-Za-z0-9]{22})/?$").unwrap());
static PRESENTATION_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)^(?:official(?:\s+(?:music|lyric[s]?|hd|4k|animated|performance|studio))?\s+(?:audio|video|visuali[sz]er|mv|soundtrack)|lyrics?(?:\s+video)?|music\s+video|visuali[sz]er|audio(?:\s+only)?|full\s+(?:audio|song)|mv|song|4k(?:\s+upgrade)?|hd(?:\s+upgrade)?|hq|explicit(?:\s+version)?|prod\.?(?:\s+by)?\s+.+|официальн(?:ый|ое)\s+(?:клип|видео|аудио)|премьера(?:\s+(?:клипа|трека|песни|видео))?(?:\s+\d{4})?|клип(?:\s+\d{4})?|аудио|лирик[\s-]?видео|текст(?:\s+песни)?)$",
    )
    .unwrap()
});
static FEAT_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:feat\.?|ft\.?|featuring|with)\s+.+$").unwrap());
static SOURCE_TAG_HINT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)^from\s+(?:the\s+|["'“«]|.*(?::|\b(?:album|soundtrack|ost|edition|deluxe|movie|film|series|game|motion\s+picture|netflix|disney|hbo|amazon|musical|anime)\b))"#,
    )
    .unwrap()
});
static CLEAN_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:\s*(?:\||[-–—])\s*|\s+)(?:official(?:\s+(?:music|lyric[s]?|hd|4k|animated|performance|studio))?\s+(?:video|audio|visuali[sz]er|mv|soundtrack)|lyric[s]?\s+video|music\s+video|official\s+mv|официальн(?:ый|ое)\s+(?:клип|видео|аудио)|премьера\s+(?:клипа|трека|песни))\s*$",
    )
    .unwrap()
});
static TRAILING_SPLIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\s*\|\s*|\s+[-–—]\s+)").unwrap());
static CHANNEL_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:\s*-\s*Topic|\s*VEVO|\s+Official(?:\s+(?:Channel|Music|Artist|TV))?|\s+(?:Music|Channel|TV))$",
    )
    .unwrap()
});
static VEVO_SUFFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\s*VEVO$").unwrap());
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

fn choice_key(order: &Value) -> Option<String> {
    let channel = s(order, "broadcaster");
    let video = youtube(s(order, "input"))?;
    (!channel.is_empty()).then(|| format!("{channel}:{video}"))
}

pub(crate) fn remember_track_choice(p: &mut Profile, index: usize) {
    let order = &p.v["orders"][index];
    // Only the manual picker can resume an order with a choice timestamp.
    if n(order, "choiceSince") > 0
        && matches!(s(order, "status"), "queued" | "done")
        && let Some(key) = choice_key(order)
        && let Some(uri) = spotify(s(order, "uri"))
    {
        p.v["youtubeChoices"][key] = json!(uri);
    }
}

fn track_metadata(a: &Api, p: &mut Profile, uri: &str) -> Result<Value> {
    let track_id = uri.strip_prefix("spotify:track:").context("Invalid URI")?;
    a.call(p, true, "GET", &format!("tracks/{track_id}"), None)
}

fn remembered_track(a: &Api, p: &mut Profile, index: usize) -> Result<Option<(String, Value)>> {
    let Some(key) = choice_key(&p.v["orders"][index]) else {
        return Ok(None);
    };
    let Some(uri) = spotify(s(&p.v["youtubeChoices"], &key)) else {
        return Ok(None);
    };
    // Reuse fresh metadata for moderation. Only definitive unavailability clears a choice.
    match track_metadata(a, p, &uri) {
        Ok(track) => {
            ensure!(
                track["type"] == "track" && track["uri"].is_string(),
                "Invalid metadata"
            );
            if !unavailable(&track) {
                return Ok(Some((uri, track)));
            }
        }
        Err(e) if status(&e) == 404 => {}
        Err(e) => return Err(e),
    }
    if let Some(choices) = p.v["youtubeChoices"].as_object_mut() {
        choices.remove(&key);
    }
    Ok(None)
}

fn collapse_whitespace(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_presentation_tag(inner: &str) -> bool {
    PRESENTATION_TAG_RE.is_match(inner.trim())
}

fn is_source_tag(inner: &str, square_brackets: bool) -> bool {
    let trimmed = inner.trim();
    if square_brackets {
        trimmed
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("from "))
            && trimmed.len() > 5
    } else {
        SOURCE_TAG_HINT_RE.is_match(trimmed)
    }
}

fn strip_brackets_matching(raw: &str, mut predicate: impl FnMut(&str, bool) -> bool) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices();
    while let Some((start, ch)) = chars.next() {
        if let Some((close_ch, is_bracket)) = match ch {
            '(' => Some((')', false)),
            '（' => Some(('）', false)),
            '[' => Some((']', true)),
            '［' => Some(('］', true)),
            '【' => Some(('】', true)),
            _ => None,
        } {
            let mut depth = 1usize;
            let content_start = start + ch.len_utf8();
            let mut scan = chars.clone();
            let mut close_end = None;
            for (idx, c) in scan.by_ref() {
                if c == ch {
                    depth += 1;
                } else if c == close_ch {
                    depth -= 1;
                    if depth == 0 {
                        close_end = Some(idx);
                        break;
                    }
                }
            }
            if let Some(end) = close_end {
                let inner = raw[content_start..end].trim();
                if predicate(inner, is_bracket) {
                    out.push(' ');
                    chars = scan;
                    continue;
                }
            }
        }
        out.push(ch);
    }
    out
}

fn strip_brackets(raw: &str, strip_all: bool) -> String {
    strip_brackets_matching(raw, |inner, is_bracket| {
        strip_all || is_presentation_tag(inner) || is_source_tag(inner, is_bracket)
    })
}

fn strip_feat_brackets(raw: &str) -> String {
    collapse_whitespace(&strip_brackets_matching(raw, |inner, _| {
        FEAT_TAG_RE.is_match(inner)
    }))
}

fn unwrap_brackets(raw: &str) -> String {
    let replaced: String = raw
        .chars()
        .map(|c| {
            if matches!(
                c,
                '(' | ')'
                    | '['
                    | ']'
                    | '（'
                    | '）'
                    | '［'
                    | '］'
                    | '【'
                    | '】'
                    | '「'
                    | '」'
                    | '『'
                    | '』'
            ) {
                ' '
            } else {
                c
            }
        })
        .collect();
    collapse_whitespace(&replaced)
}

fn clean(raw: &str) -> String {
    // Preserve edition names like "(Live)" and "(Acoustic)".
    let stripped = strip_brackets(raw, false);
    let mut cur = collapse_whitespace(&CLEAN_SUFFIX_RE.replace(&stripped, ""));
    while let Some(m) = TRAILING_SPLIT_RE.find_iter(&cur).last() {
        let lhs = cur[..m.start()].trim();
        let rhs = cur[m.end()..].trim();
        if lhs.is_empty() || !is_source_tag(rhs, false) {
            break;
        }
        cur = collapse_whitespace(&CLEAN_SUFFIX_RE.replace(lhs, ""));
    }
    cur
}

fn split_camel_case(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 4);
    let mut prev: Option<char> = None;
    for ch in raw.chars() {
        if prev.is_some_and(|p| p.is_lowercase()) && ch.is_uppercase() {
            out.push(' ');
        }
        out.push(ch);
        prev = Some(ch);
    }
    out
}

fn channel(raw: &str) -> String {
    let trimmed = raw.trim();
    if VEVO_SUFFIX_RE.is_match(trimmed) {
        let base = VEVO_SUFFIX_RE.replace(trimmed, "");
        let base = base.trim();
        return if base.contains(char::is_whitespace) {
            base.to_owned()
        } else {
            split_camel_case(base)
        };
    }
    let stripped = CHANNEL_SUFFIX_RE.replace(trimmed, "").trim().to_owned();
    if stripped.is_empty() {
        trimmed.to_owned()
    } else {
        stripped
    }
}

fn channel_names(raw: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut push = |candidate: &str| {
        let n = norm(&channel(candidate));
        if !n.is_empty() && !names.contains(&n) {
            names.push(n);
        }
    };
    push(raw);
    for part in raw.split('/') {
        push(part);
    }
    names
}

fn compact(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn artist_matches(a: &str, b: &str) -> bool {
    !a.is_empty() && !b.is_empty() && (a == b || compact(a) == compact(b))
}

fn is_connector_word(word: &str) -> bool {
    matches!(
        word,
        "feat" | "ft" | "featuring" | "with" | "x" | "and" | "и"
    )
}

fn is_search_noise(word: &str) -> bool {
    matches!(
        word,
        "official"
            | "video"
            | "audio"
            | "music"
            | "lyrics"
            | "lyric"
            | "visualizer"
            | "visualiser"
            | "mv"
            | "hd"
            | "4k"
            | "hq"
            | "full"
            | "song"
            | "from"
            | "original"
            | "soundtrack"
            | "ost"
            | "album"
            | "deluxe"
            | "edition"
            | "version"
            | "ver"
            | "explicit"
            | "cover"
            | "prod"
            | "feat"
            | "ft"
            | "featuring"
            | "клип"
            | "премьера"
            | "официальныи"
            | "официальное"
            | "аудио"
            | "видео"
            | "песня"
    )
}

fn is_stopword(word: &str) -> bool {
    is_search_noise(word)
        || matches!(
            word,
            "the"
                | "and"
                | "for"
                | "with"
                | "that"
                | "this"
                | "remaster"
                | "remastered"
                | "theme"
                | "score"
                | "game"
                | "movie"
                | "series"
                | "remix"
                | "live"
                | "acoustic"
                | "slowed"
                | "reverb"
                | "instrumental"
                | "karaoke"
                | "nightcore"
                | "radio"
                | "edit"
                | "кавер"
                | "ремикс"
                | "акустика"
                | "лаив"
                | "минус"
                | "караоке"
        )
}

fn edition_tags(raw: &str) -> Vec<&'static str> {
    let normalized = norm(raw);
    let mut tags = Vec::new();
    let mut add = |tag: &'static str| {
        if !tags.contains(&tag) {
            tags.push(tag);
        }
    };
    for word in normalized.split_whitespace() {
        match word {
            "live" | "лаив" | "концерт" => add("live"),
            "acoustic" | "unplugged" | "акустика" => add("acoustic"),
            "remix" | "ремикс" | "bootleg" | "vip" => add("remix"),
            "remaster" | "remastered" | "ремастер" => add("remaster"),
            "slowed" | "reverb" | "sped" | "speedup" | "nightcore" => add("slowed"),
            "instrumental" | "karaoke" | "инструментал" | "караоке" | "минус" => {
                add("instrumental")
            }
            "cover" | "кавер" | "fingerstyle" | "tribute" | "lullaby" | "8bit" => add("cover"),
            "mashup" => add("mashup"),
            _ => {}
        }
    }
    tags.sort_unstable();
    tags
}

fn contains_phrase(haystack: &[&str], needle: &[&str]) -> bool {
    !needle.is_empty() && haystack.windows(needle.len()).any(|w| w == needle)
}

fn strip_phrase_once<'a>(haystack: &[&'a str], needle: &[&str]) -> Option<Vec<&'a str>> {
    if needle.is_empty() {
        return None;
    }
    let pos = haystack.windows(needle.len()).position(|w| w == needle)?;
    let mut rest = Vec::with_capacity(haystack.len() - needle.len());
    rest.extend_from_slice(&haystack[..pos]);
    rest.extend_from_slice(&haystack[pos + needle.len()..]);
    Some(rest)
}

fn distinctive_tokens<'a>(tokens: &[&'a str]) -> Vec<&'a str> {
    let mut set: Vec<&'a str> = tokens
        .iter()
        .copied()
        .filter(|w| w.chars().count() >= 2 && !is_stopword(w))
        .collect();
    set.sort_unstable();
    set.dedup();
    set
}

fn accounted_by_track_and_artists(
    full_tokens: &[&str],
    cand_tokens: &[&str],
    artists: &[String],
) -> bool {
    let Some(mut rest) = strip_phrase_once(full_tokens, cand_tokens) else {
        return false;
    };
    let mut matched_artist = false;
    let mut sorted_artists: Vec<&str> = artists.iter().map(String::as_str).collect();
    sorted_artists.sort_by_key(|a| std::cmp::Reverse(a.len()));
    for artist in sorted_artists {
        let artist_tokens: Vec<&str> = artist.split_whitespace().collect();
        if let Some(next) = strip_phrase_once(&rest, &artist_tokens) {
            rest = next;
            matched_artist = true;
        }
    }
    matched_artist && rest.iter().all(|w| is_connector_word(w))
}

const TITLE_ALIASES: &[(&str, &str)] = &[("愚カシイ機械", "The Wretched Automatons")];

fn replace_alias(raw: &str, from: &str, to: &str) -> Option<String> {
    if from.is_empty() || raw.len() < from.len() {
        return None;
    }
    let mut out = String::with_capacity(raw.len());
    let mut replaced = false;
    let mut cursor = 0usize;
    let ascii_from = from.is_ascii();

    while cursor < raw.len() {
        let matched = if ascii_from {
            raw.get(cursor..cursor + from.len()).is_some_and(|slice| {
                if !slice.eq_ignore_ascii_case(from) {
                    return false;
                }
                let prev_ok = raw[..cursor]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_ascii_alphanumeric());
                let next_ok = raw[cursor + from.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_ascii_alphanumeric());
                prev_ok && next_ok
            })
        } else {
            raw[cursor..].starts_with(from)
        };

        if matched {
            let need_leading_space = raw[..cursor]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric())
                && to.chars().next().is_some_and(|c| c.is_alphanumeric())
                && !out.ends_with(char::is_whitespace);
            if need_leading_space {
                out.push(' ');
            }
            out.push_str(to);
            let after = cursor + from.len();
            let need_trailing_space = raw[after..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric())
                && to.chars().next_back().is_some_and(|c| c.is_alphanumeric());
            if need_trailing_space {
                out.push(' ');
            }
            cursor = after;
            replaced = true;
        } else if let Some(ch) = raw[cursor..].chars().next() {
            out.push(ch);
            cursor += ch.len_utf8();
        } else {
            break;
        }
    }

    replaced.then(|| collapse_whitespace(&out))
}

fn alias_substitutions(raw: &str) -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    seen.insert(norm(raw));
    for &(left, right) in TITLE_ALIASES {
        for (from, to) in [(left, right), (right, left)] {
            if let Some(replaced) = replace_alias(raw, from, to) {
                let key = norm(&replaced);
                if !key.is_empty() && seen.insert(key) {
                    out.push((replaced, to));
                }
            }
        }
    }
    out
}

fn title_with_aliases(raw: &str) -> Vec<String> {
    let mut out = vec![raw.to_owned()];
    for (replaced, _) in alias_substitutions(raw) {
        out.push(replaced);
    }
    out
}

fn expand_name_variants(base_variants: &[String]) -> Vec<String> {
    let mut variants = base_variants.to_vec();
    for base in base_variants {
        for (replaced, _) in alias_substitutions(base) {
            let key = norm(&replaced);
            if !key.is_empty() && !variants.contains(&key) {
                variants.push(key);
            }
        }
    }
    variants
}

fn canonicalize_alias_norm(normalized: &str) -> String {
    let mut current = normalized.to_owned();
    for &(left, right) in TITLE_ALIASES {
        let left_norm = norm(left);
        let right_norm = norm(right);
        if let Some(replaced) = replace_alias(&current, &left_norm, &right_norm) {
            current = norm(&replaced);
        }
    }
    current
}

fn album_edition_key(raw_album: &str) -> String {
    let album_norm = norm(raw_album);
    if album_norm.is_empty() {
        return String::new();
    }
    let tokens: Vec<&str> = album_norm.split_whitespace().collect();
    let is_distinct_edition_album = !edition_tags(raw_album).is_empty()
        || tokens.iter().any(|w| {
            matches!(
                *w,
                "soundtrack"
                    | "ost"
                    | "score"
                    | "ver"
                    | "version"
                    | "remake"
                    | "rebirth"
                    | "arrange"
                    | "arranged"
                    | "arrangement"
                    | "arrangements"
                    | "orchestra"
                    | "orchestral"
                    | "symphonic"
                    | "piano"
                    | "rerecorded"
                    | "reissue"
                    | "anniversary"
            )
        });
    if is_distinct_edition_album {
        album_norm
    } else {
        String::new()
    }
}

#[derive(Clone, Debug)]
struct MatchedCandidate {
    uri: String,
    group_name: String,
    artists: Vec<String>,
    album_edition: String,
    duration_ms: i64,
    item: Value,
}

impl MatchedCandidate {
    fn same_recording(&self, other: &Self) -> bool {
        self.group_name == other.group_name
            && self.artists == other.artists
            && self.album_edition == other.album_edition
            && (self.duration_ms <= 0
                || other.duration_ms <= 0
                || (self.duration_ms - other.duration_ms).abs() <= 10_000)
    }
}

fn has_distinct_recordings(matches: &[MatchedCandidate]) -> bool {
    for (idx, a) in matches.iter().enumerate() {
        if matches[idx + 1..].iter().any(|b| !a.same_recording(b)) {
            return true;
        }
    }
    false
}

fn track_name_variants(raw_name: &str) -> Vec<String> {
    let mut variants = Vec::new();
    for candidate in [
        norm(raw_name),
        norm(&clean(raw_name)),
        norm(&strip_feat_brackets(&clean(raw_name))),
    ] {
        if !candidate.is_empty() && !variants.contains(&candidate) {
            variants.push(candidate);
        }
    }
    variants
}

// A subtitle may appear before a dash on YouTube and in parentheses on Spotify.
fn title_forms(raw: &str) -> Vec<String> {
    let mut forms = vec![norm(raw)];
    if let Some(c) = TITLE_DASH_RE.captures(raw) {
        forms.push(norm(&format!("{} {}", &c[2], &c[1])))
    }
    forms
}

fn unavailable(t: &Value) -> bool {
    t["is_playable"] == false || t["restrictions"].as_object().is_some_and(|v| !v.is_empty())
}

fn collect_matched_candidates(title: &str, author: &str, items: &[Value]) -> Vec<MatchedCandidate> {
    let title_variants: Vec<Vec<String>> = title_with_aliases(title)
        .iter()
        .map(|variant| title_forms(variant))
        .collect();
    let yt_editions = edition_tags(title);
    let channels = channel_names(author);
    let mut matches = Vec::new();
    for t in items {
        if unavailable(t) {
            continue;
        }
        let Some(uri) = spotify(s(t, "uri")) else {
            continue;
        };
        let raw_name = s(t, "name");
        if edition_tags(raw_name) != yt_editions {
            continue;
        }
        let base_name_variants = track_name_variants(raw_name);
        let name_variants = expand_name_variants(&base_name_variants);
        let Some(rows) = t["artists"].as_array() else {
            continue;
        };
        let mut artists: Vec<_> = rows
            .iter()
            .map(|v| norm(s(v, "name")))
            .filter(|v| !v.is_empty())
            .collect();
        if artists.is_empty() || name_variants.is_empty() {
            continue;
        }
        let raw_album = s(&t["album"], "name");
        let album = norm(raw_album);
        let cleaned_album = norm(&clean(raw_album));
        let channel_hit = artists
            .iter()
            .any(|a| channels.iter().any(|ch| artist_matches(a, ch)));
        let matched = title_variants.iter().any(|forms| {
            let full = &forms[0];
            let full_tokens: Vec<&str> = full.split_whitespace().collect();
            let album_matches = |cand: &str, alb: &str| {
                !alb.is_empty()
                    && (*full == format!("{cand} {alb}") || *full == format!("{alb} {cand}"))
            };
            name_variants.iter().any(|cand| {
                let cand_tokens: Vec<&str> = cand.split_whitespace().collect();
                let credited = artists
                    .iter()
                    .any(|a| *full == format!("{a} {cand}") || *full == format!("{cand} {a}"))
                    || *full == format!("{} {cand}", artists.join(" "))
                    || accounted_by_track_and_artists(&full_tokens, &cand_tokens, &artists);
                let from_artist = channel_hit && forms.iter().any(|f| f == cand);
                let from_album = album_matches(cand, &album)
                    || (!cleaned_album.is_empty()
                        && cleaned_album != album
                        && album_matches(cand, &cleaned_album));
                credited || from_artist || from_album
            })
        });
        if !matched {
            continue;
        }
        let base_group = base_name_variants
            .last()
            .cloned()
            .unwrap_or_else(|| norm(raw_name));
        let group_name = canonicalize_alias_norm(&base_group);
        artists.sort();
        matches.push(MatchedCandidate {
            uri,
            group_name,
            artists,
            album_edition: album_edition_key(raw_album),
            duration_ms: n(t, "duration_ms"),
            item: t.clone(),
        });
    }
    matches
}

pub(crate) fn match_results(title: &str, author: &str, items: &[Value]) -> Result<Option<String>> {
    let matches = collect_matched_candidates(title, author, items);
    let Some(first) = matches.first() else {
        return Ok(None);
    };
    if has_distinct_recordings(&matches) {
        return Err(NeedsTrack(Vec::new()).into());
    }
    Ok(Some(first.uri.clone()))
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
fn score_candidate(title: &str, author: &str, t: &Value) -> Option<i32> {
    title_with_aliases(title)
        .iter()
        .filter_map(|variant| score_candidate_single(variant, author, t))
        .max()
}
fn score_candidate_single(title: &str, author: &str, t: &Value) -> Option<i32> {
    if unavailable(t) {
        return None;
    }
    let raw_name = s(t, "name");
    let base_variants = track_name_variants(raw_name);
    let name_variants = expand_name_variants(&base_variants);
    if name_variants.is_empty() {
        return None;
    }
    let rows = t["artists"].as_array()?;
    let artists: Vec<String> = rows
        .iter()
        .map(|artist| norm(s(artist, "name")))
        .filter(|a| !a.is_empty())
        .collect();
    if artists.is_empty() {
        return None;
    }

    let title_norm = norm(title);
    let title_tokens: Vec<&str> = title_norm.split_whitespace().collect();
    if title_tokens.is_empty() {
        return None;
    }
    let title_sig = distinctive_tokens(&title_tokens);
    let variant_tokens: Vec<Vec<&str>> = name_variants
        .iter()
        .map(|v| v.split_whitespace().collect())
        .collect();
    let channels = channel_names(author);
    let channel_artist_hit = artists
        .iter()
        .any(|a| channels.iter().any(|ch| artist_matches(a, ch)));

    let mut title_artist_rest: Option<Vec<&str>> = None;
    for artist in &artists {
        if artist.chars().count() < 2 || is_stopword(artist) {
            continue;
        }
        let artist_tokens: Vec<&str> = artist.split_whitespace().collect();
        if let Some(remaining) = strip_phrase_once(&title_tokens, &artist_tokens)
            && !remaining.is_empty()
        {
            title_artist_rest = Some(remaining);
            break;
        }
    }
    let title_artist_hit = title_artist_rest.is_some();
    let artist_hit = channel_artist_hit || title_artist_hit;
    let track_haystack: &[&str] = title_artist_rest.as_deref().unwrap_or(&title_tokens);

    let name_phrase_hit = variant_tokens
        .iter()
        .any(|cand| contains_phrase(track_haystack, cand));
    let channel_word_overlap = channel_artist_hit
        && title_tokens
            .iter()
            .any(|word| word.len() >= 3 && variant_tokens.iter().any(|cand| cand.contains(word)));
    let track_overlap_count = track_haystack
        .iter()
        .filter(|word| {
            word.chars().count() >= 3
                && !is_stopword(word)
                && variant_tokens.iter().any(|cand| cand.contains(word))
        })
        .count();

    let album = norm(s(&t["album"], "name"));
    let album_tokens: Vec<&str> = album.split_whitespace().collect();
    let mut album_overlap_count = 0usize;
    if !album_tokens.is_empty() {
        for cand_tokens in &variant_tokens {
            if cand_tokens.len() < 2 && cand_tokens.iter().all(|w| w.chars().count() < 3) {
                continue;
            }
            if let Some(remaining) = strip_phrase_once(&title_tokens, cand_tokens) {
                let hits = remaining
                    .iter()
                    .filter(|word| {
                        word.chars().count() >= 3
                            && !is_stopword(word)
                            && album_tokens.contains(word)
                    })
                    .count();
                album_overlap_count = album_overlap_count.max(hits);
            }
        }
    }

    let mut sp_all_tokens: Vec<&str> = Vec::new();
    for cand in &variant_tokens {
        sp_all_tokens.extend(cand.iter().copied());
    }
    for a in &artists {
        sp_all_tokens.extend(a.split_whitespace());
    }
    sp_all_tokens.extend(album_tokens.iter().copied());
    let sp_all_sig = distinctive_tokens(&sp_all_tokens);
    let best_name_sig = variant_tokens
        .iter()
        .map(|cand| distinctive_tokens(cand))
        .max_by_key(|sig| {
            let hits = sig.iter().filter(|w| title_sig.contains(w)).count();
            (hits, sig.len())
        })
        .unwrap_or_default();

    let yt_explained_count = title_sig.iter().filter(|w| sp_all_sig.contains(w)).count();
    let sp_name_explained_count = best_name_sig
        .iter()
        .filter(|w| title_sig.contains(w))
        .count();
    let yt_ratio = if title_sig.is_empty() {
        0.0
    } else {
        yt_explained_count as f32 / title_sig.len() as f32
    };
    let sp_ratio = if best_name_sig.is_empty() {
        0.0
    } else {
        sp_name_explained_count as f32 / best_name_sig.len() as f32
    };

    let exact_word_set = title_sig.len() >= 2
        && variant_tokens
            .iter()
            .any(|cand| distinctive_tokens(cand) == title_sig);
    let mutual_overlap = title_sig.len() >= 2
        && best_name_sig.len() >= 2
        && sp_name_explained_count >= 2
        && sp_ratio >= 0.75
        && yt_ratio >= 0.70;

    let gate_a = channel_artist_hit && (channel_word_overlap || name_phrase_hit);
    let gate_b = title_artist_hit && (name_phrase_hit || track_overlap_count >= 1);
    let gate_c = album_overlap_count >= 1
        && variant_tokens.iter().any(|cand| {
            (cand.len() >= 2 || cand.iter().any(|w| w.chars().count() >= 3))
                && contains_phrase(&title_tokens, cand)
        });
    let gate_d = exact_word_set || mutual_overlap;

    if !(gate_a || gate_b || gate_c || gate_d) {
        return None;
    }

    let yt_editions = edition_tags(title);
    let sp_editions = edition_tags(raw_name);
    let unwanted_alt = sp_editions
        .iter()
        .any(|tag| matches!(*tag, "instrumental" | "cover") && !yt_editions.contains(tag));

    let mut score: i32 = 0;
    if artist_hit {
        score += 300;
    }
    if name_phrase_hit {
        score += 250;
    }
    score += (sp_ratio * 200.0) as i32;
    score += (yt_ratio * 200.0) as i32;
    if album_overlap_count >= 1 {
        score += (150 + (album_overlap_count.saturating_sub(1) as i32) * 50).min(250);
    }
    if sp_editions == yt_editions {
        score += 40;
    }
    if unwanted_alt {
        score -= 120;
    }
    score += (n(t, "popularity").clamp(0, 100) / 2) as i32;
    Some(score)
}
#[cfg(test)]
fn plausible_candidate(title_words: &str, channel_name: &str, t: &Value) -> bool {
    score_candidate(title_words, channel_name, t).is_some()
}
fn distill_keywords(raw: &str) -> String {
    raw.split_whitespace()
        .filter(|word| {
            let n = norm(word);
            !n.is_empty() && !is_search_noise(&n)
        })
        .take(8)
        .collect::<Vec<_>>()
        .join(" ")
}
fn search_queries(title: &str, author: &str) -> Vec<String> {
    let mut queries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |raw: String| {
        let q = collapse_whitespace(&raw);
        let key = norm(&q);
        if !key.is_empty() && seen.insert(key) {
            queries.push(q);
        }
    };

    let unwrapped = unwrap_brackets(title);
    if title.chars().any(|c| {
        matches!(
            c,
            '【' | '】' | '「' | '」' | '『' | '』' | '（' | '）' | '［' | '］'
        )
    }) {
        push(unwrapped.clone());
    } else {
        push(title.to_owned());
    }

    let stripped = collapse_whitespace(
        strip_brackets(title, true)
            .split('|')
            .next()
            .unwrap_or(title),
    );
    if !stripped.is_empty() && stripped != title {
        push(stripped.clone());
    }

    let distilled = distill_keywords(&unwrapped);
    if !distilled.is_empty() {
        push(distilled);
    }

    let core = if stripped.is_empty() {
        title
    } else {
        stripped.as_str()
    };
    let parts: Vec<&str> = SEARCH_DASH_RE.split(core).collect();
    if parts.len() >= 3 {
        push(format!("{} - {}", parts[0], parts[1]));
    }

    let aliases = alias_substitutions(title);
    for (alias_title, alias_target) in &aliases {
        let alias_unwrapped = unwrap_brackets(alias_title);
        let alias_distilled = distill_keywords(&alias_unwrapped);
        if !alias_distilled.is_empty() {
            push(alias_distilled);
        }
        let alias_stripped = collapse_whitespace(
            strip_brackets(alias_title, true)
                .split('|')
                .next()
                .unwrap_or(alias_title),
        );
        if !alias_stripped.is_empty() && alias_stripped != *alias_title {
            push(alias_stripped);
        }
        push((*alias_target).to_owned());
    }

    if !author.is_empty() {
        let author_norm = norm(author);
        let title_norm = norm(title);
        let title_tokens: Vec<&str> = title_norm.split_whitespace().collect();
        let author_tokens: Vec<&str> = author_norm.split_whitespace().collect();
        let author_in_title = !author_tokens.is_empty()
            && (contains_phrase(&title_tokens, &author_tokens)
                || title_tokens
                    .iter()
                    .any(|token| artist_matches(token, &author_norm)));

        if !author_in_title {
            push(format!("{core} {author}"));
            push(format!("{title} {author}"));
        }
        if let Some(m) = SEARCH_DASH_RE.find(title) {
            let right = title[m.end()..].trim();
            if !right.is_empty() {
                let stripped_right = collapse_whitespace(
                    strip_brackets(right, true)
                        .split('|')
                        .next()
                        .unwrap_or(right),
                );
                if !stripped_right.is_empty() {
                    push(format!("{stripped_right} {author}"));
                }
                push(format!("{right} {author}"));
            }
        }
        let first = SEARCH_DASH_RE.split(title).next().unwrap_or(title);
        if first != title {
            let first_head = first.split('(').next().unwrap_or(first).trim();
            if !first_head.is_empty() && !artist_matches(&norm(first_head), &author_norm) {
                push(format!("{first_head} {author}"));
            }
        }
        for (_, alias_target) in &aliases {
            if !author_in_title {
                push(format!("{alias_target} {author}"));
            }
        }
    }

    for (alias_title, _) in &aliases {
        push(alias_title.clone());
    }

    queries.truncate(6);
    queries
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
    if unavailable(t) {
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
fn resolve_youtube_meta(
    a: &Api,
    p: &mut Profile,
    raw_title: &str,
    raw_author: &str,
) -> Result<String> {
    let title = clean(raw_title);
    if title.is_empty() {
        return Err(Reject("Нет названия / Missing title").into());
    }
    let author = channel(raw_author);
    let queries = search_queries(&title, &author);
    let mut scored: std::collections::HashMap<String, (i32, i64, Value)> =
        std::collections::HashMap::new();
    let mut matched: Vec<MatchedCandidate> = Vec::new();
    let upsert_candidate =
        |map: &mut std::collections::HashMap<String, (i32, i64, Value)>, t: &Value, score: i32| {
            if let Some(summary) = candidate_summary(t) {
                let uri = s(&summary, "uri").to_owned();
                let pop = n(t, "popularity");
                map.entry(uri)
                    .and_modify(|existing| {
                        if (score, pop) > (existing.0, existing.1) {
                            *existing = (score, pop, summary.clone());
                        }
                    })
                    .or_insert((score, pop, summary));
            }
        };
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
            if let Some(score) = score_candidate(&title, raw_author, t) {
                upsert_candidate(&mut scored, t, score);
            }
        }
        let query_matches = collect_matched_candidates(&title, raw_author, items);
        for m in &query_matches {
            let score = score_candidate(&title, raw_author, &m.item).unwrap_or(1);
            upsert_candidate(&mut scored, &m.item, score);
        }
        matched.extend(query_matches);
    }
    if let Some(first) = matched.first()
        && !has_distinct_recordings(&matched)
    {
        return Ok(first.uri.clone());
    }
    if !scored.is_empty() {
        let mut rows: Vec<_> = scored.values().collect();
        rows.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.cmp(&a.1))
                .then_with(|| s(&a.2, "uri").cmp(s(&b.2, "uri")))
        });
        let top = rows
            .into_iter()
            .take(5)
            .map(|(_, _, v)| v.clone())
            .collect();
        return Err(NeedsTrack(top).into());
    }
    Err(Reject("Трек не найден / No matching track").into())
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
    resolve_youtube_meta(a, p, s(&meta, "title"), s(&meta, "author_name"))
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

pub(crate) fn matches_spotify_uri(order: &Value, item: &Value) -> bool {
    if !item.is_object() {
        return false;
    }
    let order_uri = s(order, "uri");
    if order_uri.is_empty() {
        return false;
    }
    let item_uri = s(item, "uri");
    let linked_uri = s(&item["linked_from"], "uri");
    order_uri == item_uri || order_uri == linked_uri
}

pub(crate) fn matches_spotify_identity(order: &Value, item: &Value) -> bool {
    if !item.is_object() {
        return false;
    }
    let Some(order_id) = track_identity(s(order, "trackTitle"), s(order, "trackArtist")) else {
        return false;
    };
    track_identity(s(item, "name"), &item_artists(item)).as_ref() == Some(&order_id)
}

#[cfg(test)]
pub(crate) fn matches_spotify_item(order: &Value, item: &Value) -> bool {
    matches_spotify_uri(order, item) || matches_spotify_identity(order, item)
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
    let (uri, metadata) = if !existing_uri.is_empty() {
        (existing_uri, None)
    } else if let Some((uri, track)) = remembered_track(a, p, i)? {
        (uri, Some(track))
    } else {
        (resolve(a, p, &raw_input)?, None)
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
    if moderation_active || needs_metadata || metadata.is_some() {
        match metadata.map_or_else(|| track_metadata(a, p, &uri), Ok) {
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
                if queued && let Some(index) = p.order_index(&broadcaster, &order_id) {
                    remember_track_choice(p, index);
                }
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
            (
                "Travis Scott - Burn This Shit Down [from Grand Theft Auto VI: The Album (Deluxe Edition)]",
                "Atlantic Records",
                "Burn This Shit Down",
                "Travis Scott",
                true,
                true,
            ),
            (
                "Travis Scott - Burn This Shit Down [from Grand Theft Auto VI: The Album (Deluxe Edition)]",
                "Grand Theft Auto VI - Topic",
                "Burn This Shit Down (from GTAVI: The Album)",
                "Travis Scott",
                true,
                true,
            ),
            (
                "Burn This Shit Down [from Grand Theft Auto VI: The Album (Deluxe Edition)]",
                "TravisScottVEVO",
                "Burn This Shit Down",
                "Travis Scott",
                true,
                true,
            ),
            (
                "Travis Scott - Burn This Shit Down (Slowed + Reverb)",
                "SlowedChannel",
                "Burn This Shit Down",
                "Travis Scott",
                false,
                true,
            ),
            (
                "Travis Scott - Unreleased Leak (The Preview)",
                "LeakChannel",
                "HIGHEST IN THE ROOM",
                "Travis Scott",
                false,
                false,
            ),
            (
                "Lord Verity - Master of Humanity (song)",
                "Other uploader",
                "Master of Humanity (Lord Verity)",
                "Horror Skunx",
                false,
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
        assert_eq!(
            clean("The Beatles - From Me to You"),
            "The Beatles - From Me to You"
        );
        assert_eq!(
            clean("Enemy - from the series Arcane League of Legends"),
            "Enemy"
        );
        assert_eq!(channel("TravisScottVEVO"), "Travis Scott");
        let gta_title = clean(
            "Travis Scott - Burn This Shit Down [from Grand Theft Auto VI: The Album (Deluxe Edition)]",
        );
        assert_eq!(gta_title, "Travis Scott - Burn This Shit Down");
        let gta_queries = search_queries(&gta_title, "Travis Scott");
        assert_eq!(gta_queries[0], "Travis Scott - Burn This Shit Down");
        assert!(!gta_queries.iter().any(|q| q == "Travis Scott Travis Scott"));
        let rick_title =
            clean("Rick Astley - Never Gonna Give You Up (Official Video) (4K Remaster)");
        let rick_queries = search_queries(&rick_title, "Rick Astley");
        assert!(
            rick_queries
                .iter()
                .any(|q| q == "Rick Astley - Never Gonna Give You Up")
        );

        let nier_exact = json!({
            "name": "The Wretched Automatons",
            "artists": [{"name": "Keiichi Okabe"}],
            "album": {"name": "NieR Gestalt & Replicant Original Soundtrack"},
            "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e",
        });
        let nier_title = clean(
            "The Wretched Automatons (NieR Gestalt & Replicant Original Soundtrack)【Audio】",
        );
        assert_eq!(
            nier_title,
            "The Wretched Automatons (NieR Gestalt & Replicant Original Soundtrack)"
        );
        assert!(
            match_results(
                &nier_title,
                "Square Enix Music",
                std::slice::from_ref(&nier_exact)
            )?
            .is_some()
        );
        let nier_ost_title =
            clean("The Wretched Automatons (NieR Gestalt & Replicant OST)【Audio】");
        assert!(
            match_results(
                &nier_ost_title,
                "Square Enix Music",
                std::slice::from_ref(&nier_exact)
            )?
            .is_none()
        );
        assert!(plausible_candidate(
            &norm(&nier_ost_title),
            &norm(&channel("Square Enix Music")),
            &nier_exact
        ));
        let nier_queries = search_queries(&nier_ost_title, "Square Enix Music");
        assert!(
            nier_queries
                .iter()
                .any(|q| q == "The Wretched Automatons NieR Gestalt Replicant")
        );
        assert!(nier_queries.iter().any(|q| q == "The Wretched Automatons"));

        let feat_track = json!({
            "name": "Instant Crush (feat. Julian Casablancas)",
            "artists": [{"name": "Daft Punk"}, {"name": "Julian Casablancas"}],
            "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e",
        });
        let feat_title = clean("Daft Punk - Instant Crush (Official Video) ft. Julian Casablancas");
        assert!(
            match_results(
                &feat_title,
                "DaftPunkVEVO",
                std::slice::from_ref(&feat_track)
            )?
            .is_some()
        );

        let ru_title = clean("МЭЙБИ БЭЙБИ — Ахегао (Премьера клипа 2020)");
        assert_eq!(ru_title, "МЭЙБИ БЭЙБИ — Ахегао");
        assert!(
            match_results(
                &ru_title,
                "МЭЙБИ БЭЙБИ Official",
                &[candidate("Ахегао", "Мэйби Бэйби")]
            )?
            .is_some()
        );

        let yoasobi_title = clean("YOASOBI「アイドル」 Official Music Video");
        assert!(
            match_results(
                &yoasobi_title,
                "Ayase / YOASOBI",
                &[candidate("アイドル", "YOASOBI")]
            )?
            .is_some()
        );

        let studio = json!({"name": "Never Gonna Give You Up", "artists": [{"name": "Rick Astley"}], "popularity": 80, "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e"});
        let karaoke = json!({"name": "Never Gonna Give You Up (Karaoke)", "artists": [{"name": "Rick Astley"}], "popularity": 10, "uri": "spotify:track:4uLU6hMCjMI75M1A2tKUQC"});
        assert!(
            score_candidate(&rick_title, "Rick Astley", &studio).unwrap()
                > score_candidate(&rick_title, "Rick Astley", &karaoke).unwrap()
        );

        let ado_show = candidate("Show", "Ado");
        let ado_show_title = clean("【Ado】Show【Official MV】");
        assert_eq!(ado_show_title, "【Ado】Show");
        assert!(match_results(&ado_show_title, "Ado", std::slice::from_ref(&ado_show))?.is_some());
        assert_eq!(search_queries(&ado_show_title, "Ado")[0], "Ado Show");

        let bad_apple_reupload = json!({
            "name": "Bad Apple -Ado - Cover",
            "artists": [{"name": "nqwlh"}],
            "album": {"name": "Bad Apple -Ado (Cover)"},
            "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e",
        });
        let bad_apple_other = json!({
            "name": "Bad Apple!!",
            "artists": [{"name": "Alstroemeria Records"}],
            "album": {"name": "Bad Apple!! (Cover)"},
            "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e",
        });
        let ado_bad_apple = clean("【Ado】Bad Apple!! Cover");
        assert!(
            match_results(
                &ado_bad_apple,
                "Ado",
                std::slice::from_ref(&bad_apple_reupload)
            )?
            .is_none()
        );
        assert!(plausible_candidate(
            &norm(&ado_bad_apple),
            &norm(&channel("Ado")),
            &bad_apple_reupload
        ));
        assert!(
            match_results(
                &ado_bad_apple,
                "Ado",
                std::slice::from_ref(&bad_apple_other)
            )?
            .is_none()
        );
        assert!(!plausible_candidate(
            &norm(&ado_bad_apple),
            &norm(&channel("Ado")),
            &bad_apple_other
        ));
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

    fn fixture_profile() -> Profile {
        let mut p = Profile {
            dir: Default::default(),
            v: defaults(),
        };
        p.v["spotify"] = json!({"access_token": "test", "expires": now() + 3600});
        p
    }

    fn run_spotify_search_fixture<F>(
        expected_queries: usize,
        mut respond: F,
    ) -> Result<(Api, std::thread::JoinHandle<Result<Vec<String>>>)>
    where
        F: FnMut(&str) -> Value + Send + 'static,
    {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
        let api = Api::loopback_fixture(listener.local_addr()?.port());
        let handle = std::thread::spawn(move || -> Result<Vec<String>> {
            use std::io::{BufRead, BufReader, Write};
            let mut seen = Vec::with_capacity(expected_queries);
            for _ in 0..expected_queries {
                let (mut stream, _) = listener.accept()?;
                stream.set_read_timeout(Some(std::time::Duration::from_secs(3)))?;
                let mut reader = BufReader::new(&stream);
                let mut first = String::new();
                reader.read_line(&mut first)?;
                let mut parts = first.split_whitespace();
                let method = parts.next().unwrap_or_default();
                let path = parts.next().unwrap_or_default();
                ensure!(method == "GET", "Expected GET, got {method}");
                let parsed = Url::parse(&format!("http://localhost{path}"))?;
                ensure!(
                    parsed.path() == "/spotify/search",
                    "Unexpected path: {}",
                    parsed.path()
                );
                let query = parsed
                    .query_pairs()
                    .find(|(k, _)| k == "q")
                    .map(|(_, v)| v.into_owned())
                    .context("Missing q parameter")?;
                loop {
                    let mut header = String::new();
                    ensure!(reader.read_line(&mut header)? > 0);
                    if header == "\r\n" {
                        break;
                    }
                }
                let body = json!({ "tracks": { "items": respond(&query) } }).to_string();
                seen.push(query);
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )?;
            }
            Ok(seen)
        });
        Ok((api, handle))
    }

    #[test]
    fn remembered_choices_are_channel_specific_and_recover_from_unavailable_tracks() -> Result<()> {
        let mut p = fixture_profile();
        let mut order = json!({
            "input":"https://youtube.com/shorts/dQw4w9WgXcQ", "broadcaster":"first",
            "uri":"spotify:track:3qWjq3rURGmsWEfIpAo6IP", "status":"done"
        });
        p.v["orders"] = json!([order]);
        remember_track_choice(&mut p, 0);
        assert!(p.v["youtubeChoices"].is_null());
        order["choiceSince"] = json!(now());
        order["status"] = json!("canceled");
        p.v["orders"][0] = order;
        remember_track_choice(&mut p, 0);
        assert!(p.v["youtubeChoices"].is_null());
        p.v["orders"][0]["status"] = json!("queued");
        remember_track_choice(&mut p, 0);
        let path = "GET /spotify/tracks/3qWjq3rURGmsWEfIpAo6IP ";
        let (api, server) = serve_fixture(vec![(path, 429, ""), (path, 404, "")])?;
        p.v["orders"][0]["broadcaster"] = json!("second");
        assert!(remembered_track(&api, &mut p, 0)?.is_none());
        p.v["orders"][0]["broadcaster"] = json!("first");
        let error = remembered_track(&api, &mut p, 0).unwrap_err();
        assert_eq!(status(&error), 429);
        assert!(remembered_track(&api, &mut p, 0)?.is_none());
        assert_eq!(p.v["youtubeChoices"], json!({}));
        server.join().unwrap()?;
        Ok(())
    }

    #[test]
    fn matches_spotify_uri_and_identity_helpers() {
        let uri = "spotify:track:6nxwpI2PRJSgDwSxOl0n8e";
        let relinked = "spotify:track:4uLU6hMCjMI75M1A2tKUQC";
        let order = json!({
            "uri": uri,
            "trackTitle": "Ахегао",
            "trackArtist": "Мэйби Бэйби",
        });
        let direct = json!({
            "uri": uri,
            "name": "Other Title",
            "artists": [{"name": "Other Artist"}],
        });
        let via_linked = json!({
            "uri": relinked,
            "linked_from": {"uri": uri},
            "name": "Other Title",
            "artists": [{"name": "Other Artist"}],
        });
        let by_identity = json!({
            "uri": relinked,
            "name": "АХЕГАО",
            "artists": [{"name": "МЭЙБИ БЭЙБИ"}],
        });
        assert!(matches_spotify_uri(&order, &direct));
        assert!(matches_spotify_uri(&order, &via_linked));
        assert!(!matches_spotify_uri(&order, &by_identity));
        assert!(!matches_spotify_uri(&order, &json!(null)));
        assert!(!matches_spotify_uri(&json!({"uri": ""}), &direct));

        assert!(!matches_spotify_identity(&order, &direct));
        assert!(matches_spotify_identity(&order, &by_identity));
        assert!(!matches_spotify_identity(&order, &json!("not-object")));
        assert!(!matches_spotify_identity(&json!({}), &json!({})));

        assert!(matches_spotify_item(&order, &direct));
        assert!(matches_spotify_item(&order, &via_linked));
        assert!(matches_spotify_item(&order, &by_identity));
    }

    #[test]
    fn multi_query_continues_past_ambiguity_and_ranks_later_match() -> Result<()> {
        let raw_title = "Artist Alpha - Midnight Signal";
        let raw_author = "Uploader";
        let expected_queries = search_queries(&clean(raw_title), &channel(raw_author));
        assert!(expected_queries.len() >= 2);
        let q1 = expected_queries[0].clone();
        let q2 = expected_queries[1].clone();

        let weak_live = json!({
            "uri": "spotify:track:1111111111111111111111",
            "name": "Midnight Signal",
            "artists": [{"name": "Artist Alpha"}],
            "album": {"name": "Midnight Signal (Live)"},
            "popularity": 15,
            "duration_ms": 210_000,
        });
        let weak_acoustic = json!({
            "uri": "spotify:track:2222222222222222222222",
            "name": "Midnight Signal",
            "artists": [{"name": "Artist Alpha"}],
            "album": {"name": "Midnight Signal (Acoustic)"},
            "popularity": 20,
            "duration_ms": 205_000,
        });
        let studio_best = json!({
            "uri": "spotify:track:3333333333333333333333",
            "name": "Midnight Signal",
            "artists": [{"name": "Artist Alpha"}],
            "album": {"name": "Midnight Signal"},
            "popularity": 92,
            "duration_ms": 215_000,
        });

        let (api, server) = run_spotify_search_fixture(expected_queries.len(), move |query| {
            if query == q1 {
                json!([weak_live.clone(), weak_acoustic.clone()])
            } else if query == q2 {
                json!([studio_best.clone()])
            } else {
                json!([])
            }
        })?;
        let mut profile = fixture_profile();
        let err = resolve_youtube_meta(&api, &mut profile, raw_title, raw_author).unwrap_err();
        let seen = server.join().unwrap()?;
        assert_eq!(seen.len(), expected_queries.len());
        let needs = err
            .downcast_ref::<NeedsTrack>()
            .context("Expected NeedsTrack when distinct matching recordings remain")?;
        let uris: Vec<&str> = needs.0.iter().map(|c| s(c, "uri")).collect();
        assert_eq!(uris.len(), 3);
        assert_eq!(uris[0], "spotify:track:3333333333333333333333");
        assert!(uris.contains(&"spotify:track:1111111111111111111111"));
        assert!(uris.contains(&"spotify:track:2222222222222222222222"));
        Ok(())
    }

    #[test]
    fn nier_japanese_alias_and_multi_edition_disambiguation() -> Result<()> {
        let ost_2010 = json!({
            "uri": "spotify:track:1111111111111111111111",
            "name": "The Wretched Automatons",
            "artists": [{"name": "Keiichi Okabe"}],
            "album": {"name": "NieR Gestalt & Replicant Original Soundtrack"},
            "popularity": 50,
            "duration_ms": 277_000,
        });
        let remaster_122 = json!({
            "uri": "spotify:track:2222222222222222222222",
            "name": "The Wretched Automatons",
            "artists": [{"name": "Keiichi Okabe"}],
            "album": {"name": "NieR Replicant ver.1.22474487139... Original Soundtrack"},
            "popularity": 55,
            "duration_ms": 331_000,
        });
        let jp_2010 = json!({
            "uri": "spotify:track:4444444444444444444444",
            "name": "愚カシイ機械",
            "artists": [{"name": "Keiichi Okabe"}],
            "album": {"name": "NieR Gestalt & Replicant Original Soundtrack"},
            "popularity": 45,
            "duration_ms": 277_000,
        });

        // Generic Japanese title: alias query reaches Spotify and both OST editions are offered.
        let generic_title = "愚カシイ機械 (NieR OST)";
        let generic_author = "Square Enix Music";
        let generic_queries = search_queries(&clean(generic_title), &channel(generic_author));
        assert!(
            generic_queries
                .iter()
                .any(|q| q.contains("The Wretched Automatons"))
        );
        let ost_clone = ost_2010.clone();
        let remaster_clone = remaster_122.clone();
        let (api, server) = run_spotify_search_fixture(generic_queries.len(), move |query| {
            if query.contains("The Wretched Automatons") {
                json!([ost_clone.clone(), remaster_clone.clone()])
            } else {
                json!([])
            }
        })?;
        let mut profile = fixture_profile();
        let err =
            resolve_youtube_meta(&api, &mut profile, generic_title, generic_author).unwrap_err();
        let seen = server.join().unwrap()?;
        assert!(seen.iter().any(|q| q.contains("The Wretched Automatons")));
        let needs = err
            .downcast_ref::<NeedsTrack>()
            .context("Expected NeedsTrack for generic NieR OST title with two editions")?;
        let uris: Vec<&str> = needs.0.iter().map(|c| s(c, "uri")).collect();
        assert_eq!(uris.len(), 2);
        assert!(uris.contains(&"spotify:track:1111111111111111111111"));
        assert!(uris.contains(&"spotify:track:2222222222222222222222"));

        // Artist-credited Japanese title across queries (JP query returns 2010 OST, EN alias
        // query returns ver.1.22 remaster): must NOT auto-pick one edition.
        let credited_title = "Keiichi Okabe - 愚カシイ機械";
        let credited_author = "Keiichi Okabe - Topic";
        let credited_queries = search_queries(&clean(credited_title), &channel(credited_author));
        let jp_clone = jp_2010.clone();
        let remaster_clone = remaster_122.clone();
        let (api, server) = run_spotify_search_fixture(credited_queries.len(), move |query| {
            if query.contains("愚カシイ機械") {
                json!([jp_clone.clone()])
            } else if query.contains("The Wretched Automatons") {
                json!([remaster_clone.clone()])
            } else {
                json!([])
            }
        })?;
        let mut profile = fixture_profile();
        let err =
            resolve_youtube_meta(&api, &mut profile, credited_title, credited_author).unwrap_err();
        let _ = server.join().unwrap()?;
        let needs = err.downcast_ref::<NeedsTrack>().context(
            "Expected NeedsTrack when distinct soundtrack editions match across queries",
        )?;
        let uris: Vec<&str> = needs.0.iter().map(|c| s(c, "uri")).collect();
        assert_eq!(uris.len(), 2);
        assert!(uris.contains(&"spotify:track:4444444444444444444444"));
        assert!(uris.contains(&"spotify:track:2222222222222222222222"));

        // Exact-edition Japanese title disambiguates the 2010 OST edition via alias.
        let exact_title = "愚カシイ機械 (NieR Gestalt & Replicant Original Soundtrack)【Audio】";
        let exact_author = "Square Enix Music";
        let exact_queries = search_queries(&clean(exact_title), &channel(exact_author));
        let ost_clone = ost_2010.clone();
        let remaster_clone = remaster_122.clone();
        let (api, server) = run_spotify_search_fixture(exact_queries.len(), move |query| {
            if query.contains("The Wretched Automatons") {
                json!([ost_clone.clone(), remaster_clone.clone()])
            } else {
                json!([])
            }
        })?;
        let mut profile = fixture_profile();
        let matched_uri = resolve_youtube_meta(&api, &mut profile, exact_title, exact_author)?;
        let seen = server.join().unwrap()?;
        assert!(seen.iter().any(|q| q.contains("The Wretched Automatons")));
        assert_eq!(matched_uri, "spotify:track:1111111111111111111111");

        // Bidirectional alias: English YouTube title <-> Japanese Spotify track title.
        let en_exact = clean(
            "The Wretched Automatons (NieR Gestalt & Replicant Original Soundtrack)【Audio】",
        );
        assert!(
            search_queries(&en_exact, "Square Enix Music")
                .iter()
                .any(|q| q.contains("愚カシイ機械"))
        );
        assert_eq!(
            match_results(
                &en_exact,
                "Square Enix Music",
                std::slice::from_ref(&jp_2010)
            )?
            .as_deref(),
            Some("spotify:track:4444444444444444444444")
        );
        assert!(score_candidate("The Wretched Automatons", "Uploader", &jp_2010).is_some());
        Ok(())
    }

    #[test]
    fn ado_bad_apple_cover_fixture_offers_reupload_only() -> Result<()> {
        let raw_title = "【Ado】Bad Apple!! Cover";
        let raw_author = "Ado";
        let expected_queries = search_queries(&clean(raw_title), &channel(raw_author));
        let reupload = json!({
            "uri": "spotify:track:6nxwpI2PRJSgDwSxOl0n8e",
            "name": "Bad Apple -Ado - Cover",
            "artists": [{"name": "nqwlh"}],
            "album": {"name": "Bad Apple -Ado (Cover)"},
            "popularity": 42,
            "duration_ms": 218_000,
        });
        let original_nomico = json!({
            "uri": "spotify:track:4uLU6hMCjMI75M1A2tKUQC",
            "name": "Bad Apple!!",
            "artists": [{"name": "nomico"}, {"name": "Alstroemeria Records"}],
            "album": {"name": "Lovelight"},
            "popularity": 80,
            "duration_ms": 319_000,
        });
        let original_alstroemeria = json!({
            "uri": "spotify:track:3qWjq3rURGmsWEfIpAo6IP",
            "name": "Bad Apple!!",
            "artists": [{"name": "Alstroemeria Records"}],
            "album": {"name": "Bad Apple!! (Cover)"},
            "popularity": 75,
            "duration_ms": 319_000,
        });

        let (api, server) = run_spotify_search_fixture(expected_queries.len(), move |query| {
            if query.contains("Ado") && query.contains("Cover") {
                json!([reupload.clone(), original_nomico.clone()])
            } else {
                json!([
                    original_nomico.clone(),
                    original_alstroemeria.clone(),
                    reupload.clone()
                ])
            }
        })?;
        let mut profile = fixture_profile();
        let err = resolve_youtube_meta(&api, &mut profile, raw_title, raw_author).unwrap_err();
        let seen = server.join().unwrap()?;
        assert_eq!(seen.len(), expected_queries.len());
        let needs = err
            .downcast_ref::<NeedsTrack>()
            .context("Expected NeedsTrack for 【Ado】Bad Apple!! Cover")?;
        let uris: Vec<&str> = needs.0.iter().map(|c| s(c, "uri")).collect();
        assert_eq!(uris, vec!["spotify:track:6nxwpI2PRJSgDwSxOl0n8e"]);
        Ok(())
    }
}
