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
    "全集",
    "大全",
    "百首",
    "全收录",
    "一次看过瘾",
];

const LIVE_MARKERS: &[&str] = &["现场", "演唱会", "音乐会", "大合唱"];

const QUERY_STOPWORDS: &[&str] = &[
    "live", "现场", "演唱会", "歌曲", "音乐", "mv", "完整版", "无损", "高音质",
];

const TITLE_NOISE: &[&str] = &[
    "hi-res",
    "hires",
    "无损音质",
    "无损",
    "音质",
    "2160p",
    "1080p",
    "60fps",
    "60p",
    "4k",
    "8k",
    "mv",
    "官方mv",
    "官方",
    "修复版",
    "修复",
    "歌词重制",
    "歌词版",
    "动态歌词",
    "完整版",
    "纯享版",
    "纯享",
    "纯伴奏",
    "伴奏",
    "钢琴版",
    "钢琴",
    "教学",
    "教程",
    "cover",
    "翻唱",
    "高音质",
    "超赞音质",
    "清晰度爆表",
    "极致修复",
    "未收录版",
    "未修音",
    "演唱会",
    "音乐会",
    "无与伦比",
    "大合唱",
    "ktv",
];

const ARTIST_JUNK: &[&str] = &[
    "现场",
    "演唱会",
    "音乐会",
    "大合唱",
    "纯享",
    "完整版",
    "伴奏",
    "教学",
    "教程",
    "钢琴",
    "吉他",
    "尤克里里",
    "音效",
    "蝰蛇",
    "人声",
    "提取",
    "入门",
    "指弹",
    "修复",
    "歌词",
    "无损",
    "音质",
    "翻唱",
    "cover",
    "mv",
    "神级",
    "音乐地砖",
    "像素",
    "日常",
];

/// Common Chinese surnames used to judge 2-3 character singer names.
const COMMON_SURNAMES: &str = "\
王李张刘陈杨黄赵周吴徐孙马朱胡郭何高林罗郑梁谢宋唐许韩冯邓曹彭曾肖田董袁潘于蒋蔡余杜叶程苏魏吕丁任沈姚卢姜崔钟谭陆汪范金石廖贾夏韦付方白邹孟熊秦邱江尹薛闫段雷侯龙史陶黎贺顾毛郝龚邵万钱严覃武戴莫孔向汤常温康施文牛樊葛邢安齐易乔伍庞颜倪庄聂章鲁岳翟殷詹申耿关兰焦俞左柳甘祝包宁尚符舒阮柯纪梅童凌毕单季裴霍涂成苗谷盛曲翁冉骆蓝路游辛靳管柴蒙鲍华喻祁蒲房滕屈饶解牟艾尤阳时穆农司卓古吉缪简车项连芦麦褚娄窦戚岑景党宫费卜冷晏席卫米柏宗瞿桂全佟应臧闵苟邬边卞姬师和仇栾隋商刁沙荣巫寇桑郎甄丛仲虞敖巩明佘池查麻苑迟邝那刀阿朴金张劉陳楊黃趙吳孫馬羅鄭謝許馮鄧蕭盧鍾譚陸萬錢嚴單於葉餘蘇閆薑顧龔聶魯嶽歐陽";

const COMPOUND_SURNAMES: &[&str] = &[
    "欧阳", "司马", "上官", "诸葛", "司徒", "夏侯", "东方", "皇甫", "尉迟", "公孙",
    "慕容", "长孙", "宇文", "司空", "端木", "独孤",
];

const KNOWN_SINGERS: &[&str] = &["光良", "刀郎", "阿杜", "阿桑", "那英"];

const KNOWN_GROUPS: &[&str] = &[
    "五月天",
    "凤凰传奇",
    "房东的猫",
    "逃跑计划",
    "新裤子",
    "苏打绿",
    "告五人",
    "万能青年旅店",
    "草东没有派对",
    "痛仰乐队",
    "二手玫瑰",
    "好妹妹乐队",
    "声音玩具",
    "旅行团乐队",
];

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
    let raw = clean_raw_title(raw_title);
    let is_live = is_live_title(&raw);
    let hint = artist_hint.trim();

    let (mut title, mut artist) = if let Some(parsed) = parse_book_title(&raw, hint) {
        parsed
    } else if let Some(parsed) = parse_bracket_artist_title(&raw, hint) {
        parsed
    } else {
        let working = strip_bracket_tags(&strip_event_brackets(&raw));
        if let Some(parsed) = parse_dash_title(&working, hint) {
            parsed
        } else if let Some(parsed) = parse_leading_artist(&working, hint) {
            parsed
        } else {
            (strip_title_noise(&working), hint.to_string())
        }
    };

    title = strip_title_noise(&title);
    if title.is_empty() {
        title = strip_title_noise(&strip_bracket_tags(&raw));
    }
    if title.is_empty() {
        title = raw.clone();
    }

    artist = refine_artist(&artist);
    if !looks_like_singer(&artist) {
        let event_artist = artist_from_event_brackets(&raw);
        artist = if looks_like_singer(&event_artist) {
            event_artist
        } else {
            hint.to_string()
        };
    }
    if artist.is_empty() {
        artist = hint.to_string();
    }

    title = collapse_ws(&title)
        .trim_matches(|ch| matches!(ch, '【' | '】' | '[' | ']' | '「' | '」'))
        .to_string();
    artist = collapse_ws(&artist)
        .trim_matches(|ch| matches!(ch, '【' | '】' | '[' | ']' | '「' | '」' | '丨' | '|'))
        .to_string();
    if let Some(extracted) = extract_singer(&artist) {
        artist = extracted;
    }
    if !looks_like_singer(&artist) {
        artist = hint.to_string();
    }
    if is_live && !title.to_ascii_lowercase().ends_with(" live") {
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
    if count_book_titles(&track.title) >= 2 {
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

/// Keep search hits whose raw title or uploader still contains the query terms.
pub fn retain_query_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let tokens = query_tokens(keyword);
    if tokens.is_empty() {
        return;
    }
    tracks.retain(|track| track_matches_tokens(track, &tokens));
}

/// Drop search hits whose cleaned title still looks like a sentence or tutorial.
pub fn retain_song_like_tracks(tracks: &mut Vec<Track>) {
    tracks.retain(is_display_song_like);
}

fn is_display_song_like(track: &Track) -> bool {
    let title = track
        .title
        .strip_suffix(" Live")
        .unwrap_or(track.title.as_str())
        .trim();
    if title.is_empty() {
        return false;
    }
    if title
        .chars()
        .any(|ch| matches!(ch, '！' | '!' | '？' | '?' | '，' | ',' | '。'))
    {
        return false;
    }
    if title.chars().count() > 16 {
        return false;
    }
    if title.chars().count() > 8 && title.contains('唱') {
        return false;
    }
    let lower = title.to_ascii_lowercase();
    !["直播", "教程", "教学", "入门"]
        .iter()
        .any(|word| title.contains(word) || lower.contains(word))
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
    lower.ends_with(" live")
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
}

fn parse_book_title(text: &str, hint: &str) -> Option<(String, String)> {
    let (open, close) = if text.contains('《') {
        ('《', '》')
    } else if text.contains('「') {
        ('「', '」')
    } else {
        return None;
    };
    let start = text.find(open)?;
    let after_open = start + open.len_utf8();
    let rel_close = text[after_open..].find(close)?;
    let end = after_open + rel_close;
    let inner = text[after_open..end].trim();
    if open == '「' && (is_live_title(inner) || inner.chars().any(|ch| ch.is_ascii_digit())) {
        return None;
    }
    let title = strip_title_noise(inner);
    if title.is_empty() {
        return None;
    }

    let before = extract_singer_from(
        &strip_title_noise(&strip_bracket_tags(&text[..start])),
        true,
    )
    .unwrap_or_default();
    let after = text[end + close.len_utf8()..].trim();
    let after_artist = extract_singer_from(after, false).unwrap_or_default();
    let event_artist = artist_from_event_brackets(text);

    let artist = [
        before.as_str(),
        after_artist.as_str(),
        event_artist.as_str(),
        hint,
    ]
    .into_iter()
    .find(|candidate| looks_like_singer(candidate))
    .unwrap_or(hint)
    .to_string();
    Some((title, artist))
}

fn parse_bracket_artist_title(text: &str, hint: &str) -> Option<(String, String)> {
    let trimmed = text.trim();
    let (artist, rest) = if let Some(inner) = trimmed.strip_prefix('【').and_then(|s| s.split_once('】'))
    {
        (inner.0.trim(), inner.1.trim())
    } else if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.split_once(']')) {
        (inner.0.trim(), inner.1.trim())
    } else {
        return None;
    };
    if !looks_like_singer(artist) {
        return None;
    }
    let title = strip_title_noise(rest);
    if title.is_empty() {
        return None;
    }
    let _ = hint;
    Some((title, artist.to_string()))
}

fn strip_event_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '「' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '」') {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                if is_live_title(&inner) || inner.chars().any(|ch| ch.is_ascii_digit()) {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                    i += end + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    collapse_ws(&out)
}

fn parse_leading_artist(text: &str, hint: &str) -> Option<(String, String)> {
    let cleaned = strip_title_noise(text);
    let mut parts = cleaned.split_whitespace();
    let first = parts.next()?;
    let rest = parts.collect::<Vec<_>>().join(" ");
    if rest.is_empty() {
        return None;
    }
    if looks_like_singer(first) && (names_match(first, hint) || first.chars().all(is_cjk)) {
        return Some((rest, first.to_string()));
    }
    None
}

fn parse_dash_title(text: &str, hint: &str) -> Option<(String, String)> {
    let cleaned = strip_year_prefix(&strip_bracket_tags(text));
    let (left_raw, right_raw) = split_once_sep(&cleaned)?;
    let left = extract_singer(&strip_title_noise(left_raw))
        .unwrap_or_else(|| strip_title_noise(left_raw));
    let right = extract_singer(&strip_title_noise(right_raw))
        .unwrap_or_else(|| strip_title_noise(right_raw));
    if left.is_empty() || right.is_empty() {
        return None;
    }

    if names_match(&left, hint) {
        return Some((strip_title_noise(right_raw), left));
    }
    if names_match(&right, hint) {
        return Some((strip_title_noise(left_raw), right));
    }

    let left_songish = has_song_marker(left_raw);
    let right_songish = has_song_marker(right_raw);
    if left_songish && looks_like_singer(&right) {
        return Some((strip_title_noise(left_raw), right));
    }
    if right_songish && looks_like_singer(&left) {
        return Some((strip_title_noise(right_raw), left));
    }

    let left_singer = looks_like_singer(&left);
    let right_singer = looks_like_singer(&right);
    if left_singer && !right_singer {
        return Some((strip_title_noise(right_raw), left));
    }
    if right_singer && !left_singer {
        return Some((strip_title_noise(left_raw), right));
    }
    if left_singer && right_singer {
        let spaced = cleaned.contains(" - ") || cleaned.contains(" — ") || cleaned.contains(" – ");
        if spaced {
            return Some((strip_title_noise(right_raw), left));
        }
        return Some((strip_title_noise(left_raw), right));
    }
    // Unspaced `童话-光良`: both sides are short, right side is the singer.
    if left.chars().count() == 2
        && right.chars().count() == 2
        && left.chars().all(is_cjk)
        && right.chars().all(is_cjk)
        && !is_artist_junk(&right)
    {
        return Some((strip_title_noise(left_raw), right));
    }
    None
}

fn split_once_sep(text: &str) -> Option<(&str, &str)> {
    const SEPS: &[&str] = &[" - ", " — ", " – ", " —— ", "丨", "|", "/", " -", "- ", "-", "—", "–"];
    for sep in SEPS {
        if let Some((left, right)) = text.split_once(sep) {
            if !left.trim().is_empty() && !right.trim().is_empty() {
                return Some((left, right));
            }
        }
    }
    None
}

fn looks_like_singer(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() || is_artist_junk(trimmed) {
        return false;
    }
    looks_like_chinese_singer(trimmed)
        || looks_like_english_singer(trimmed)
        || KNOWN_GROUPS.iter().any(|group| *group == trimmed)
        || KNOWN_SINGERS.iter().any(|singer| *singer == trimmed)
}

fn looks_like_chinese_singer(text: &str) -> bool {
    let trimmed = text.trim();
    if !trimmed.chars().all(is_cjk) || is_artist_junk(trimmed) {
        return false;
    }
    let chars = trimmed.chars().count();
    if chars == 4 {
        return COMPOUND_SURNAMES
            .iter()
            .any(|surname| trimmed.starts_with(surname));
    }
    if !(2..=3).contains(&chars) {
        return false;
    }
    chinese_surname_len(trimmed).is_some()
}

fn looks_like_english_singer(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.chars().any(|ch| ch.is_ascii_digit()) {
        return false;
    }
    if !trimmed
        .chars()
        .all(|ch| ch.is_ascii_alphabetic() || matches!(ch, ' ' | '.' | '-' | '\'' | '&'))
    {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "live"
            | "album"
            | "mv"
            | "cover"
            | "official"
            | "audio"
            | "lyrics"
            | "video"
            | "the"
            | "a"
            | "an"
            | "and"
            | "of"
            | "to"
            | "for"
            | "in"
            | "on"
    ) {
        return false;
    }
    let words = trimmed.split_whitespace().count();
    (1..=4).contains(&words) && (2..=40).contains(&trimmed.len())
}

fn chinese_surname_len(name: &str) -> Option<usize> {
    for surname in COMPOUND_SURNAMES {
        if name.starts_with(surname) {
            return Some(surname.chars().count());
        }
    }
    let first = name.chars().next()?;
    COMMON_SURNAMES.contains(first).then_some(1)
}

fn is_artist_junk(text: &str) -> bool {
    let trimmed = text.trim();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.chars().any(|ch| {
        matches!(
            ch,
            '！' | '!' | '？' | '?' | '“' | '”' | '"' | '‘' | '’' | '「' | '」' | '《' | '》' | '，'
                | '。' | '、' | '#' | '@'
        )
    }) {
        return true;
    }
    if trimmed.ends_with('站') || trimmed.ends_with("巡演") {
        return true;
    }
    ARTIST_JUNK
        .iter()
        .chain(TITLE_NOISE.iter())
        .any(|junk| trimmed == *junk || lower == *junk)
}

fn is_cjk(ch: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&ch)
}

fn refine_artist(text: &str) -> String {
    extract_singer(text).unwrap_or_else(|| text.trim().to_string())
}

fn extract_singer(text: &str) -> Option<String> {
    extract_singer_from(text, true)
}

fn extract_singer_from(text: &str, prefer_last: bool) -> Option<String> {
    let trimmed = collapse_ws(
        &text
            .trim()
            .trim_matches(|ch: char| matches!(ch, '」' | '』' | '《' | '》' | '【' | '】')),
    );
    if trimmed.is_empty() {
        return None;
    }
    if looks_like_singer(&trimmed) {
        return Some(trimmed);
    }

    let tokens: Vec<String> = trimmed
        .split(|ch: char| {
            ch.is_whitespace()
                || matches!(ch, '丨' | '|' | '/' | '·' | '-' | '—' | '」' | '』' | '！' | '!' | '。')
        })
        .map(|token| {
            token
                .trim_matches(|ch: char| matches!(ch, '」' | '』' | '《' | '》' | '\'' | '"'))
                .to_string()
        })
        .filter(|token| !token.is_empty())
        .collect();
    let chinese = tokens.iter().filter(|token| {
        looks_like_chinese_singer(token)
            || KNOWN_GROUPS.iter().any(|group| group == token)
            || KNOWN_SINGERS.iter().any(|singer| singer == token)
    });
    let picked = if prefer_last {
        chinese.last()
    } else {
        chinese.into_iter().next()
    };
    if let Some(token) = picked {
        return Some(token.clone());
    }
    let english = tokens.iter().filter(|token| looks_like_english_singer(token));
    let picked = if prefer_last {
        english.last()
    } else {
        english.into_iter().next()
    };
    if let Some(token) = picked {
        return Some(token.clone());
    }

    leading_singer(&trimmed).or_else(|| trailing_singer(&trimmed))
}

fn leading_singer(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    for len in [3usize, 2, 4] {
        if chars.len() > len {
            let name: String = chars[..len].iter().collect();
            if looks_like_chinese_singer(&name)
                || KNOWN_GROUPS.iter().any(|group| *group == name)
                || KNOWN_SINGERS.iter().any(|singer| *singer == name)
            {
                return Some(name);
            }
        }
    }
    None
}

fn trailing_singer(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() < 3 {
        return None;
    }
    let prefix_ends_at_boundary = |len: usize| {
        chars
            .get(chars.len() - len - 1)
            .is_some_and(|ch| !is_cjk(*ch))
    };
    for len in [3usize, 2, 4] {
        if chars.len() > len && prefix_ends_at_boundary(len) {
            let name: String = chars[chars.len() - len..].iter().collect();
            if looks_like_chinese_singer(&name)
                || KNOWN_SINGERS.iter().any(|singer| *singer == name)
            {
                return Some(name);
            }
        }
    }
    None
}

fn artist_from_event_brackets(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let close = match chars[i] {
            '【' => Some('】'),
            '[' => Some(']'),
            '「' => Some('」'),
            _ => None,
        };
        if let Some(close) = close {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == close) {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                if is_live_title(&inner) || inner.contains("演唱会") || inner.contains("音乐会") {
                    if let Some(name) = extract_singer(&inner) {
                        return name;
                    }
                }
                i += end + 2;
                continue;
            }
        }
        i += 1;
    }
    String::new()
}

fn has_song_marker(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    ["mv", "伴奏", "现场", "演唱会", "歌词", "修复", "纯享"]
        .iter()
        .any(|marker| lower.contains(marker) || text.contains(marker))
}

fn strip_title_noise(text: &str) -> String {
    let mut value = strip_year_prefix(&collapse_ws(text));
    value = value.replace('_', " ");
    loop {
        let before = value.clone();
        value = strip_bracket_tags(&value);
        value = strip_live_suffix(&value);
        for noise in TITLE_NOISE {
            value = strip_noise_word(&value, noise);
        }
        value = collapse_ws(
            &value
                .split_whitespace()
                .filter(|token| !token.starts_with('#'))
                .collect::<Vec<_>>()
                .join(" "),
        )
        .trim_matches(is_sep_char)
        .trim()
        .to_string();
        if value == before {
            break;
        }
    }
    value
}

fn strip_noise_word(text: &str, noise: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let needle = noise.to_ascii_lowercase();
    if let Some(idx) = lower.find(&needle) {
        let end = idx + needle.len();
        let prev_ok = idx == 0 || !lower.as_bytes()[idx - 1].is_ascii_alphanumeric();
        let next_ok = end == lower.len()
            || !lower.as_bytes()[end].is_ascii_alphanumeric()
            || needle.chars().any(|ch| ch.is_ascii_digit());
        if prev_ok && next_ok {
            let mut out = String::new();
            out.push_str(text[..idx].trim_end());
            if !out.is_empty() && end < text.len() {
                out.push(' ');
            }
            out.push_str(text[end..].trim_start());
            return collapse_ws(&out);
        }
    }
    text.to_string()
}

fn strip_live_suffix(text: &str) -> String {
    let mut value = text.trim().to_string();
    let suffixes = [
        " Live", " live", " LIVE", "-Live", "-live", " 现场", " 现场版", " 大合唱",
    ];
    for suffix in suffixes {
        if let Some(stripped) = value.strip_suffix(suffix) {
            value = stripped.trim().to_string();
        }
    }
    value
}

fn strip_year_prefix(text: &str) -> String {
    let trimmed = text.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 5
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && (bytes[4] == b' ' || bytes[4] == b'-')
    {
        trimmed[4..].trim_start_matches([' ', '-', '—']).to_string()
    } else {
        trimmed.to_string()
    }
}

fn strip_bracket_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        let close = match ch {
            '【' => Some('】'),
            '[' => Some(']'),
            '（' => Some('）'),
            '(' => Some(')'),
            _ => None,
        };
        if let Some(close) = close {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == close) {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                if !inner.contains('《') {
                    i += end + 2;
                    continue;
                }
            }
        }
        out.push(ch);
        i += 1;
    }
    collapse_ws(&out)
}

fn clean_raw_title(raw: &str) -> String {
    raw.replace("<em class=\"keyword\">", "")
        .replace("</em>", "")
        .replace(['｜', '│', '丨', '|'], " ")
        .trim()
        .to_string()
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
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            if i < chars.len() && chars[i] == '首' && i > start {
                return true;
            }
            continue;
        }
        i += 1;
    }
    false
}

fn count_book_titles(title: &str) -> usize {
    title.matches('《').count().max(title.matches('「').count())
}

fn has_bracketed_live(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    const PAIRS: &[(&str, &str)] = &[("【", "】"), ("[", "]"), ("（", "）"), ("(", ")")];
    for (open, close) in PAIRS {
        let mut rest = lower.as_str();
        while let Some(start) = rest.find(open) {
            let after = &rest[start + open.len()..];
            let Some(end) = after.find(close) else {
                break;
            };
            let inner = after[..end].trim();
            if inner.contains("live") || inner.contains("现场") {
                return true;
            }
            rest = &after[end + close.len()..];
        }
    }
    false
}

fn query_tokens(keyword: &str) -> Vec<String> {
    keyword
        .split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | '，' | '/' | '|'))
        .map(|token| token.trim().to_lowercase())
        .filter(|token| !token.is_empty() && !QUERY_STOPWORDS.contains(&token.as_str()))
        .collect()
}

fn track_matches_tokens(track: &Track, tokens: &[String]) -> bool {
    let hay = format!("{} {}", track.title, track.artist.name).to_lowercase();
    tokens.iter().all(|token| hay.contains(token))
}

fn names_match(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn is_sep_char(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '-' | '—' | '–' | '·' | '/' | '|' | ':' | '：' | '_' | '丨')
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
    fn parse_real_bilibili_title_shapes() {
        let cases = [
            (
                "【Hi-Res无损音质】｜《晴天》- 周杰伦 -'故事的小黄花'",
                "VV音乐局",
                "晴天",
                "周杰伦",
                false,
            ),
            (
                "【4K修复】周杰伦 - 晴天MV 2160P修复版",
                "zyl2012_音乐无限",
                "晴天",
                "周杰伦",
                false,
            ),
            ("【4K Hi-Res】晴天-周杰伦", "如歌如梦", "晴天", "周杰伦", false),
            (
                "周杰伦《晴天》钢琴纯享版",
                "星韵钢琴LyraKeys",
                "晴天",
                "周杰伦",
                false,
            ),
            (
                "【4K60FPS】周杰伦《晴天》神级现场！祝大家新年快乐！",
                "音乐私藏馆",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            (
                "【Live】周杰伦《晴天》演唱会现场",
                "音乐台",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            (
                "【4K ·Hi - Res】周杰伦「2013魔天伦演唱会」晴天 live 官方未收录版",
                "杰伦的对饭产房",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            (
                "4K60P丨周杰伦 - 晴天 无与伦比演唱会",
                "唉呦葛格",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            ("【TV版歌词】晴天 - 周杰伦（伴奏）", "华小V", "晴天", "周杰伦", false),
            ("【周杰伦】晴天_纯伴奏", "Lagom-D", "晴天", "周杰伦", false),
            ("2003 周杰伦 - 晴天", "连建忠", "晴天", "周杰伦", false),
            ("周杰伦——《晴天》", "寻意zzzz", "晴天", "周杰伦", false),
            (
                "蝰蛇音效丨周杰伦《晴天》万人现场！雨终究会停止。",
                "酷狗音乐",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            (
                "【周杰伦地表最强西安演唱会】晴天大合唱",
                "最酷的T恤",
                "晴天 Live",
                "周杰伦",
                true,
            ),
            (
                "【4K 超赞音质】「《晴天》」周兴哲 odyssey 杭州站 2024.11.23",
                "Susie_Dai",
                "晴天",
                "周兴哲",
                false,
            ),
            (
                "【Mr吉他】怅然若失的青春是孤独的诗句！《晴天》电吉他 Cover 周杰伦",
                "MR吉他",
                "晴天",
                "周杰伦",
                false,
            ),
            (
                "【4K修复】“你是友情，还是错过的爱情”周董《蒲公英的约定》",
                "唉呦葛格",
                "蒲公英的约定",
                "周董",
                false,
            ),
            ("telephone - 晴天 #梦田音乐", "Neco_R", "晴天", "telephone", false),
            ("童话-光良", "音乐台", "童话", "光良", false),
            ("王菲《红豆》", "搬运号", "红豆", "王菲", false),
        ];
        for (raw, hint, title, artist, live) in cases {
            let parsed = parse_song_display(raw, hint);
            assert_eq!(parsed.title, title, "title mismatch for {raw}");
            assert_eq!(parsed.artist, artist, "artist mismatch for {raw}");
            assert_eq!(parsed.is_live, live, "live mismatch for {raw}");
        }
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
        assert!(is_compilation_track(&track(
            "周杰伦《晴天》《稻香》《青花瓷》",
            200,
            1
        )));
        assert!(!is_compilation_track(&track("晴天", 269, 1)));

        let mut part = track("晴天", 269, 3);
        part.part_title = Some("晴天".into());
        assert!(!is_compilation_track(&part));
    }

    #[test]
    fn query_filter_drops_unrelated_live_search_hits() {
        let mut tracks = vec![
            track("周杰伦《晴天》万人现场", 246, 1),
            track("周杰伦《白色风车》演唱会", 272, 1),
        ];
        retain_query_matches(&mut tracks, "周杰伦 晴天 live");
        assert_eq!(tracks.len(), 1);
        assert!(tracks[0].title.contains("晴天"));
    }

    #[test]
    fn song_like_filter_drops_clickbait_sentences() {
        let mut tracks = vec![
            track("晴天", 269, 1),
            track(
                "绷不住了！郭总教勇次郎唱周杰伦的晴天，直播间疯狂掉人！",
                247,
                1,
            ),
            track("周杰伦在你耳边唱晴天", 271, 1),
        ];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "晴天");
    }

    #[test]
    fn singer_check_prefers_short_surnames_and_rejects_lyric_bits() {
        assert!(looks_like_singer("周杰伦"));
        assert!(looks_like_singer("王菲"));
        assert!(looks_like_singer("周董"));
        assert!(looks_like_singer("五月天"));
        assert!(!looks_like_singer("晴天"));
        assert!(!looks_like_singer("现场"));
        assert!(!looks_like_singer("怅然若"));
        assert!(!looks_like_singer("从前从前有个人爱你很久"));
    }
}
