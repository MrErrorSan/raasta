import re
s=open('../src.html',encoding='utf8').read()
def r(a,b,n=1):
    global s
    assert s.count(a)>=1,a
    s=s.replace(a,b)
def cut(a,b,new):
    global s
    i=s.index(a);j=s.index(b,i);s=s[:i]+new+s[j:]
# head
r("DeviantArt won't open on your internet? Raasta gets past blocks on a site's name with one button","DeviantArt won’t open on your internet? Raasta gets past blocks on a site’s name with one button")
r("--rw:clamp(110px,9.5vw,150px)","--rw:clamp(124px,11.7vw,190px)")
# hero css
cut(".hero>div{","h1{",".hero>div{pointer-events:auto;position:absolute;left:calc(var(--m) + var(--rw)*2.6);right:var(--m);top:var(--head);display:flex;flex-direction:column;justify-content:center;align-items:flex-start}\n")
r("h1{font-weight:900;font-size:clamp(44px,min(5.5vw,10.4vh),88px);line-height:.98;letter-spacing:-.034em}\nh1 span{display:block;white-space:nowrap}","h1{font-weight:900;font-size:clamp(40px,min(4.9vw,8.6vh),84px);line-height:1;letter-spacing:-.03em;max-width:13.4em}\nh1 span{display:block}")
r(".hero p{font-size:clamp(20px,1.65vw,25px);line-height:1.4;margin-top:26px;max-width:25em;font-weight:500}",".hero p{font-size:clamp(19px,min(1.7vw,3vh),26px);line-height:1.4;margin-top:20px;max-width:27em;font-weight:500;text-wrap:balance}\n.hero .row1{display:flex;align-items:center;gap:22px;margin-top:28px}")
r("height:64px;padding:0 30px;margin-top:32px;","height:60px;padding:0 28px;border-radius:4px;")
r(".hero .small{font-size:17px;margin-top:14px;font-weight:500}",".hero .small{font-size:17px;margin:0;font-weight:500}")
cut(".road .w{",".world{",".cast{pointer-events:none}\n")
cut(".still-hero{",".steps{","")
r("font-size:clamp(29px,3.6vw,62px)","font-size:clamp(28px,3.4vw,58px)")
r("padding:0 18px;line-height:38px}","padding:0 18px;line-height:38px;border-radius:4px}")
# app + booth
r(".app{position:absolute;width:360px;height:384px;transform-origin:0 0}",".app{position:absolute;width:360px;height:384px;transform-origin:0 0;z-index:2;border-radius:8px;box-shadow:8px 11px 22px #2a040c73}")
r(".app img{position:absolute;inset:0;width:360px;height:auto;opacity:0}",".app img{position:absolute;inset:0;width:360px;height:auto;opacity:0;border-radius:8px}")
cut(".plate{","/* Without motion",""".booth{position:absolute;--pf:34px;color:#fff;aspect-ratio:3/1.4;display:flex;flex-direction:column;justify-content:center;padding:0 0 0 34px;font-size:18px;line-height:1.3;font-weight:500;white-space:nowrap}
.booth::before{content:"";position:absolute;z-index:-1;left:-13.333%;top:-28.571%;width:126.667%;height:157.143%;background:url(assets/b/booth.webp) 0 0/100% 100%}
.booth b{display:block;position:relative;font-weight:800;font-size:var(--pf);line-height:1.15;letter-spacing:-.01em;margin:12px 0 12px;height:1.15em}
.booth b span{position:absolute;left:0;top:0}
.booth b i{font-style:normal}
.booth .v{position:relative;height:1.3em}
.booth .v span{position:absolute;left:0;top:0;opacity:0;font-weight:700}
.booth .v .on{opacity:1}

""")
r("/* Without motion","html:not(.move) .ride{margin-top:0}\nhtml:not(.move) .stage{height:auto;min-height:0}\nhtml:not(.move) .hero{position:static}\nhtml:not(.move) .hero>div{position:static;display:block;padding:56px var(--m) 20px;max-width:1100px}\nhtml:not(.move) .stage>.road,html:not(.move) .world{display:none}\n/* Without motion")
r(".stills{background:var(--crimson);padding:10px 0 90px;",".stills{position:relative;z-index:1;background:var(--crimson);padding:10px 0 80px;box-shadow:0 6px 14px #16010673;")
r("max-width:calc(900px + 2*var(--m))","max-width:calc(900px + 2*var(--m))")
r(".stills svg{width:min(100% - var(--m),760px);height:auto;overflow:visible;margin-left:var(--m)}\nhtml:not(.move) .apron{height:0}\n",".stills svg{width:min(100% - var(--m),760px);height:auto;overflow:visible;margin-left:var(--m)}\n")
r(".stills figure img{width:min(300px,100%);height:auto}",".stills figure img{width:min(300px,100%);height:auto;border-radius:8px;box-shadow:8px 11px 22px #2a040c73}")
# opened
cut(".white{","section{position:relative}",""".lane{padding-right:calc(var(--rw) + 64px)}
.opened .in{padding-top:92px;padding-bottom:120px}
.opened h2{font-size:clamp(34px,4.7vw,72px);letter-spacing:-.028em;line-height:1.02;max-width:12em}
.opened p{font-size:clamp(18px,1.6vw,22px);line-height:1.45;font-weight:500;margin-top:18px;max-width:34em}
.prints{display:grid;grid-template-columns:.657fr 1.117fr .622fr;gap:18px;margin-top:56px}
.prints img{width:100%;height:auto;box-shadow:1px 1px 0 #bda6a9,3px 4px 5px #160106b3,6px 8px 14px #16010680}

""")
r(".cross{height:calc(var(--rw) + 64px)}",".cross{height:calc(var(--rw) + 64px)}\n.pic{display:none;width:min(640px,100%);height:auto;overflow:hidden}\n.shot{border-radius:8px;box-shadow:8px 11px 22px #1601068c}")
r(".deep{background:var(--deep);--g:var(--deep)}",".deep{background:var(--deep)}")
cut(".switch .in{",".end{",""".switch .in{display:grid;grid-template-columns:minmax(0,1fr) 360px;gap:64px;align-items:center;padding-top:110px;padding-bottom:110px;padding-right:calc(var(--m) + var(--rw) + 90px)}
.turn{position:relative;height:404px;width:360px}
.turn img{position:absolute;left:0;top:0;width:360px;height:auto}
.move .turn img{opacity:0}
.move .turn img.on{opacity:1}
html:not(.move) .turn .x{display:none}
.switch p,.will p,.vpn p,.before p{margin-top:16px}

.will .in{padding-top:44px;padding-bottom:104px}
.ask{position:absolute;top:96px;left:var(--m);width:calc(50vw - var(--m) - var(--rw)*.5 - 60px)}
.ask h2{font-size:clamp(34px,4.7vw,72px);letter-spacing:-.028em}
.ask p{font-size:clamp(18px,1.5vw,21px);line-height:1.45;max-width:27em}
.will [data-c=over]{display:none}
.fork{height:calc(var(--rw)*3.5)}
.two{display:grid;grid-template-columns:calc(36vw - var(--m) - var(--rw)*.5 - 44px) calc(36vw - var(--m) - var(--rw)*.5 - 44px);justify-content:space-between}
.stub{display:none}
""")
r(".end{height:1px;margin-top:56px}\n.unsure{margin:96px 0 0 calc(var(--rw) + 44px);",".end{height:1px;margin-top:calc(var(--rw)*.95)}\n.unsure{margin:88px 0 0 calc(36vw - var(--m) + var(--rw)*.5 + 48px);")
cut(".vpn .in{",".before .in{",""".vpn .in{padding-top:40px;padding-bottom:40px;display:grid;align-items:center}
.vpn .txt{width:calc(36vw - var(--m) - var(--rw)*.5 - 44px)}
.vpn h2{font-size:clamp(36px,4.9vw,76px);letter-spacing:-.03em;line-height:1}
.vpn .txt p{font-size:clamp(18px,1.5vw,21px);line-height:1.45;margin-top:20px}
.ways{position:absolute;left:0;right:0;top:0;bottom:0}
.ways i{position:absolute;height:1px;width:1px}
.ways [data-c=v1]{top:calc(50% - var(--rw)*1.55)}
.ways [data-c=v2]{top:calc(50% + var(--rw)*1.55)}
.vpn{min-height:calc(var(--rw)*5.4);display:grid}

""")
r(".before .in{padding-top:96px;padding-bottom:70px}\n.before h2{margin-left:calc(var(--rw) + 56px)}",".before .in{padding-top:40px;padding-bottom:90px;padding-left:calc(var(--m) + var(--rw) + 64px)}\n.before h2{margin-top:52px;max-width:14em}")
cut(".row{display:grid",".win{",""".row{display:grid;gap:36px 56px;align-items:center;margin-top:84px}
.row.a{margin-top:44px}
.row.b{grid-template-columns:430px minmax(0,1fr)}
.row.c{grid-template-columns:430px minmax(0,1fr)}
.row.c img{order:-1}
.row.c img{width:360px;height:auto}
.row .txt p{max-width:32em}
""")
cut(".ss{",".blue strong{",""".ss{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:24px;max-width:960px}
.blue{background:#0061b0;color:#fff;padding:24px 26px 26px;min-height:300px;font-size:15px;display:flex;flex-direction:column;align-items:flex-start;box-shadow:8px 11px 22px #1601068c}
""")
r(".blue .bs{position:absolute;right:22px;bottom:20px;display:flex;gap:12px}",".blue .bs{margin-top:auto;align-self:flex-end;display:flex;gap:40px;padding-top:26px}")
r("border-radius:8px;overflow:hidden;font-size:15px}","border-radius:8px;overflow:hidden;font-size:15px;box-shadow:8px 11px 22px #1601068c}")
# install
r(".install .in{padding-top:70px;",".install .in{padding-top:84px;")
cut(".go{",".go svg{",""".go{position:relative;display:inline-flex;height:var(--rw);padding:calc(var(--rw)*.13);margin:46px 0 40px;text-decoration:none}
.go>span{display:flex;align-items:center;gap:20px;background:var(--deep);color:var(--white);border-radius:4px;padding:0 38px;font-weight:800;font-size:clamp(21px,2.3vw,32px);letter-spacing:-.012em;white-space:nowrap}
.go:hover>span{background:#7c172c}
.go:active>span{background:#470b17}
.go:focus-visible{outline-offset:6px}
""")
# mobile
cut("@media (max-width:1099px){","header nav{display:contents}","""@media (max-width:1099px){
  :root{--rw:56px;--m:24px}
  .in,.before .in,.install .in{padding-left:82px;padding-right:22px}
  header{gap:18px;font-size:16px}
  header .dl{padding:0 14px}
  .hero>div{left:24px;right:24px;top:calc(var(--head) + 24px);display:block}
  h1{font-size:clamp(33px,min(9.4vw,5.6vh),64px)}
  .hero p{font-size:clamp(17px,2.3vh,22px);margin-top:14px}
  .hero .row1{flex-wrap:wrap;gap:8px 18px;margin-top:20px}
  .get{height:54px;padding:0 22px;font-size:19px}
  .hero .small{font-size:16px}
  .steps h2{font-size:clamp(26px,5.2vw,44px)}
  .steps p{margin-top:8px}
  .booth{font-size:15.5px;padding-left:20px}
  .booth b{margin:7px 0}
  .pass{bottom:auto;display:none!important}
  .lane{padding:0}
  .opened .in{padding:56px 84px 64px 24px}
  .ask{position:static;width:auto;margin-bottom:36px}
  .prints{grid-template-columns:.657fr .622fr;gap:12px;margin-top:36px;max-width:560px}
  .prints img:nth-child(2){grid-column:1/-1;order:-1}
  .prints img{height:100%;object-fit:cover}
  .switch .in{display:block;padding-top:0;padding-bottom:64px;padding-right:22px}
  .switch .cross{height:190px;margin-bottom:12px}
  .turn{margin-top:32px;width:min(300px,100%);height:auto;aspect-ratio:360/404}
  .turn img{width:100%}
  .will .in{padding-top:44px;padding-bottom:56px}
  .fork{height:28px}
  .two{display:block}
  .two>div+div{margin-top:44px}
  .stub{display:block;height:200px;margin-top:4px}.end{display:none}
  .vpn{display:block;min-height:0}
  .vpn .in{display:block;padding-top:40px;padding-bottom:30px}
  .vpn .txt{width:auto}
  .ways{position:relative;height:330px;margin-top:16px}
  .ways [data-c=v1]{top:70px}
  .ways [data-c=v2]{top:270px}
  .before .in{padding-top:36px;padding-bottom:56px}
  .before h2{margin-top:0}
  .before .cross{display:none}
  .row.a,.row.b,.row.c{margin-top:56px;grid-template-columns:minmax(0,1fr);gap:22px;justify-items:start}
  .row.a{margin-top:36px}
  .row.b .txt{order:-1}
  .row.c img{order:0}
  .install .in{padding-top:44px;padding-bottom:70px}
  .go{display:flex;width:max-content;max-width:100%;margin:40px 0 30px;padding:7px 7px 7px 0}
  .go>span{padding:0 15px;gap:10px;font-size:clamp(17px,4.5vw,24px)}
  .facts{grid-template-columns:1fr;gap:26px}
  .name{align-items:flex-start;text-align:left}
  .asks{grid-template-columns:1fr;gap:28px;padding-top:64px;padding-bottom:70px}
}
@media (max-width:719px){
  .stills svg{width:480px;margin-left:-8px;max-width:none}
  header nav a:not(.dl){display:none}
  .row.c img{width:min(300px,100%)}
  .ss{grid-template-columns:minmax(0,1fr)}
  .blue{min-height:0;padding:20px 20px 22px}
  .blue strong{font-size:20px}
}
""")
i=s.index("/* No JavaScript: the road");j=s.index("</style>");s=s[:i]+"""/* No JavaScript: the road can't be laid, so the fork and the VPN's way round are pictures. */
html:not(.js) .road,html:not(.js) .cross,html:not(.js) .fork,html:not(.js) .ways,html:not(.js) .end{display:none}
html:not(.js) .pic{display:block;margin:40px 0}
html:not(.js) .in{padding-left:var(--m)!important;padding-right:var(--m)!important}
html:not(.js) .two{grid-template-columns:repeat(2,minmax(0,34em));gap:32px 48px;justify-content:start}
html:not(.js) .ask{position:static;width:auto}
html:not(.js) .vpn{min-height:0}
html:not(.js) .vpn .txt{width:auto;max-width:34em}
html:not(.js) .go{padding-left:0}
@media (max-width:719px){html:not(.js) .two{display:block}}
"""+s[j:]
# body
r('>Download</a></nav>','>Download for Windows</a></nav>')
i=s.index('  <svg class="still-hero"');j=s.index('  <ol class="steps">')
s=s[:i]+"""  <svg class="road" id="map" aria-hidden="true"><g class="cam"></g></svg>
  <div class="world" id="world" aria-hidden="true">
    <div class="booth"><div>Your internet provider reads</div><b><span></span><span></span><span></span></b><div class="v"><span>Not on its list. It lets it pass.</span><span>On its list. It cuts the connection.</span><span>Not a name on its list. It lets it pass.</span><span>Waiting for the next name.</span></div></div>
    <div class="app">
      <img src="assets/app/main-off-light.webp" width="720" height="768" alt=""><img src="assets/app/main-connecting-light.webp" width="720" height="768" alt=""><img src="assets/app/main-connected-light.webp" width="720" height="768" alt="">
      <span class="ring"></span>
      <svg class="ptr" viewBox="0 0 20 28"><path d="M1.5 1.5v20.2l4.7-4.4 3 7.2 3.9-1.6-3-7.1h6.6z" fill="#fff" stroke="#5e1020" stroke-width="1.6" stroke-linejoin="round"/></svg>
    </div>
  </div>
  <svg class="road rider" id="rider" aria-hidden="true"><g class="cam"></g></svg>
  <div class="hero"><div>
    <h1><span>DeviantArt is up.</span> Your ISP reads the name and cuts you off.</h1>
    <p>Raasta is a free Windows app that gets you through on your own connection. It isn’t a VPN.</p>
    <div class="row1"><a class="get" href="#install">Download for Windows</a><p class="small">Version 0.0.1, a test release.</p></div>
  </div></div>
"""+s[j:]
r("<h2>It’s on the list. The connection is cut.</h2>","<h2>It’s on the list, so the connection is cut.</h2>")
r("<p>Same road, same connection, no detour.</p>","<p>Same road, same connection.</p>")
i=s.index('<div class="apron">');j=s.index('<section class="deep on-deep will"')
s=s[:i]+"""<section class="deep on-deep opened" id="opens" tabindex="-1"><svg class="road" data-road aria-hidden="true"></svg>
  <div class="in"><div class="lane" style="padding-left:0">
    <h2>DeviantArt opens, on your own connection.</h2>
    <p>Raasta only changes the first moment, when the name is said. There’s no server in between.</p>
    <div class="prints">
      <img src="assets/b/shower.webp" width="538" height="819" alt="Hiroshige: people crossing a bridge in sudden rain">
      <img src="assets/b/tiger.webp" width="891" height="798" alt="Rousseau: a tiger and a buffalo in a jungle">
      <img src="assets/b/flowers.webp" width="510" height="820" alt="Redon: flowers in a tall vase against yellow">
    </div>
  </div></div>
</section>

<section class="crimson switch"><svg class="road" data-road aria-hidden="true"></svg>
  <div class="in">
    <div><div class="cross small-only" data-c="over"></div><h2>If the filter changes, Raasta switches by itself.</h2><p>It has 33 methods and checks your test sites every hour. When a method stops working, it tries another.</p></div>
    <div class="turn"><img class="shot x" src="assets/app/main-connected-light.webp" width="720" height="768" alt=""><img class="shot" src="assets/app/main-switching-light.webp" width="720" height="808" alt="The Raasta window: Connecting, trying another method"><img class="shot x" src="assets/app/main-connected-light.webp" width="720" height="768" alt=""></div>
  </div>
</section>

"""+s[j:]
s=s.replace('data-road="2"','data-road')
r('''    <div class="cross" data-c="fork"></div>
''','''    <!--FORK-->
    <div class="cross big-only" data-c="over"></div>
    <div class="fork"></div>
''')
r('<div><div class="cross stub" data-c="stub"></div><h3>Blocked by address: no</h3>','<div><h3>Blocked by address: no</h3>')
r('and no method can fix those.</p><div class="end" data-c="end"></div>','and no method can fix those.</p><div class="cross stub" data-c="stub"></div><div class="end" data-c="end"></div>')
i=s.index('    <div class="cross" data-c="v1"></div>');j=s.index('  </div>\n</section>',i)
s=s[:i]+"""    <div class="txt"><h2>It isn’t a VPN.</h2><p>A VPN sends you round through a company’s server. With Raasta your IP address stays the same, and your provider can still see which sites you visit.</p></div>
    <div class="ways" aria-hidden="true"><i data-c="v1"></i><i data-c="v2"></i></div>
    <!--VPN-->
"""+s[j:]
r('''  <div class="in">
    <h2>You’ll meet three questions''','''  <div class="in">
    <div class="cross" data-c="b1"></div>
    <h2>You’ll meet three questions''')
r('    <div class="cross" data-c="b1"></div>\n    <div class="row b">','    <div class="row b">')
r('    <div class="cross" data-c="b2"></div>\n','')
r('<div style="height:38px"></div>','')
r('<img src="assets/app/main-driver-light.webp"','<img class="shot" src="assets/app/main-driver-light.webp"')
r('Download the test version</span>','Download for Windows</span>')
r('Not affiliated with DeviantArt, PTCL or Microsoft; names belong to their owners.','Not affiliated with DeviantArt, Wikipedia, PTCL or Microsoft; names belong to their owners.')
i=s.index('  <p>Pictures:');j=s.index('</footer>');s=s[:i]+'''  <p>Pictures: <a href="https://clevelandart.org/art/1921.318">Hiroshige</a>, <a href="https://clevelandart.org/art/1949.186">Rousseau</a> and <a href="https://clevelandart.org/art/1958.46">Redon</a>, CC0 from the Cleveland Museum of Art. They stand in for a page of art; they aren’t from DeviantArt.</p>
'''+s[j:]
# the crossing: on a phone in the switch section, on a wide screen in the next
r(".will [data-c=over]{display:none}\n",".small-only{display:none!important}\n")
r("  .fork{height:28px}\n","  .fork{height:28px}\n  .small-only{display:block!important}.big-only{display:none!important}\n")
r('    <h2>Will it work for you?</h2>\n','    <div class="ask"><h2>Will it work for you?</h2><p>That depends on how your provider blocks the site. If you aren’t sure, try it: Raasta shows which one it is. It has been tested on one line, PTCL in Pakistan; other providers may differ.</p></div>\n')
i=s.index('    <p class="unsure">');j=s.index('</p>',i)+5;s=s[:i]+s[j:]
import re as _r;s=_r.sub(r'\.unsure\{[^}]*\}\n','',s)

# Review pass: version line, a skip link on phones, which button to press
def one(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:60]); s=s.replace(a,b)
one('height="34" alt="">Raasta</a>','height="34" alt=""><span>Raasta</span></a>')
one('<nav aria-label="Page">','<a class="over" href="#opens">Skip the story</a><nav aria-label="Page">')
one("header a{white-space:nowrap}","header a{white-space:nowrap}\nheader .over{display:none}")
one("  .pass{bottom:auto;display:none!important}","  .pass{bottom:auto;display:none!important}\n  .telling header .logo{margin-right:0}.telling header .logo span{display:none}.telling header .over{display:block;margin-right:auto;padding:10px 0}\n  .telling header{gap:12px;font-size:15px}.telling header .dl{padding:0 11px}")
one("change how your connection starts.</p></div>\n    </div>\n    <div class=\"row c\">","change how your connection starts. Press Yes.</p></div>\n    </div>\n    <div class=\"row c\">")
one("<strong>Version 0.0.1, 7.5 MB. For 64-bit","<strong>You get version 0.0.1, a test release (7.5&nbsp;MB). For 64-bit")
one("This is a test release. The pictures here show 0.0.2","The pictures on this page show 0.0.2")
one("Version 0.0.1, a test release.</p>","You get version 0.0.1, a test release.</p>")
open('src.html','w',encoding='utf8',newline='\n').write(s)
