  // Lengths of the wagons, in ems of their lettering. The pictures carry a margin of a tenth of an em.
  const LEN = {"nav": 3.06, "strip": 4.8774, "A-s": 4.9202, "com": 5.0729, "com-s": 3.7219, "yo": 1.2817, "utu": 1.7493, "be": 1.2998, "all-yt": 17.3411, "all-yt-s": 12.9729 };
  const TRAIN = { yt: ['strip', 'yo', 'utu', 'be', 'com'] };
  const train = (n, small) => small ? TRAIN[n].map((k, i, a) => !i ? 'A-s' : i === a.length - 1 ? k + '-s' : k) : ['nav', ...TRAIN[n]];
  const DIR = 'assets/b/', BH = 2.85, SX = .58, SY = .73; // a shadow falls right and down, this far for each unit of height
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
