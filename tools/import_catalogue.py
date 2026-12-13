"""Import zapret2-gui 78bc61e (v1.6.0, MIT) strategy data into data/strategies.toml.

    python -I tools/import_catalogue.py <zapret2-gui dir> > data/strategies.toml

Copies the blobs the kept strategies reference into data/blobs/. Data only: the kinlay0
.bat files, the blob table and strategy order in imported_strategies.rs, and the
zapret2 argument lists transcribed from supervisor.rs.
"""
import os
import re
import shlex
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
BLOBS_OUT = os.path.join(HERE, "..", "data", "blobs")

# Profile filters removed from every profile (A14): the site filter is added at launch.
STRIP = ("--hostlist", "--ipset")
GAME_SECTIONS = {"gamefiltertcp", "gamefilterudp"}
LUA_INITS = ["zapret-lib.lua", "zapret-antidpi.lua", "zapret-auto.lua"]

WF = "--wf-tcp-out=80,443,2053,2083,2087,2096,8443"
WF_UDP = "--wf-udp-out=443,19294-19344,50000-65535"
DISCORD_VOICE = ["--new=discord_voice", "--filter-udp=19294-19344,50000-65535", "--payload=all",
                 "--out-range=n1-n4", "--lua-desync=fake:blob=discord_udp:repeats=6"]

# supervisor.rs build_ultimate_args_with_auto (auto off).
ULTIMATE = [
    WF, WF_UDP, "--lua-init=@{lua}/zapret-lib.lua", "--lua-init=@{lua}/zapret-antidpi.lua",
    "--blob=quic_google:@{blobs}/quic_initial_www_google_com.bin",
    "--blob=discord_udp:@{blobs}/ACTIVE_DISCORD_UDP.bin",
    "--blob=tls_google:@{blobs}/tls_clienthello_www_google_com.bin",
    "--blob=tls_max_ru:@{blobs}/tls_clienthello_max_ru.bin",
    "--blob=stun2:@{blobs}/stun2.bin",
    "--new=quic_youtube", "--filter-udp=443", "--hostlist={lists}/list-general.txt",
    "--hostlist={lists}/list-general-user.txt", "--hostlist-exclude={lists}/list-exclude.txt", "--payload=quic_initial", "--lua-desync=fake:blob=quic_google:repeats=11",
    *DISCORD_VOICE,
    "--new=discord_media", "--filter-tcp=443,2053,2083,2087,2096,8443", "--hostlist-domains=discord.media",
    "--payload=tls_client_hello", "--out-range=n1-n4",
    "--lua-desync=fake:blob=tls_google:repeats=8:tcp_ts=1000",
    "--lua-desync=multisplit:pos=2:seqovl=681:seqovl_pattern=tls_google:tcp_ts=1000",
    "--new=youtube_4k", "--filter-tcp=443", "--hostlist={lists}/list-google.txt",
    "--payload=tls_client_hello", "--out-range=n1-n4",
    "--lua-desync=fake:blob=tls_google:repeats=8:tcp_ts=1000:ip_id=zero",
    "--lua-desync=multisplit:pos=2:seqovl=681:seqovl_pattern=tls_google:tcp_ts=1000:ip_id=zero",
    "--new=general_https", "--filter-tcp=80,443", "--hostlist={lists}/list-general.txt",
    "--hostlist={lists}/list-general-user.txt", "--hostlist-exclude={lists}/list-exclude.txt",
    "--payload=tls_client_hello", "--out-range=n1-n4",
    "--lua-desync=fake:blob=tls_max_ru:repeats=8:tcp_ts=1000",
    "--lua-desync=multisplit:pos=2:seqovl=664:seqovl_pattern=tls_max_ru:tcp_ts=1000",
    "--new=general_http", "--filter-tcp=80", "--hostlist={lists}/list-general.txt", "--payload=http_req",
    "--lua-desync=fake:blob=tls_max_ru:tcp_ts=1000",
    "--lua-desync=multisplit:pos=2:seqovl=664:seqovl_pattern=tls_max_ru:tcp_ts=1000",
    "--new=ipset_fallback", "--filter-tcp=80,443,8443", "--ipset={lists}/ipset-all.txt",
    "--hostlist-exclude={lists}/list-exclude.txt", "--payload=tls_client_hello", "--out-range=n1-n4",
    "--lua-desync=fake:blob=tls_max_ru:repeats=8:tcp_ts=1000",
    "--lua-desync=multisplit:pos=2:seqovl=664:seqovl_pattern=tls_max_ru:tcp_ts=1000",
]

# supervisor.rs build_lua_preset_args, Full mode, preset zapret-antidpi.lua (stock Lua).
ANTIDPI = [
    WF, WF_UDP,
    "--blob=discord_udp:@{blobs}/ACTIVE_DISCORD_UDP.bin",
    "--blob=quic_google:@{blobs}/quic_initial_www_google_com.bin",
    "--filter-tcp=80,443,2053,2083,2087,2096,8443",
    "--lua-init=@{lua}/zapret-lib.lua", "--lua-init=@{lua}/zapret-antidpi.lua",
    "--payload=tls_client_hello",
    "--lua-desync=fake:blob=fake_default_tls:tcp_md5:tls_mod=rnd,rndsni,dupsid",
    "--payload=http_req", "--lua-desync=fake:blob=fake_default_http:tcp_md5",
    "--payload=tls_client_hello,http_req",
    "--lua-desync=multisplit:pos=2:seqovl=5:seqovl_pattern=0x1603030000",
    *DISCORD_VOICE,
    "--new=quic", "--filter-udp=443", "--payload=quic_initial", "--lua-desync=fake:blob=quic_google:repeats=11",
]

PTCL_BASE = ["--wf-tcp-out=80,443", "--wf-tcp-in=80,443", "--wf-tcp-empty=0",
             "--lua-init=@{lua}/zapret-lib.lua", "--lua-init=@{lua}/zapret-antidpi.lua",
             "--filter-tcp=80,443", "--payload=tls_client_hello"]
PTCL = [
    ("ptcl-fake-md5", "fake (md5)", "fake:blob=fake_default_tls:tcp_md5:repeats=6"),
    ("ptcl-hostfakesplit-md5", "hostfakesplit (md5)", "hostfakesplit:tcp_md5:repeats=6"),
    ("ptcl-fakedsplit-md5", "fakedsplit (md5)", "fakedsplit:pos=midsld:tcp_md5"),
    ("ptcl-fake-ttl6", "fake (ttl 6)", "fake:blob=fake_default_tls:ip_ttl=6:repeats=6"),
    ("ptcl-multisplit-seqovl", "multisplit (seqovl)", "multisplit:pos=10,midsld:seqovl=1"),
]


def strip_lists(args):
    return [a for a in args if not a.startswith(STRIP)]


def no_empty_first_profile(args):
    """winws2 picks the first matching profile; a filterless first block with no desync swallows all traffic."""
    first = next(i for i, a in enumerate(args) if a.startswith("--new"))
    if not any(a.startswith(("--filter-", "--lua-desync")) for a in args[:first]):
        args[first] = "--name=" + args[first].split("=", 1)[1]
    return args


def parse_bat(path):
    lines = open(path, encoding="utf-8").read().splitlines()
    start = next(i for i, line in enumerate(lines) if "winws2.exe" in line)
    tail = " ".join(line.rstrip().rstrip("^") for line in lines[start:])
    tokens = shlex.split(tail.split('winws2.exe"', 1)[1])
    root, profiles, cur = [], [], None
    for tok in tokens:
        if tok == "--new":
            cur = None
        elif tok.startswith("--name="):
            cur = [tok[7:].lower().replace(" ", "_")]
            profiles.append(cur)
        elif cur is None:
            root.append(tok)
        else:
            cur.append(tok)
    return root, profiles


def kinlay0(gui, rs):
    blob_file = dict(re.findall(r'"([a-z0-9_]+)" => "([A-Za-z0-9_.]+\.bin)"', rs))
    entries = re.findall(r'id: "(kinlay0-[a-z0-9-]+)",\s*name: "[^"]*",\s*filename: "([^"]+)"', rs)
    out = []
    for sid, bat in entries:
        root, profiles = parse_bat(os.path.join(gui, "strategies", "imported", "kinlay0", bat))
        args = []
        for tok in root:
            if tok.startswith("--lua-init="):
                lua = tok.split("%LUA%", 1)[1]
                if lua != "blobs.lua":
                    args.append("--lua-init=@{lua}/" + lua)
            elif tok.startswith(("--wf-", "--ctrack-")):
                args.append(re.sub(r",%GameFilter(TCP|UDP)%", "", tok))
            else:
                sys.exit(f"{bat}: unexpected root token {tok}")
        if [a.rsplit("/", 1)[1] for a in args if a.startswith("--lua-init")] != LUA_INITS:
            sys.exit(f"{bat}: unexpected lua-init set")
        body, blobs = [], []
        for slug, *pargs in profiles:
            if slug in GAME_SECTIONS:
                continue
            body.append(f"--new={slug}")
            for a in strip_lists(pargs):
                if "%" in a:
                    sys.exit(f"{bat}: unresolved variable in {a}")
                body.append(a)
                for name in re.findall(r"(?:blob|seqovl_pattern|fallback)=([a-z0-9_]+)", a):
                    if not name.startswith("0x") and name != "ch_clone" and not name.startswith("fake_default"):
                        if name not in blob_file:
                            sys.exit(f"{bat}: blob {name} has no file")
                        if name not in blobs:
                            blobs.append(name)
        args += [f"--blob={b}:@{{blobs}}/{blob_file[b]}" for b in blobs]
        name = re.match(r"general \((.+)\)\.bat$", bat).group(1)
        out.append((sid, name, "kinlay0", no_empty_first_profile(args + body)))
    return out


def toml_str(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    gui = sys.argv[1]
    rs = open(os.path.join(gui, "src-tauri", "src", "engine", "imported_strategies.rs"), encoding="utf-8").read()
    catalogue = kinlay0(gui, rs)
    catalogue.append(("zapret2-ultimate", "Ultimate", "zapret2", no_empty_first_profile(strip_lists(ULTIMATE))))
    catalogue.append(("zapret2-antidpi", "antidpi", "zapret2", ANTIDPI))
    catalogue += [(sid, name, "PTCL", PTCL_BASE + ["--lua-desync=" + m]) for sid, name, m in PTCL]

    os.makedirs(BLOBS_OUT, exist_ok=True)
    out = ["# Generated by tools/import_catalogue.py from zapret2-gui 78bc61e (MIT; kinlay0, bol-van).",
           "# Order is the last rank tiebreak. Group \"PTCL\" is shown as \"PTCL (tested 2026-12-13)\" (A12).",
           ""]
    for sid, name, group, args in catalogue:
        for a in args:
            for f in re.findall(r"\{blobs\}/([A-Za-z0-9_.]+)", a):
                shutil.copyfile(os.path.join(gui, "bin", f), os.path.join(BLOBS_OUT, f))
        out += ["[[strategy]]", f"id = {toml_str(sid)}", f"name = {toml_str(name)}", f"group = {toml_str(group)}",
                'engine = "winws2"', "args = ["] + [f"  {toml_str(a)}," for a in args] + ["]", ""]
    sys.stdout.buffer.write("\n".join(out).encode())


if __name__ == "__main__":
    main()
