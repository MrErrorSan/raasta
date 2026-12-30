(() => {
  const root = document.documentElement, $ = s => document.querySelector(s), all = s => [...document.querySelectorAll(s)];
  const NS = 'http://www.w3.org/2000/svg', moving = root.classList.contains('move');
  const el = (n, a, into) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); if (into) into.append(e); return e; };
  // How far x has come from a to b, eased
  const part = (a, b, x) => { const t = mid(0, 1, (x - a) / (b - a)); return t * t * (3 - 2 * t); };
  // Lengths of the wagons, in ems of their lettering. The pictures carry a margin of a tenth of an em.
  const LEN = {"nav": 3.06, "strip": 4.8774, "A-s": 4.9202, "com": 5.0729, "com-s": 3.7219, "yo": 1.2817, "utu": 1.7493, "be": 1.2998, "all-yt": 17.3411, "all-yt-s": 12.9729 };
  const TRAIN = { yt: ['strip', 'yo', 'utu', 'be', 'com'] };
  const train = (n, small) => small ? TRAIN[n].map((k, i, a) => !i ? 'A-s' : i === a.length - 1 ? k + '-s' : k) : ['nav', ...TRAIN[n]];
  const DIR = 'img/', BH = 2.85, SX = .58, SY = .73; // a shadow falls right and down, this far for each unit of height
  const mid = (a, b, x) => Math.max(a, Math.min(b, x)), mix = (a, b, t) => a + (b - a) * t, n2 = x => +x.toFixed(2);

  // A line that records its own points, so a place on the road is looked up and never measured while scrolling.
  const line = (x, y) => {
    const o = { d: `M${n2(x)} ${n2(y)}`, pts: [[x, y]] };
    const at = () => o.pts[o.pts.length - 1];
    o.to = (x, y) => { const [a, b] = at(), n = Math.max(1, Math.round(Math.hypot(x - a, y - b) / 24)); for (let i = 1; i <= n; i++) o.pts.push([mix(a, x, i / n), mix(b, y, i / n)]); o.d += `L${n2(x)} ${n2(y)}`; return o; };
    o.bend = (a, b, c, d, e, f) => { const [x, y] = at(); for (let i = 1; i <= 48; i++) { const t = i / 48, u = 1 - t; o.pts.push([u*u*u*x + 3*u*u*t*a + 3*u*t*t*c + t*t*t*e, u*u*u*y + 3*u*u*t*b + 3*u*t*t*d + t*t*t*f]); } o.d += `C${[a, b, c, d, e, f].map(n2).join(' ')}`; return o; };
    // Corners as [x, y, r]: the bend starts r before the corner and tightens gradually, so there is no kink where it joins.
    o.via = (...cs) => { let [px, py] = at(); cs.forEach(([x, y, r = 0], i) => {
      const n = cs[i + 1]; if (!n || !r) { o.to(x, y); px = x; py = y; return; }
      const l = Math.hypot(x - px, y - py), m = Math.hypot(n[0] - x, n[1] - y), ux = (x - px) / l, uy = (y - py) / l, vx = (n[0] - x) / m, vy = (n[1] - y) / m, k = .4;
      o.to(x - ux * r, y - uy * r).bend(x - ux * r * k, y - uy * r * k, x + vx * r * k, y + vy * r * k, x + vx * r, y + vy * r); px = x; py = y; }); return o; };
    o.done = () => { let s = 0; o.s = o.pts.map((p, i) => i ? s += Math.hypot(p[0] - o.pts[i-1][0], p[1] - o.pts[i-1][1]) : 0); o.len = s; return o; };
    o.xy = s => { const S = o.s, P = o.pts; let a = 0, b = S.length - 1; if (s <= 0) b = 1; else if (s >= o.len) a = b - 1; else while (b - a > 1) { const m = a + b >> 1; S[m] <= s ? a = m : b = m; } const t = (s - S[a]) / (S[b] - S[a] || 1); return [mix(P[a][0], P[b][0], t), mix(P[a][1], P[b][1], t)]; };
    o.pose = s => { const [x, y] = o.xy(s), a = o.xy(s - 5), b = o.xy(s + 5); return [x, y, Math.atan2(b[1] - a[1], b[0] - a[0])]; };
    // The first place, from s on, that passes the test
    o.find = (f, s = 0) => { const i = o.pts.findIndex((q, i) => o.s[i] >= s && f(q)); return i < 0 ? o.len : o.s[i]; };
    return o;
  };

  // The road: a strip of thick white card on the board. All shadows first, then all edges, then all tops, so forks and joins are exact.
  // On the light ground the logo's colours change places: a crimson road.
  const BOARD = { crimson: ['#c8324b', '#3a0713', .12, '#7b1428', '#fbf8f6', '#bda6a9'], deep: ['#5e1020', '#160106', .15, '#2c0610', '#fbf8f6', '#bda6a9'], tint: ['#f8dde2', '#7a2a3c', .055, '#d3a2ad', '#c8324b', '#861a30'] };
  const strips = (d, RW, board, top = BOARD[board][4], edge = BOARD[board][5]) => {
    const [, sh, al] = BOARD[board], T = RW * .11, n = 9, p = (x, y, c, o) => `<path class="cut" d="${d}" transform="translate(${n2(x)} ${n2(y)})" fill="none" stroke="${c}" stroke-width="${RW}"${o ? ` stroke-opacity="${o}"` : ''}/>`;
    let h = ''; for (let i = 1; i <= n; i++) h += p(T * SX * i / n, T * SY * i / n, sh, al);
    return h + p(Math.max(1, RW * .011), Math.max(1.3, RW * .0145), edge) + p(0, 0, top);
  };
  // Dashes are slots cut through the card: the board shows at the bottom, with the slot's own wall and shadow on the lit side.
  const slots = (o, list, RW, board, attr = '') => {
    const [c, , , wall] = BOARD[board], e = RW * .02, run = (a, b) => { let d = ''; for (let i = 0; i <= 8; i++) d += (i ? 'L' : 'M') + o.xy(mix(a, b, i / 8)).map(n2).join(' '); return d; };
    return `<g fill="none"${attr}><path d="${list.map(([a, b]) => run(a, b)).join('')}" stroke="${wall}" stroke-width="${n2(RW * .2)}"/><path d="${list.map(([a, b]) => run(a + e * .8, b - e * .8)).join('')}" transform="translate(${n2(e * .6)} ${n2(e * .75)})" stroke="${c}" stroke-width="${n2(RW * .2 - e * 1.6)}"/></g>`;
  };
  const picture = (n, x, y, w, h, a = '') => `<image href="${DIR}${n}.webp" x="${n2(x)}" y="${n2(y)}" width="${n2(w)}" height="${n2(h)}"${a}/>`;
  // Wagons on the road. Each has two axles, like a real one, so it cuts a corner evenly. Two pictures, lit for straight on and for straight down.
  const place = (pose, o, L) => { const a = pose(o - L * .46), b = pose(o + L * .46); return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, Math.atan2(b[1] - a[1], b[0] - a[0])]; };
  const wagon = (k, f, t = 0) => [0, 90].filter(q => t === '' || q === t).map(q => picture(`w-${k}-${q}`, -(LEN[k] / 2 + .1) * f, -(BH + .2) / 2 * f, Math.ceil((LEN[k] + .2) * 72) / 72 * f, (BH + .2) * f, ' preserveAspectRatio="none"')).join('');
  const outline = ([x, y, a], L, B, l, r) => {
    const c = Math.cos(a), s = Math.sin(a), q = B * .25, P = [], arc = (cx, cy, from) => { for (let i = 0; i <= 5; i++) { const t = (from + i * 18) * Math.PI / 180; P.push([cx + q * Math.cos(t), cy + q * Math.sin(t)]); } }, X = L / 2, Y = B / 2;
    l ? (arc(-X + q, Y - q, 90), arc(-X + q, -Y + q, 180)) : P.push([-X - .3, Y], [-X - .3, -Y]);
    r ? (arc(X - q, -Y + q, 270), arc(X - q, Y - q, 0)) : P.push([X + .3, -Y], [X + .3, Y]);
    return 'M' + P.map(([u, v]) => n2(x + u * c - v * s) + ' ' + n2(y + u * s + v * c)).join('L') + 'Z';
  };
  const standing = (names, f, split, G) => { const g = G * split, gaps = names.length - (names[0] === 'nav' ? 2 : 1), tot = names.reduce((a, k) => a + LEN[k] * f, 0) + g * gaps; let o = -tot / 2; return names.map(k => { const L = LEN[k] * f, c = o + L / 2; o += L + (k === 'nav' ? 0 : g); return [k, c, L]; }); };
  const SHADE = 9;
  const casts = (d, f, board) => Array.from({ length: SHADE }, (_, i) => `<path class="cast" d="${d}" transform="translate(${n2(f * .6 * SX * (i + 1) / SHADE)} ${n2(f * .6 * SY * (i + 1) / SHADE)})" fill="#3a0713" fill-opacity="${board === 'deep' ? .1 : .075}"/>`).join('');
  const stillTrain = (id, front, y, f, { small, split = 0, G = 0 } = {}) => {
    const L = standing(train(id, small), f, split, G), w = L[L.length - 1][1] + L[L.length - 1][2] / 2, X = front - w;
    return `<g>${casts(L.map(([, c, l], i) => outline([X + c, y, 0], l, BH * f, !i, i === L.length - 1)).join(''), f)}${(split ? L : [[`all-${id}${small ? '-s' : ''}`, w - L.reduce((a, c) => a + c[2], 0) / 2]]).map(([k, c]) => `<g transform="translate(${n2(X + c)} ${n2(y)})">${wagon(k, f, 0)}</g>`).join('')}</g>`;
  };
  // The barrier: two posts beside the road and an arm. (x, y) is on the road's centre line; `down` when the road runs down the page.
  const ARM = 1.62, PIVOT = .76, REST = .70;
  const posts = (x, y, RW, down) => { const at = (n, q) => { const [X, Y] = down ? [x + q * RW, y] : [x, y + q * RW]; return picture(n, X - .51 * RW, Y - .51 * RW, 1.26 * RW, 1.26 * RW); }; return at('housing3', -PIVOT) + at('cradle3', REST); };
  const armShade = (x, y, RW, a) => { const c = Math.cos(a), s = Math.sin(a), dx = .3 * RW * SX, dy = .3 * RW * SY; return [.27, .252, .234, .216, .198, .18, .162, .144].map(w => [w, .05]).map(([w, o]) => `<path d="M${n2(x + dx - .3 * RW * c)} ${n2(y + dy - .3 * RW * s)}L${n2(x + dx + (ARM - .06) * RW * c)} ${n2(y + dy + (ARM - .06) * RW * s)}" stroke="#3a0713" stroke-opacity="${o}" stroke-width="${n2(w * RW)}" stroke-linecap="round"/>`).join(''); };
  const armImg = (RW, q) => picture(`arm3-${q}`, -.45 * RW, -.24 * RW, 2.3 * RW, .48 * RW);
  const capImg = (x, y, RW) => picture('cap3', x - .165 * RW, y - .165 * RW, .33 * RW, .33 * RW);
  const barrier = (x, y, RW, down) => { const px = down ? x - PIVOT * RW : x, py = down ? y : y - PIVOT * RW, a = down ? 0 : 90; return posts(x, y, RW, down) + armShade(px, py, RW, a * Math.PI / 180) + `<g transform="translate(${n2(px)} ${n2(py)}) rotate(${a})">${armImg(RW, a)}</g>` + capImg(px, py, RW); };
  const server = (x, y, RW, k = 1) => picture('server', x - .9 * RW * k, y - (2.375 / 2 - .1) * RW * k, 2 * RW * k, 2.375 * RW * k);
  const label = (t, x, y, f, fill, anchor = 'middle', w = 700) => `<text x="${n2(x)}" y="${n2(y + f * .3515)}" font-family="Overpass,sans-serif" font-weight="${w}" font-size="${n2(f)}" fill="${fill}" text-anchor="${anchor}">${t}</text>`;

  // An address bar on the road: five wagons, each placed on its own axles, so the train bends with the road.
  const train5 = (into, id, f, small, G) => {
    const names = train(id, small), g = el('g', {}, into), sh = el('g', {}, g); sh.innerHTML = casts('', f);
    const casters = [...sh.children], cars = names.map(k => { const e = el('g', {}, g); e.innerHTML = wagon(k, f, ''); return e; });
    // The bar in one piece, shown for as long as the name is whole and the road is straight
    const one = el('g', {}, g); one.innerHTML = wagon(`all-${id}${small ? '-s' : ''}`, f, '');
    const turned = (e, q) => { const deg = q[2] * 57.29578, t = mid(0, 1, (Math.abs(deg) - 12) / 66), [a0, a90] = e.children; e.setAttribute('transform', `translate(${n2(q[0])} ${n2(q[1])}) rotate(${n2(deg)})`); a0.style.display = t === 1 ? 'none' : ''; a90.style.display = t ? '' : 'none'; a90.style.opacity = t; };
    const whole = standing(names, f, 0, 0), L = whole.reduce((a, c) => a + c[2], 0);
    const draw = (pose, split) => { let d = ''; const Q = []; standing(names, f, split, G).forEach(([, o, l], i, a) => {
      const q = place(pose, o, l); Q.push(q); turned(cars[i], q);
      d += outline(q, l, BH * f, !i, i === a.length - 1); });
      casters.forEach(c => c.setAttribute('d', d));
      const joined = !split && Q.every(q => Math.abs(q[2] - Q[0][2]) < .004); one.style.display = joined ? '' : 'none'; cars.forEach(e => e.style.display = joined ? 'none' : ''); if (joined) turned(one, place(pose, 0, L)); };
    return { g, L, draw, at: (i, u, split) => { const s = standing(names, f, split, G)[i]; return s[1] + (u - .5) * s[2]; } };
  };

  let W, H, small, RW, way, bars, K, base, stepH, unpin, sweep, slip;
  const stage = $('.stage'), ride = $('.ride'), world = $('#world'), app = $('.app'), booth = $('.booth');
  const cams = all('.cam'), shots = all('.app img'), ring = $('.ring'), ptr = $('.ptr'), hero = $('.hero'), lis = all('.steps li'), pass = $('.pass'), turn = all('.turn img');
  const names = all('.booth b span'), says = all('.booth .v span');
  const NAMES = ['www.youtube.com', 'www.youtube.com'], CUTS = [4, 6, 9, 11];
  names.forEach((s, i) => [...NAMES[i]].forEach((c, j) => { const e = document.createElement('i'); e.textContent = c; if (i === 1 && CUTS.includes(j)) e.style.marginLeft = '.3em'; s.append(e); }));
  const letters = names.map(s => [...s.children]);
  const top = e => e.getBoundingClientRect().top + scrollY, left = e => e.getBoundingClientRect().left;

  function lay() {
    W = root.clientWidth; H = stage.offsetHeight; small = innerWidth < 1100;
    RW = small ? 56 : 2 * Math.round(mid(108, 164, Math.min(Math.min(W - 96, 1400) / 8.9, innerHeight * .165)) / 2);
    root.style.setProperty('--rw', RW + 'px');
    const m = left($('.opened .in')) + parseFloat(getComputedStyle($('.opened .in')).paddingLeft);
    // Whole pixels, so that the road and the board it lies on meet exactly.
    all('section').forEach(e => { e.style.minHeight = ''; e.style.minHeight = Math.ceil(e.getBoundingClientRect().height) + 'px'; });
    base = moving ? top(ride) + ride.offsetHeight - H : top($('#opens')) - H;
    const Y = e => top(e) - base, c = n => { const e = all(`[data-c=${n}]`).find(e => e.offsetHeight); return Y(e) + e.offsetHeight / 2; };
    const xR = W - (small ? 34 : m + RW / 2), xl = small ? 34 : m + RW / 2, R = small ? 60 : RW * 1.08;
    const S = moving ? layStage(m, xR, R) : null, go = $('.go'), yG = Math.round(Y(go)) + RW / 2, xe = left(go) + go.offsetWidth, P = RW * .657, dash = RW * .343;

    // One road for the whole page, from the first screen to the download button. Its bends are the .cross gaps in the text.
    way = S ? S.start : line(xR, Y($('#opens')) - 60);
    const cx = Math.round(W / 2), xa = Math.round(W * .36), xb = W - xa;
    let dead, loop, forkY = 1e9, sep = () => 1e9;
    if (small) {
      way.via(...(S ? [[xR, S.yR, R]] : []), [xR, c('over'), R], [xl, c('over'), R], [xl, yG, Math.min(R * .7, left(go) - xl + 20)], [xe, yG]);
      dead = line(xl, c('stub') - R * 1.5).via([xl, c('stub'), R], [W - 40, c('stub')]).done();
    } else {
      const yx = c('over'), Rf = RW * .84, ys = yx + Rf + RW * .06, yt = ys + RW * 1.95, h = (yt - ys) * .52, b = c('b1'), Rb = Math.min(R, (xa - xl) / 2);
      way.via(...(S ? [[xR, S.yR, R]] : []), [xR, yx, Rf], [cx, yx, Rf], [cx, ys]).bend(cx, ys + h, xa, yt - h, xa, yt).via([xa, b, Rb], [xl, b, Rb], [xl, yG, Math.min(R, left(go) - xl + RW * .3)], [xe, yG]);
      dead = line(cx, ys - RW * .05).to(cx, ys).bend(cx, ys + h, xb, yt - h, xb, yt).to(xb, yt + RW * .95).done(); forkY = ys;
      sep = q => q[1] > ys - RW * .1 && q[1] < yt ? 2 * Math.abs(q[0] - cx) : 1e9;
    }
    way.done();
    const v1 = c('v1'), v2 = c('v2'), main = small ? xl : xa, xv = small ? W - 46 : W - m - RW * .72;
    loop = line(main, v1 - R - 6).via([main, v1, R], [xv, v1, R], [xv, v2, R], [main, v2, R], [main, v2 + R + 6]).done();

    // Whole dashes only. In the story one of them sits right behind the barrier: that is where the road is cut.
    const cut = S ? way.find(q => Math.abs(q[1] - S.yR) < .5 && q[0] >= S.xg) + S.xg - way.xy(way.find(q => Math.abs(q[1] - S.yR) < .5 && q[0] >= S.xg))[0] + RW * .62 : 0;
    const paint0 = v1 + (v2 - v1) / 2, plain = q => q[1] > paint0 - RW * .62 && q[1] < paint0 + RW * .62, marks = [];
    for (let s = S ? cut - Math.floor(cut / P) * P : P; s < way.len - dash * .6; s += P) { const A = way.xy(s - dash / 2), B = way.xy(s + dash / 2); if ((!S || Math.abs(s - cut) > 1 && Math.abs(s - cut - P) > 1) && Math.min(sep(A), sep(B)) > RW * 1.02 && !plain(A) && !plain(B) && !(B[1] > yG - RW * .4 && B[0] > left(go) - 8)) marks.push([s - dash / 2, s + dash / 2]); }
    const lost = []; for (let s = dead.len - RW * .12 - dash; s > 0; s -= P) { const q = dead.xy(s); if (small ? q[0] > xl + RW * .75 : sep(q) > RW * 1.02 && q[1] > forkY) lost.push([s, s + dash]); }
    all('[data-road]').forEach(svg => {
      const box = svg.parentNode, y = Y(box), h = box.offsetHeight, board = ['deep', 'tint'].find(n => box.classList.contains(n)) || 'crimson', is = n => box.classList.contains(n);
      let s = '';
      if (is('vpn')) s += strips(loop.d, RW, board, '#6d1428', '#360610') + slots(loop, [], RW, board);
      const near = marks.filter(([a]) => { const q = way.xy(a)[1]; return q > y - RW && q < y + h + RW; });
      s += strips(is('will') ? way.d + dead.d : way.d, RW, board) + slots(way, near, RW, board);
      if (is('will')) { s += slots(dead, lost, RW, board); const e = dead.xy(dead.len - RW * .42); s += barrier(e[0], e[1], RW, !small); }
      if (is('vpn')) {
        const f = small ? 14 : RW * .2; s += label('With', main, paint0 - f * .6, f, '#5e1020') + label('Raasta', main, paint0 + f * .6, f, '#5e1020');
        s += label('With a VPN', (main + xv) / 2 + (small ? 6 : 0), v1, small ? 15 : RW * .2, '#fff') + server(xv, paint0, RW);
        const X = xv - RW * .58 - (small ? 12 : 26), F = small ? 15 : 22; (small ? ['The VPN', 'company’s', 'server'] : ['The VPN company’s', 'server']).forEach((t, i, a) => s += label(t, X, paint0 + (i - (a.length - 1) / 2) * F * 1.25, F, '#fff', 'end', 600));
      }
      svg.innerHTML = `<g transform="translate(0 ${n2(-y)})">${s}</g>`;
    });
    if (S) dress(S, marks, cut, m, xR, R);
    turnWindow();
    if (moving) paint(shown, true);
  }

  // The pinned stage: where things stand
  function layStage(m, xR, R) {
    // Wide: the road runs across the top, and beneath it stand the window, the words and the provider's board. Phone: words first.
    const xL = m + RW / 2, list = $('.steps'), headY = small ? 78 : 0, foot = 50;
    list.style.cssText = small ? `left:24px;top:${headY}px;width:${W - 48}px` : '';
    const tall = Math.max(...lis.map(l => l.offsetHeight)), f = small ? RW * .73 / BH : RW * .62 / BH, G = small ? 4.5 : RW * .1;
    const Ld = standing(train('yt', small), f, 0, 0).reduce((a, c) => a + c[2], 0), xg = xR - R - RW * (small ? 1.3 : 1.64), hold = RW * .2;
    let yR, bx, by, wx, wy, ws, over = false, tablet = false;
    booth.style.paddingLeft = '';
    // An upright tablet: the board as wide as it can be, and beneath it the window with the words beside it.
    if (small && W >= 620) {
      const room = xR - RW / 2 - 46, y0 = 60 + RW * 2.04 + 12, s = Math.min(1.3, (room - 24 - 250) / 360), w = Math.min(room, (H - 22 - y0 - 28 - 384 * s) * 3 / 1.4);
      if (tablet = w > room * .7) {
        ws = s; bx = wx = 24; booth.style.width = w + 'px'; booth.style.paddingLeft = w * .068 + 'px'; booth.style.setProperty('--pf', w * .84 / 10.2 + 'px'); booth.style.fontSize = Math.min(26, w / 22) + 'px';
        const bh = booth.offsetHeight, drop = Math.max(0, H - 22 - y0 - bh - 28 - 384 * s) * .4; by = y0 + drop; yR = by - RW * 1.04; wy = by + bh + 28;
        list.style.cssText = `left:${wx + 360 * ws + 24}px;top:${wy - 4}px;width:${room - 360 * ws - 24}px`;
      }
    }
    if (tablet); else if (small) {
      yR = headY + tall + RW * 1.02 + 14; by = yR + RW * 1.04;
      const wide = W >= 620, bw = wide ? 316 : xR - RW / 2 - 14 - 16; bx = wide ? xR - RW / 2 - 20 - bw : 16;
      booth.style.width = bw + 'px'; booth.style.setProperty('--pf', (bw - 44) / 10.2 + 'px'); booth.style.fontSize = Math.min(15.5, bw / 19.5) + 'px';
      const bh = booth.offsetHeight, wy0 = wide ? by : by + bh + 18, room = H - 22 - wy0, avail = wide ? bx - 40 - 16 : bw; ws = Math.min(wide ? 1.3 : 1, room / 384, avail / 360);
      if (!wide && ws < .62) { over = true; ws = Math.min(1, (H - 22 - by) / 384, avail / 360); } // a short phone: the window comes over the booth while it is used
      const drop = over ? 0 : Math.max(0, room - 384 * ws) * .4; yR += drop; by += drop;
      wx = 16 + (wide ? 0 : (avail - 360 * ws) / 2); wy = over ? yR + RW * 1.04 : wy0 + drop;
    } else {
      booth.style.fontSize = '';
      yR = 60 + RW * 1.0 + 12; wy = yR + RW * 1.12; const room = H - foot - wy, right = xR - RW / 2 - 44;
      ws = mid(.7, 1.3, room / 384); wx = m; const drop = Math.max(0, room - 384 * ws) * .45; yR += drop; wy += drop;
      const x = wx + 360 * ws + 48, col = right - x; list.style.cssText = `left:${x}px;top:${wy - 6}px;width:${col}px`;
      const words = Math.max(...lis.map(l => l.offsetHeight)), bw = Math.min(col, 560, (384 * ws - words - 22) * 3 / 1.4); bx = x; booth.style.width = bw + 'px'; booth.style.setProperty('--pf', (bw - 68) / 10.2 + 'px');
      by = wy + 384 * ws - bw * 1.4 / 3;
    }
    booth.style.transform = `translate(${bx}px,${by}px)`; app.style.opacity = '';
    pass.style.right = small ? '' : W - xR + RW / 2 + 30 + 'px';
    // On a wide screen the road comes down through the logo's own curve.
    const U = RW / 7, oy = yR - RW * .88 - 31 * U, q = (x, y) => [xL + (x - 11) * U, oy + y * U], j = (...a) => a.flatMap(b => q(...b));
    const start = small ? line(-RW * 2, yR) : line(...q(12.4, -17)).to(...q(15, -4)).to(...q(16, 1)).bend(...j([17, 6], [21, 8], [21, 13])).bend(...j([21, 21], [11, 21], [11, 31]));
    if (!small) start.via([xL, yR, RW * .88], [xR - R * 1.02, yR]);
    const text = hero.firstElementChild;
    if (small) hero.style.cssText = ''; else { text.style.left = xL + 10 * U + RW / 2 + 30 + 'px'; text.style.right = m + 'px'; }
    // The first view of the same model: a pan on a wide screen, and closer in on a phone.
    let cam; if (small) { const s0 = mid(1, 1.7, (W - 20) / (Ld + RW * 1.25)), low = text.offsetTop + text.offsetHeight + 18; cam = [s0, W - 6 - (xg + RW * .85) * s0, low + RW * 1.1 * s0 - yR * s0]; }
    else { const y = H - RW * 1.1; cam = [1, 0, y - yR]; text.style.top = 60 + 'px'; text.style.height = y - RW * .5 - 60 + 'px'; }
    return { start, yR, xg, hold, f, G, Ld, wx, wy, ws, over, cam, bx, by, bw: booth.offsetWidth };
  }

  // Put the road, the barrier and the address bar on the stage
  function dress(S, marks, cut, m, xR, R) {
    const { yR, xg, f, G } = S, here = marks.filter(([a]) => way.xy(a)[1] < H + RW * 2), dash = RW * .343, py = yR - PIVOT * RW;
    cams[0].innerHTML = `<g id="card">${strips(way.d, RW, 'crimson')}</g>${slots(way, here, RW, 'crimson')}${slots(way, [[cut - dash / 2, cut + dash / 2], [cut + RW * .657 - dash / 2, cut + RW * .657 + dash / 2]], RW, 'crimson', ' id="slip"')}${posts(xg, yR, RW)}<g id="armshade"></g>`;
    cams[1].innerHTML = ''; bars = [train5(cams[1], 'yt', f, small, G)];
    sweep = el('rect', { x: small ? -1.5 : -2.5, y: -RW * .3, width: small ? 3 : 5, height: RW * .6, fill: '#c8324b' }, cams[1]);
    const boom = el('g', {}, cams[1]); boom.innerHTML = armImg(RW, 0) + armImg(RW, 90); el('g', {}, cams[1]).innerHTML = capImg(xg, py, RW);
    slip = $('#slip');
    const sg = cut - RW * .62, k0 = way.find(q => q[0] > xR - .5 && q[1] > yR), L = bars[0].L, wall = $('.watch'), py0 = top(wall) - base + wall.offsetHeight / 2;
    K = { ...S, cut, sg, boom, py, L, tops: all('#card .cut'), shade: $('#armshade'), xR, small, half: S.over };
    K.end = k0 + L / 2 + RW * .1;
    K.gone = k0 + (small ? top(wall) - base + L / 2 + 8 : py0) - way.xy(k0)[1];
    unpin = ride.offsetHeight - H; stepH = unpin / 4;
  }

  const fade = (e, on) => e.classList.toggle('on', on);
  let last = -1, lastQ = -1;
  function paint(p, force) {
    const q = mid(0, 1, (scrollY - top0 - unpin) / (H * .9));
    if (!force && Math.abs(p - last) < 1e-4 && Math.abs(q - lastQ) < 1e-4) return;
    last = p; lastQ = q;
    const [bar] = bars, z = part(.04, .62, p), [s0, tx, ty] = K.cam, s = mix(s0, 1, z), X = mix(tx, 0, z), Y = mix(ty, 0, z);
    cams.forEach(c => c.setAttribute('transform', `translate(${n2(X)} ${n2(Y)}) scale(${s})`));
    world.style.transform = `translate(${X}px,${Y}px) scale(${s})`;
    // On a phone the first view is closer in than the board is wide: there the board is fitted to the screen, and the window waits.
    if (K.small) { const w = Math.min(W - 48, K.bw * s0, Math.max(280, (H - 24 - ty - K.by * s0) * 3 / 1.4)), k = mix(w / K.bw / s0, 1, z); booth.style.transform = `translate(${mix((20 - tx) / s0, K.bx, z)}px,${K.by}px) scale(${k})`; app.style.opacity = part(.3, .55, p); }
    hero.style.transform = `translateY(${-p * H * 2.4}px)`; hero.style.visibility = p > .5 ? 'hidden' : '';
    // Three steps: stopped, Connect, through. The last has two moves: past the barrier (2 to 3) and on down the road (3 to 4).
    const step = p < .52 ? -1 : p <= 1.05 ? 0 : p <= 2.05 ? 1 : 2;
    lis.forEach((l, i) => fade(l, i === step)); fade(pass, step >= 0 && p < 3.9); root.classList.toggle('telling', p > .4 && p < 3.9 && q < .3);

    // The first screen already shows the trouble: the bar stopped, the barrier shut, the road cut. After Connect it goes again in pieces, and closes up.
    const zone = K.sg - K.hold - bar.L / 2, along = c => o => way.pose(c + o), split = part(2.06, 2.26, p) * (1 - part(3.5, 3.8, p));
    let c = mix(zone - RW * .12, zone - 2 * K.G, part(2.04, 2.24, p));
    c = mix(c, K.end, part(3, 3.95, p)); c = mix(c, K.gone, part(.04, .8, q));
    bar.draw(along(c), split);

    // The provider reads, one letter after another
    const read = [K.small ? 1 : part(.6, .9, p), part(2.28, 2.6, p)], on = [p < 2.04, p >= 2.24];
    let beam = null;
    letters.forEach((l, i) => { const n = Math.round(read[i] * l.length); l.forEach((e, j) => e.style.opacity = on[i] && j < n ? 1 : 0);
      if (on[i] && read[i] > 0 && read[i] < 1) { const w = CUTS.filter(x => x <= n - 1).length, first = K.small ? 0 : 1, a = [0, ...CUTS][w], b = [...CUTS, 15][w], [u, v] = [[K.small ? .49 : .45, 1], [0, 1], [0, 1], [0, 1], [0, K.small ? .61 : .45]][w]; beam = c + bar.at(w + first, mix(u, v, (n - a) / (b - a)), split); } });
    sweep.style.display = beam ? '' : 'none';
    if (beam) { const [x, y, a] = way.pose(beam); sweep.setAttribute('transform', `translate(${n2(x)} ${n2(y)}) rotate(${n2(a * 57.3)})`); }
    fade(says[0], (K.small || p > .92) && p < 2.04); fade(says[1], p > 2.62);

    // The barrier stays shut and the road cut until the name has been read again, in pieces.
    const shut = 1 - part(2.68, 2.95, p), cut = 1 - part(2.66, 2.9, p), a = 90 * shut, t = shut, [i0, i90] = K.boom.children;
    K.boom.setAttribute('transform', `translate(${n2(K.xg)} ${n2(K.py)}) rotate(${n2(a)})`); i0.style.display = t === 1 ? 'none' : ''; i90.style.opacity = t; K.shade.innerHTML = armShade(K.xg, K.py, RW, a * Math.PI / 180);
    const from = K.cut - mix(RW * .1715, RW * .33, cut), gap = mix(RW * .343, RW * 1.3, cut); slip.style.display = cut ? 'none' : ''; K.tops.forEach(e => cut ? e.setAttribute('stroke-dasharray', `${n2(from)} ${n2(gap)} 99999`) : e.removeAttribute('stroke-dasharray'));

    // Connect: the pointer comes, presses, and only then does anything change. "Connected" shows as the barrier lifts.
    const now = p < 1.42 ? 0 : p < 2.68 ? 1 : 2; shots.forEach((e, i) => fade(e, i === now));
    const go = part(1.08, 1.34, p), out = part(1.8, 1.95, p), rip = mid(0, 1, (p - 1.35) / .17);
    ptr.style.opacity = go ? Math.min(1, go * 4) * (1 - out) : 0; ptr.style.transform = `translate(${mix(330, 190, go)}px,${mix(350, 172, go)}px) scale(${p > 1.34 && p < 1.4 ? .86 : 1})`;
    ring.style.opacity = rip > 0 && rip < 1 ? 1 - rip * rip : 0; ring.style.transform = `scale(${.35 + rip * .95})`;
    const up = K.over ? 1 - part(1, 1.1, p) * (1 - part(1.96, 2.2, p)) : 0; app.style.visibility = up > .999 || K.over && q > .02 ? 'hidden' : ''; app.style.transform = `translate(${K.wx}px,${K.wy + up * (H - K.wy + 40)}px) scale(${K.ws})`;
  }

  // Further down, the same window: the method in use stops working and Raasta tries another.
  function turnWindow() { if (!moving) return; const b = $('.turn').getBoundingClientRect(), u = (b.top + b.height / 2) / innerHeight, i = u > .74 ? 0 : u > .3 ? 1 : 2; turn.forEach((e, j) => fade(e, i === j)); }

  // The scroll sets the place in the story. Each step is done after three quarters of its share and rests for the last.
  // The picture follows quickly but never jumps, and a move that has begun finishes in the direction it was going.
  let shown = 0, raw = 0, want = 0, dirn = 1, idle = 0, busy = 0, then = 0, top0 = 0;
  const where = () => { const x = mid(0, 4, (scrollY - top0) / stepH), k = Math.min(3, Math.floor(x)); return k + Math.min(1, (x - k) / .75); };
  const tick = t => {
    const dt = Math.min(50, t - then || 16) / 1000; then = t;
    if (t - idle > 170) { const f = raw % 1; want = f > .06 && f < 1 ? (dirn > 0 ? Math.ceil(raw) : Math.floor(raw)) : raw; }
    const gap = want - shown, far = Math.abs(gap), speed = far > 1.2 ? 4.5 : 1.05;
    shown += mid(-speed * dt, speed * dt, gap * (1 - Math.exp(-dt * 11)));
    if (far < .0015) shown = want;
    paint(shown);
    busy = shown !== want || t - idle < 260 ? requestAnimationFrame(tick) : 0;
  };
  const wake = () => { if (!busy) { then = performance.now(); busy = requestAnimationFrame(tick); } };
  const moved = () => { const r = where(); if (r !== raw) dirn = r > raw ? 1 : -1; raw = want = r; idle = performance.now(); turnWindow(); wake(); };

  let soon; const relay = () => { clearTimeout(soon); soon = setTimeout(() => { lay(); if (moving) moved(); }, 80); };
  const start = () => {
    top0 = Math.max(0, top(ride)); lay();
    if (moving) { shown = raw = want = where(); paint(shown, true); addEventListener('scroll', moved, { passive: true });  }
    document.fonts.ready.then(relay);
    new ResizeObserver(relay).observe($('main')); addEventListener('resize', relay);
  };
  document.fonts.load('700 20px Overpass').then(start, start);
})();

