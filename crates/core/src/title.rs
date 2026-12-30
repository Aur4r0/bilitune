use crate::lyrics::clean_music_title;
use crate::models::Track;

/// Single songs longer than this are treated as multi-song compilations.
const COMPILATION_DURATION_SECS: u64 = 12 * 60;

const COMPILATION_KEYWORDS: &[&str] = &[
    "歌单",
    "合集",
    "串烧",
    "连唱",
    "连播",
    "playlist",
    "分p",
    "分P",
];

const LIVE_MARKERS: &[&str] = &["现场", "演唱会", "音乐会"];

/// Parsed song name / singer used for display.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SongDisplay {
    pub title: String,
    pub artist: String,
    pub is_live: bool,
}

/// Extract song name and singer from a Bilibili video title.
///
/// Live tracks get a trailing ` Live` label; non-live tracks keep the song name only.
pub fn parse_song_display(raw_title: &str, artist_hint: &str) -> SongDisplay {
    let is_live = is_live_title(raw_title);
    let source = if is_live {
        strip_live_tokens(raw_title)
    } else {
        raw_title.trim().to_string()
    };
    let (mut title, mut artist) = clean_music_title(&source, artist_hint);
    title = strip_live_markers(&title);
    if is_live_artist(&artist) {
        artist = artist_hint.trim().to_string();
        if let Some(before) = artist_before_book_title(&source) {
            artist = before;
        }
    }
    if title.is_empty() {
        title = strip_live_markers(source.trim());
    }
    if title.is_empty() {
        title = raw_title.trim().to_string();
    }

    if artist.trim() == artist_hint.trim() {
        if let Some((split_title, split_artist)) = split_title_artist(&title, artist_hint) {
            title = split_title;
            artist = split_artist;
        }
    }

    title = collapse_ws(&title);
    artist = collapse_ws(&artist);
    if is_live && !title.is_empty() {
        title = format!("{title} Live");
    }

    SongDisplay {
        title,
        artist,
        is_live,
    }
}

/// Rewrite a track so UI / MPRIS show song name and singer.
pub fn apply_song_display(track: &mut Track) {
    let parsed = parse_song_display(&track.title, &track.artist.name);
    if !parsed.title.is_empty() {
        track.title = parsed.title;
    }
    if !parsed.artist.is_empty() {
        track.artist.name = parsed.artist;
    }
}

/// True when one video likely contains many songs rather than a single track.
pub fn is_compilation_track(track: &Track) -> bool {
    if track.part_title.is_some() {
        return false;
    }
    if track.page_count > 1 {
        return true;
    }
    if track.duration_secs >= COMPILATION_DURATION_SECS {
        return true;
    }
    has_compilation_keyword(&track.title)
}

/// Normalize titles, optionally dropping multi-song videos.
pub fn prepare_tracks(tracks: Vec<Track>, drop_compilations: bool) -> Vec<Track> {
    tracks
        .into_iter()
        .filter_map(|mut track| {
            if drop_compilations && is_compilation_track(&track) {
                return None;
            }
            apply_song_display(&mut track);
            Some(track)
        })
        .collect()
}

pub fn prepare_track(mut track: Track) -> Track {
    apply_song_display(&mut track);
    track
}

pub fn is_live_title(title: &str) -> bool {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return false;
    }
    if LIVE_MARKERS.iter().any(|marker| trimmed.contains(marker)) {
        return true;
    }
    if has_bracketed_live(trimmed) {
        return true;
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.ends_with(" live")
        || lower.ends_with("-live")
        || lower.ends_with("—live")
        || lower.ends_with("(live)")
        || lower.ends_with("（live）")
        || lower.ends_with("[live]")
        || lower.ends_with("【live】")
        || lower.contains(" live ")
        || lower.contains("-live")
        || lower.contains("live-")
        || lower.contains(" live-")
        || lower.contains("live版")
        || lower.contains("live ver")
    {
        return true;
    }
    false
}

fn has_compilation_keyword(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    if COMPILATION_KEYWORDS
        .iter()
        .any(|kw| title.contains(kw) || lower.contains(&kw.to_ascii_lowercase()))
    {
        return true;
    }
    contains_song_count(title)
}

fn contains_song_count(title: &str) -> bool {
    let chars: Vec<char> = title.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let digits = i - start;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if digits > 0 && i < chars.len() && chars[i] == '首' {
                return true;
            }
            continue;
        }
        i += 1;
    }
    false
}

fn has_bracketed_live(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    const PAIRS: &[(&str, &str)] = &[
        ("【", "】"),
        ("[", "]"),
        ("（", "）"),
        ("(", ")"),
    ];
    for (open, close) in PAIRS {
        let mut rest = lower.as_str();
        while let Some(start) = rest.find(open) {
            let after = &rest[start + open.len()..];
            let Some(end) = after.find(close) else {
                break;
            };
            let inner = after[..end].trim();
            if inner == "live" || inner.contains("live") || inner.contains("现场") {
                return true;
            }
            rest = &after[end + close.len()..];
        }
    }
    false
}

fn is_live_artist(artist: &str) -> bool {
    let lower = artist.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "live" | "现场" | "演唱会" | "音乐会" | "live版" | "现场版"
    )
}

fn artist_before_book_title(title: &str) -> Option<String> {
    let open = title.find('《')?;
    let before = title[..open].trim_matches(|ch: char| {
        ch.is_whitespace() || matches!(ch, '-' | '—' | '–' | '·' | '/' | '|' | ':' | '：' | '_')
    });
    let cleaned = strip_noise_like_brackets(before);
    (!cleaned.is_empty() && !is_live_artist(&cleaned)).then_some(cleaned)
}

fn strip_noise_like_brackets(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text.trim();
    loop {
        let trimmed = rest.trim();
        if let Some(inner) = trimmed
            .strip_prefix('【')
            .and_then(|s| s.split_once('】'))
        {
            rest = inner.1;
            continue;
        }
        if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.split_once(']')) {
            rest = inner.1;
            continue;
        }
        out.push_str(trimmed);
        break;
    }
    collapse_ws(&out)
}

fn strip_live_tokens(title: &str) -> String {
    let mut text = title.trim().to_string();
    const BRACKETS: &[(&str, &str)] = &[
        ("【Live】", ""),
        ("【live】", ""),
        ("【LIVE】", ""),
        ("[Live]", ""),
        ("[live]", ""),
        ("[LIVE]", ""),
        ("(Live)", ""),
        ("(live)", ""),
        ("（Live）", ""),
        ("（live）", ""),
        ("【现场】", ""),
        ("【现场版】", ""),
        ("[现场]", ""),
        ("(现场)", ""),
    ];
    for (from, to) in BRACKETS {
        text = text.replace(from, to);
    }
    strip_live_markers(&collapse_ws(&text))
}

fn strip_live_markers(title: &str) -> String {
    let mut text = title.trim().to_string();
    let suffixes = [
        " Live",
        " live",
        " LIVE",
        "-Live",
        "-live",
        "—Live",
        "(Live)",
        "(live)",
        "（Live）",
        "（live）",
        "[Live]",
        "[live]",
        "【Live】",
        "【live】",
        " 现场",
        " 现场版",
        " Live版",
        " live版",
    ];
    loop {
        let before = text.clone();
        for suffix in suffixes {
            if let Some(stripped) = text.strip_suffix(suffix) {
                text = stripped.trim().to_string();
            }
        }
        if text == before {
            break;
        }
    }
    collapse_ws(&text)
}

fn split_title_artist(title: &str, artist_hint: &str) -> Option<(String, String)> {
    const SEPS: &[&str] = &[" - ", " — ", " – ", " / ", " | "];
    for sep in SEPS {
        let Some((left, right)) = title.split_once(sep) else {
            continue;
        };
        let left = left.trim();
        let right = right.trim();
        if left.is_empty() || right.is_empty() {
            continue;
        }
        let hint = artist_hint.trim();
        if !hint.is_empty() && names_match(left, hint) {
            return Some((strip_live_markers(right), left.to_string()));
        }
        if !hint.is_empty() && names_match(right, hint) {
            return Some((strip_live_markers(left), right.to_string()));
        }
    }
    None
}

fn names_match(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn collapse_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Artist, TrackId};

    fn track(title: &str, duration_secs: u64, page_count: u32) -> Track {
        Track {
            id: TrackId::new("BV1test", "1"),
            title: title.into(),
            artist: Artist {
                id: Some("1".into()),
                name: "UP主".into(),
            },
            duration_secs,
            cover_url: String::new(),
            page_count,
            part_title: None,
        }
    }

    #[test]
    fn parse_extracts_book_title_and_singer() {
        let parsed = parse_song_display("【4K 60FPS】【官方MV】周杰伦《晴天》", "搬运号");
        assert_eq!(parsed.title, "晴天");
        assert_eq!(parsed.artist, "周杰伦");
        assert!(!parsed.is_live);
    }

    #[test]
    fn parse_marks_live_and_leaves_studio_unlabeled() {
        let live = parse_song_display("周杰伦《晴天》 Live", "音乐台");
        assert_eq!(live.title, "晴天 Live");
        assert_eq!(live.artist, "周杰伦");
        assert!(live.is_live);

        let studio = parse_song_display("周杰伦《晴天》官方MV", "音乐台");
        assert_eq!(studio.title, "晴天");
        assert!(!studio.is_live);
    }

    #[test]
    fn parse_does_not_treat_live_album_as_live_version() {
        let parsed = parse_song_display("Live Album", "Band");
        assert_eq!(parsed.title, "Live Album");
        assert!(!parsed.is_live);
    }

    #[test]
    fn parse_splits_dash_title_when_uploader_matches() {
        let parsed = parse_song_display("周杰伦 - 夜曲【无损】", "周杰伦");
        assert_eq!(parsed.title, "夜曲");
        assert_eq!(parsed.artist, "周杰伦");
    }

    #[test]
    fn apply_song_display_is_idempotent() {
        let mut t = track("【官方MV】周杰伦《晴天》 Live", 240, 1);
        apply_song_display(&mut t);
        assert_eq!(t.title, "晴天 Live");
        assert_eq!(t.artist.name, "周杰伦");
        apply_song_display(&mut t);
        assert_eq!(t.title, "晴天 Live");
        assert_eq!(t.artist.name, "周杰伦");
    }

    #[test]
    fn compilation_detects_multip_long_duration_and_keywords() {
        assert!(is_compilation_track(&track("随便一首", 200, 3)));
        assert!(is_compilation_track(&track("华语金曲", 20 * 60, 1)));
        assert!(is_compilation_track(&track("周杰伦歌曲合集", 200, 1)));
        assert!(is_compilation_track(&track("经典老歌 30首", 200, 1)));
        assert!(!is_compilation_track(&track("晴天", 269, 1)));

        let mut part = track("晴天", 269, 3);
        part.part_title = Some("晴天".into());
        assert!(!is_compilation_track(&part));
    }
}
