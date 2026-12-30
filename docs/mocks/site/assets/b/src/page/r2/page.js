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
  const NAMES = ['www.wikipedia.org', 'www.deviantart.com', 'www.deviantart.com'], CUTS = [4, 8, 11, 14];
  names.forEach((s, i) => [...NAMES[i]].forEach((c, j) => { const e = document.createElement('i'); e.textContent = c; if (i === 2 && CUTS.includes(j)) e.style.marginLeft = '.3em'; s.append(e); }));
  const letters = names.map(s => [...s.children]);
  const top = e => e.getBoundingClientRect().top + scrollY, left = e => e.getBoundingClientRect().left;

  function lay() {
    W = root.clientWidth; H = stage.offsetHeight; small = innerWidth < 1100;
    RW = small ? 56 : 2 * Math.round(mid(116, 180, Math.min(Math.min(W - 96, 1400) / 8, innerHeight * .187)) / 2);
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
      const yx = c('over'), ys = yx + R + RW * .12, yt = Y($('.two')) + RW * .1, h = (yt - ys) * .52, b = c('b1'), Rb = Math.min(R, (xa - xl) / 2);
      way.via(...(S ? [[xR, S.yR, R]] : []), [xR, yx, R], [cx, yx, R], [cx, ys]).bend(cx, ys + h, xa, yt - h, xa, yt).via([xa, b, Rb], [xl, b, Rb], [xl, yG, Math.min(R, left(go) - xl + RW * .3)], [xe, yG]);
      dead = line(cx, ys - 40).to(cx, ys).bend(cx, ys + h, xb, yt - h, xb, yt).to(xb, c('end')).done(); forkY = ys;
      sep = q => q[1] > ys - RW * .1 && q[1] < yt ? 2 * Math.abs(q[0] - cx) : 1e9;
    }
    way.done();
    const v1 = c('v1'), v2 = c('v2'), main = small ? xl : xa, xv = small ? W - 46 : W - m - RW * .72;
    loop = line(main, v1 - R - 6).via([main, v1, R], [xv, v1, R], [xv, v2, R], [main, v2, R], [main, v2 + R + 6]).done();

    // Whole dashes only. In the story one of them sits right behind the barrier: that is where the road is cut.
    const cut = S ? way.find(q => Math.abs(q[1] - S.yR) < .5 && q[0] >= S.xg) + S.xg - way.xy(way.find(q => Math.abs(q[1] - S.yR) < .5 && q[0] >= S.xg))[0] + RW * .62 : 0;
    const paint0 = v1 + (v2 - v1) / 2, plain = q => q[1] > paint0 - RW * .62 && q[1] < paint0 + RW * .62, marks = [];
    for (let s = S ? cut - Math.floor(cut / P) * P : P; s < way.len - dash * .6; s += P) { const A = way.xy(s - dash / 2), B = way.xy(s + dash / 2); if ((!S || Math.abs(s - cut) > 1) && Math.min(sep(A), sep(B)) > RW * 1.02 && !plain(A) && !plain(B) && !(B[1] > yG - RW * .4 && B[0] > left(go) - 8)) marks.push([s - dash / 2, s + dash / 2]); }
    const lost = []; for (let s = dead.len - RW * .12 - dash; s > 0; s -= P) { const q = dead.xy(s); if (small ? q[0] > xl + RW * .75 : sep(q) > RW * 1.02 && q[1] > forkY) lost.push([s, s + dash]); }
    all('[data-road]').forEach(svg => {
      const box = svg.parentNode, y = Y(box), h = box.offsetHeight, board = box.classList.contains('deep') ? 'deep' : 'crimson', is = n => box.classList.contains(n);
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
    const headY = 60 + (small ? 18 : Math.min(34, H * .036)), xL = m + RW / 2, xh = small ? 24 : xL + RW / 2 + 48, list = $('.steps');
    list.style.cssText = `left:${xh}px;top:${headY}px;width:${small ? W - 48 : xR + RW / 2 - xh}px`;
    const tall = Math.max(...lis.map(l => l.offsetHeight)), f = small ? RW * .73 / BH : RW * .545 / BH, G = small ? 4.5 : RW * .1;
    const Ld = standing(train('da', small), f, 0, 0).reduce((a, c) => a + c[2], 0), xg = xR - R - RW * .97, hold = RW * .2;
    let yR = headY + tall + RW * (small ? .8 : .97) + 14;
    const by = yR + RW * .86, wide = !small || W >= 620, bw = small ? (wide ? 316 : xR - RW / 2 - 14 - 16) : Math.min(RW * 3, 520);
    const bx = small ? (wide ? xR - RW / 2 - 20 - bw : 16) : xR - RW / 2 - 36 - bw;
    booth.style.width = bw + 'px'; booth.style.setProperty('--pf', (bw - (small ? 44 : 68)) / 10.75 + 'px'); 
    const bh = booth.offsetHeight, x0 = small ? 16 : xh, wy0 = wide ? yR + RW * .86 : by + bh + 18;
    let room = H - 22 - wy0, avail = wide ? bx - 40 - x0 : bw, ws = Math.min(1, room / 384, avail / 360), over = false;
    if (!wide && ws < .62) { over = true; ws = Math.min(1, (H - 22 - by) / 384, avail / 360); } // a short phone: the window comes over the booth while it is used
    const slack = Math.max(0, room - 384 * ws), drop = over ? 0 : slack * .4; yR += drop;
    const wx = x0 + (wide ? Math.max(0, avail - 360 * ws) * (small ? 0 : .45) : (avail - 360 * ws) / 2), wy = over ? yR + RW * .86 : wy0 + drop;
    booth.style.transform = `translate(${bx}px,${by + drop}px)`;
    pass.style.right = small ? '' : W - xR + RW / 2 + 30 + 'px';
    // On a wide screen the road comes down through the logo's own curve.
    const U = RW / 7, oy = Math.min(yR - RW * .88, headY + RW * .22) - 31 * U, q = (x, y) => [xL + (x - 11) * U, oy + y * U], j = (...a) => a.flatMap(b => q(...b));
    const start = small ? line(-RW * 2, yR) : line(...q(12.4, -17)).to(...q(15, -4)).to(...q(16, 1)).bend(...j([17, 6], [21, 8], [21, 13])).bend(...j([21, 21], [11, 21], [11, 31]));
    if (!small) start.via([xL, yR, RW * .88], [xR - R * 1.02, yR]);
    const text = hero.firstElementChild;
    if (small) hero.style.cssText = ''; else { text.style.left = xL + 10 * U + RW / 2 + 30 + 'px'; text.style.right = m + 'px'; }
    // The first view of the same model: a pan on a wide screen, and closer in on a phone.
    let cam; if (small) { const s0 = mid(1, 1.7, (W - 24) / (Ld + RW * .88)), low = text.offsetTop + text.offsetHeight + 18; cam = [s0, W - 14 - (xg + RW * .32) * s0, low + RW * 1.12 * s0 - yR * s0]; }
    else { const y = H - RW * 1.42; cam = [1, 0, y - yR]; text.style.top = 60 + 'px'; text.style.height = y - RW * .5 - 60 + 'px'; }
    return { start, yR, xg, hold, f, G, Ld, wx, wy, ws, over, cam, bx, by: by + drop };
  }

  // Put the road, the barrier and the two address bars on the stage
  function dress(S, marks, cut, m, xR, R) {
    const { yR, xg, f, G } = S, here = marks.filter(([a]) => way.xy(a)[1] < H + RW * 2), dash = RW * .343, py = yR - PIVOT * RW;
    cams[0].innerHTML = `<g id="card">${strips(way.d, RW, 'crimson')}</g>${slots(way, here, RW, 'crimson')}${slots(way, [[cut - dash / 2, cut + dash / 2]], RW, 'crimson', ' id="slip"')}${posts(xg, yR, RW)}<g id="armshade"></g>`;
    cams[1].innerHTML = ''; bars = [train5(cams[1], 'wiki', f, small, G), train5(cams[1], 'da', f, small, G)];
    sweep = el('rect', { x: small ? -1.5 : -2.5, y: -RW * .3, width: small ? 3 : 5, height: RW * .6, fill: '#c8324b' }, cams[1]);
    const boom = el('g', {}, cams[1]); boom.innerHTML = armImg(RW, 0) + armImg(RW, 90); el('g', {}, cams[1]).innerHTML = capImg(xg, py, RW);
    slip = $('#slip');
    const sg = cut - RW * .62, k0 = way.find(q => q[0] > xR - .5 && q[1] > yR), L = bars[1].L, wall = $('.prints'), py0 = top(wall) - base + wall.offsetHeight / 2;
    K = { ...S, cut, sg, boom, py, L, tops: all('#card .cut'), shade: $('#armshade'), xR, small, half: S.over };
    K.end = k0 + L / 2 + RW * .1;
    K.gone = k0 + (small ? top(wall) - base + L / 2 + 8 : py0) - way.xy(k0)[1];
    unpin = ride.offsetHeight - H; stepH = unpin / 6;
  }

  const fade = (e, on) => e.classList.toggle('on', on);
  let last = -1, lastQ = -1;
  function paint(p, force) {
    const q = mid(0, 1, (scrollY - top0 - unpin) / (H * .9));
    if (!force && Math.abs(p - last) < 1e-4 && Math.abs(q - lastQ) < 1e-4) return;
    last = p; lastQ = q;
    const [wiki, art] = bars, z = part(.04, .9, p), [s0, tx, ty] = K.cam, s = mix(s0, 1, z), X = mix(tx, 0, z), Y = mix(ty, 0, z);
    cams.forEach(c => c.setAttribute('transform', `translate(${n2(X)} ${n2(Y)}) scale(${s})`));
    world.style.transform = `translate(${X}px,${Y}px) scale(${s})`;
    hero.style.transform = `translateY(${-p * H * 1.7}px)`; hero.style.visibility = p > .7 ? 'hidden' : '';
    const step = p < .8 ? -1 : p <= 1.05 ? 0 : Math.min(5, Math.ceil(p - .05) - 1);
    lis.forEach((l, i) => fade(l, i === step)); fade(pass, step >= 0 && p < 5.9); root.classList.toggle('telling', p > .5 && p < 5.9);

    // Wikipedia is through already and drives on
    const zone = b => K.sg - K.hold - b.L / 2, along = c => o => way.pose(c + o);
    const wc = mix(K.end, K.end + wiki.L + H * .3, part(1, 1.5, p));
    wiki.g.style.display = p > 1.55 ? 'none' : ''; if (p <= 1.55) wiki.draw(along(wc), 0);

    // DeviantArt: is read, is stopped, backs up, goes again in pieces, closes up, drives on to the pictures
    const split = part(4.14, 4.36, p) * (1 - part(5.45, 5.75, p)), jolt = RW * .12;
    let c = zone(art) - RW * .3 * (1 - part(1.05, 1.35, p)) - jolt * part(2.42, 2.5, p);
    c = mix(c, zone(art) - 2 * K.G, part(4, 4.26, p));
    c = mix(c, K.end, part(5, 5.9, p)); c = mix(c, K.gone, part(.04, .8, q));
    art.draw(along(c), split);

    // The provider reads, one letter after another
    const first = p < .5, read = [part(.5, .84, p), first ? 1 : part(1.4, 1.86, p), part(4.36, 4.68, p)], on = [!first && p < 1.16, first || p >= 1.16 && p < 4.06, p >= 4.3];
    let beam = null;
    letters.forEach((l, i) => { const n = Math.round(read[i] * l.length); l.forEach((e, j) => e.style.opacity = on[i] && j < n ? 1 : 0);
      if (i && on[i] && read[i] > 0 && read[i] < 1) { const w = CUTS.filter(x => x <= n - 1).length, first = K.small ? 0 : 1, a = [0, ...CUTS][w], b = [...CUTS, 18][w], [u, v] = [[K.small ? .49 : .45, 1], [0, 1], [0, 1], [0, 1], [0, K.small ? .61 : .45]][w]; beam = c + art.at(w + first, mix(u, v, (n - a) / (b - a)), split); } });
    sweep.style.display = beam ? '' : 'none';
    if (beam) { const [x, y, a] = way.pose(beam); sweep.setAttribute('transform', `translate(${n2(x)} ${n2(y)}) rotate(${n2(a * 57.3)})`); }
    fade(says[0], p > .88 && p < 1.16); fade(says[1], p > 1.94 && p < 4.06); fade(says[2], p > 4.72); fade(says[3], p >= 4.06 && p < 4.32);

    // The barrier shuts and the road is cut. Both stay so until the name has been read again, in pieces.
    const shut = part(2.12, 2.4, p) * (1 - part(4.76, 4.96, p)), cut = part(2.4, 2.62, p) * (1 - part(4.76, 4.92, p)), a = -90 * (1 - shut) + 90, t = shut, [i0, i90] = K.boom.children;
    K.boom.setAttribute('transform', `translate(${n2(K.xg)} ${n2(K.py)}) rotate(${n2(a)})`); i0.style.display = t === 1 ? 'none' : ''; i90.style.opacity = t; K.shade.innerHTML = armShade(K.xg, K.py, RW, a * Math.PI / 180);
    const gap = mix(RW * .343, RW * .657, cut); slip.style.display = cut ? 'none' : ''; K.tops.forEach(e => cut ? e.setAttribute('stroke-dasharray', `${n2(K.cut - gap / 2)} ${n2(gap)} 99999`) : e.removeAttribute('stroke-dasharray'));

    // Connect: the pointer comes, presses, and only then does anything change
    const now = p < 3.38 ? 0 : p < 3.64 ? 1 : 2; shots.forEach((e, i) => fade(e, i === now));
    const go = part(3.06, 3.3, p), out = part(3.74, 3.9, p), rip = mid(0, 1, (p - 3.31) / .17);
    ptr.style.opacity = go ? Math.min(1, go * 4) * (1 - out) : 0; ptr.style.transform = `translate(${mix(330, 190, go)}px,${mix(350, 172, go)}px) scale(${p > 3.3 && p < 3.36 ? .86 : 1})`;
    ring.style.opacity = rip > 0 && rip < 1 ? 1 - rip * rip : 0; ring.style.transform = `scale(${.35 + rip * .95})`;
    const up = K.over ? 1 - part(3, 3.18, p) * (1 - part(3.98, 4.2, p)) : 0; app.style.transform = `translate(${K.wx}px,${K.wy + up * (H - K.wy + 40)}px) scale(${K.ws})`;
  }

  // Further down, the same window: the method in use stops working and Raasta tries another.
  function turnWindow() { if (!moving) return; const b = $('.turn').getBoundingClientRect(), u = (b.top + b.height / 2) / innerHeight, i = u > .74 ? 0 : u > .3 ? 1 : 2; turn.forEach((e, j) => fade(e, i === j)); }

  // The scroll sets the place in the story. Each step is done after three quarters of its share and rests for the last.
  // The picture follows quickly but never jumps, and a move that has begun finishes in the direction it was going.
  let shown = 0, raw = 0, want = 0, dirn = 1, idle = 0, busy = 0, then = 0, top0 = 0;
  const where = () => { const x = mid(0, 6, (scrollY - top0) / stepH), k = Math.min(5, Math.floor(x)); return k + Math.min(1, (x - k) / .75); };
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
