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
    "一次听到过瘾",
    "精选",
    "合辑",
    "混剪",
    "整合",
    "最全",
    "多现场",
    "多视角",
];

const LIVE_MARKERS: &[&str] = &["现场", "演唱会", "音乐会", "大合唱"];

const QUERY_STOPWORDS: &[&str] = &[
    "live", "现场", "演唱会", "歌曲", "音乐", "mv", "完整版", "无损", "高音质",
];

const TITLE_NOISE: &[&str] = &[
    "hi-res",
    "hires",
    "无损音质",
    "最高音质",
    "音质增强",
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
    "官方版",
    "官方",
    "demo",
    "mtv",
    "国语",
    "粤语",
    "竖屏",
    "专辑版",
    "宝丽金原版",
    "宝丽金",
    " ld",
    "修复版",
    "修复",
    "修復",
    "蓝光",
    "藍光",
    "歌词重制",
    "歌词版",
    "动态歌词",
    "完整版",
    "纯享完整版",
    "纯享版",
    "纯享",
    "重混音版本",
    "重混音",
    "vhs",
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
    "动态鼓谱",
    "鼓谱",
    "琴谱",
    "字幕",
    "繁体",
    "无水印",
    "超清",
    "画质",
    "收藏级",
    "伴奏版",
    "高清",
    "hi",
    "res",
    "加速版",
    "加速",
    "抖音",
    "卡拉ok",
    "karaoke",
    "字幕版",
    "dj版",
    "dj",
    "贝斯谱",
    "吉他谱",
    "钢琴谱",
    "简谱",
    "视频背景",
    "特别版",
    "简体",
    "remix",
    "ver.",
    "ver",
    "lars",
    "三专",
    "四专",
    "四专经典",
    "百万级装备试听",
    "百万级装备",
    "试听",
    "中英字幕",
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
    "dj",
    "排版",
];

/// Common Chinese surnames used to judge 2-3 character singer names.
const COMMON_SURNAMES: &str = "\
王李张刘陈杨黄赵周吴徐孙马朱胡郭何高林罗郑梁谢宋唐许韩冯邓曹彭曾肖萧田董袁潘于蒋蔡余杜叶程苏魏吕丁任沈姚卢姜崔钟谭陆汪范金石廖贾夏韦付方白邹孟熊秦邱江尹薛闫段雷侯龙史陶黎贺顾毛郝龚邵万钱严覃武戴莫孔向汤常温康施文牛樊葛邢安齐易乔伍庞颜倪庄聂章鲁岳翟殷詹申耿关兰焦俞左柳甘祝包宁尚符舒阮柯纪梅童凌毕单季裴霍涂成苗谷盛曲翁冉骆蓝路游辛靳管柴蒙鲍华喻祁蒲房滕屈饶解牟艾尤阳时穆农司卓古吉缪简车项连芦麦褚娄窦戚岑景党宫费卜冷晏席卫米柏宗瞿桂全佟应臧闵苟邬边卞姬师和仇栾隋商刁沙荣巫寇桑郎甄丛仲虞敖巩明佘池查麻苑迟邝那刀阿朴金云鹿郁羽容张劉陳楊黃趙吳孫馬羅鄭謝許馮鄧蕭盧鍾譚陸萬錢嚴單於葉餘蘇閆薑顧龔聶魯嶽歐陽";

const TRAD_TO_SIMP: &[(char, char)] = &[
    ('劉', '刘'), ('陳', '陈'), ('張', '张'), ('華', '华'), ('蕭', '萧'), ('鄧', '邓'),
    ('傑', '杰'), ('倫', '伦'), ('謙', '谦'), ('榮', '荣'), ('孫', '孙'), ('靜', '静'),
    ('瑩', '莹'), ('蘇', '苏'), ('綠', '绿'), ('學', '学'), ('許', '许'), ('騰', '腾'),
    ('楊', '杨'), ('國', '国'), ('後', '后'), ('與', '与'), ('為', '为'), ('無', '无'),
    ('愛', '爱'), ('說', '说'), ('還', '还'), ('這', '这'), ('來', '来'), ('時', '时'),
    ('會', '会'), ('對', '对'), ('開', '开'), ('關', '关'), ('東', '东'), ('樂', '乐'),
    ('風', '风'), ('雲', '云'), ('龍', '龙'), ('萬', '万'), ('裡', '里'), ('裏', '里'),
    ('臺', '台'), ('灣', '湾'), ('廣', '广'), ('東', '东'), ('門', '门'), ('們', '们'),
    ('飛', '飞'), ('兒', '儿'), ('團', '团'), ('軒', '轩'), ('遊', '游'), ('記', '记'),
    ('專', '专'),
];

const PLACE_OR_EVENT_PREFIXES: &[&str] = &[
    "西安", "香港", "台北", "北京", "上海", "广州", "深圳", "南京", "杭州", "成都",
    "重庆", "武汉", "苏州", "澳门", "台湾", "巡回", "巡演", "演唱会", "现场", "世界",
    "鸟巢", "红馆", "贵阳", "厦门",
];

/// City names that are also real song titles and should survive singer-only search.
const CITY_SONG_TITLES: &[&str] = &["成都"];

const LEFTOVER_PLACE_TITLES: &[&str] = &[
    "重庆", "贵阳", "西安", "香港", "台北", "厦门", "广州", "深圳", "武汉", "苏州",
    "澳门", "巡回", "现场", "鸟巢", "红馆", "哈尔滨", "南京", "杭州", "北京", "上海",
    "宁波", "花莲", "高雄", "成都站", "圣保罗",
];

/// Signature songs that Bilibili uploads often tag with the wrong singer.
const KNOWN_SONG_OWNERS: &[(&str, &str)] = &[
    ("我不难过", "孙燕姿"),
    ("笑忘书", "王菲"),
    ("爱我还是他", "陶喆"),
    ("流年", "王菲"),
    ("给我一首歌的时间", "周杰伦"),
    ("修炼爱情", "林俊杰"),
    ("晴天", "周杰伦"),
    ("青花瓷", "周杰伦"),
    ("演员", "薛之谦"),
    ("泡沫", "邓紫棋"),
    ("后来", "刘若英"),
    ("童话", "光良"),
    ("十年", "陈奕迅"),
    ("富士山下", "陈奕迅"),
    ("红日", "李克勤"),
    ("吻别", "张学友"),
    ("甜蜜蜜", "邓丽君"),
    ("月亮代表我的心", "邓丽君"),
    ("起风了", "买辣椒也用券"),
    ("不能说的秘密", "周杰伦"),
    ("美人鱼", "周杰伦"),
    ("夜空中最亮的星", "逃跑计划"),
    ("说爱你", "蔡依林"),
    ("刻在我心底的名字", "卢广仲"),
    ("uptown funk", "Bruno Mars"),
    ("apt", "Bruno Mars"),
    ("billie jean", "Michael Jackson"),
    ("不为谁而作的歌", "林俊杰"),
    ("love the way you lie", "Eminem"),
    ("die with a smile", "Lady Gaga"),
    ("something just like this", "Coldplay"),
    ("my universe", "Coldplay"),
    ("poker face", "Lady Gaga"),
    ("don't look back in anger", "Oasis"),
    ("hips don't lie", "Shakira"),
    ("hips don’t lie", "Shakira"),
    ("never enough", "Loren Allred"),
    ("fast love", "George Michael"),
    ("心雨", "毛宁"),
    ("there's nothing holding me back", "Shawn Mendes"),
    ("there’s nothing holding me back", "Shawn Mendes"),
];

const COMPOUND_SURNAMES: &[&str] = &[
    "欧阳", "司马", "上官", "诸葛", "司徒", "夏侯", "东方", "皇甫", "尉迟", "公孙",
    "慕容", "长孙", "宇文", "司空", "端木", "独孤",
];

const KNOWN_SINGERS: &[&str] = &[
    "光良", "刀郎", "阿杜", "阿桑", "那英", "黄子弘凡", "宝石Gem", "Tank", "A-Lin",
];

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
    "羽泉",
    "BY2",
    "南征北战",
    "南征北战NZBZ",
    "飞儿乐团",
    "F.I.R.",
    "F.I.R.飞儿乐团",
    "时代少年团",
    "S.H.E",
    "BEYOND",
];

const SINGER_ALIASES: &[&[&str]] = &[
    &["南征北战nzbz", "南征北战"],
    &["f.i.r.飞儿乐团", "飞儿乐团", "f.i.r.", "f.i.r", "fir"],
    &["宝石gem"],
    &["by2"],
    &["时代少年团"],
    &["s.h.e"],
    &["beyond"],
    &["tank"],
    &["a-lin", "alin"],
    &["蔡依林", "jolin", "jolin tsai"],
];

/// Mainstream English singers and the aliases Bilibili uploads actually use.
const ENGLISH_SINGERS: &[(&str, &[&str])] = &[
    ("Taylor Swift", &["taylor swift", "taylorswift", "泰勒斯威夫特", "泰勒·斯威夫特", "霉霉"]),
    ("Adele", &["adele", "阿黛尔"]),
    ("Ed Sheeran", &["ed sheeran", "edsheeran", "黄老板", "艾德希兰"]),
    ("Bruno Mars", &["bruno mars", "brunomars", "布鲁诺马尔斯"]),
    ("Billie Eilish", &["billie eilish", "billieeilish", "碧梨"]),
    ("The Weeknd", &["the weeknd", "weeknd", "theweeknd", "威肯"]),
    ("Coldplay", &["coldplay", "酷玩乐队", "酷玩"]),
    ("Beyonce", &["beyonce", "beyoncé", "碧昂丝", "碧昂斯"]),
    ("Lady Gaga", &["lady gaga", "ladygaga", "嘎嘎小姐"]),
    ("Eminem", &["eminem", "埃米纳姆"]),
    ("Ariana Grande", &["ariana grande", "arianagrande", "爱莉安娜"]),
    ("Justin Bieber", &["justin bieber", "justinbieber", "贾斯汀比伯"]),
    ("Rihanna", &["rihanna", "蕾哈娜"]),
    ("Drake", &["drake"]),
    ("Katy Perry", &["katy perry", "katyperry", "凯蒂佩里"]),
    ("Shawn Mendes", &["shawn mendes", "shawnmendes"]),
    ("Dua Lipa", &["dua lipa", "dualipa"]),
    ("Olivia Rodrigo", &["olivia rodrigo", "oliviarodrigo"]),
    ("Harry Styles", &["harry styles", "harrystyles"]),
    ("Sam Smith", &["sam smith", "samsmith"]),
    ("Imagine Dragons", &["imagine dragons", "imaginedragons", "梦龙乐队", "梦龙"]),
    ("Maroon 5", &["maroon 5", "maroon5", "魔力红"]),
    ("Linkin Park", &["linkin park", "linkinpark", "林肯公园"]),
    ("Green Day", &["green day", "greenday"]),
    ("Queen", &["queen"]),
    ("Michael Jackson", &["michael jackson", "michaeljackson", "迈克尔杰克逊"]),
    ("Westlife", &["westlife", "西城男孩"]),
    ("Backstreet Boys", &["backstreet boys", "backstreetboys", "后街男孩"]),
    ("OneRepublic", &["onerepublic", "one republic"]),
    ("Charlie Puth", &["charlie puth", "charlieputh"]),
    ("Sia", &["sia"]),
    ("ROSÉ", &["rosé", "rose", "朴彩英"]),
    ("BTS", &["bts"]),
    ("The Chainsmokers", &["the chainsmokers", "chainsmokers"]),
    ("Nicki Minaj", &["nicki minaj", "nickiminaj"]),
    ("Daft Punk", &["daft punk", "daftpunk"]),
    ("Tim McGraw", &["tim mcgraw", "timmcgraw"]),
    ("Anderson .Paak", &["anderson .paak", "anderson paak", ".paak"]),
    ("Mark Ronson", &["mark ronson", "markronson"]),
    ("Avicii", &["avicii"]),
    ("JID", &["jid"]),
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
    } else if let Some(parsed) = parse_bracket_song_title(&raw, hint) {
        parsed
    } else {
        let working = strip_bracket_tags(&strip_event_brackets(&raw));
        if let Some(parsed) = parse_dash_title(&working, hint) {
            parsed
        } else if let Some(parsed) = parse_leading_artist(&working, hint) {
            parsed
        } else if let Some(parsed) = parse_embedded_singer_title(&working, hint) {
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

    if !names_match(&artist, hint) && format_collab_singers(&artist).is_none() {
        artist = refine_artist(&artist);
    }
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

    title = strip_title_noise(&title);
    title = strip_show_prefix(&title);
    title = strip_slash_tail(&title);
    title = clean_collab_dash_title(&title);
    title = collapse_ws(&title)
        .trim_matches(|ch| {
            matches!(
                ch,
                '【' | '】' | '[' | ']' | '「' | '」' | '『' | '』' | '«' | '»' | '～' | '~' | '@'
                    | '.' | '．' | '♪' | '"' | '“' | '”' | '\''
            )
        })
        .to_string();
    title = collapse_ws(&title.replace(['[', ']', '【', '】'], " "));
    title = title
        .trim_matches(|ch: char| ch.is_whitespace() || matches!(ch, '.' | '．' | '♪'))
        .to_string();
    artist = collapse_ws(&artist)
        .trim_matches(|ch| matches!(ch, '【' | '】' | '[' | ']' | '「' | '」' | '丨' | '|'))
        .to_string();
    if !names_match(&artist, hint) && format_collab_singers(&artist).is_none() {
        if let Some(extracted) = extract_singer(&artist) {
            artist = extracted;
        }
    }
    if !looks_like_singer(&artist) && !names_match(&artist, hint) {
        artist = hint.to_string();
    }
    if title.to_ascii_lowercase().ends_with("live") && !title.to_ascii_lowercase().ends_with(" live")
    {
        let cut = title.len() - 4;
        title = format!("{} Live", title[..cut].trim());
    }
    if is_live && !title.to_ascii_lowercase().ends_with(" live") {
        title = format!("{title} Live");
    }
    title = collapse_internal_live(&title);
    title = strip_english_title_tail(&title);
    title = clean_english_display_title(&title);
    if let Some(collab) = format_collab_singers(&artist) {
        artist = collab;
    }
    if let Some(collab) = english_collab_from_text(&raw) {
        artist = collab;
    }
    artist = dedup_collab_artist(&artist);
    if let Some(full) = english_singer_in_text(&raw) {
        if artist_is_english_fragment(&artist, full) || known_english_singer(&artist).is_some() {
            artist = full.to_string();
        }
        let stripped = strip_english_singer_from_title(&title, full);
        if !stripped.is_empty() && stripped != title {
            title = stripped;
        }
        title = clean_english_display_title(&title);
    }
    if let Some(swapped) = swap_english_song_and_singer(&title, &artist) {
        title = swapped.0;
        artist = swapped.1;
    }

    SongDisplay {
        title,
        artist,
        is_live,
    }
}

fn collapse_internal_live(title: &str) -> String {
    let live = title.to_ascii_lowercase().ends_with(" live");
    let core = display_title_core(title);
    let cleaned = core
        .split(" Live")
        .next()
        .unwrap_or(core)
        .split(" live")
        .next()
        .unwrap_or(core)
        .trim();
    if cleaned.is_empty() {
        return title.to_string();
    }
    if live {
        format!("{cleaned} Live")
    } else {
        cleaned.to_string()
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
    if track.title.contains('+') || track.title.contains('＋') {
        return true;
    }
    if is_song_mashup_title(&track.title) {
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
    if let Some((singer, songs)) = split_english_singer_query(keyword) {
        tracks.retain(|track| {
            let hay = format!("{} {}", track.title, track.artist.name);
            english_hay_has_singer(&hay, singer)
                && songs.iter().all(|song| {
                    fold_latin(&hay).to_lowercase().contains(&song.to_lowercase())
                })
        });
        return;
    }
    let tokens = query_tokens(keyword);
    if tokens.is_empty() {
        return;
    }
    tracks.retain(|track| track_matches_tokens(track, &tokens));
}

/// After display cleaning, keep hits whose singer still matches the queried artist.
pub fn retain_display_singer_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let (singers, _) = query_roles(keyword);
    if singers.is_empty() {
        return;
    }
    tracks.retain(|track| {
        let hay = fold_zh(&format!("{} {}", track.title, track.artist.name)).to_lowercase();
        singers.iter().any(|singer| {
            hay_has_singer_or_token(&hay, singer) || english_hay_has_singer(&hay, singer)
        })
    });
}

/// Drop search hits whose raw title looks like a tutorial, score, or clickbait.
pub fn retain_song_like_raw_tracks(tracks: &mut Vec<Track>) {
    tracks.retain(|track| {
        let lower = track.title.to_ascii_lowercase();
        ![
            "直播", "教程", "教学", "入门", "鼓谱", "琴谱", "弹唱", "幕后", "音高", "指弹",
            "加速", "抖音", "karaoke", "卡拉ok", "卡拉OK", "贝斯谱", "吉他谱", "钢琴谱",
            "简谱", "光遇", "reaction", "混剪", "买断谱", "sky studio", "钢琴课", "曲谱",
            "乐评", "盘点", "大碟", "上线", "锐评", "点评", "解析",
            "花絮", "练习室", "古早", "大尺度", "磁带", "卡座",
            "示范", "饭拍", "直拍", "短剧", "钢伴",
            "片段", "未播", "大本营", "商演", "名场面", "持更", "试听", "考古",
            "又火了", "一听前奏", "suno",
            "talk", "混音", "第一排", "颁奖", "頒獎", "典礼", "典禮", "搜查线", "focus",
            "vs", "更喜欢谁", "友好向",
            "小品", "一首歌回顾", "职业生涯", "live show", "真正顶级", "北美必吃榜",
            "侧拍", "小提琴", "violin", "萨拉萨蒂", "bootleg", "pop mix", "remix",
            "熟肉", "硬广", "格莱美", "劲歌热舞", "fanmade", "visualiser",
            "closed captioned", "slowed", "reverb", "mashup", "prores",
            "发布新歌", "欧美风", "混搭", "收藏向", "新装备", "新专", "vlog",
            "暴力演绎", "大妈",
        ]
        .iter()
        .any(|word| track.title.contains(word) || lower.contains(word))
            && !is_ai_generated_title(&track.title)
            && !is_ai_generated_title(&track.artist.name)
    });
}

/// When the query names a singer, drop covers and AI stand-ins of that singer.
pub fn retain_original_performance_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let (singers, _) = query_roles(keyword);
    if singers.is_empty() {
        return;
    }
    tracks.retain(|track| {
        let lower = track.title.to_ascii_lowercase();
        !lower.contains("cover") && !track.title.contains("翻唱")
    });
}

/// When searching a singer, drop famous songs that belong to someone else
/// unless the raw title is a collab that also names the real owner.
pub fn retain_original_song_owner_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let (singers, _) = query_roles(keyword);
    if singers.is_empty() {
        return;
    }
    tracks.retain(|track| {
        let parsed = parse_song_display(&track.title, &track.artist.name);
        let song = display_title_core(&parsed.title);
        let Some(owner) = known_song_owner(song) else {
            return true;
        };
        singers
            .iter()
            .any(|singer| song_owner_allows(song, owner, singer, &track.title))
    });
}

/// Drop covers whose raw title names a different original singer.
pub fn retain_original_singer_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let (singers, _) = query_roles(keyword);
    if singers.is_empty() {
        return;
    }
    tracks.retain(|track| {
        let Some(after) = track.title.split("原唱").nth(1) else {
            return true;
        };
        singers
            .iter()
            .any(|singer| hay_has_singer_or_token(after, singer))
    });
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
    if !title.chars().any(|ch| ch.is_alphanumeric()) {
        return false;
    }
    if title.chars().any(|ch| {
        matches!(
            ch,
            '！' | '!' | '？' | '?' | '，' | ',' | '。' | '～' | '~'
        )
    }) {
        return false;
    }
    if title.chars().count() > english_title_limit(title) {
        return false;
    }
    if title.chars().count() > 8 && title.contains('唱') {
        return false;
    }
    if title.chars().any(|ch| ch.is_ascii_digit()) {
        return false;
    }
    if title.contains('+')
        || title.contains('＋')
        || title.contains('*')
        || title.contains('［')
        || title.contains('］')
        || title.contains('：')
        || title.contains(':')
        || title.contains('、')
        || title.contains("- &")
        || title.contains("-&")
        || title.starts_with('的')
        || title.starts_with('之')
        || title.contains("出演")
        || title.contains("开场")
        || title.contains("最好听")
        || title.contains("完整")
        || title.contains("官方版")
        || title.to_ascii_lowercase().contains("official")
        || title.contains("播放指數")
        || title.contains("播放指数")
        || title.contains("花絮")
        || title.contains("练习室")
        || title.contains("出品")
        || title.contains("视频")
        || title.contains("推荐")
        || title.contains("热门")
        || title.contains("示范")
        || title.contains("独奏")
        || title.contains("尾奏")
        || title.contains("口风琴")
        || title.contains("钢伴")
        || title.contains("磁带")
        || title.contains("卡座")
        || title.contains("饭拍")
        || title.contains("直拍")
        || title.contains("短剧")
        || title.contains("很猛")
        || title.contains("这方面")
        || title.contains("音乐站")
        || title.contains("音樂站")
        || title.contains("音乐缘")
        || title.contains("出道")
        || title.contains("纯人声")
        || title.contains("原声")
        || title.contains("厦门场")
        || title.contains("现场")
        || title.contains("晚会")
        || title.contains("我想和你唱")
        || title.to_ascii_lowercase().contains("vcr")
        || title.to_ascii_lowercase().contains("solo")
        || title.to_ascii_lowercase().contains("feat")
        || title.to_ascii_lowercase().contains("vhs")
        || title.contains("入坑")
        || title.contains("自用")
        || title.contains("重混音")
        || title.contains('#')
        || title.contains("片段")
        || title.contains("商演")
        || title.contains("名场面")
        || title.contains("持更")
        || title.contains("试听")
        || title.contains("广音")
        || title.contains("同一首歌")
        || title.contains("音效")
        || title.to_ascii_lowercase().contains("mtv")
        || title.to_ascii_lowercase().contains("tvb")
        || title.to_ascii_lowercase().contains("demo")
        || title.to_ascii_lowercase().contains("cut")
        || title.contains("环版")
        || title.contains("合作系列")
        || title.contains("大合体")
        || title.contains("歌曲")
        || title.contains("晚点再")
        || title.contains("音乐汇")
        || title.contains("双机位")
        || title.contains("空耳")
        || title.contains("很痛苦")
        || title.contains("初心依旧")
        || title.contains("疯批")
        || title.contains('“')
        || title.contains('”')
        || has_glued_pinyin(title)
        || is_spaced_lyric_title(title)
        || title.contains("至今难忘")
        || title.contains("最强")
        || title.eq_ignore_ascii_case("talk")
        || title.eq_ignore_ascii_case("aaa")
        || title.eq_ignore_ascii_case("vs")
        || title.eq_ignore_ascii_case("中英")
        || title.eq_ignore_ascii_case("live show")
        || title.to_ascii_lowercase().ends_with(" 中英")
        || title.contains('"')
        || title.to_ascii_lowercase().contains("mix")
        || title.to_ascii_lowercase().contains("bootleg")
        || title.contains("演唱会")
        || title.contains("音乐会")
        || title.contains("小品")
        || title.contains("必吃榜")
        || title.contains("真正顶级")
    {
        return false;
    }
    if title_is_other_performer(title) {
        return false;
    }
    if LEFTOVER_PLACE_TITLES.contains(&title) && !CITY_SONG_TITLES.contains(&title) {
        return false;
    }
    if title.chars().count() <= 6
        && (title.ends_with('场') || title.ends_with('站') || title.ends_with('場'))
        && !CITY_SONG_TITLES.contains(&title)
    {
        return false;
    }
    if matches!(
        title,
        "爆了" | "了" | "天赐的声音" | "唱作人" | "音你而来" | "我是歌手" | "我想和你唱"
    ) {
        return false;
    }
    if title.chars().count() == 6 && title.chars().all(is_cjk) {
        let left: String = title.chars().take(3).collect();
        let right: String = title.chars().skip(3).collect();
        if looks_like_chinese_singer(&left) && looks_like_chinese_singer(&right) {
            return false;
        }
    }
    if matches!(
        title,
        "版" | "安" | "西安" | "香港" | "斥学员" | "纯净典藏版" | "惊艳演绎"
            | "传点自己爱听的" | "非常好听的歌" | "冷门好歌" | "吉他独奏" | "SHEN"
            | "和声放大" | "忘词" | "吃还是要吃一点的" | "要死就死在" | "原版"
            | "压轴表演" | "现场直拍" | "回归单曲" | "双语" | "中英" | "中字"
            | "熟肉" | "早期" | "降调男版" | "硬广" | "格莱美" | "保密协议" | "美哭"
            | "最喜欢的版本" | "好听到哭" | "高音公主" | "极致" | "欧美风音乐"
            | "早年劲歌热舞表演" | "辣妹舞曲" | "情人节首播" | "中文" | "组"
            | "黄氏铁手" | "这辈子都不可能" | "同类之鸟" | "音源"
            | "Hosea" | "hosea" | "圣徒" | "回声" | "新装备" | "新专最佳"
            | "高 收藏向" | "收藏向" | "神级混搭" | "混搭" | "phonephone"
            | "张兵男孩" | "CCTV" | "cctv" | "Spotify" | "spotify"
            | "Apple Music" | "apple music" | "Born" | "MEDLEY" | "medley"
    ) {
        return false;
    }
    if title.contains("收藏向")
        || title.contains("混搭")
        || title.contains("新装备")
        || title.contains("新专")
        || title.contains("暴力演绎")
        || title.contains("大妈")
        || title.to_ascii_lowercase().contains("vlog")
        || title.to_ascii_lowercase().contains("spotify")
        || title.to_ascii_lowercase().contains("freestyle")
        || title.eq_ignore_ascii_case("apple music")
        || title.starts_with('\'')
        || title.starts_with('’')
        || title.to_ascii_lowercase().ends_with(" the")
        || title.contains("节奏小球")
        || title.contains("萨克斯")
        || title.contains("马丁吉他")
        || title.contains('谱')
        || title.to_ascii_lowercase().ends_with("version")
        || title.to_ascii_lowercase().contains("prd by")
        || title.to_ascii_lowercase().starts_with("x ")
    {
        return false;
    }
    if is_english_leftover_title(title) {
        return false;
    }
    let lower = title.to_ascii_lowercase();
    ![
        "直播", "教程", "教学", "入门", "鼓谱", "琴谱", "弹唱", "幕后", "音高", "加速",
        "抖音", "karaoke", "卡拉ok", "贝斯谱", "吉他谱", "钢琴谱", "简谱", "dj", "排版",
        "考古", "舞美", "推介", "钢琴课", "曲谱", "乐评", "盘点",
    ]
    .iter()
    .any(|word| title.contains(word) || lower.contains(word))
}

/// After display cleaning, keep hits whose song token still appears as its own title.
pub fn retain_display_song_matches(tracks: &mut Vec<Track>, keyword: &str) {
    let (_, songs) = query_roles(keyword);
    let songs: Vec<String> = songs
        .into_iter()
        .filter(|token| {
            !TITLE_NOISE.iter().any(|noise| *noise == token)
                && !COMPILATION_KEYWORDS.iter().any(|word| *word == token)
        })
        .collect();
    if songs.is_empty() {
        return;
    }
    let phrase = songs.join(" ");
    tracks.retain(|track| {
        let title = display_title_core(&track.title).to_lowercase();
        if songs.len() > 1 && phrase.chars().any(|ch| ch.is_ascii_alphabetic()) {
            title == phrase || title.contains(&phrase)
        } else {
            songs
                .iter()
                .any(|song| title_has_independent_token(&track.title, song))
        }
    });
}

/// Use the search query to swap reversed song/singer and trim dirty artist suffixes.
pub fn refine_display_with_query(tracks: &mut [Track], keyword: &str) {
    let (singers, songs) = query_roles(keyword);

    for track in tracks.iter_mut() {
        let title_core = display_title_core(&track.title).to_lowercase();
        let artist = track.artist.name.to_lowercase();
        if singers.iter().any(|singer| title_core == *singer)
            && songs.iter().any(|song| artist == *song)
        {
            let live = track.title.ends_with(" Live");
            track.title = if live {
                format!("{} Live", track.artist.name)
            } else {
                track.artist.name.clone()
            };
            track.artist.name = title_core;
            if let Some(singer) = singers.iter().find(|singer| track.artist.name == **singer) {
                track.artist.name = singer.clone();
            }
        }
        if format_collab_singers(&track.artist.name).is_some() {
            if let Some(singer) = singers.iter().find(|singer| known_english_singer(singer).is_some())
            {
                track.artist.name = expand_english_collab(&track.artist.name, singer);
            }
            continue;
        }
        if let Some(singer) = singers.iter().find(|singer| known_english_singer(singer).is_some()) {
            let canonical = known_english_singer(singer).unwrap_or(singer);
            if known_english_singer(&track.artist.name).is_none() {
                track.artist.name = canonical.to_string();
            }
        }
        if let Some(singer) = singers.iter().find(|singer| {
            artist_is_english_fragment(&track.artist.name, singer)
                || known_english_singer(&track.artist.name)
                    .is_some_and(|known| names_match(known, singer) || known.eq_ignore_ascii_case(singer))
        }) {
            track.artist.name = display_performer(singer, keyword);
            continue;
        }
        if let Some(singer) = singers.iter().find(|singer| {
            let artist = fold_zh(&track.artist.name).to_lowercase();
            let wanted = fold_zh(singer).to_lowercase();
            artist.contains(&wanted) && artist != wanted
        }) {
            track.artist.name = display_performer(singer, keyword);
        } else if let Some(singer) = singers.iter().find(|singer| {
            let artist = fold_zh(&track.artist.name).to_lowercase();
            singer_aliases(singer).iter().any(|alias| artist == *alias)
                || fold_zh(&track.artist.name).eq_ignore_ascii_case(&fold_zh(singer))
        }) {
            track.artist.name = display_performer(singer, keyword);
        }
    }

    if songs.is_empty() {
        for track in tracks.iter_mut() {
            let title_core = display_title_core(&track.title).to_lowercase();
            if singers.iter().any(|singer| {
                title_core == fold_latin(singer).to_lowercase()
                    || known_english_singer(&title_core)
                        .is_some_and(|known| known.eq_ignore_ascii_case(singer))
            }) && looks_like_english_song(&track.artist.name)
            {
                let live = track.title.ends_with(" Live") || track.artist.name.to_ascii_lowercase().ends_with(" live");
                let song = display_title_core(&track.artist.name).to_string();
                track.artist.name = display_performer(&title_core, keyword);
                track.title = if live { format!("{song} Live") } else { song };
            }
        }
    }
}

/// Drop clips and duration outliers that are unlikely to be the same song.
pub fn retain_search_durations(tracks: &mut Vec<Track>) {
    const MIN_SONG_SECS: u64 = 90;
    tracks.retain(|track| track.duration_secs == 0 || track.duration_secs >= MIN_SONG_SECS);

    let mut groups: std::collections::HashMap<String, Vec<u64>> = std::collections::HashMap::new();
    for track in tracks.iter() {
        if track.duration_secs == 0 {
            continue;
        }
        groups
            .entry(display_title_core(&track.title).to_lowercase())
            .or_default()
            .push(track.duration_secs);
    }
    let medians: std::collections::HashMap<String, u64> = groups
        .into_iter()
        .filter(|(_, durations)| durations.len() >= 3)
        .map(|(title, mut durations)| {
            durations.sort_unstable();
            (title, durations[durations.len() / 2])
        })
        .collect();
    if medians.is_empty() {
        return;
    }
    tracks.retain(|track| {
        if track.duration_secs == 0 {
            return true;
        }
        let Some(median) = medians.get(&display_title_core(&track.title).to_lowercase()) else {
            return true;
        };
        track.duration_secs * 5 >= median * 3 && track.duration_secs * 5 <= median * 8
    });
}

/// Keep the first upload of the same cleaned song, singer, and live flag.
pub fn dedupe_display_songs(tracks: &mut Vec<Track>) {
    let mut seen = std::collections::HashSet::new();
    tracks.retain(|track| seen.insert(display_song_key(track)));
}

fn display_song_key(track: &Track) -> String {
    let live = track.title.ends_with(" Live");
    let compact: String = fold_zh(display_title_core(&track.title))
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect();
    let artist = fold_zh(&track.artist.name).to_lowercase();
    format!("{compact}|{artist}|{live}")
}

/// For a signature song, drop extra singer names that are not the owner or a featured partner.
pub fn rewrite_known_owner_artist(tracks: &mut [Track]) {
    for track in tracks.iter_mut() {
        if !track.artist.name.contains('&') && !track.artist.name.contains('＆') {
            continue;
        }
        let Some(owner) = known_song_owner(display_title_core(&track.title)) else {
            continue;
        };
        let artist = fold_zh(&track.artist.name).to_lowercase();
        let mut names = vec![owner.to_string()];
        for partner in featured_partners(display_title_core(&track.title)) {
            let folded = fold_zh(partner).to_lowercase();
            if artist.contains(&folded) || english_hay_has_singer(&artist, partner) {
                names.push((*partner).to_string());
            }
        }
        track.artist.name = names.join(" & ");
    }
}

fn featured_partners(song: &str) -> &'static [&'static str] {
    match fold_zh(song).to_lowercase().as_str() {
        "给我一首歌的时间" => &["蔡依林"],
        "die with a smile" => &["Bruno Mars"],
        "love the way you lie" => &["Rihanna"],
        "apt" => &["ROSÉ"],
        "something just like this" => &["The Chainsmokers"],
        "my universe" => &["BTS"],
        "uptown funk" => &["Mark Ronson"],
        _ => &[],
    }
}

/// Drop singer-only search hits whose cleaned title is just the artist name.
pub fn retain_display_not_just_singer(tracks: &mut Vec<Track>, keyword: &str) {
    let (singers, _) = query_roles(keyword);
    if singers.is_empty() {
        return;
    }
    let (_, songs) = query_roles(keyword);
    tracks.retain(|track| {
        let title = fold_zh(display_title_core(&track.title)).to_lowercase();
        if singers.iter().any(|singer| {
            singer_aliases(singer)
                .iter()
                .any(|alias| title == *alias)
        }) {
            return false;
        }
        if songs.is_empty()
            && singers.iter().any(|singer| {
                singer_aliases(singer)
                    .iter()
                    .any(|alias| title.contains(alias))
                    || known_english_singer(singer).is_some_and(|known| {
                        known
                            .split_whitespace()
                            .next()
                            .is_some_and(|first| title == first.to_lowercase())
                    })
            })
        {
            return false;
        }
        true
    });
}

fn query_roles(keyword: &str) -> (Vec<String>, Vec<String>) {
    if let Some((singer, songs)) = split_english_singer_query(keyword) {
        return (vec![singer.to_lowercase()], songs);
    }
    let tokens = query_tokens(keyword);
    let strong_singers: Vec<String> = tokens
        .iter()
        .filter(|token| is_strong_singer_token(token))
        .cloned()
        .collect();
    if tokens.len() >= 2 && !strong_singers.is_empty() {
        let songs = tokens
            .into_iter()
            .filter(|token| !strong_singers.iter().any(|singer| singer == token))
            .collect();
        return (strong_singers, songs);
    }
    let singers: Vec<String> = tokens
        .iter()
        .filter(|token| is_singer_token(token))
        .cloned()
        .collect();
    let songs = tokens
        .into_iter()
        .filter(|token| !singers.iter().any(|singer| singer == token))
        .collect();
    (singers, songs)
}

fn is_strong_singer_token(token: &str) -> bool {
    is_known_performer(token)
        || (token.chars().count() >= 3 && looks_like_chinese_singer(token))
        || COMPOUND_SURNAMES
            .iter()
            .any(|surname| token.starts_with(surname) && token.chars().count() == 4)
}

fn is_singer_token(token: &str) -> bool {
    is_strong_singer_token(token) || looks_like_singer(token)
}

fn display_title_core(title: &str) -> &str {
    title.strip_suffix(" Live").unwrap_or(title).trim()
}

fn title_has_independent_token(title: &str, token: &str) -> bool {
    display_title_core(title).eq_ignore_ascii_case(token)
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
        || (lower.ends_with("live") && !lower.ends_with("live album"))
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
    } else if text.contains('『') {
        ('『', '』')
    } else {
        return None;
    };
    let start = text.find(open)?;
    let after_open = start + open.len_utf8();
    let rel_close = text[after_open..].find(close)?;
    let end = after_open + rel_close;
    let inner = text[after_open..end].trim();
    if open == '「'
        && (is_live_title(inner)
            || inner.chars().any(|ch| ch.is_ascii_digit())
            || inner.chars().count() > 8
            || inner.contains(' '))
    {
        return None;
    }
    let after = text[end + close.len_utf8()..].trim();
    if is_soundtrack_label(after) {
        return parse_soundtrack_title(text, start, hint);
    }

    let title = strip_title_noise(inner);
    if title.is_empty() {
        return None;
    }

    let before_text = strip_title_noise(&strip_bracket_tags(&text[..start]));
    let before = extract_singer_from(&before_text, true).unwrap_or_default();
    let after_artist = extract_singer_from(after, false).unwrap_or_default();
    let event_artist = artist_from_event_brackets(text);
    let collab = format_collab_singers(&before_text)
        .or_else(|| format_collab_singers(text))
        .unwrap_or_default();

    let known = known_performer_in_text(text).unwrap_or_default();
    let artist = [
        collab.as_str(),
        before.as_str(),
        after_artist.as_str(),
        event_artist.as_str(),
        known.as_str(),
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

fn parse_bracket_song_title(text: &str, hint: &str) -> Option<(String, String)> {
    let trimmed = text.trim();
    let (song, rest) = if let Some(inner) = trimmed.strip_prefix('【').and_then(|s| s.split_once('】')) {
        (inner.0.trim(), inner.1.trim())
    } else if let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.split_once(']')) {
        (inner.0.trim(), inner.1.trim())
    } else {
        return None;
    };
    if song.is_empty()
        || song.chars().count() > 8
        || !song.chars().all(is_cjk)
        || looks_like_singer(song)
        || is_artist_junk(song)
        || song.contains("推荐")
        || song.contains("热门")
        || rest.contains('-')
        || rest.contains('—')
        || rest.contains('–')
    {
        return None;
    }
    let title = strip_title_noise(song);
    if title.is_empty() {
        return None;
    }
    let artist = extract_singer_from(rest, true)
        .or_else(|| extract_singer_from(hint, true))
        .unwrap_or_else(|| hint.to_string());
    Some((title, artist))
}

fn strip_event_brackets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '「' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '」') {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                if is_live_title(&inner)
                    || inner.chars().any(|ch| ch.is_ascii_digit())
                    || inner.chars().count() > 8
                    || inner.contains(' ')
                {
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
    if first.chars().all(is_cjk)
        && rest.chars().all(is_cjk)
        && looks_like_singer(&rest)
        && looks_like_singer(first)
        && rest.chars().count() > first.chars().count()
    {
        return Some((first.to_string(), rest));
    }
    if looks_like_singer(first) && (names_match(first, hint) || first.chars().all(is_cjk)) {
        return Some((rest, first.to_string()));
    }
    None
}

fn parse_embedded_singer_title(text: &str, hint: &str) -> Option<(String, String)> {
    let cleaned = strip_title_noise(&strip_bracket_tags(text));
    if cleaned.is_empty() {
        return None;
    }

    if let Some(singer) = extract_singer_from(&cleaned, true).filter(|name| {
        looks_like_chinese_singer(name) || is_known_performer(name)
    }) {
        let title = strip_title_noise(&cleaned.replace(&singer, " "));
        if !title.is_empty() && title != cleaned && title.chars().count() <= 12 {
            return Some((pick_song_token(&title), singer));
        }
        if looks_like_english_song(&title) {
            return Some((title, singer));
        }
        if let Some(song) = ascii_song_token(&cleaned) {
            return Some((song, singer));
        }
    }

    if let Some(singer) = known_performer_in_text(&cleaned)
        .or_else(|| english_singer_in_text(&cleaned).map(str::to_string))
        .or_else(|| leading_singer(&cleaned))
        .or_else(|| trailing_singer(&cleaned))
        .or_else(|| find_singer_in_text(&cleaned))
    {
        let title = strip_english_singer_from_title(&cleaned, &singer);
        if !title.is_empty() {
            let picked = pick_song_token(&title);
            if (is_clickbait_token(&picked) || picked.chars().count() > 12)
                && ascii_song_token(&cleaned).is_some()
            {
                return Some((ascii_song_token(&cleaned).unwrap(), singer));
            }
            return Some((picked, singer));
        }
    }

    let _ = hint;
    None
}

fn pick_song_token(text: &str) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut candidates: Vec<&str> = tokens
        .iter()
        .copied()
        .filter(|token| {
            let chars = token.chars().count();
            (1..=8).contains(&chars)
                && token.chars().all(is_cjk)
                && !looks_like_singer(token)
                && !is_artist_junk(token)
                && !is_clickbait_token(token)
        })
        .collect();
    candidates.sort_by_key(|token| token.chars().count());
    candidates.first().copied().unwrap_or(text).to_string()
}

fn is_clickbait_token(token: &str) -> bool {
    ["最强", "难忘", "开场", "最好", "感动", "时刻", "创新", "突破"]
        .iter()
        .any(|word| token.contains(word))
}

fn is_latin_song_char(ch: char) -> bool {
    ch == '\'' || ch.is_ascii_alphanumeric() || (ch.is_alphabetic() && !is_cjk(ch))
}

fn ascii_song_token(text: &str) -> Option<String> {
    text.split(|ch: char| !is_latin_song_char(ch))
        .find(|token| {
            let len = token.chars().count();
            (2..=16).contains(&len)
                && token.chars().any(|ch| ch.is_alphabetic())
                && token.chars().all(is_latin_song_char)
                && !matches!(
                    token.to_ascii_lowercase().as_str(),
                    "live" | "mv" | "ai" | "dj" | "ost" | "hd" | "hq" | "flac" | "talk" | "aaa"
                )
        })
        .map(ToOwned::to_owned)
}

fn is_song_mashup_title(title: &str) -> bool {
    title.matches(['x', 'X', '×']).count() >= 2
}

fn find_singer_in_text(text: &str) -> Option<String> {
    let mut run = String::new();
    let mut found = None;
    let flush = |run: &mut String, found: &mut Option<String>| {
        if run.is_empty() {
            return;
        }
        if looks_like_singer(run) {
            *found = Some(run.clone());
        }
        run.clear();
    };
    for ch in text.chars() {
        if is_cjk(ch) {
            run.push(ch);
        } else {
            flush(&mut run, &mut found);
            if found.is_some() && looks_like_singer(found.as_deref().unwrap_or("")) {
                return found;
            }
        }
    }
    flush(&mut run, &mut found);
    found.filter(|name| looks_like_singer(name))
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
        if names_match(&left, hint) {
            return Some((strip_title_noise(right_raw), left));
        }
        if names_match(&right, hint) {
            return Some((strip_title_noise(left_raw), right));
        }
        let left_len = left.chars().count();
        let right_len = right.chars().count();
        if left_len >= 3 && right_len <= 2 {
            return Some((strip_title_noise(right_raw), left));
        }
        if right_len >= 3 && left_len <= 2 {
            return Some((strip_title_noise(left_raw), right));
        }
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
    const SEPS: &[&str] = &[" - ", " — ", " – ", " —— ", "丨", "|", " -", "- ", "-", "—", "–", "/"];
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
        || is_known_performer(trimmed)
        || format_collab_singers(trimmed).is_some()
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
            | "hi"
            | "res"
            | "music"
            | "apple"
            | "top"
            | "studio"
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
    if trimmed.contains("推荐") {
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
        &strip_title_noise(text)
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
        looks_like_chinese_singer(token) || is_known_performer(token)
    });
    let picked = if prefer_last {
        chinese.last()
    } else {
        chinese.into_iter().next()
    };
    if let Some(token) = picked {
        return Some(token.clone());
    }
    let known = tokens.iter().find(|token| is_known_performer(token));
    if let Some(token) = known {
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

fn leading_singer_prefix(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    for len in [3usize, 2, 4] {
        if chars.len() > len {
            let name: String = chars[..len].iter().collect();
            if looks_like_chinese_singer(&name) || is_known_performer(&name) {
                return Some(name);
            }
        }
    }
    None
}

fn leading_singer(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() > 8 {
        return None;
    }
    for len in [3usize, 2, 4] {
        if chars.len() > len {
            let name: String = chars[..len].iter().collect();
            let rest: String = chars[len..].iter().collect();
            if (looks_like_chinese_singer(&name) || is_known_performer(&name))
                && rest.chars().all(is_cjk)
                && (1..=4).contains(&rest.chars().count())
                && !longer_singer_eats_place(&name, &rest)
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
    for len in [3usize, 2, 4] {
        if chars.len() > len {
            let name: String = chars[chars.len() - len..].iter().collect();
            if (looks_like_chinese_singer(&name) || is_known_performer(&name))
                && !longer_singer_eats_place(&name, "")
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
                    if let Some(name) = leading_singer_prefix(&inner).or_else(|| extract_singer(&inner))
                    {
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
        value = strip_feat_suffix(&value);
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
        let needle_is_cjk = needle.chars().any(is_cjk);
        let prev_ok = idx == 0
            || needle_is_cjk
            || !lower[..idx]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_ascii_alphanumeric());
        let next_ok = end == lower.len()
            || needle_is_cjk
            || !lower[end..]
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_alphanumeric())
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

fn is_ai_generated_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    if lower.contains("aimusic") || title.contains("AI音乐") || title.contains("人工智能") {
        return true;
    }
    if lower
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .any(|token| token == "ai")
    {
        return true;
    }
    let chars: Vec<char> = title.chars().collect();
    chars.windows(3).enumerate().any(|(idx, window)| {
        let is_ai = (window[0] == 'A' || window[0] == 'a') && (window[1] == 'I' || window[1] == 'i');
        let prev_ok = idx == 0 || !chars[idx - 1].is_ascii_alphanumeric();
        is_ai && prev_ok && is_cjk(window[2])
    })
}

fn title_is_other_performer(title: &str) -> bool {
    let core = display_title_core(title);
    if core.chars().count() == 3 && core.chars().all(is_cjk) && looks_like_chinese_singer(core) {
        return true;
    }
    let has_latin = core.chars().any(|ch| ch.is_ascii_alphabetic());
    if !has_latin {
        return false;
    }
    let cjk: String = core.chars().filter(|ch| is_cjk(*ch)).collect();
    looks_like_chinese_singer(&cjk)
}

fn is_soundtrack_label(text: &str) -> bool {
    let trimmed = text.trim_start_matches(|ch: char| ch.is_whitespace() || is_sep_char(ch));
    trimmed.starts_with("插曲")
        || trimmed.starts_with("主题曲")
        || trimmed.starts_with("片尾曲")
        || trimmed.starts_with("片头曲")
        || trimmed.starts_with("推广曲")
        || trimmed.to_ascii_lowercase().starts_with("ost")
}

fn parse_soundtrack_title(text: &str, book_start: usize, hint: &str) -> Option<(String, String)> {
    let before = collapse_ws(&strip_title_noise(&text[..book_start]));
    if before.is_empty() {
        return None;
    }
    let artist = extract_singer_from(&before, true)
        .or_else(|| extract_singer_from(hint, true))
        .unwrap_or_else(|| hint.to_string());
    let title = collapse_ws(&before.replace(&artist, " "));
    let title = strip_title_noise(&title);
    if title.is_empty() || title == artist {
        return None;
    }
    Some((pick_longest_song_token(&title), artist))
}

fn pick_longest_song_token(text: &str) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    let mut candidates: Vec<&str> = tokens
        .iter()
        .copied()
        .filter(|token| {
            let chars = token.chars().count();
            (2..=12).contains(&chars)
                && token.chars().all(is_cjk)
                && !looks_like_singer(token)
                && !is_artist_junk(token)
        })
        .collect();
    candidates.sort_by_key(|token| std::cmp::Reverse(token.chars().count()));
    candidates.first().copied().unwrap_or(text).to_string()
}

fn is_spaced_lyric_title(title: &str) -> bool {
    title.contains(' ')
        && title.chars().count() > 12
        && title
            .chars()
            .all(|ch| ch.is_whitespace() || is_cjk(ch))
}

fn has_glued_pinyin(title: &str) -> bool {
    title.split_whitespace().any(|token| {
        token.chars().any(is_cjk) && token.chars().any(|ch| ch.is_ascii_alphabetic())
    })
}

fn strip_show_prefix(text: &str) -> String {
    let trimmed = text.trim();
    for prefix in ["LIVE秀-", "LIVE秀—", "Live秀-", "live秀-"] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            return rest.trim().to_string();
        }
    }
    trimmed.to_string()
}

fn clean_collab_dash_title(text: &str) -> String {
    let Some((left, right)) = text.split_once('-').or_else(|| text.split_once('—')) else {
        return text.to_string();
    };
    let left = left.trim();
    let right = right.trim();
    if looks_like_singer(left) && !right.is_empty() && !looks_like_singer(right) {
        return right.to_string();
    }
    if looks_like_singer(right) && !left.is_empty() && !looks_like_singer(left) {
        return left.to_string();
    }
    text.to_string()
}

fn strip_slash_tail(text: &str) -> String {
    if let Some((left, _)) = text.split_once('/') {
        let left = left.trim();
        if !left.is_empty() {
            return left.to_string();
        }
    }
    text.to_string()
}

fn strip_feat_suffix(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    for marker in [" feat.", " feat ", " ft.", " ft ", " featuring ", "feat.", " ft."] {
        if let Some(idx) = lower.find(marker) {
            return text[..idx].trim().to_string();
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
                if looks_like_singer(inner.trim()) {
                    if !out.is_empty() && !out.ends_with(' ') {
                        out.push(' ');
                    }
                    out.push_str(inner.trim());
                    out.push(' ');
                    i += end + 2;
                    continue;
                }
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
        .split_whitespace()
        .filter_map(|token| {
            if let Some(tag) = token.strip_prefix('#') {
                if looks_like_singer(tag)
                    || (tag.chars().all(is_cjk) && (1..=3).contains(&tag.chars().count()))
                {
                    Some(tag)
                } else {
                    None
                }
            } else {
                Some(token)
            }
        })
        .filter(|token| !token.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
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
    let hay = fold_zh(&format!("{} {}", track.title, track.artist.name)).to_lowercase();
    tokens.iter().all(|token| hay_has_singer_or_token(&hay, token))
}

fn names_match(a: &str, b: &str) -> bool {
    fold_zh(a.trim()).eq_ignore_ascii_case(&fold_zh(b.trim()))
}

fn canonical_performer(name: &str) -> String {
    if let Some(english) = known_english_singer(name) {
        return english.to_string();
    }
    let folded = fold_zh(name.trim()).to_lowercase();
    KNOWN_SINGERS
        .iter()
        .chain(KNOWN_GROUPS.iter())
        .find(|known| fold_zh(known).to_lowercase() == folded)
        .map(|known| (*known).to_string())
        .or_else(|| {
            SINGER_ALIASES.iter().find_map(|group| {
                group
                    .iter()
                    .any(|alias| *alias == folded)
                    .then(|| {
                        KNOWN_SINGERS
                            .iter()
                            .chain(KNOWN_GROUPS.iter())
                            .find(|known| {
                                let known_folded = fold_zh(known).to_lowercase();
                                group.iter().any(|alias| *alias == known_folded)
                            })
                            .map(|known| (*known).to_string())
                    })
                    .flatten()
            })
        })
        .unwrap_or_else(|| name.to_string())
}

fn display_performer(token: &str, keyword: &str) -> String {
    let canonical = canonical_performer(token);
    if fold_zh(&canonical).to_lowercase() != fold_zh(token).to_lowercase()
        || known_english_singer(&canonical).is_some()
        || KNOWN_SINGERS
            .iter()
            .chain(KNOWN_GROUPS.iter())
            .any(|known| fold_zh(known).eq_ignore_ascii_case(&fold_zh(&canonical)))
    {
        return canonical;
    }
    original_query_casing(keyword, token)
}

fn original_query_casing(keyword: &str, lowered: &str) -> String {
    if keyword.trim().eq_ignore_ascii_case(lowered) {
        return keyword.trim().to_string();
    }
    keyword
        .split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | '，' | '/' | '|'))
        .map(str::trim)
        .find(|token| token.to_lowercase() == lowered)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| lowered.to_string())
}

fn known_performer_in_text(text: &str) -> Option<String> {
    let hay = fold_zh(text).to_lowercase();
    let mut names: Vec<&str> = KNOWN_GROUPS
        .iter()
        .chain(KNOWN_SINGERS.iter())
        .copied()
        .collect();
    names.sort_by_key(|name| std::cmp::Reverse(name.chars().count()));
    names.into_iter().find_map(|name| {
        let needle = fold_zh(name).to_lowercase();
        hay.contains(&needle).then(|| name.to_string())
    })
}

fn known_song_owner(title: &str) -> Option<&'static str> {
    let folded = fold_zh(title.trim()).to_lowercase();
    KNOWN_SONG_OWNERS
        .iter()
        .find(|(song, _)| fold_zh(song).to_lowercase() == folded)
        .map(|(_, owner)| *owner)
}

fn song_owner_allows(song: &str, owner: &str, singer: &str, raw_title: &str) -> bool {
    if names_match(singer, owner)
        || known_english_singer(singer).is_some_and(|known| names_match(known, owner))
    {
        return true;
    }
    let featured = featured_partners(song);
    if featured.iter().any(|name| {
        names_match(singer, name)
            || known_english_singer(singer).is_some_and(|known| names_match(known, name))
    }) {
        return true;
    }
    let raw = fold_zh(raw_title).to_lowercase();
    let collab = raw_title.contains('&')
        || raw_title.contains('＆')
        || raw_title.contains('×')
        || raw.contains(" feat")
        || raw.contains(" ft.")
        || raw.contains(" ft ");
    collab
        && (hay_has_singer_or_token(&raw, owner) || english_hay_has_singer(&raw, owner))
        && (hay_has_singer_or_token(&raw, singer) || english_hay_has_singer(&raw, singer))
}

fn format_collab_singers(text: &str) -> Option<String> {
    let parts = split_collab_parts(text);
    if parts.len() < 2 {
        return None;
    }
    let mut singers: Vec<String> = Vec::new();
    for part in parts {
        let without_book = part
            .split(['《', '「', '『'])
            .next()
            .unwrap_or(part.as_str());
        let cleaned = collapse_ws(&strip_bracket_tags(without_book))
            .trim_end_matches("合唱")
            .trim_end_matches("合体")
            .trim()
            .to_string();
        let name = if looks_like_chinese_singer(&cleaned)
            || looks_like_english_singer(&cleaned)
            || is_known_performer(&cleaned)
        {
            cleaned
        } else {
            trailing_singer(&cleaned)
                .or_else(|| leading_singer(&cleaned))
                .or_else(|| extract_singer_from(&cleaned, true))
                .filter(|candidate| {
                    looks_like_chinese_singer(candidate)
                        || looks_like_english_singer(candidate)
                        || is_known_performer(candidate)
                })?
        };
        if !singers.iter().any(|existing| names_match(existing, &name)) {
            singers.push(name);
        }
    }
    (singers.len() >= 2).then(|| singers.join(" & "))
}

fn split_collab_parts(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        let is_sep = matches!(ch, '&' | '＆' | '×')
            || ((ch == 'x' || ch == 'X')
                && i > 0
                && i + 1 < chars.len()
                && (is_cjk(chars[i - 1]) || chars[i - 1].is_whitespace())
                && (is_cjk(chars[i + 1]) || chars[i + 1].is_whitespace()));
        if is_sep {
            let piece = collapse_ws(&current);
            if !piece.is_empty() {
                parts.push(piece);
            }
            current.clear();
        } else {
            current.push(ch);
        }
        i += 1;
    }
    let piece = collapse_ws(&current);
    if !piece.is_empty() {
        parts.push(piece);
    }
    parts
}

/// Extra Bilibili queries that can fill an English singer search.
pub fn english_search_aliases(keyword: &str) -> Vec<String> {
    let Some((singer, songs)) = split_english_singer_query(keyword) else {
        return Vec::new();
    };
    let Some((_, aliases)) = ENGLISH_SINGERS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(singer))
    else {
        return Vec::new();
    };
    let song_tail = songs.join(" ");
    aliases
        .iter()
        .copied()
        .filter(|alias| {
            alias.chars().any(is_cjk) && !alias.eq_ignore_ascii_case(keyword.trim())
        })
        .map(|alias| {
            if song_tail.is_empty() {
                alias.to_string()
            } else {
                format!("{alias} {song_tail}")
            }
        })
        .take(2)
        .collect()
}

fn english_title_limit(title: &str) -> usize {
    if title.chars().all(|ch| ch.is_ascii() || ch.is_whitespace() || matches!(ch, '\'' | '-' | '.' | '&'))
    {
        42
    } else {
        16
    }
}

fn fold_latin(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            'é' | 'É' | 'è' | 'ê' | 'ë' => 'e',
            'á' | 'à' | 'â' | 'ä' => 'a',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            _ => ch,
        })
        .collect()
}

fn english_key(text: &str) -> String {
    fold_latin(text)
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || is_cjk(*ch))
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn known_english_singer(text: &str) -> Option<&'static str> {
    let key = english_key(text);
    if key.is_empty() {
        return None;
    }
    ENGLISH_SINGERS.iter().find_map(|(name, aliases)| {
        let matched = english_key(name) == key
            || aliases.iter().any(|alias| english_key(alias) == key);
        matched.then_some(*name)
    })
}

fn english_singer_aliases(name: &str) -> Vec<String> {
    ENGLISH_SINGERS
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(name))
        .map(|(known, aliases)| {
            let mut values = vec![known.to_lowercase(), english_key(known)];
            values.extend(aliases.iter().map(|alias| alias.to_lowercase()));
            values.extend(aliases.iter().map(|alias| english_key(alias)));
            values.sort();
            values.dedup();
            values
        })
        .unwrap_or_else(|| vec![name.to_lowercase()])
}

fn english_singer_in_text(text: &str) -> Option<&'static str> {
    let hay = english_key(text);
    let folded = fold_latin(text).to_lowercase();
    let mut best: Option<(&'static str, usize)> = None;
    for (name, aliases) in ENGLISH_SINGERS {
        let mut keys = vec![english_key(name), name.to_lowercase()];
        keys.extend(aliases.iter().map(|alias| english_key(alias)));
        keys.extend(aliases.iter().map(|alias| alias.to_lowercase()));
        for key in keys {
            if key.chars().count() < 3 {
                continue;
            }
            if hay.contains(&english_key(&key)) || folded.contains(&key) {
                let len = key.chars().count();
                if best.is_none_or(|(_, best_len)| len > best_len) {
                    best = Some((*name, len));
                }
            }
        }
    }
    best.map(|(name, _)| name)
}

fn split_english_singer_query(keyword: &str) -> Option<(&'static str, Vec<String>)> {
    let trimmed = keyword.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(singer) = known_english_singer(trimmed) {
        return Some((singer, Vec::new()));
    }
    let lower = fold_latin(trimmed).to_lowercase();
    let mut best: Option<(&'static str, String)> = None;
    for (name, aliases) in ENGLISH_SINGERS {
        let mut phrases = vec![name.to_lowercase()];
        phrases.extend(aliases.iter().map(|alias| alias.to_lowercase()));
        phrases.sort_by_key(|phrase| std::cmp::Reverse(phrase.chars().count()));
        for phrase in phrases {
            if phrase.chars().count() < 3 {
                continue;
            }
            if let Some(rest) = strip_query_phrase(&lower, &phrase) {
                let rest_len = phrase.chars().count();
                if best.as_ref().is_none_or(|(_, current)| rest_len > current.chars().count()) {
                    best = Some((*name, rest));
                }
            }
        }
    }
    best.map(|(singer, rest)| (singer, query_tokens(&rest)))
}

fn strip_query_phrase(query: &str, phrase: &str) -> Option<String> {
    if query == phrase {
        return Some(String::new());
    }
    if let Some(rest) = query.strip_prefix(phrase) {
        let rest = rest.trim();
        if rest.is_empty() || query.as_bytes().get(phrase.len()) == Some(&b' ') {
            return Some(rest.to_string());
        }
    }
    if let Some(rest) = query.strip_suffix(phrase) {
        let rest = rest.trim();
        if rest.is_empty() || rest.ends_with(' ') || query[..query.len() - phrase.len()].ends_with(' ')
        {
            return Some(rest.to_string());
        }
    }
    None
}

fn english_hay_has_singer(hay: &str, singer: &str) -> bool {
    let Some(name) = known_english_singer(singer).or_else(|| {
        ENGLISH_SINGERS
            .iter()
            .find(|(known, _)| known.eq_ignore_ascii_case(singer))
            .map(|(known, _)| *known)
    }) else {
        return fold_latin(hay)
            .to_lowercase()
            .contains(&fold_latin(singer).to_lowercase());
    };
    let folded = fold_latin(hay).to_lowercase();
    english_singer_aliases(name)
        .iter()
        .any(|alias| english_alias_in_text(&folded, alias))
}

fn english_alias_in_text(hay: &str, alias: &str) -> bool {
    if alias.is_empty() {
        return false;
    }
    if alias.chars().any(is_cjk) {
        return hay.contains(alias) || english_key(hay).contains(&english_key(alias));
    }
    let hay_key = format!(" {} ", hay.split_whitespace().collect::<Vec<_>>().join(" "));
    let alias_key = alias.split_whitespace().collect::<Vec<_>>().join(" ");
    if hay_key.contains(&format!(" {alias_key} ")) {
        return true;
    }
    english_key(hay).contains(&english_key(alias)) && alias.chars().count() >= 8
}

fn strip_english_singer_from_title(text: &str, singer: &str) -> String {
    let mut title = text.to_string();
    let mut phrases = vec![singer.to_string()];
    if let Some(name) = known_english_singer(singer) {
        phrases.extend(english_singer_aliases(name));
    }
    phrases.sort_by_key(|phrase| std::cmp::Reverse(phrase.chars().count()));
    for phrase in phrases {
        if phrase.chars().count() < 3 {
            continue;
        }
        let lower: Vec<char> = fold_latin(&title).to_lowercase().chars().collect();
        let needle: Vec<char> = fold_latin(&phrase).to_lowercase().chars().collect();
        if needle.is_empty() || lower.len() < needle.len() {
            continue;
        }
        if let Some(idx) = lower
            .windows(needle.len())
            .position(|window| window == needle.as_slice())
        {
            let chars: Vec<char> = title.chars().collect();
            let kept: String = chars[..idx]
                .iter()
                .chain(chars[idx + needle.len()..].iter())
                .collect();
            title = collapse_ws(&kept);
            break;
        }
    }
    strip_title_noise(&title)
}

fn clean_english_display_title(title: &str) -> String {
    let live = title.to_ascii_lowercase().ends_with(" live");
    let mut core = display_title_core(title).trim().to_string();
    if core.contains('.')
        && core
            .chars()
            .all(|ch| ch.is_ascii_alphabetic() || ch == '.' || ch.is_whitespace())
    {
        core = collapse_ws(&core.replace('.', " "));
    }
    for suffix in ["Hi", "HD", "hi", "hd", "II"] {
        if core.ends_with(suffix) && core.chars().count() > suffix.chars().count() + 2 {
            let stem: String = core
                .chars()
                .take(core.chars().count() - suffix.chars().count())
                .collect();
            if stem
                .trim_end()
                .chars()
                .last()
                .is_some_and(|ch| ch.is_alphabetic())
            {
                core = stem.trim().to_string();
            }
        }
    }
    if let Some((left, right)) = core.split_once(" - ") {
        if is_english_title_tail(right) {
            core = left.trim().to_string();
        }
    }
    loop {
        let before = core.clone();
        let lower = core.to_ascii_lowercase();
        for suffix in ENGLISH_TITLE_TAILS {
            if lower.ends_with(suffix) && core.chars().count() > suffix.chars().count() {
                let keep = core.chars().count() - suffix.chars().count();
                core = core
                    .chars()
                    .take(keep)
                    .collect::<String>()
                    .trim()
                    .trim_end_matches('-')
                    .trim()
                    .to_string();
            }
        }
        if core == before {
            break;
        }
    }
    if core.chars().any(|ch| ch.is_ascii_alphabetic()) && core.chars().any(is_cjk) {
        let english = collapse_ws(
            &core
                .chars()
                .filter(|ch| {
                    ch.is_ascii_alphanumeric()
                        || ch.is_whitespace()
                        || matches!(ch, '\'' | '-' | '&' | '$')
                })
                .collect::<String>(),
        );
        if english.chars().count() >= 3 {
            core = english;
        }
    }
    if live && !core.is_empty() {
        format!("{core} Live")
    } else {
        core
    }
}

const ENGLISH_TITLE_TAILS: &[&str] = &[
    " music video",
    " visualiser video",
    " closed captioned",
    " acoustic",
    " extended",
    " explicit",
    " stripped",
    " orange version",
    " internet version",
    " slowed & reverb",
    " snl",
    " one night only",
    " no crowd version",
    " ncs fanmade",
    " fanmade",
    " world music awards",
    " the x factor uk",
    " star academy",
    " a colors show",
    " colors show",
    " billie by finneas",
    " short film",
    " global film project",
    " epic orchestra",
    " prores",
    " video mashup",
    " with",
    " brzy songs",
    " 英文歌词",
    " 英文",
    " 音源",
    " 发布新歌",
    " hybrid theory",
    " kamikaze",
    " live - hd",
    " - live - hd",
    " liva at sofi stadium",
    " decaf",
    " lyric video",
    " with lyric video",
    " captioned",
    " chzf",
    " hd",
    " ii",
];

fn is_english_title_tail(text: &str) -> bool {
    let lower = text.trim().to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "hybrid theory"
            | "kamikaze"
            | "live"
            | "hd"
            | "live - hd"
            | "acoustic"
            | "extended"
            | "music video"
    ) || ENGLISH_TITLE_TAILS
        .iter()
        .any(|tail| lower == tail.trim() || format!(" {lower}").ends_with(tail))
}

fn is_english_leftover_title(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    if title.starts_with('&') || title.starts_with('＆') {
        return true;
    }
    if matches!(
        lower.as_str(),
        "the" | "dr" | "this" | "make" | "live" | "hong kong" | "avicii" | "you" | "only"
            | "captioned" | "guy" | "j fla" | "nathan schaumann" | "the national"
    ) {
        return true;
    }
    if lower.contains("hong kong") || lower.contains("no crowd") || lower == "beyonc" {
        return true;
    }
    if title.contains('@') || title.ends_with('组') || title.contains("喵呜") {
        return true;
    }
    if title.contains(" & ") || title.contains('&') && !title.eq_ignore_ascii_case("s&m") {
        let parts: Vec<&str> = title.split('&').map(str::trim).filter(|part| !part.is_empty()).collect();
        if parts.len() >= 2
            && parts.iter().all(|part| {
                part.chars().count() >= 4 || part.contains(' ')
            })
        {
            return true;
        }
    }
    if lower.contains(" x ") {
        return true;
    }
    known_english_singer(title).is_some()
}

fn dedup_collab_artist(artist: &str) -> String {
    let mut names = Vec::new();
    for part in artist.split('&').map(str::trim).filter(|part| !part.is_empty()) {
        let canonical = known_english_singer(part).unwrap_or(part);
        if !names.iter().any(|seen: &String| seen.eq_ignore_ascii_case(canonical)) {
            names.push(canonical.to_string());
        }
    }
    if names.is_empty() {
        artist.to_string()
    } else {
        names.join(" & ")
    }
}

fn english_collab_from_text(text: &str) -> Option<String> {
    let folded = fold_latin(text).to_lowercase();
    let mut found: Vec<(&'static str, usize)> = Vec::new();
    for (name, aliases) in ENGLISH_SINGERS {
        let mut phrases = vec![name.to_lowercase()];
        phrases.extend(aliases.iter().map(|alias| alias.to_lowercase()));
        let mut best_idx = None;
        for phrase in phrases {
            if phrase.chars().count() < 3 {
                continue;
            }
            if let Some(idx) = folded.find(&phrase) {
                if english_alias_in_text(&folded, &phrase) {
                    best_idx = Some(best_idx.map_or(idx, |current: usize| current.min(idx)));
                }
            }
        }
        if let Some(idx) = best_idx {
            found.push((*name, idx));
        }
    }
    found.sort_by_key(|(_, idx)| *idx);
    found.dedup_by_key(|(name, _)| *name);
    if found.len() < 2 {
        return None;
    }
    let mut names: Vec<String> = found.into_iter().map(|(name, _)| name.to_string()).collect();
    names.dedup();
    if names.len() < 2 {
        return None;
    }
    Some(names.join(" & "))
}

fn strip_english_title_tail(title: &str) -> String {
    let live = title.to_ascii_lowercase().ends_with(" live");
    let mut core = display_title_core(title).trim().to_string();
    for suffix in [" 中英", " 中字", " 双语", " official video", " lyrics"] {
        if core.to_ascii_lowercase().ends_with(suffix) {
            let keep = core.chars().count().saturating_sub(suffix.chars().count());
            core = core.chars().take(keep).collect::<String>().trim().to_string();
        }
    }
    if live {
        format!("{core} Live")
    } else {
        core
    }
}

fn artist_is_english_fragment(artist: &str, singer: &str) -> bool {
    let Some(name) = known_english_singer(singer).or(known_english_singer(artist)) else {
        let artist_key = english_key(artist);
        let singer_key = english_key(singer);
        return !artist_key.is_empty()
            && artist_key != singer_key
            && singer_key.contains(&artist_key);
    };
    if known_english_singer(artist).is_some_and(|known| known == name) {
        return true;
    }
    let artist_key = english_key(artist);
    let singer_key = english_key(name);
    !artist_key.is_empty() && singer_key.contains(&artist_key)
}

fn expand_english_collab(artist: &str, singer: &str) -> String {
    let Some(full) = known_english_singer(singer) else {
        return artist.to_string();
    };
    artist
        .split('&')
        .map(|part| {
            let part = part.trim();
            if artist_is_english_fragment(part, full) {
                full.to_string()
            } else {
                part.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" & ")
}

fn looks_like_english_song(text: &str) -> bool {
    let trimmed = display_title_core(text);
    !trimmed.is_empty()
        && known_english_singer(trimmed).is_none()
        && trimmed.chars().any(|ch| ch.is_ascii_alphabetic())
        && trimmed.chars().count() <= 42
}

fn swap_english_song_and_singer(title: &str, artist: &str) -> Option<(String, String)> {
    let title_core = display_title_core(title);
    let artist_core = display_title_core(artist);
    let title_singer = known_english_singer(title_core)?;
    if known_english_singer(artist_core).is_some() || !looks_like_english_song(artist_core) {
        return None;
    }
    let live = title.to_ascii_lowercase().ends_with(" live")
        || artist.to_ascii_lowercase().ends_with(" live");
    let song = if live {
        format!("{artist_core} Live")
    } else {
        artist_core.to_string()
    };
    Some((song, title_singer.to_string()))
}

fn is_known_performer(name: &str) -> bool {
    if known_english_singer(name).is_some() {
        return true;
    }
    let folded = fold_zh(name.trim()).to_lowercase();
    if folded.is_empty() {
        return false;
    }
    KNOWN_GROUPS
        .iter()
        .chain(KNOWN_SINGERS.iter())
        .any(|known| fold_zh(known).to_lowercase() == folded)
        || SINGER_ALIASES
            .iter()
            .any(|group| group.iter().any(|alias| *alias == folded))
}

fn singer_aliases(name: &str) -> Vec<String> {
    if let Some(english) = known_english_singer(name) {
        return english_singer_aliases(english);
    }
    let folded = fold_zh(name.trim()).to_lowercase();
    let mut aliases = vec![folded.clone()];
    for group in SINGER_ALIASES {
        if group.iter().any(|alias| *alias == folded) {
            aliases.extend(group.iter().map(|alias| (*alias).to_string()));
        }
    }
    aliases.sort();
    aliases.dedup();
    aliases
}

fn hay_has_singer_or_token(hay: &str, token: &str) -> bool {
    let hay = fold_zh(hay).to_lowercase();
    singer_aliases(token)
        .iter()
        .any(|alias| !alias.is_empty() && hay.contains(alias))
}

fn fold_zh(text: &str) -> String {
    text.chars()
        .map(|ch| {
            TRAD_TO_SIMP
                .iter()
                .find(|(trad, _)| *trad == ch)
                .map(|(_, simp)| *simp)
                .unwrap_or(ch)
        })
        .collect()
}

fn longer_singer_eats_place(name: &str, rest: &str) -> bool {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() != 3 {
        return false;
    }
    let short: String = chars[..2].iter().collect();
    if !looks_like_chinese_singer(&short) {
        return false;
    }
    let joined = format!("{}{rest}", chars[2]);
    PLACE_OR_EVENT_PREFIXES
        .iter()
        .any(|prefix| joined.starts_with(prefix))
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
            (
                "在百万豪装录音棚大声听陈奕迅《十年》【Hi-res】",
                "JLRS-LeoFM",
                "十年",
                "陈奕迅",
                false,
            ),
            (
                "【Hi-Res无损】五月天-倔强「我和我最后的倔强 握紧双手绝对不放」动态歌词",
                "索性自挂东南枝",
                "倔强",
                "五月天",
                false,
            ),
            (
                "【十年】陈奕迅KTV繁体字幕伴奏版无水印",
                "花零无果",
                "十年",
                "陈奕迅",
                false,
            ),
            (
                "【4K60帧 超清修复】G.E.M.邓紫棋｜泡沫｜我是歌手【收藏级画质】",
                "4k计划",
                "泡沫",
                "邓紫棋",
                false,
            ),
            ("周杰伦晴天", "不想再进黑屋了", "晴天", "周杰伦", false),
            (
                "十年【陈奕迅】动态鼓谱",
                "看哦爱随风原创鼓谱",
                "十年",
                "陈奕迅",
                false,
            ),
            (
                "Apple Music 2026年度TOP100，年冠为周杰伦《晴天》，连续八年登顶！",
                "无损音乐合集",
                "晴天",
                "周杰伦",
                false,
            ),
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
            track("十年动态鼓谱", 206, 1),
            track("《安静》周杰伦歌曲视频钢琴课", 180, 1),
            track("周杰伦《夜曲》曲谱+教学", 200, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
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

    #[test]
    fn parse_keeps_three_char_singer_ahead_of_two_char_song() {
        let parsed = parse_song_display("林俊杰-江南", "音乐台");
        assert_eq!(parsed.title, "江南");
        assert_eq!(parsed.artist, "林俊杰");
    }

    #[test]
    fn search_filters_keep_independent_song_title_and_typical_duration() {
        let mut tracks = vec![
            track("江南", 266, 1),
            track("梦江南", 101, 1),
            track("江南", 42, 1),
            track("江南", 268, 1),
            track("江南", 270, 1),
            track("江南", 469, 1),
        ];
        for item in &mut tracks {
            item.artist.name = "林俊杰".into();
        }
        tracks.push(track("江南 王者荣耀特別版", 259, 1));
        tracks.last_mut().unwrap().artist.name = "林俊杰".into();
        retain_display_song_matches(&mut tracks, "林俊杰 江南");
        retain_search_durations(&mut tracks);
        assert_eq!(tracks.len(), 3);
        assert!(tracks.iter().all(|item| item.title == "江南"));
        assert!(tracks.iter().all(|item| item.duration_secs >= 90));
        assert!(tracks.iter().all(|item| item.duration_secs < 400));
    }

    #[test]
    fn query_refine_swaps_reversed_song_and_singer() {
        let mut tracks = vec![track("林俊杰", 266, 1)];
        tracks[0].artist.name = "江南".into();
        refine_display_with_query(&mut tracks, "林俊杰 江南");
        assert_eq!(tracks[0].title, "江南");
        assert_eq!(tracks[0].artist.name, "林俊杰");
    }

    #[test]
    fn xiao_surname_and_traditional_names_are_recognized() {
        assert!(looks_like_singer("萧敬腾"));
        let parsed = parse_song_display("【4K Hi-Res】王妃-萧敬腾", "如歌如梦");
        assert_eq!(parsed.title, "王妃");
        assert_eq!(parsed.artist, "萧敬腾");

        let mut tracks = vec![track("今天", 297, 1)];
        tracks[0].artist.name = "劉德華".into();
        retain_display_singer_matches(&mut tracks, "刘德华");
        refine_display_with_query(&mut tracks, "刘德华");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].artist.name, "刘德华");
    }

    #[test]
    fn parse_does_not_eat_city_name_after_two_char_singer() {
        let parsed = parse_song_display("那英西安演唱会", "UP");
        assert_eq!(parsed.artist, "那英");
        assert_ne!(parsed.title, "安 Live");
        assert_ne!(parsed.title, "安");
    }

    #[test]
    fn glued_live_suffix_gets_normalized() {
        let parsed = parse_song_display("华晨宇 - 开到荼蘼Live", "UP");
        assert_eq!(parsed.title, "开到荼蘼 Live");
        assert!(parsed.is_live);
    }

    #[test]
    fn plus_sign_titles_are_compilations() {
        assert!(is_compilation_track(&track("会爱不完+肉麻情歌", 220, 1)));
        assert!(!is_compilation_track(&track("晴天", 269, 1)));
    }

    #[test]
    fn unrecognized_stage_names_are_not_treated_as_song_titles() {
        assert!(looks_like_singer("郁可唯"));
        assert!(looks_like_singer("鹿晗"));
        assert!(looks_like_singer("宝石Gem"));
        assert!(looks_like_singer("BY2"));
        assert!(looks_like_singer("黄子弘凡"));
        assert!(looks_like_singer("F.I.R.飞儿乐团"));

        let mut tracks = vec![track("过了", 240, 1)];
        tracks[0].artist.name = "郁可唯".into();
        retain_display_song_matches(&mut tracks, "郁可唯");
        assert_eq!(tracks.len(), 1);

        let mut tracks = vec![track("原来", 240, 1)];
        tracks[0].artist.name = "南征北战".into();
        retain_query_matches(&mut tracks, "南征北战NZBZ");
        retain_display_singer_matches(&mut tracks, "南征北战NZBZ");
        assert_eq!(tracks.len(), 1);
    }

    #[test]
    fn leftover_non_song_titles_are_dropped() {
        let mut tracks = vec![
            track("晴天", 269, 1),
            track("热门歌曲推荐", 240, 1),
            track("吉他独奏慢速示范", 240, 1),
            track("重庆", 240, 1),
            track("现场 Live", 240, 1),
            track("巡回 Live", 240, 1),
            track("成都", 240, 1),
        ];
        retain_song_like_tracks(&mut tracks);
        let titles: Vec<_> = tracks.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["晴天", "成都"]);

        let mut tracks = vec![
            track("【热门歌曲推荐】郭采洁-你在不在", 240, 1),
            track("热门歌曲推荐", 240, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
        assert_eq!(tracks.len(), 2);
        let parsed = parse_song_display("【热门歌曲推荐】郭采洁-你在不在", "音乐台");
        assert_eq!(parsed.title, "你在不在");
        assert_eq!(parsed.artist, "郭采洁");
        let mut tracks = prepare_tracks(tracks, true);
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "你在不在");
    }

    #[test]
    fn cover_titles_keep_only_the_named_original_singer() {
        let mut tracks = vec![
            track("蓝专陶喆《可爱女人》（原唱：周杰伦）", 240, 1),
            track("周杰伦《晴天》", 240, 1),
        ];
        retain_original_singer_matches(&mut tracks, "陶喆");
        assert_eq!(tracks.len(), 1);
        assert!(tracks[0].title.contains("晴天"));
    }

    #[test]
    fn official_mv_raw_titles_are_kept_for_parsing() {
        let mut tracks = vec![track("Tank《花香》Official MV", 240, 1)];
        retain_song_like_raw_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        apply_song_display(&mut tracks[0]);
        assert_eq!(tracks[0].title, "花香");
        assert_eq!(tracks[0].artist.name, "Tank");
    }

    #[test]
    fn query_refine_keeps_english_stage_name_casing() {
        let mut tracks = vec![track("花香", 240, 1)];
        tracks[0].artist.name = "tank".into();
        refine_display_with_query(&mut tracks, "Tank");
        assert_eq!(tracks[0].artist.name, "Tank");

        let mut tracks = vec![track("后来的我们", 240, 1)];
        tracks[0].artist.name = "a-lin".into();
        refine_display_with_query(&mut tracks, "A-Lin");
        assert_eq!(tracks[0].artist.name, "A-Lin");
    }

    #[test]
    fn traditional_group_name_is_not_kept_as_song_title() {
        let mut tracks = vec![track("飛兒樂團", 240, 1), track("千年之恋", 240, 1)];
        for item in &mut tracks {
            item.artist.name = "F.I.R.飞儿乐团".into();
        }
        retain_display_not_just_singer(&mut tracks, "F.I.R.飞儿乐团");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "千年之恋");
    }

    #[test]
    fn version_suffixes_are_stripped_from_song_titles() {
        let parsed = parse_song_display("宝石Gem 飞鸟Remix", "宝石Gem");
        assert_eq!(parsed.title, "飞鸟");
        let parsed = parse_song_display("F.I.R. I don't care 三专", "F.I.R.飞儿乐团");
        assert_eq!(parsed.title, "I don't care");
        let parsed = parse_song_display("黄子弘凡 青火 Lars ver.", "黄子弘凡");
        assert_eq!(parsed.title, "青火");
        let parsed = parse_song_display("时代少年团«相遇»", "时代少年团");
        assert_eq!(parsed.title, "相遇");
        let parsed = parse_song_display("汪苏泷 到底深夜是谁的电话响@", "汪苏泷");
        assert_eq!(parsed.title, "到底深夜是谁的电话响");
    }

    #[test]
    fn ai_covers_and_feat_credits_are_dropped_for_singer_search() {
        let mut tracks = vec![
            track("《欧若拉》陶喆纯享完整版", 240, 1),
            track("AI陶喆《夏天的风》Feat. Tension", 240, 1),
            track("散场前，再听她唱一首《大约在冬季》｜AI 孙燕姿", 240, 1),
            track("【五月天】星空cover feat.蛋蛋蛋蛋", 240, 1),
            track("陶喆《普通朋友》", 240, 1),
        ];
        tracks[0].artist.name = "棟AIMusic".into();
        retain_song_like_raw_tracks(&mut tracks);
        retain_original_performance_matches(&mut tracks, "陶喆");
        let titles: Vec<_> = tracks.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["陶喆《普通朋友》"]);

        let mut tracks = vec![track("【五月天】星空cover feat.蛋蛋蛋蛋", 240, 1)];
        retain_original_performance_matches(&mut tracks, "五月天");
        assert!(tracks.is_empty());
    }

    #[test]
    fn soundtrack_book_title_keeps_the_song_name() {
        let parsed = parse_song_display(
            "落在心上的花 张远《惜花芷》插曲 超级好听 非常温柔",
            "之忆音乐",
        );
        assert_eq!(parsed.title, "落在心上的花");
        assert_eq!(parsed.artist, "张远");
    }

    #[test]
    fn leftover_quality_and_guest_titles_are_cleaned() {
        let parsed = parse_song_display(
            "周深-泪海（live） 最高音质无损纯享 重混音版本【Hi-Res无损】",
            "琉云星",
        );
        assert_eq!(parsed.title, "泪海 Live");
        let parsed = parse_song_display(
            "刘德华 - 我爱你 【广州引进版MV】 VHS 1080P 60FPS (全网首发)",
            "maspicture",
        );
        assert_eq!(parsed.title, "我爱你");

        let mut tracks = vec![
            track("Ella陈嘉桦 Live", 240, 1),
            track("星空", 240, 1),
            track("我就是从这首歌开始入坑", 240, 1),
        ];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "星空");
    }

    #[test]
    fn leftover_show_and_collab_titles_are_cleaned() {
        let parsed = parse_song_display("李克勤 - 一生不变/BBE音效/TVB版", "音乐台");
        assert_eq!(parsed.title, "一生不变");
        let parsed = parse_song_display("黄品源、莫文蔚 - 那么爱你为什么(MTV)_国语", "怀旧音乐风");
        assert_eq!(parsed.title, "那么爱你为什么");
        let parsed = parse_song_display("【考古】蔡依林LIVE秀-不想让你知道_4K修复版", "ljy1005");
        assert_eq!(parsed.title, "不想让你知道");
        let parsed = parse_song_display("潘玮柏/弦子-不得不爱 DJ版", "不白BuM");
        assert_eq!(parsed.title, "不得不爱");
        let parsed = parse_song_display("任然MV | 一个人 一段故事 一座『凉城』", "音乐人任然");
        assert_eq!(parsed.title, "凉城");
        let parsed = parse_song_display("【𝐇𝐢-𝐑𝐞𝐬无损音质】｜《纽约地铁 (Demo)》- 周杰伦", "VV音乐局");
        assert_eq!(parsed.title, "纽约地铁");
        let parsed = parse_song_display("李克勤 红日 宝丽金原版 LD", "音乐台");
        assert_eq!(parsed.title, "红日");
        let parsed = parse_song_display("孙楠 拯救 竖屏", "音乐台");
        assert_eq!(parsed.title, "拯救");

        let mut tracks = vec![
            track("EXO快乐大本营未播片段之ACE鹿晗", 240, 1),
            track("商演 名场面cut 努力持更", 240, 1),
            track("音响试听", 240, 1),
            track("愿yuan与yu愁chou", 240, 1),
            track("被丈夫伤害后黑化的疯批貌美妻子", 240, 1),
            track("从灿烂到黑白 也许抹掉才是解放", 240, 1),
            track("因为你 所以我", 240, 1),
            track("晴天", 240, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "因为你 所以我");
        assert_eq!(tracks[1].title, "晴天");
    }

    #[test]
    fn mashups_and_clickbait_leftovers_are_dropped_or_repaired() {
        assert!(is_compilation_track(&track(
            "【周杰伦】《夏天的风》多视角多现场最全整合，让你一次听到过瘾！",
            240,
            1
        )));
        assert!(is_compilation_track(&track(
            "【周杰伦x刘瑞琦】夏天的风x美人鱼x半岛铁盒",
            240,
            1
        )));
        assert!(!is_compilation_track(&track("周杰伦x刘瑞琦 说好的幸福呢", 240, 1)));

        let parsed = parse_song_display(
            "五月天最好的一版OAOA开场 是在现场一直创新突破的五月天 也是创造无数感动时刻的五月天 至今难忘的最强音质现场！",
            "Sweet五迷音乐台",
        );
        assert_eq!(parsed.title, "OAOA Live");
        assert_eq!(parsed.artist, "五月天");

        let mut tracks = vec![track("至今难忘的最强 Live", 240, 1), track("干杯", 240, 1)];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "干杯");
    }

    #[test]
    fn concert_talk_and_wrong_owner_songs_are_dropped() {
        let mut tracks = vec![
            track("开场talk-Tank宁波2026.12.26", 240, 1),
            track("漂流瓶talk~Tank宁波2026.12.26", 240, 1),
            track("花香", 240, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "花香");

        let parsed = parse_song_display("开场talk-Tank宁波2026.12.26", "一只鱼晨_tk");
        assert_ne!(parsed.title.to_ascii_lowercase(), "talk");

        let mut tracks = vec![track("哈尔滨", 240, 1), track("哈尔滨场", 240, 1), track("唯一", 240, 1)];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "唯一");

        let mut tracks = vec![
            track("李荣浩《我不难过》百万豪装录音棚大声听", 240, 1),
            track("李荣浩《模特》", 240, 1),
            track("周杰伦&蔡依林《给我一首歌的时间》", 240, 1),
        ];
        retain_original_song_owner_matches(&mut tracks, "李荣浩");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "李荣浩《模特》");

        let mut tracks = vec![track("周杰伦&蔡依林《给我一首歌的时间》", 240, 1)];
        retain_original_song_owner_matches(&mut tracks, "蔡依林");
        assert_eq!(tracks.len(), 1);

        let parsed = parse_song_display(
            "【8K】极限画质 周杰伦&蔡依林《给我一首歌的时间》",
            "同学们的音乐君",
        );
        assert_eq!(parsed.title, "给我一首歌的时间");
        assert_eq!(parsed.artist, "周杰伦 & 蔡依林");

        let parsed = parse_song_display("林俊杰 X 谢金燕 - 姐姐 Live 时线新地球演唱会", "音乐台");
        assert_eq!(parsed.title, "姐姐 Live");
        assert_eq!(parsed.artist, "林俊杰 & 谢金燕");

        let parsed = parse_song_display(
            "【4K 60FPS修复】林俊杰&李健合唱《传奇》LIVE JJ20演唱会武汉站-超清官摄",
            "音乐台",
        );
        assert_eq!(parsed.title, "传奇 Live");
        assert_eq!(parsed.artist, "林俊杰 & 李健");

        let mut tracks = vec![
            track("林俊杰《美人鱼》", 240, 1),
            track("林俊杰《江南》", 240, 1),
            track("孙楠VS林俊杰A4~Eb5，这是一个友好向视频", 240, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
        retain_original_song_owner_matches(&mut tracks, "林俊杰");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "林俊杰《江南》");
    }

    #[test]
    fn english_singer_queries_keep_the_full_name() {
        let parsed = parse_song_display(
            "霉霉《Love Story》超清MV｜Taylor Swift 泰勒·斯威夫特",
            "音乐台",
        );
        assert_eq!(parsed.title, "Love Story");
        assert_eq!(parsed.artist, "Taylor Swift");

        let parsed = parse_song_display("The Weeknd-A Lonely Night【𝗛𝗶-𝗥𝗲𝘀无损】", "音乐台");
        assert_eq!(parsed.title, "A Lonely Night");
        assert_eq!(parsed.artist, "The Weeknd");

        let parsed = parse_song_display("Hello - Adele【Hi-Res】百万级装备试听", "音乐台");
        assert_eq!(parsed.title, "Hello");
        assert_eq!(parsed.artist, "Adele");

        let mut tracks = vec![track("Love Story", 240, 1), track("Style", 240, 1)];
        tracks[0].artist.name = "Taylor".into();
        tracks[1].artist.name = "Swift".into();
        refine_display_with_query(&mut tracks, "Taylor Swift");
        retain_display_singer_matches(&mut tracks, "Taylor Swift");
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].artist.name, "Taylor Swift");
        assert_eq!(tracks[1].artist.name, "Taylor Swift");

        let mut tracks = vec![track("After Hours", 240, 1)];
        tracks[0].artist.name = "Weeknd".into();
        retain_query_matches(
            &mut vec![track("【Hi-Res】After Hours - The Weeknd", 240, 1)],
            "The Weeknd",
        );
        refine_display_with_query(&mut tracks, "The Weeknd");
        retain_display_singer_matches(&mut tracks, "The Weeknd");
        retain_display_song_matches(&mut tracks, "The Weeknd");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].artist.name, "The Weeknd");

        let mut tracks = vec![track("Hello", 240, 1), track("Someone Like You", 240, 1)];
        tracks[0].artist.name = "Adele".into();
        tracks[1].artist.name = "Adele".into();
        retain_display_song_matches(&mut tracks, "Adele Hello");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Hello");

        let mut tracks = vec![
            track("真假阿呆 阿黛尔 小品", 240, 1),
            track("Hello", 240, 1),
            track("中英", 240, 1),
            track("live show", 240, 1),
        ];
        retain_song_like_raw_tracks(&mut tracks);
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Hello");

        let mut tracks = vec![track("Love Story", 240, 1)];
        tracks[0].artist.name = "taylor swift".into();
        refine_display_with_query(&mut tracks, "Taylor Swift Love Story");
        assert_eq!(tracks[0].artist.name, "Taylor Swift");

        let parsed = parse_song_display("Imagine Dragons - Shots 中英字幕", "音乐台");
        assert_eq!(parsed.title, "Shots");
        assert_eq!(parsed.artist, "Imagine Dragons");

        let parsed = parse_song_display("don't ed sheeran (无消音) 黄老板", "音乐台");
        assert_eq!(parsed.title.to_ascii_lowercase(), "don't");

        let parsed = parse_song_display("Beyoncé - Halo", "音乐台");
        assert_eq!(parsed.title, "Halo");
        assert_eq!(parsed.artist, "Beyonce");

        let parsed = parse_song_display("Beyoncé Halo", "音乐台");
        assert_ne!(parsed.title, "Beyonc");
        let parsed = parse_song_display("Beyoncé", "音乐台");
        assert_ne!(parsed.title, "Beyonc");
        let parsed = parse_song_display("Halo Beyoncé", "音乐台");
        assert_ne!(parsed.title, "Beyonc");

        let parsed = parse_song_display("Adele - Hello One Night Only", "音乐台");
        assert_eq!(parsed.title, "Hello");
        assert_eq!(parsed.artist, "Adele");

        let parsed = parse_song_display("Linkin Park - In the End - Hybrid Theory", "音乐台");
        assert_eq!(parsed.title, "In the End");
        assert_eq!(parsed.artist, "Linkin Park");

        let parsed = parse_song_display("Coldplay YellowHi", "音乐台");
        assert_eq!(parsed.title, "Yellow");

        let parsed = parse_song_display("ROSÉ & Bruno Mars - APT.", "音乐台");
        assert_eq!(parsed.title, "APT");
        assert_eq!(parsed.artist, "ROSÉ & Bruno Mars");

        let mut tracks = vec![
            track("Hong Kong", 240, 1),
            track("Hello", 240, 1),
            track("🌈", 240, 1),
            track("The", 240, 1),
        ];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Hello");

        let mut tracks = vec![
            track("Coldplay Uptown Funk", 240, 1),
            track("Coldplay Yellow", 240, 1),
        ];
        retain_original_song_owner_matches(&mut tracks, "Coldplay");
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Coldplay Yellow");

        let mut tracks = vec![track("bored", 240, 1)];
        tracks[0].artist.name = "碧梨种植园".into();
        refine_display_with_query(&mut tracks, "碧梨");
        assert_eq!(tracks[0].artist.name, "Billie Eilish");

        let mut tracks = vec![
            track("Hosea", 240, 1),
            track("新装备", 240, 1),
            track("新专最佳", 240, 1),
            track("回声", 240, 1),
            track("高 收藏向", 240, 1),
            track("神级混搭", 240, 1),
            track("晴天", 240, 1),
        ];
        retain_song_like_tracks(&mut tracks);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "晴天");

        let parsed = parse_song_display("Taylor Swift - Cannonball with Justin Bieber", "音乐台");
        assert_eq!(parsed.title, "Cannonball");

        let mut tracks = vec![track("Poker Face", 240, 1), track("给我一首歌的时间", 240, 1)];
        tracks[0].artist.name = "Adele & Lady Gaga".into();
        tracks[1].artist.name = "周杰伦 & 蔡依林".into();
        rewrite_known_owner_artist(&mut tracks);
        assert_eq!(tracks[0].artist.name, "Lady Gaga");
        assert_eq!(tracks[1].artist.name, "周杰伦 & 蔡依林");

        let mut tracks = vec![
            track("Love Story", 240, 1),
            track("love story", 240, 1),
            track("Love Story Live", 240, 1),
            track("Style", 240, 1),
        ];
        for item in &mut tracks {
            item.artist.name = "Taylor Swift".into();
        }
        tracks[1].id.bvid = "BV1dup".into();
        dedupe_display_songs(&mut tracks);
        let titles: Vec<_> = tracks.iter().map(|item| item.title.as_str()).collect();
        assert_eq!(titles, vec!["Love Story", "Love Story Live", "Style"]);
    }
}
