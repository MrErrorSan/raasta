//! Load `strategies.toml`, fill placeholders, reject unknown placeholders or missing files (A3).

use crate::{EngineKind, Strategy};
use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const STRATEGIES_TOML: &str = include_str!("../../../data/strategies.toml");

macro_rules! blobs {
    ($($f:literal),* $(,)?) => {
        &[$((concat!("blobs/", $f), include_bytes!(concat!("../../../data/blobs/", $f)))),*]
    };
}

/// Files shipped inside the app, as (path under the engine dir, bytes), written at setup.
pub const VENDORED: &[(&str, &[u8])] = blobs![
    "ACTIVE_DISCORD_UDP.bin",
    "quic_initial_rutube_ru.bin",
    "quic_initial_www_google_com.bin",
    "stun.bin",
    "stun2.bin",
    "tls_clienthello_5ka_ru.bin",
    "tls_clienthello_max_ru.bin",
    "tls_clienthello_retext_ai.bin",
    "tls_clienthello_sochi_park.bin",
    "tls_clienthello_steam_chat_com.bin",
    "tls_clienthello_teamspeak_com.bin",
    "tls_clienthello_www_google_com.bin",
    "tls_clienthello_www_sferum_ru.bin",
];

const GAME_PORTS: &str = "1024-65535";

pub struct Paths {
    pub bin: PathBuf,
    pub lua: PathBuf,
    pub lists: PathBuf,
    pub blobs: PathBuf,
}

impl Paths {
    pub fn under(engine_dir: &Path) -> Self {
        Paths {
            bin: engine_dir.join("bin"),
            lua: engine_dir.join("lua"),
            lists: engine_dir.join("lists"),
            blobs: engine_dir.join("blobs"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejected {
    pub id: String,
    pub reason: String,
}

#[derive(Deserialize)]
struct File {
    strategy: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    group: String,
    engine: EngineKind,
    args: Vec<String>,
}

pub fn load(text: &str, paths: &Paths, exists: &dyn Fn(&Path) -> bool) -> (Vec<Strategy>, Vec<Rejected>) {
    let file: File = match toml::from_str(text) {
        Ok(f) => f,
        Err(e) => {
            return (
                Vec::new(),
                vec![Rejected {
                    id: String::new(),
                    reason: e.to_string(),
                }],
            )
        }
    };
    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    for e in file.strategy {
        match e.args.iter().map(|a| fill(a, paths, exists)).collect() {
            Ok(args) => ok.push(Strategy {
                id: e.id,
                name: e.name,
                group: e.group,
                engine: e.engine,
                args,
            }),
            Err(reason) => bad.push(Rejected { id: e.id, reason }),
        }
    }
    (ok, bad)
}

/// Fill one argument. A directory placeholder starts a file path that runs to the end of the argument.
fn fill(arg: &str, paths: &Paths, exists: &dyn Fn(&Path) -> bool) -> Result<String, String> {
    let (mut out, mut rest, mut file_at) = (String::new(), arg, None);
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let j = rest[i..].find('}').ok_or_else(|| format!("unclosed brace in {arg}"))? + i;
        let dir = match &rest[i + 1..j] {
            "bin" => &paths.bin,
            "lua" => &paths.lua,
            "lists" => &paths.lists,
            "blobs" => &paths.blobs,
            "game_tcp" | "game_udp" => {
                out.push_str(GAME_PORTS);
                rest = &rest[j + 1..];
                continue;
            }
            key => return Err(format!("unknown placeholder {{{key}}} in {arg}")),
        };
        file_at.get_or_insert(out.len());
        out.push_str(&dir.to_string_lossy());
        rest = &rest[j + 1..];
    }
    out.push_str(rest);
    match file_at {
        Some(at) if !exists(Path::new(&out[at..])) => Err(format!("missing file {}", &out[at..])),
        _ => Ok(out),
    }
}

fn is_new(arg: &str) -> bool {
    arg == "--new" || arg.starts_with("--new=")
}

/// Add the one site-filter argument to every profile: the first block and each `--new` block (A14).
pub fn with_site_filter(args: &[String], filter: &str) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len() + 8);
    for a in args {
        if is_new(a) {
            out.push(filter.to_string());
        }
        out.push(a.clone());
    }
    out.push(filter.to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> PathBuf {
        PathBuf::from("/ProgramData/Raasta/engine")
    }

    /// The setup layout: the files `data/pinned.toml` installs, plus `VENDORED`.
    fn layout() -> Vec<PathBuf> {
        let pinned: toml::Table = toml::from_str(include_str!("../../../data/pinned.toml")).unwrap();
        let installed: Vec<PathBuf> = pinned["file"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| engine().join(f["dest"].as_str().unwrap()))
            .collect();
        installed
            .into_iter()
            .chain(VENDORED.iter().map(|(rel, _)| engine().join(rel)))
            .collect()
    }

    fn shipped() -> Vec<Strategy> {
        let layout = layout();
        let (ok, bad) = load(STRATEGIES_TOML, &Paths::under(&engine()), &|p| {
            layout.iter().any(|l| l == p)
        });
        assert_eq!(bad, vec![]);
        ok
    }

    fn profiles(args: &[String]) -> impl Iterator<Item = &[String]> {
        args.split(|a| is_new(a))
    }

    fn is_list(arg: &str) -> bool {
        arg.starts_with("--hostlist") || arg.starts_with("--ipset")
    }

    #[test]
    fn shipped_catalogue_loads_and_every_file_is_in_the_layout() {
        let all = shipped();
        assert_eq!(all.len(), STRATEGIES_TOML.matches("[[strategy]]").count());
        let (root, layout) = (engine().to_string_lossy().into_owned(), layout());
        for s in &all {
            for a in &s.args {
                if let Some(at) = a.find(&root) {
                    assert!(layout.iter().any(|l| l == Path::new(&a[at..])), "{}: {a}", s.id);
                }
                assert!(!a.contains('{'), "{}: {a}", s.id);
            }
        }
    }

    #[test]
    fn unknown_placeholder_or_missing_file_is_rejected() {
        let text = r#"
[[strategy]]
id = "bad"
name = "x"
group = "zapret2"
engine = "winws2"
args = ["--filter-tcp={ports}"]

[[strategy]]
id = "gone"
name = "x"
group = "zapret2"
engine = "winws2"
args = ["--lua-init=@{lua}/nope.lua"]

[[strategy]]
id = "good"
name = "x"
group = "zapret2"
engine = "winws2"
args = ["--wf-tcp-out={game_tcp}", "--lua-init=@{lua}/zapret-lib.lua"]
"#;
        let layout = layout();
        let (ok, bad) = load(text, &Paths::under(&engine()), &|p| layout.iter().any(|l| l == p));
        assert_eq!(bad.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["bad", "gone"]);
        assert_eq!(ok.len(), 1);
        assert_eq!(ok[0].args[0], "--wf-tcp-out=1024-65535");
    }

    #[test]
    fn ptcl_group_comes_first_with_exactly_the_five_spec_methods() {
        // QS2: the quick start tries methods in catalogue order.
        let groups: Vec<String> = shipped().into_iter().take(6).map(|s| s.group).collect();
        assert_eq!(groups[..5], ["PTCL"; 5]);
        assert_ne!(groups[5], "PTCL");
        let base = "--wf-tcp-out=80,443 --wf-tcp-in=80,443 --wf-tcp-empty=0 --lua-init=@{lua}/zapret-lib.lua \
                    --lua-init=@{lua}/zapret-antidpi.lua --filter-tcp=80,443 --payload=tls_client_hello";
        let paths = Paths::under(&engine());
        let base: Vec<String> = base.split(' ').map(|a| fill(a, &paths, &|_| true).unwrap()).collect();
        let ptcl: Vec<Strategy> = shipped().into_iter().filter(|s| s.group == "PTCL").collect();
        let methods: Vec<&str> = ptcl.iter().map(|s| s.args.last().unwrap().as_str()).collect();
        assert_eq!(
            methods,
            [
                "--lua-desync=fake:blob=fake_default_tls:tcp_md5:repeats=6",
                "--lua-desync=hostfakesplit:tcp_md5:repeats=6",
                "--lua-desync=fakedsplit:pos=midsld:tcp_md5",
                "--lua-desync=fake:blob=fake_default_tls:ip_ttl=6:repeats=6",
                "--lua-desync=multisplit:pos=10,midsld:seqovl=1",
            ]
        );
        assert!(ptcl.iter().all(|s| s.args[..s.args.len() - 1] == base[..]));
    }

    #[test]
    fn no_shipped_profile_carries_a_list_and_none_is_empty() {
        for s in shipped() {
            for p in profiles(&s.args) {
                assert!(!p.iter().any(|a| is_list(a)), "{}: {p:?}", s.id);
                assert!(
                    p.iter().any(|a| a.starts_with("--lua-desync=")),
                    "{}: empty profile {p:?}",
                    s.id
                );
            }
        }
    }

    #[test]
    fn site_filter_lands_once_in_every_profile() {
        for s in shipped() {
            let filtered = with_site_filter(&s.args, r"--hostlist-exclude=C:\x\list-exclude-user.txt");
            assert_eq!(profiles(&filtered).count(), profiles(&s.args).count());
            for p in profiles(&filtered) {
                assert_eq!(p.iter().filter(|a| is_list(a)).count(), 1, "{}: {p:?}", s.id);
            }
        }
    }
}
