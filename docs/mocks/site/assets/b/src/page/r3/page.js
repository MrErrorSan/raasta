(() => {
  const root = document.documentElement, $ = s => document.querySelector(s), all = s => [...document.querySelectorAll(s)];
  const NS = 'http://www.w3.org/2000/svg', moving = root.classList.contains('move');
  const el = (n, a, into) => { const e = document.createElementNS(NS, n); for (const k in a) e.setAttribute(k, a[k]); if (into) into.append(e); return e; };
  // How far x has come from a to b, eased
  const part = (a, b, x) => { const t = mid(0, 1, (x - a) / (b - a)); return t * t * (3 - 2 * t); };
/*ROAD*/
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
    let yR, bx, by, wx, wy, ws, over = false;
    if (small) {
      yR = headY + tall + RW * 1.02 + 14; by = yR + RW * 1.04;
      const wide = W >= 620, bw = wide ? 316 : xR - RW / 2 - 14 - 16; bx = wide ? xR - RW / 2 - 20 - bw : 16;
      booth.style.width = bw + 'px'; booth.style.setProperty('--pf', (bw - 44) / 10.2 + 'px'); booth.style.fontSize = Math.min(15.5, bw / 19.5) + 'px';
      const bh = booth.offsetHeight, wy0 = wide ? by : by + bh + 18, room = H - 22 - wy0, avail = wide ? bx - 40 - 16 : bw; ws = Math.min(1, room / 384, avail / 360);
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
    if (K.small) { const w = Math.min(W - 48, K.bw * s0), k = mix(w / K.bw / s0, 1, z); booth.style.transform = `translate(${mix((20 - tx) / s0, K.bx, z)}px,${K.by}px) scale(${k})`; app.style.opacity = part(.3, .55, p); }
    hero.style.transform = `translateY(${-p * H * 2.4}px)`; hero.style.visibility = p > .5 ? 'hidden' : '';
    // Three steps: stopped, Connect, through. The last has two moves: past the barrier (2 to 3) and on down the road (3 to 4).
    const step = p < .52 ? -1 : p <= 1.05 ? 0 : p <= 2.05 ? 1 : 2;
    lis.forEach((l, i) => fade(l, i === step)); fade(pass, step >= 0 && p < 3.9); root.classList.toggle('telling', p > .4 && p < 3.9);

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

    // Connect: the pointer comes, presses, and only then does anything change
    const now = p < 1.42 ? 0 : p < 1.72 ? 1 : 2; shots.forEach((e, i) => fade(e, i === now));
    const go = part(1.08, 1.34, p), out = part(1.8, 1.95, p), rip = mid(0, 1, (p - 1.35) / .17);
    ptr.style.opacity = go ? Math.min(1, go * 4) * (1 - out) : 0; ptr.style.transform = `translate(${mix(330, 190, go)}px,${mix(350, 172, go)}px) scale(${p > 1.34 && p < 1.4 ? .86 : 1})`;
    ring.style.opacity = rip > 0 && rip < 1 ? 1 - rip * rip : 0; ring.style.transform = `scale(${.35 + rip * .95})`;
    const up = K.over ? 1 - part(1, 1.1, p) * (1 - part(1.96, 2.2, p)) : 0; app.style.transform = `translate(${K.wx}px,${K.wy + up * (H - K.wy + 40)}px) scale(${K.ws})`;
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
  document.fonts.load('700 20px Overpass').then(() => {
    top0 = Math.max(0, top(ride)); lay();
    if (moving) { shown = raw = want = where(); paint(shown, true); addEventListener('scroll', moved, { passive: true }); /*DEV*/window.now = () => [+shown.toFixed(3), +raw.toFixed(3)]; window.at = p => { idle = 1e12; want = shown = p; paint(p, true); };/*/DEV*/ }
    document.fonts.ready.then(relay);
    new ResizeObserver(relay).observe($('main')); addEventListener('resize', relay);
  });
})();
