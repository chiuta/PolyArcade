//! `polyarcade check-update`: verificarea manuală a unei versiuni noi.
//!
//! Rulează numai când utilizatorul o cere. Citește lista versiunilor publicate pe GitHub
//! prin programul `curl` al sistemului; nu descarcă și nu instalează nimic.

use polyarcade_core::t;
use std::cmp::Ordering;
use std::process::Command;

const API: &str = "https://api.github.com/repos/chiuta/PolyArcade";
const RELEASES: &str = "https://github.com/chiuta/PolyArcade/releases";

/// Face verificarea, o tipărește în limba `lang` și întoarce codul de ieșire.
pub fn run(lang: &str) -> i32 {
    let version = env!("CARGO_PKG_VERSION");
    println!("{}", t(lang, "upd_contact"));
    let agent = format!("PolyArcade-check-update/{version}");
    match check(version, |url| fetch(url, &agent)) {
        Ok(Outcome::Newer(v)) => {
            println!(
                "PolyArcade {version}: {} {v}\n{RELEASES}",
                t(lang, "upd_new")
            )
        }
        Ok(Outcome::UpToDate) => println!("PolyArcade {version}: {}", t(lang, "upd_latest")),
        Ok(Outcome::NoReleases) => {
            println!("PolyArcade {version}: {}\n{RELEASES}", t(lang, "upd_none"))
        }
        Err(e) => {
            eprintln!("{} [{e}]", t(lang, "upd_fail"));
            return 1;
        }
    }
    0
}

#[derive(Debug, PartialEq)]
enum Outcome {
    UpToDate,
    Newer(String),
    NoReleases,
}

/// `fetch` primește o adresă și întoarce corpul JSON al unui răspuns 200.
/// Fără lansări, se citesc etichetele.
fn check(
    current: &str,
    mut fetch: impl FnMut(&str) -> Result<String, String>,
) -> Result<Outcome, String> {
    let current = Version::parse(current).ok_or("local version")?;
    let releases = list(&fetch(&format!("{API}/releases?per_page=20"))?)?;
    let mut latest = newest(&releases, "tag_name");
    if latest.is_none() {
        let tags = list(&fetch(&format!("{API}/tags?per_page=30"))?)?;
        latest = newest(&tags, "name");
    }
    Ok(match latest {
        None => Outcome::NoReleases,
        Some(v) if v.cmp_semver(&current) == Ordering::Greater => Outcome::Newer(v.text),
        Some(_) => Outcome::UpToDate,
    })
}

fn list(body: &str) -> Result<Vec<Json>, String> {
    match Json::parse(body) {
        Some(Json::Array(a)) => Ok(a),
        _ => Err("api.github.com: invalid response".into()),
    }
}

/// Cea mai nouă versiune din listă; ciornele și etichetele care nu sunt versiuni se sar.
fn newest(list: &[Json], field: &str) -> Option<Version> {
    list.iter()
        .filter(|o| !matches!(o.get("draft"), Some(Json::Bool(true))))
        .filter_map(|o| match o.get(field) {
            Some(Json::Str(s)) => Version::parse(s),
            _ => None,
        })
        .max_by(|a, b| a.cmp_semver(b))
}

fn fetch(url: &str, agent: &str) -> Result<String, String> {
    let r = Command::new("curl")
        .args(["-sS", "-L", "--proto", "=https"])
        .args(["--connect-timeout", "10", "--max-time", "20"])
        .args(["-A", agent, "-H", "Accept: application/vnd.github+json"])
        .args(["-w", "\n%{http_code}"])
        .arg(url)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !r.status.success() {
        let msg = String::from_utf8_lossy(&r.stderr);
        return Err(msg.lines().next().unwrap_or("curl").trim().to_string());
    }
    let text = String::from_utf8_lossy(&r.stdout);
    let (body, code) = text.rsplit_once('\n').ok_or("curl: invalid output")?;
    match code.trim() {
        "200" => Ok(body.to_string()),
        "403" | "429" => Err(format!("api.github.com: HTTP {}, rate limit", code.trim())),
        other => Err(format!("api.github.com: HTTP {other}")),
    }
}

// ---------- versiuni (semver; `v` la început e permis) ----------

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Id {
    Num(u64),
    Text(String),
}

#[derive(Debug)]
struct Version {
    core: Vec<u64>,
    pre: Vec<Id>,
    text: String,
}

impl Version {
    /// Doar etichete de forma `v?<cifră>…`; altele (`engine-v1`) dau `None`.
    fn parse(tag: &str) -> Option<Version> {
        let text = tag.strip_prefix('v').unwrap_or(tag);
        let no_build = text.split('+').next()?;
        let (base, pre) = match no_build.split_once('-') {
            Some((b, p)) => (b, Some(p)),
            None => (no_build, None),
        };
        let digits = |p: &str| !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit());
        let core = base
            .split('.')
            .map(|p| digits(p).then(|| p.parse().ok()).flatten())
            .collect::<Option<Vec<u64>>>()?;
        let pre = match pre {
            None => Vec::new(),
            Some(s) => s
                .split('.')
                .map(|p| {
                    let ok =
                        !p.is_empty() && p.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-');
                    ok.then(|| p.parse().map_or_else(|_| Id::Text(p.into()), Id::Num))
                })
                .collect::<Option<Vec<_>>>()?,
        };
        Some(Version {
            core,
            pre,
            text: text.to_string(),
        })
    }

    fn cmp_semver(&self, other: &Version) -> Ordering {
        for i in 0..self.core.len().max(other.core.len()) {
            let a = self.core.get(i).copied().unwrap_or(0);
            let b = other.core.get(i).copied().unwrap_or(0);
            if a != b {
                return a.cmp(&b);
            }
        }
        // versiunea finală vine după pre-lansările ei
        match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => self.pre.cmp(&other.pre),
        }
    }
}

// ---------- JSON, strictul necesar ----------

#[derive(Debug, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number,
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, name: &str) -> Option<&Json> {
        match self {
            Json::Object(o) => o.iter().find(|(k, _)| k == name).map(|(_, v)| v),
            _ => None,
        }
    }

    fn parse(text: &str) -> Option<Json> {
        let mut r = Reader {
            s: text.as_bytes(),
            i: 0,
            depth: 0,
        };
        let v = r.value()?;
        r.space();
        (r.i == r.s.len()).then_some(v)
    }
}

struct Reader<'a> {
    s: &'a [u8],
    i: usize,
    depth: u32,
}

impl Reader<'_> {
    fn space(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.space();
        let yes = self.s.get(self.i) == Some(&c);
        if yes {
            self.i += 1;
        }
        yes
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        match *self.s.get(self.i)? {
            b'"' => self.string().map(Json::Str),
            b'[' | b'{' => self.compound(),
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'-' | b'0'..=b'9' => {
                while matches!(
                    self.s.get(self.i),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.i += 1;
                }
                Some(Json::Number)
            }
            _ => None,
        }
    }

    fn word(&mut self, word: &str, v: Json) -> Option<Json> {
        self.s[self.i..].starts_with(word.as_bytes()).then(|| {
            self.i += word.len();
            v
        })
    }

    fn compound(&mut self) -> Option<Json> {
        let object = self.s[self.i] == b'{';
        let end = if object { b'}' } else { b']' };
        self.i += 1;
        self.depth += 1;
        if self.depth > 64 {
            return None;
        }
        let (mut items, mut fields) = (Vec::new(), Vec::new());
        if !self.eat(end) {
            loop {
                if object {
                    self.space();
                    let key = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    fields.push((key, self.value()?));
                } else {
                    items.push(self.value()?);
                }
                if self.eat(end) {
                    break;
                }
                if !self.eat(b',') {
                    return None;
                }
            }
        }
        self.depth -= 1;
        Some(if object {
            Json::Object(fields)
        } else {
            Json::Array(items)
        })
    }

    fn string(&mut self) -> Option<String> {
        if self.s.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let c = *self.s.get(self.i)?;
            self.i += 1;
            match c {
                b'"' => return Some(String::from_utf8_lossy(&out).into_owned()),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    let ch = match e {
                        b'"' | b'\\' | b'/' => e as char,
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => self.unicode()?,
                        _ => return None,
                    };
                    out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                }
                _ => out.push(c),
            }
        }
    }

    fn hex4(&mut self) -> Option<u32> {
        let h = self.s.get(self.i..self.i + 4)?;
        self.i += 4;
        u32::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()
    }

    fn unicode(&mut self) -> Option<char> {
        let mut code = self.hex4()?;
        if (0xD800..0xDC00).contains(&code) && self.s[self.i..].starts_with(b"\\u") {
            self.i += 2;
            let low = self.hex4()?;
            code = 0x10000 + ((code - 0xD800) << 10) + (low.checked_sub(0xDC00)? & 0x3FF);
        }
        Some(char::from_u32(code).unwrap_or('\u{FFFD}'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(t: &str) -> Version {
        Version::parse(t).unwrap_or_else(|| panic!("necitită: {t}"))
    }

    #[test]
    fn semver_order() {
        let order = [
            "0.34.0",
            "0.35.0-alpha",
            "0.35.0-alpha.9",
            "0.35.0-alpha.10",
            "0.35.0-alpha.beta",
            "0.35.0-rc.1",
            "v0.35.0",
            "0.35.1",
            "0.100.0",
            "1.0",
        ];
        for p in order.windows(2) {
            assert_eq!(v(p[0]).cmp_semver(&v(p[1])), Ordering::Less, "{p:?}");
            assert_eq!(v(p[1]).cmp_semver(&v(p[0])), Ordering::Greater, "{p:?}");
        }
        assert_eq!(v("v1").cmp_semver(&v("1.0.0+x")), Ordering::Equal);
        for t in ["", "v", "engine-v1.0.0", "latest", "1..0", "1.a"] {
            assert!(Version::parse(t).is_none(), "{t}");
        }
    }

    const RELEASE_LIST: &str = r#"[
      {"tag_name":"v9.0.0","draft":true},
      {"tag_name":"engine-v7","draft":false},
      {"tag_name":"v0.36.0-beta.2","draft":false,"prerelease":true,"body":"\"x\" \ud83d\ude00\n"},
      {"tag_name":"v0.35.0","draft":false,"id":7,"assets":[],"author":{"site_admin":false,"x":null}}
    ]"#;

    #[test]
    fn releases_skip_drafts_and_keep_prereleases() {
        let r = check("0.35.0", |url| {
            assert!(url.ends_with("/releases?per_page=20"), "{url}");
            Ok(RELEASE_LIST.into())
        });
        assert_eq!(r, Ok(Outcome::Newer("0.36.0-beta.2".into())));
        assert_eq!(
            check("0.36.0", |_| Ok(RELEASE_LIST.into())),
            Ok(Outcome::UpToDate)
        );
    }

    #[test]
    fn without_releases_the_tags_are_read() {
        let mut asked = Vec::new();
        let r = check("0.35.0", |url| {
            asked.push(url.to_string());
            Ok(if url.contains("/tags") {
                r#"[{"name":"engine-v3","commit":{}},{"name":"v0.35.1"}]"#.into()
            } else {
                "[]".into()
            })
        });
        assert_eq!(r, Ok(Outcome::Newer("0.35.1".into())));
        assert_eq!(asked.len(), 2);
        assert!(asked[1].ends_with("/tags?per_page=30"));
        assert_eq!(
            check("0.35.0", |_| Ok("[]".into())),
            Ok(Outcome::NoReleases)
        );
    }

    #[test]
    fn errors_and_broken_answers() {
        assert_eq!(
            check("0.35.0", |_| Err("offline".into())),
            Err("offline".into())
        );
        for body in [r#"{"message":"Not Found"}"#, "<html>", "[", "[1,]", "[] x"] {
            assert!(check("0.35.0", |_| Ok(body.into())).is_err(), "{body}");
        }
        assert!(Json::parse(&"[".repeat(100_000)).is_none());
    }

    #[test]
    fn messages_exist_in_every_language() {
        for key in [
            "upd_contact",
            "upd_latest",
            "upd_new",
            "upd_none",
            "upd_fail",
        ] {
            for lang in polyarcade_core::i18n::complete_langs() {
                assert!(!t(lang, key).is_empty(), "{lang}: {key}");
            }
        }
    }
}
