# Attribution

Raasta is free software under the [GNU General Public License v3.0 or later](LICENSE)
(GPL-3.0-or-later). It is built on other people's work, listed here with their licences.
The Rust crates Raasta links are listed with their licences in `THIRD-PARTY-NOTICES.txt`,
which comes with the installer.

## Shipped in the installer

These files come unchanged from the official zapret2 release
([`data/pinned.toml`](data/pinned.toml) pins the URL and every file's SHA-256). The
installer puts them in `%ProgramData%\Raasta\engine\`; if any goes missing, the app
downloads the same release again. Their source code is at the links below: zapret2 and
WinDivert on GitHub, and the Cygwin runtime at <https://cygwin.com/git/>.

| What | Files | Author | Licence |
|---|---|---|---|
| [zapret2](https://github.com/bol-van/zapret2) v1.0.8 | `winws2.exe`, `lua/*.lua` | bol-van | MIT |
| [WinDivert](https://github.com/basil00/WinDivert), as packaged in the zapret2 release | `WinDivert.dll`, `WinDivert64.sys` | basil00 | LGPL-3.0 or GPL-2.0 (your choice) |
| [Cygwin](https://cygwin.com) runtime, as packaged in the zapret2 release (`winws2.exe` needs it) | `cygwin1.dll` | Cygwin authors | LGPL-3.0-or-later |

## Inside Raasta

| What | Where | From | Licence |
|---|---|---|---|
| Strategy (method) arguments | [`data/strategies.toml`](data/strategies.toml) | [zapret2-gui](https://github.com/mqclass/zapret2-gui) v1.6.0 (`78bc61e`) by mqclass: data only, none of its code | MIT |
| The 26 kinlay0 strategies | [`data/strategies.toml`](data/strategies.toml), group `kinlay0` | [kinlay0/zapret2-discord-youtube-strats](https://github.com/kinlay0/zapret2-discord-youtube-strats) (`ce0cddc`), via zapret2-gui; Flowseal's presets rewritten for zapret2 | MIT |
| Fake-payload blobs | [`data/blobs/`](data/blobs/) | zapret2-gui's `bin/` folder. `quic_initial_www_google_com.bin`, `stun.bin` and `tls_clienthello_www_google_com.bin` are zapret2's own (`files/fake/`, bol-van); `tls_clienthello_retext_ai.bin` is kinlay0's | MIT |
| The design of the site checker and the ranking rule | `crates/raasta-scan`, `crates/raasta-core/src/rank.rs` | [Sluis](https://github.com/rayytor/sluis) (`424218a`) by rayytor. The code was written fresh | GPL-3.0-or-later |
| The app shell: tray, window handling, theme, controls, installer | `crates/raasta-app`, `packaging/windows/Raasta.iss` | [thinkvision-control](https://github.com/MrErrorSan/thinkvision-control) by MrErrorSan | GPL-2.0-or-later, used here under GPL-3.0-or-later |

## MIT licence

zapret2, zapret2-gui and the kinlay0 collection are under the MIT licence. Their
copyright lines:

- zapret2: Copyright (c) 2016-2026 bol-van
- zapret2-gui: Copyright (c) 2026 zapret2-gui Contributors
- kinlay0 collection: Copyright (c) 2016-2026 bol-van, Copyright (c) 2024-2026 Flowseal,
  Copyright (c) 2026 kinlay0

> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
