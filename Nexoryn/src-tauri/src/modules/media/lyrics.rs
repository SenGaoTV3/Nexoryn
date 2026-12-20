use crate::modules::http::fetch;
use serde::{Deserialize, Serialize};
use serde_json::Value;
const GET: &str = "https://lrclib.net/api/get";
const SEARCH: &str = "https://lrclib.net/api/search";

#[derive(Deserialize, Clone, PartialEq)]
pub struct Song {
    title: String,
    artist: String,
    album: String,
    duration: i64,
}

#[derive(Serialize, Debug, PartialEq, Clone)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Lyrics {
    Synced { lines: Vec<(i64, String)> },
    Plain { text: String },
    Instrumental,
    Missing,
}

fn timestamp(tag: &str) -> Option<i64> {
    let (m, s) = tag.split_once(':')?;
    let min = m.parse::<u32>().ok()?;
    let (seconds, fraction) = s.split_once('.').unwrap_or((s, ""));
    let sec = seconds.parse::<u32>().ok()?;
    if sec >= 60 || !fraction.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let ms = fraction
        .chars()
        .chain(std::iter::repeat('0'))
        .take(3)
        .collect::<String>()
        .parse::<u32>()
        .ok()?;
    Some(min as i64 * 60000 + sec as i64 * 1000 + ms as i64)
}

fn parse_lrc(lrc: &str) -> Vec<(i64, String)> {
    let mut lines = Vec::new();
    let mut offset = 0i64;
    for raw in lrc.lines() {
        let mut rest = raw.trim().trim_start_matches('\u{feff}');
        let mut times = Vec::new();
        while let Some((tag, tail)) = rest.strip_prefix('[').and_then(|v| v.split_once(']')) {
            if let Some(t) = timestamp(tag) {
                times.push(t)
            } else if let Some(value) = tag.strip_prefix("offset:") {
                offset = value.trim().parse().unwrap_or(0)
            } else {
                break;
            }
            rest = tail.trim_start();
        }
        for t in times {
            lines.push((t, rest.to_owned()))
        }
    }
    for line in &mut lines {
        line.0 = line.0.saturating_sub(offset).max(0);
    }
    lines.sort_by_key(|l| l.0);
    lines.dedup();
    lines
}
fn normalize(s: &str) -> String {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
fn version(s: &str) -> Vec<String> {
    let s = normalize(s);
    s.split_whitespace()
        .filter(|w| {
            matches!(
                *w,
                "live"
                    | "acoustic"
                    | "remix"
                    | "remastered"
                    | "remaster"
                    | "instrumental"
                    | "karaoke"
                    | "sped"
                    | "slowed"
                    | "cover"
                    | "demo"
            )
        })
        .map(str::to_string)
        .collect()
}
fn field<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default().trim()
}

// Do not strip qualifiers from the title: a live or remix version is a different recording.
fn score(song: &Song, v: &Value) -> Option<i64> {
    if normalize(&song.title) != normalize(field(v, "trackName"))
        || normalize(&song.artist) != normalize(field(v, "artistName"))
    {
        return None;
    }
    let album = field(v, "albumName");
    if !song.album.is_empty() && version(album) != version(&song.album) {
        return None;
    }
    let delta = if song.duration > 0 {
        ((v["duration"].as_f64()? * 1000.).round() as i64).abs_diff(song.duration)
    } else {
        0
    };
    if delta > 3000 {
        return None;
    }
    Some(
        delta as i64
            + if normalize(album) == normalize(&song.album) {
                0
            } else {
                1500
            },
    )
}

fn extract(v: &Value) -> Lyrics {
    let lines = parse_lrc(field(v, "syncedLyrics"));
    if lines.iter().any(|(_, t)| !t.is_empty()) {
        return Lyrics::Synced { lines };
    }
    if v["instrumental"].as_bool() == Some(true) {
        return Lyrics::Instrumental;
    }
    let plain = field(v, "plainLyrics");
    if plain.is_empty() {
        Lyrics::Missing
    } else {
        Lyrics::Plain {
            text: plain.to_string(),
        }
    }
}

fn lookup(song: Song) -> Result<Lyrics, String> {
    if song.artist.trim().is_empty() || song.title.trim().is_empty() {
        return Ok(Lyrics::Missing);
    }
    if [&song.title, &song.artist, &song.album]
        .iter()
        .any(|s| s.len() > 1024)
    {
        return Ok(Lyrics::Missing);
    }
    #[cfg(debug_assertions)]
    if std::env::var("NEXORYN_TEST").as_deref() == Ok("fixture-offline") {
        return Err("offline".into());
    }
    let params = [
        ("track_name", song.title.trim()),
        ("artist_name", song.artist.trim()),
    ];
    let mut fallback = Lyrics::Missing;
    if !song.album.is_empty() && song.duration > 0 {
        let seconds = (song.duration as f64 / 1000.).round().to_string();
        match fetch(
            GET,
            &[
                params[1],
                params[0],
                ("album_name", &song.album),
                ("duration", &seconds),
            ],
        ) {
            Ok(v) if score(&song, &v).is_some() => {
                fallback = extract(&v);
                if matches!(fallback, Lyrics::Synced { .. } | Lyrics::Instrumental) {
                    return Ok(fallback);
                }
            }
            Err(e) if e != "not-found" => return Err(e),
            _ => {}
        }
    }
    let results = match fetch(SEARCH, &params) {
        Ok(v) => v,
        Err(e) if e == "not-found" || fallback != Lyrics::Missing => return Ok(fallback),
        Err(e) => return Err(e),
    };
    let mut ranked: Vec<_> = results
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| score(&song, v).map(|s| (s, v)))
        .collect();
    ranked.sort_by_key(|r| r.0);
    for (_, v) in ranked {
        let result = extract(v);
        if matches!(result, Lyrics::Synced { .. }) {
            return Ok(result);
        }
        if fallback == Lyrics::Missing {
            fallback = result
        }
    }
    Ok(fallback)
}

#[tauri::command]
pub async fn lyrics(song: Song) -> Result<Lyrics, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // Single-flight across the desktop and lyrics panel. Bound retention to one result.
        static LAST: std::sync::Mutex<Option<(Song, Lyrics, std::time::Instant)>> =
            std::sync::Mutex::new(None);
        let mut cache = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((key, result, at)) = cache.as_ref() {
            if key == &song && at.elapsed().as_secs() < 300 {
                return Ok(result.clone());
            }
        }
        let value = lookup(song.clone())?;
        *cache = Some((song, value.clone(), std::time::Instant::now()));
        Ok::<_, String>(value)
    })
    .await
    .map_err(|_| "LRCLIB chưa phản hồi".to_string())?
    .map_err(|_| "Không kết nối được LRCLIB".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn lrc_handles_multi_tags_offset_and_fraction() {
        let lines = parse_lrc("[offset:100]\n[00:03.25][00:01.5]A\n[00:02.135]B\n[00:61]invalid");
        assert_eq!(
            lines,
            vec![(1400, "A".into()), (2035, "B".into()), (3150, "A".into())]
        );
    }
    #[test]
    fn plain_is_never_timed() {
        assert_eq!(
            extract(&json!({"syncedLyrics":"no timestamps","plainLyrics":"abc"})),
            Lyrics::Plain { text: "abc".into() }
        );
        assert_eq!(
            extract(&json!({"syncedLyrics":"[00:01.00]"})),
            Lyrics::Missing
        );
    }
    #[test]
    fn reject_wrong_version_or_length() {
        let song = Song {
            title: "Song".into(),
            artist: "Artist".into(),
            album: "Album".into(),
            duration: 120000,
        };
        let mut v =
            json!({"trackName":"Song","artistName":"artist","albumName":"Album","duration":120});
        assert_eq!(score(&song, &v), Some(0));
        v["duration"] = json!(130);
        assert_eq!(score(&song, &v), None);
        v["duration"] = json!(120);
        v["trackName"] = json!("Song (Live)");
        assert_eq!(score(&song, &v), None);
    }
}
