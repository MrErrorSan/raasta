// The truck's paint: every flower, bird and strip of reflective tape is drawn here, on one 4096 px sheet.
// Alpha below 1 marks reflective tape for the renderer. A second sheet (H) is height, for carving and stamped tape.
const K={crim:'#b91d36',deep:'#5e1020',ink:'#22080f',mari:'#f7a81b',yel:'#ffd648',fer:'#12a5a8',ferd:'#0a6a72',em:'#118a53',emd:'#0a5636',cob:'#1f4fae',pink:'#f28bb0',or:'#ee6a1f',wh:'#fdf8ee',sky:'#8fd3e6'};
const AT=4096;
const REG={};const reg=(n,x,y,w,h)=>REG[n]={x,y,w,h,uv:[x/AT,y/AT,(x+w)/AT,(y+h)/AT]};
reg('side',0,0,2160,1040);reg('crown',2200,0,1760,920);reg('crownside',2200,960,700,640);reg('bump',0,1080,1500,420);
reg('skirt',0,1540,2160,340);reg('door',0,1920,640,860);reg('cabside',680,1920,900,900);reg('hub',1620,1920,420,420);
reg('grille',2940,960,1100,340);reg('visor',2940,1330,1100,140);reg('plank',2200,1640,1760,420);reg('apron',2940,1490,1100,110);
reg('plate',2200,2100,440,200);reg('roof',2100,3560,1640,520);reg('sign',0,3560,1280,400);reg('wrong',1320,3560,760,200);reg('rear',2200,2310,1080,920);reg('disp',1320,3780,620,190);reg('dest',2780,3250,1200,290);reg('med',3320,2100,500,500);
const strips=['tri','dia','zig','chev','flow','dots','bar','leaf'];strips.forEach((s,i)=>reg('s_'+s,0,2860+i*72,2048,64));
reg('kerb',0,3460,1024,64);reg('wood',3320,2640,700,320);

function sheet(){
  const mk=()=>{const c=document.createElement('canvas');c.width=c.height=AT;return c};const C=mk(),H=mk();const g=C.getContext('2d'),h=H.getContext('2d');
  h.fillStyle='#000';h.fillRect(0,0,AT,AT);g.fillStyle='#888';g.fillRect(0,0,AT,AT);g.lineCap=g.lineJoin=h.lineCap=h.lineJoin='round';
  const T=Math.PI*2;let seed=7;const R=()=>{seed=(seed*16807)%2147483647;return seed/2147483647};
  const within=(n,fn)=>{const r=REG[n];g.save();g.beginPath();g.rect(r.x-4,r.y-4,r.w+8,r.h+8);g.clip();g.translate(r.x,r.y);h.save();h.beginPath();h.rect(r.x-4,r.y-4,r.w+8,r.h+8);h.clip();h.translate(r.x,r.y);fn(r.w,r.h);g.restore();h.restore()};
  const fill=(c,p)=>{g.fillStyle=c;p?g.fill(p):g.fill()},line=(c,w,p)=>{g.strokeStyle=c;g.lineWidth=w;p?g.stroke(p):g.stroke()};
  const put=(x,y,s,a,fn)=>{g.save();g.translate(x,y);g.rotate(a||0);Array.isArray(s)?g.scale(...s):g.scale(s,s);fn();g.restore()};
  const circ=(x,y,r,c,w,lc)=>{g.beginPath();g.arc(x,y,r,0,T);if(c)fill(c);if(w)line(lc,w)};
  // One brush stroke petal, two tones and a light edge, pointing up from the origin
  const petal=(l,w,c1,c2,edge)=>{const p=new Path2D(`M0 0C${w*.95} ${-l*.28} ${w*.75} ${-l*.86} 0 ${-l}C${-w*.75} ${-l*.86} ${-w*.95} ${-l*.28} 0 0Z`);fill(c1,p);
    fill(c2,new Path2D(`M0 ${-l*.08}C${w*.62} ${-l*.34} ${w*.4} ${-l*.76} 0 ${-l*.9}C${w*.06} ${-l*.6} ${w*.04} ${-l*.3} 0 ${-l*.08}Z`));
    if(edge)line(edge,Math.max(1.4,l*.035),p)};
  const flower=(x,y,r,n,c1,c2,mid=K.yel,edge=K.wh)=>put(x,y,1,0,()=>{for(let i=0;i<n;i++)put(0,0,1,T*i/n,()=>petal(r,r*2.5/n,c1,c2,edge));circ(0,0,r*.27,K.ink);circ(0,0,r*.2,mid);for(let i=0;i<n;i++){const a=T*(i+.5)/n;circ(Math.sin(a)*r*.38,-Math.cos(a)*r*.38,r*.035,K.wh)}});
  // Rose as the truck painters do it: overlapping crescents, dark to light
  const rose=(x,y,r,c=[K.deep,K.crim,'#e8607c',K.pink,K.wh])=>put(x,y,1,R()*6,()=>{for(let i=0;i<7;i++){const a=T*i/7;circ(Math.cos(a)*r*.55,Math.sin(a)*r*.55,r*.46,c[1],r*.05,c[0])}
    for(let i=0;i<7;i++){const a=T*i/7+.2;g.beginPath();g.arc(Math.cos(a)*r*.55,Math.sin(a)*r*.55,r*.36,a-1.3,a+1.3);line(c[2],r*.11);g.beginPath();g.arc(Math.cos(a)*r*.55,Math.sin(a)*r*.55,r*.4,a-.8,a+.8);line(c[3],r*.06)}
    circ(0,0,r*.5,c[1],r*.05,c[0]);for(let i=0;i<4;i++){g.beginPath();g.arc(0,0,r*(.4-i*.09),i*1.7,i*1.7+3.6);line(c[2+(i>1)],r*.075)}circ(0,0,r*.08,c[4])});
  const leaf=(x,y,l,a,c1=K.em,c2='#6cc067')=>put(x,y,1,a,()=>{petal(l,l*.42,c1,c2,null);g.beginPath();g.moveTo(0,-l*.05);g.lineTo(0,-l*.85);line(K.emd,Math.max(1.2,l*.04))});
  const sprig=(x,y,s,a,flip=1,c=K.em)=>put(x,y,[s*flip,s],a,()=>{g.beginPath();g.moveTo(0,0);g.bezierCurveTo(10,-34,52,-40,62,-10);g.bezierCurveTo(68,14,38,20,36,0);line(c,5);[[8,-20,-1],[24,-32,-.3],[44,-32,.5],[60,-18,1.3]].forEach(([x,y,a])=>leaf(x,y,20,a));circ(38,-2,6,K.yel);circ(38,-2,2.6,K.crim)});
  const boteh=(x,y,s,a,flip,c1,c2,c3)=>put(x,y,[s*flip,s],a,()=>{const p=new Path2D('M0 50C-34 50-44 18-28-8C-14-30 6-34 14-56C24-34 40-12 38 14C37 36 24 50 0 50Z');fill(c1,p);line(K.wh,3.4,p);put(0,8,.66,0,()=>{fill(c2,p)});put(0,14,.36,0,()=>{fill(c3,p)});for(let i=0;i<9;i++){const t=i/8*3.6-.25;circ(Math.cos(t)*30-1,Math.sin(t)*28+16,2.3,K.yel)}});
  const lotus=(x,y,s,c1=K.pink,c2=K.wh,up=0)=>put(x,y,s,up,()=>{[-1.15,1.15,-.75,.75,-.38,.38,0].forEach(a=>put(0,0,1,a,()=>petal(46,17,c1,c2,K.deep)));g.beginPath();g.ellipse(0,1,22,7,0,0,T);fill(K.em);line(K.emd,2)});
  // Peacock, facing right, about 200 wide with its tail
  const peacock=(x,y,s,flip=1)=>put(x,y,[s*flip,s],0,()=>{
    {const w=new Path2D('M-4 26C-60 40-130 26-158-14C-172-48-150-84-118-92C-70-84-30-40-2-6Z');fill(K.emd,w);line(K.ink,2.5,w)}
    for(const[n,len,r]of[[9,146,13],[8,120,12],[7,95,11],[6,71,10],[4,49,8]])for(let i=0;i<n;i++){const a=-1.87+(i+.5)/n*1.13;const x=-6+Math.sin(a)*len,y=16-Math.cos(a)*len;circ(x,y,r,'#2fae5e',1.6,K.emd);circ(x,y,r*.7,K.yel);circ(x,y,r*.5,K.fer);circ(x+r*.08,y,r*.28,K.cob)}
    const b=new Path2D('M-30 22C-22-8 8-10 22-22C32-32 30-52 38-62C46-72 62-68 62-56C62-48 54-46 52-38C50-20 50 6 30 22C14 34-18 36-30 22Z');fill(K.cob,b);line(K.ink,3,b);
    fill('#3f86dd',new Path2D('M-18 18C-6 2 14 2 28-12C38-24 38-46 44-56C40-30 44-4 26 14C12 26-8 26-18 18Z'));
    for(let i=0;i<5;i++){g.beginPath();g.arc(-6+i*8,14-i*3,7,.3,2.2);line(K.sky,2)}
    fill(K.mari,new Path2D('M61-60L76-55L61-52Z'));circ(53,-59,4,K.wh);circ(54,-59,2,K.ink);
    for(let i=0;i<4;i++){const a=-.7+i*.32;g.beginPath();g.moveTo(48,-68);g.lineTo(48+Math.sin(a)*20,-68-Math.cos(a)*20);line(K.cob,2);circ(48+Math.sin(a)*21,-68-Math.cos(a)*21,3,K.yel)}
    g.beginPath();g.moveTo(4,30);g.lineTo(2,50);g.moveTo(16,28);g.lineTo(18,50);line(K.or,3.4)});
  // Chakor partridge, facing right, about 110 wide
  const chakor=(x,y,s,flip=1)=>put(x,y,[s*flip,s],0,()=>{const b=new Path2D('M-52 6C-40-2-34-22-8-26C6-28 12-34 16-44C20-56 40-58 44-46C48-32 40-24 40-10C40 14 22 30-4 28C-24 26-34 14-52 6Z');fill('#b9c4c9',b);line(K.ink,3,b);
    fill('#e9d5ad',new Path2D('M36-30C36-14 34-2 22 4C12-2 14-24 22-34Z'));g.beginPath();g.moveTo(42,-46);g.quadraticCurveTo(16,-40,16,-20);g.quadraticCurveTo(22,2,38,-14);line(K.ink,4);
    for(let i=0;i<5;i++){g.beginPath();g.moveTo(-18+i*8,-12+i*1);g.quadraticCurveTo(-10+i*8,6,-22+i*9,20);line(i%2?K.deep:K.wh,3.4)}fill(K.crim,new Path2D('M43-47L58-42L43-39Z'));circ(34,-46,4,K.crim);circ(34,-46,2,K.ink);
    g.beginPath();g.moveTo(-2,28);g.lineTo(-4,44);g.lineTo(6,45);g.moveTo(10,26);g.lineTo(10,44);g.lineTo(20,45);line(K.crim,3.6)});
  // The little landscape every truck has: peaks, a lake, a house, a boat
  const scene=(x,y,w,ht,v=0)=>{g.save();g.beginPath();g.rect(x,y,w,ht);g.clip();g.translate(x,y);g.scale(w/100,ht/100);
    const sk=['#7cc9e0','#fbc987','#8fd3e6','#f9b7a6'][v%4];g.fillStyle=sk;g.fillRect(0,0,100,60);g.fillStyle=K.wh;circ(v%2?74:26,20,8,v%2?K.yel:K.wh);
    const peak=(p,c,s)=>{fill(c,new Path2D(p));fill(K.wh,new Path2D(s))};
    peak('M-10 60L18 16L46 60Z','#5a77b8','M18 16L9 30L15 27L19 33L23 27L28 31Z');peak('M26 60L58 6L96 60Z','#3f5fa6','M58 6L47 24L54 21L59 29L64 20L71 26Z');peak('M66 60L90 24L116 60Z','#6d8ac6','M90 24L82 36L88 34L92 39L97 34Z');
    g.fillStyle=K.em;g.beginPath();g.moveTo(0,60);g.quadraticCurveTo(24,48,50,58);g.quadraticCurveTo(76,66,100,54);g.lineTo(100,72);g.lineTo(0,72);fill(K.em);
    g.fillStyle='#2f8fc4';g.fillRect(0,66,100,34);for(let i=0;i<9;i++){g.beginPath();const yy=70+i*3.4,xx=(i*37)%70+4;g.moveTo(xx,yy);g.lineTo(xx+20,yy);line('#a9def0',1)}
    fill('#6cc067',new Path2D('M0 78Q16 68 38 82Q52 92 50 101L0 101Z'));
    fill(K.wh,new Path2D('M12 62H27V77H12Z'));fill(K.crim,new Path2D('M9 63L19.5 52L30 63Z'));fill(K.deep,new Path2D('M17 69H22V77H17Z'));
    fill('#6b3a1c',new Path2D('M80 40H83V72H80Z'));circ(81.5,38,9,K.emd);circ(77,43,7,K.em);circ(87,42,7,K.em);circ(82,33,6,'#6cc067');
    fill(K.or,new Path2D('M56 84H78L74 90H60Z'));fill(K.wh,new Path2D('M67 66V83H57Z'));fill(K.yel,new Path2D('M68.500 68V83H76Z'));g.restore();};
  // Tape and borders, along x from 0 to w, ht high
  const foil=()=>{g.globalAlpha=1};
  const tape=(kind,x,y,w,ht,A)=>{g.save();g.translate(x,y);g.beginPath();g.rect(0,0,w,ht);g.clip();const n=Math.max(1,Math.round(w/ht)),u=w/n;const[a,b,c,d]=A||[K.crim,K.wh,K.mari,K.em];g.fillStyle=a;g.fillRect(0,0,w,ht);
    if(kind==='tri')for(let i=0;i<n;i++){fill(b,new Path2D(`M${i*u} ${ht}L${(i+.5)*u} ${ht*.08}L${(i+1)*u} ${ht}Z`));fill(c,new Path2D(`M${(i+.24)*u} ${ht}L${(i+.5)*u} ${ht*.46}L${(i+.76)*u} ${ht}Z`))}
    if(kind==='dia')for(let i=0;i<n;i++){const q=(k,co)=>fill(co,new Path2D(`M${(i+.5-k)*u} ${ht/2}L${(i+.5)*u} ${ht*(.5-k)}L${(i+.5+k)*u} ${ht/2}L${(i+.5)*u} ${ht*(.5+k)}Z`));q(.5,b);q(.34,d);q(.17,c)}
    if(kind==='zig'){g.beginPath();for(let i=0;i<=n*2;i++)g.lineTo(i*u/2,i%2?ht*.2:ht*.8);line(b,ht*.3);line(c,ht*.12);for(let i=0;i<n;i++){circ((i+.5)*u,ht*.84,ht*.08,d);circ(i*u,ht*.16,ht*.08,d)}}
    if(kind==='chev')for(let i=-1;i<n*2;i++){const s=u/2;fill([b,c,a,d][((i%4)+4)%4],new Path2D(`M${i*s} 0H${(i+1)*s}L${(i+1.8)*s} ${ht/2}L${(i+1)*s} ${ht}H${i*s}L${(i+.8)*s} ${ht/2}Z`))}
    if(kind==='flow')for(let i=0;i<n;i++){leaf((i+.5)*u,ht*.5,ht*.52,Math.PI/2);leaf((i+.5)*u,ht*.5,ht*.52,-Math.PI/2);flower((i+.5)*u,ht*.5,ht*.34,6,i%2?b:c,i%2?K.pink:K.or,i%2?K.mari:K.deep,null)}
    if(kind==='dots')for(let i=0;i<n;i++){circ((i+.5)*u,ht/2,ht*.38,b);circ((i+.5)*u,ht/2,ht*.27,d);circ((i+.5)*u,ht/2,ht*.12,c)}
    if(kind==='bar')for(let i=0;i<n*2;i++){g.fillStyle=[b,c,d,a][i%4];g.fillRect(i*u/2,0,u/2+.5,ht)}
    if(kind==='leaf'){g.beginPath();for(let i=0;i<=w;i+=4)g.lineTo(i,ht*(.5+.16*Math.sin(i/u*Math.PI)));line(d,ht*.08);for(let i=0;i<n;i++){leaf((i+.1)*u,ht*.5,ht*.42,i%2?.9:2.2,K.em,K.yel);circ((i+.62)*u,ht*(i%2?.26:.74),ht*.12,c)}}
    g.restore()};
  const border=(kind,x,y,w,ht,t,A)=>{tape(kind,x,y,w,t,A);put(x+w,y+ht,1,Math.PI,()=>tape(kind,0,0,w,t,A));put(x,y+ht-t,1,-Math.PI/2,()=>tape(kind,0,0,ht-2*t,t,A));put(x+w,y+t,1,Math.PI/2,()=>tape(kind,0,0,ht-2*t,t,A));for(const[a,b]of[[x,y],[x+w-t,y],[x,y+ht-t],[x+w-t,y+ht-t]]){g.fillStyle=K.wh;g.fillRect(a,b,t,t);flower(a+t/2,b+t/2,t*.46,8,K.crim,K.pink,K.yel,null)}};
  // Pointed (mihrab-like) arch window, as on the side panels
  const arch=(x,y,w,ht)=>new Path2D(`M${x} ${y+ht}V${y+ht*.3}C${x} ${y+ht*.12} ${x+w*.3} ${y+ht*.12} ${x+w*.5} ${y}C${x+w*.7} ${y+ht*.12} ${x+w} ${y+ht*.12} ${x+w} ${y+ht*.3}V${y+ht}Z`);
  const vase=(x,y,s,c=K.fer)=>put(x,y,s,0,()=>{[[-.95,34,K.pink],[.95,34,K.pink],[-.5,46,K.mari],[.5,46,K.mari],[0,58,K.wh]].forEach(([a,l,co],i)=>{g.beginPath();g.moveTo(0,0);g.quadraticCurveTo(Math.sin(a)*l*.3,-l*.7,Math.sin(a)*l,-Math.cos(a)*l);line(K.em,3);leaf(Math.sin(a)*l*.5,-Math.cos(a)*l*.55,14,a+.9);leaf(Math.sin(a)*l*.5,-Math.cos(a)*l*.55,14,a-.9);flower(Math.sin(a)*l,-Math.cos(a)*l,13,6,co,i%2?K.wh:K.crim,K.yel,null)});
    const p=new Path2D('M-9 0H9C7 8 22 14 20 30C19 42 8 46 7 52H-7C-8 46-19 42-20 30C-22 14-7 8-9 0Z');fill(c,p);line(K.wh,2.6,p);for(let i=0;i<5;i++)circ(-13+i*6.5,29,2.5,K.yel);g.beginPath();g.moveTo(-19,22);g.lineTo(19,22);g.moveTo(-19,36);g.lineTo(19,36);line(K.wh,1.8)});
  const medal=(x,y,r)=>{circ(x,y,r,K.wh);const n=Math.round(r/5);circ(x,y,r*.97,K.crim);for(let i=0;i<n;i++){const a=T*i/n;circ(x+Math.cos(a)*r*.87,y+Math.sin(a)*r*.87,r*.066,K.wh)}circ(x,y,r*.76,K.wh);circ(x,y,r*.73,K.ferd);for(let i=0;i<24;i++)put(x,y,1,T*i/24,()=>{fill(i%2?K.fer:K.mari,new Path2D(`M0 ${-r*.5}L${r*.09} ${-r*.72}H${-r*.09}Z`))});circ(x,y,r*.52,K.deep,r*.03,K.wh)};

  // ---- cargo body, long side: 7 bays, 3 rows. The posts and rails between them are real, so here only the panels
  within('side',(w,ht)=>{g.fillStyle=K.deep;g.fillRect(0,0,w,ht);const n=6,bw=w/n;const rows=[[0,.235],[.235,.80],[.80,1]];
    for(let i=0;i<n;i++){const x=i*bw,m=26;const flip=i<n/2?1:-1;
      {const y=ht*rows[0][0]+m,H1=ht*(rows[0][1]-rows[0][0])-2*m;g.fillStyle=i%2?K.fer:K.cob;g.fillRect(x+m,y,bw-2*m,H1);line2(x+m,y,bw-2*m,H1);const cx=x+bw/2,cy=y+H1/2;lotus(cx,cy+26,1.15,i%2?K.mari:K.pink,K.wh);sprig(cx+34,cy+34,.95,.15,1);sprig(cx-34,cy+34,.95,-.15,-1)}
      {const y=ht*rows[1][0]+m,H1=ht*(rows[1][1]-rows[1][0])-2*m,W=bw-2*m;g.fillStyle=[K.mari,K.em,K.mari,K.em,K.mari,K.em][i];g.fillRect(x+m,y,W,H1);tape('dia',x+m,y,W,30,[K.crim,K.wh,K.mari,K.em]);tape('dia',x+m,y+H1-30,W,30,[K.crim,K.wh,K.mari,K.em]);
        const a=arch(x+m+22,y+50,W-44,H1-104);fill(K.wh,a);g.save();g.clip(a);
        if(i%2){g.fillStyle=K.crim;g.fillRect(x,y,bw,H1);fill('#8c1a30',arch(x+m+42,y+84,W-84,H1-160));vase(x+bw/2,y+H1*.64,2.55,K.fer);for(let k=0;k<2;k++)circ(x+bw/2+(k?1:-1)*92,y+H1*.86,8,K.yel)}
        else{scene(x+m+22,y+50,W-44,(H1-104)*.62,i/2);const yy=y+50+(H1-104)*.62;g.fillStyle=K.ferd;g.fillRect(x+m,yy,W,H1);tape('bar',x+m,yy,W,14,[K.crim,K.wh,K.mari,K.em]);if(i===2)peacock(x+bw/2-2,yy+112,1.02,1);else chakor(x+bw/2-4,yy+100,1.55,i?-1:1)}
        g.restore();line(K.wh,9,a);line(K.crim,4,a);for(const s of[0,1]){boteh(x+(s?bw-m-34:m+34),y+66,.42,s?-.5:.5,s?-1:1,K.crim,K.yel,K.crim)}}
      {const y=ht*rows[2][0]+m*.8,H1=ht*(rows[2][1]-rows[2][0])-1.7*m;g.fillStyle=i%2?K.crim:K.fer;g.fillRect(x+m,y,bw-2*m,H1);line2(x+m,y,bw-2*m,H1);rose(x+bw/2,y+H1/2,44);for(const s of[1,-1]){leaf(x+bw/2+s*46,y+H1/2-6,46,s*1.2);leaf(x+bw/2+s*46,y+H1/2+10,46,s*1.95);rose(x+bw/2+s*104,y+H1/2+2,22,[K.or,K.mari,K.yel,K.wh,K.crim])}}
    }
    function line2(x,y,w,h){g.beginPath();g.rect(x+7,y+7,w-14,h-14);line(K.wh,4);g.beginPath();g.rect(x+14,y+14,w-28,h-28);line(K.mari,2.5)}});

  // ---- crown, the board over the cab. The plank with the name covers the band from .47 to .86
  within('crown',(w,ht)=>{g.fillStyle=K.deep;g.fillRect(0,0,w,ht);const c=w/2;g.fillStyle=K.ferd;g.fillRect(0,0,w,ht*.56);for(let i=0;i<38;i++)put(c,ht*.6,1,-1.66+3.32*i/37,()=>fill(i%2?'#0d7f86':K.ferd,new Path2D('M0 0L46 -1200H-46Z')));
    for(const s of[-1,1]){peacock(c+s*318,300,1.75,-s);rose(c+s*622,352,56);leaf(c+s*676,340,78,s*1.2);leaf(c+s*672,372,64,s*1.75);leaf(c+s*570,364,62,-s*1.7);rose(c+s*752,372,34,[K.or,K.mari,K.yel,K.wh,K.crim]);leaf(c+s*790,366,50,s*1.3);flower(c+s*505,388,34,8,K.mari,K.wh,K.crim,K.deep);flower(c+s*196,404,32,8,K.wh,K.pink,K.mari,K.crim);leaf(c+s*232,412,54,s*1.7);sprig(c+s*560,240,1.2,s*-.5,s)}
    medal(c,245,172);flower(c,245,86,12,K.crim,K.pink,K.yel,K.wh)});
  within('plank',(w,ht)=>{g.fillStyle='#ffcf33';g.fillRect(0,0,w,ht);g.beginPath();g.rect(17,17,w-34,ht-34);line(K.crim,16);g.beginPath();g.rect(34,34,w-68,ht-68);line(K.wh,5);
    for(const[x,y,a]of[[52,52,0],[w-52,52,1],[w-52,ht-52,2],[52,ht-52,3]])put(x,y,1,a*Math.PI/2,()=>{petal(1,1,K.em,K.em);fill(K.crim,new Path2D('M-14-14H40C34 0 22 6 10 10C6 22 0 34-14 40Z'));circ(6,6,6,K.wh)})});
  within('crownside',(w,ht)=>{g.fillStyle=K.em;g.fillRect(0,0,w,ht);border('tri',0,0,w,ht,46,[K.crim,K.wh,K.mari,K.em]);g.save();g.beginPath();g.rect(46,46,w-92,ht-92);g.clip();g.fillStyle=K.fer;g.fillRect(46,46,w-92,ht-92);medal(w/2,ht/2,178);chakor(w/2-2,ht/2+6,1.28,-1);for(const[x,y]of[[104,104],[w-104,104],[104,ht-104],[w-104,ht-104]]){rose(x,y,40);}leaf(150,90,46,1.6);leaf(w-150,90,46,-1.6);leaf(150,ht-90,46,1.5);leaf(w-150,ht-90,46,-1.5);g.restore()});
  // ---- bumper
  within('bump',(w,ht)=>{g.fillStyle=K.crim;g.fillRect(0,0,w,ht);tape('chev',0,0,w,50,[K.crim,K.wh,K.mari,K.em]);tape('tri',0,ht-60,w,60,[K.ferd,K.wh,K.crim,K.em]);
    const c=w/2,y=ht*.49;g.fillStyle=K.mari;g.fillRect(0,62,w,ht-134);g.fillStyle=K.crim;g.fillRect(0,72,w,ht-154);
    for(let i=-3;i<=3;i++){const x=c+i*208;if(i===0)continue;flower(x,y,74,10,i%2?K.wh:K.mari,i%2?K.pink:K.or,i%2?K.mari:K.crim,K.deep);for(const s of[-1,1]){leaf(x+s*72,y,42,s*1.05,K.em,K.yel);leaf(x+s*72,y,42,s*2.1,K.em,K.yel)}}
    });
  within('apron',(w,ht)=>{tape('dia',0,0,w,ht,[K.deep,K.wh,K.crim,K.mari])});
  // ---- skirt under the body
  within('skirt',(w,ht)=>{g.fillStyle=K.fer;g.fillRect(0,0,w,ht);tape('zig',0,0,w,56,[K.crim,K.wh,K.mari,K.yel]);tape('dots',0,ht-56,w,56,[K.crim,K.wh,K.mari,K.ferd]);const n=9;for(let i=0;i<n;i++){const x=(i+.5)*w/n,y=ht/2;const p=new Path2D(`M${x-104} ${y}Q${x-90} ${y-92} ${x} ${y-92}Q${x+90} ${y-92} ${x+104} ${y}Q${x+90} ${y+92} ${x} ${y+92}Q${x-90} ${y+92} ${x-104} ${y}Z`);fill(i%2?K.deep:K.mari,p);line(K.wh,5,p);if(i%2){flower(x,y,60,10,K.mari,K.wh,K.crim,K.wh)}else{lotus(x,y+28,1.3,K.crim,K.pink)}leaf(x+w/n/2,y-14,38,0);leaf(x+w/n/2,y+14,38,Math.PI);circ(x+w/n/2,y,9,K.yel)}});
  // ---- carved teak door
  const wood=(x,y,w,ht,base='#7a431f')=>{g.save();g.beginPath();g.rect(x,y,w,ht);g.clip();g.fillStyle=base;g.fillRect(x,y,w,ht);for(let i=0;i<w/2.2;i++){const xx=x+i*2.2+R()*2;g.beginPath();g.moveTo(xx,y);g.bezierCurveTo(xx+R()*9-4,y+ht*.3,xx+R()*9-4,y+ht*.7,xx+R()*7-3,y+ht);g.globalAlpha=.10+R()*.16;line(R()<.5?'#4a2410':'#a9693a',1+R()*1.8)}g.restore()};
  within('door',(w,ht)=>{wood(0,0,w,ht);const relief=(fn)=>{for(const[c,o]of[[g,0],[h,1]]){fn(c,o)}};
    const panel=(x,y,pw,ph)=>{h.fillStyle='#777';h.fillRect(x,y,pw,ph);h.fillStyle='#222';h.fillRect(x+16,y+16,pw-32,ph-32);g.fillStyle='#3b1c0c88';g.fillRect(x+16,y+16,pw-32,ph-32);g.strokeStyle='#2c130899';g.lineWidth=4;g.strokeRect(x,y,pw,ph);g.strokeRect(x+16,y+16,pw-32,ph-32);
      const vine=(ctx,c1,c2)=>{ctx.save();ctx.beginPath();ctx.rect(x+18,y+18,pw-36,ph-36);ctx.clip();const cx=x+pw/2;ctx.translate(cx,y+ph/2);const S=Math.min(pw,ph)/150;ctx.lineCap='round';for(const s of[-1,1])for(const t of[-1,1]){ctx.save();ctx.scale(s*S,t*S);ctx.strokeStyle=c1;ctx.fillStyle=c1;ctx.lineWidth=5.5;ctx.beginPath();ctx.moveTo(0,8);ctx.bezierCurveTo(16,10,20,40,40,36);ctx.bezierCurveTo(60,30,50,10,38,20);ctx.moveTo(26,34);ctx.bezierCurveTo(34,60,60,50,62,40);ctx.stroke();for(const[a,b,r]of[[16,22,.9],[30,46,2.4],[52,20,.4],[52,54,2.2],[8,50,3.1],[62,30,.2]]){ctx.save();ctx.translate(a,b);ctx.rotate(r);ctx.fillStyle=c2;ctx.beginPath();ctx.moveTo(0,9);ctx.bezierCurveTo(10,3,7,-10,0,-15);ctx.bezierCurveTo(-7,-10,-10,3,0,9);ctx.fill();ctx.restore()}ctx.restore()}
        for(let i=0;i<8;i++){ctx.save();ctx.scale(S,S);ctx.rotate(i*Math.PI/4);ctx.fillStyle=c2;ctx.beginPath();ctx.moveTo(0,0);ctx.bezierCurveTo(10,-8,7,-22,0,-26);ctx.bezierCurveTo(-7,-22,-10,-8,0,0);ctx.fill();ctx.restore()}ctx.fillStyle=c1;ctx.beginPath();ctx.arc(0,0,7*S,0,T);ctx.fill();ctx.restore()};
      vine(g,'#9a5a2c','#a96736');vine(h,'#bbb','#eee')};
    panel(44,470,w-88,340);panel(44,392,w-88,64);g.fillStyle='#5e1020';});
  within('wood',(w,ht)=>wood(0,0,w,ht,'#8a4d25'));
  // ---- cab side enamel, with a painted falcon-wing swoosh and flowers
  within('cabside',(w,ht)=>{g.fillStyle=K.crim;g.fillRect(0,0,w,ht)});
  within('hub',(w)=>{const c=w/2;const ring=(r,co)=>circ(c,c,r*c,co);ring(1.4,K.crim);ring(.98,K.wh);ring(.93,K.fer);for(let i=0;i<20;i++)put(c,c,1,T*i/20,()=>fill(i%2?K.mari:K.wh,new Path2D(`M0 ${-c*.62}L${c*.1} ${-c*.92}H${-c*.1}Z`)));ring(.62,K.wh);ring(.58,K.crim);for(let i=0;i<10;i++){const a=T*i/10;circ(c+Math.cos(a)*c*.47,c+Math.sin(a)*c*.47,c*.065,K.yel)}ring(.36,K.wh);ring(.33,K.em)});
  within('grille',(w,ht)=>{g.fillStyle=K.ferd;g.fillRect(0,0,w,ht);const c=w/2;for(const s of[-1,1]){put(c+s*56,ht/2,1,0,()=>{for(let i=0;i<7;i++)put(0,0,1,s*(1.05+i*.17),()=>petal(330-i*30,24,i%2?K.mari:K.wh,i%2?K.or:K.pink,K.deep))});flower(c+s*440,ht*.42,60,10,K.crim,K.pink,K.yel,K.wh)}medal(c,ht/2,118);lotus(c,ht/2+26,1.05,K.mari,K.wh);tape('bar',0,0,w,26,[K.crim,K.wh,K.mari,K.em]);tape('bar',0,ht-26,w,26,[K.crim,K.wh,K.mari,K.em])});
  within('visor',(w,ht)=>{g.fillStyle=K.mari;g.fillRect(0,0,w,ht);const n=11;for(let i=0;i<n;i++){const x=(i+.5)*w/n;i%2?rose(x,ht*.5,40):flower(x,ht*.5,46,8,K.wh,K.fer,K.crim,K.ferd);leaf(x+w/n/2,ht*.5,34,0);leaf(x+w/n/2,ht*.5,34,Math.PI)}tape('bar',0,0,w,16,[K.crim,K.wh,K.crim,K.em]);tape('bar',0,ht-16,w,16,[K.crim,K.wh,K.crim,K.em])});
  within('plate',(w,ht)=>{g.fillStyle=K.deep;g.fillRect(0,0,w,ht);g.beginPath();g.rect(9,9,w-18,ht-18);line(K.yel,5);lotus(w/2,ht/2+34,1.5,K.crim,K.pink);for(const s of[-1,1]){sprig(w/2+s*62,ht/2+44,1.35,s*.1,s,'#3fae62');circ(w/2+s*172,ht/2,11,K.yel)}});
  within('roof',(w,ht)=>{g.fillStyle=K.em;g.fillRect(0,0,w,ht);border('dia',0,0,w,ht,60,[K.crim,K.wh,K.mari,K.em]);g.beginPath();g.rect(84,84,w-168,ht-168);line(K.yel,8);for(let i=-3;i<=3;i++){flower(w/2+i*205,ht/2,58,10,i%2?K.wh:K.mari,i%2?K.pink:K.or,i%2?K.mari:K.crim,K.emd);if(i<3){leaf(w/2+i*205+102,ht/2-6,48,0,'#3fae62','#a5dd7a');leaf(w/2+i*205+102,ht/2+6,48,Math.PI,'#3fae62','#a5dd7a')}}for(const s of[-1,1])for(let i=-3;i<3;i++)rose(w/2+i*205+102,ht/2+s*185,30)});
  within('sign',(w,ht)=>{g.fillStyle=K.deep;g.fillRect(0,0,w,ht);g.beginPath();g.rect(18,18,w-36,ht-36);line(K.wh,6);g.fillStyle=K.wh;g.textAlign='center';g.textBaseline='alphabetic';g.font='800 158px Overpass';g.letterSpacing='4px';g.fillText('INTERNET',w/2,182);g.fillText('PROVIDER',w/2,342);g.textAlign='left';g.letterSpacing='0px'});
  within('disp',(w,ht)=>{g.fillStyle='#170b10';g.fillRect(0,0,w,ht);g.textAlign='center';g.fillStyle='#fff';g.font='700 74px Overpass';g.fillText('devi ant art .com',w/2,88);g.fillStyle=K.yel;g.font='700 56px Overpass';g.fillText('Let through',w/2,158);g.textAlign='left'});
  within('dest',(w,ht)=>{g.fillStyle='#ffcf33';g.fillRect(0,0,w,ht);g.beginPath();g.rect(14,14,w-28,ht-28);line(K.crim,14);g.fillStyle=K.deep;g.textAlign='center';g.font='900 146px Overpass';g.fillText('deviantart.com',w/2,ht/2+52);g.textAlign='left'});
  within('wrong',(w,ht)=>{g.fillStyle=K.wh;g.fillRect(0,0,w,ht);g.fillStyle=K.deep;g.textAlign='center';g.font='900 90px Overpass';g.fillText('deviantart.com',w/2-8,ht/2+32);g.textAlign='left'});
  within('rear',(w,ht)=>{g.fillStyle=K.mari;g.fillRect(0,0,w,ht);border('dia',0,0,w,ht,44,[K.crim,K.wh,K.mari,K.em]);g.fillStyle=K.crim;g.fillRect(44,44,w-88,ht-88);
    scene(60,60,w-120,ht*.50,0);g.beginPath();g.rect(62,62,w-124,ht*.50-4);line(K.wh,6);
    peacock(w*.36,ht*.40,1.5,1);peacock(w*.70,ht*.40,1.5,-1);
    tape('flow',60,ht*.565,w-120,52,[K.em,K.wh,K.mari,K.em]);
    g.fillStyle=K.deep;g.fillRect(60,ht*.635,w-120,ht*.30);g.beginPath();g.rect(72,ht*.635+12,w-144,ht*.30-24);line(K.yel,5);
    g.fillStyle=K.wh;g.font='150px NastaliqRaasta';g.textAlign='center';g.direction='rtl';g.fillText('\u0631\u0627\u0633\u062a\u06c1',w/2,ht*.80+20);g.direction='ltr';g.textAlign='left';
    for(const s of[-1,1]){rose(w/2+s*330,ht*.785,60);leaf(w/2+s*385,ht*.77,62,s*1.2);leaf(w/2+s*385,ht*.80,62,s*1.9);leaf(w/2+s*272,ht*.785,58,-s*1.6);rose(w/2+s*425,ht*.80,28,[K.or,K.mari,K.yel,K.wh,K.crim])}});
  within('med',(w)=>{medal(w/2,w/2,w/2);flower(w/2,w/2,w*.24,12,K.crim,K.pink,K.yel,K.wh)});
  strips.forEach(s=>within('s_'+s,(w,ht)=>tape(s,0,0,w,ht,{tri:[K.crim,K.wh,K.mari,K.em],dia:[K.crim,K.wh,K.mari,K.em],zig:[K.ferd,K.wh,K.mari,K.yel],chev:[K.crim,K.wh,K.mari,K.em],flow:[K.crim,K.wh,K.mari,K.em],dots:[K.crim,K.wh,K.mari,K.ferd],bar:[K.crim,K.wh,K.mari,K.em],leaf:[K.wh,K.wh,K.crim,K.em]}[s])));
  // reflective tape: the strips also shine
  for(const s of['tri','dia','zig','chev','bar']){const r=REG['s_'+s],d=g.getImageData(r.x,r.y,r.w,r.h);for(let i=3;i<d.data.length;i+=4)d.data[i]=200;g.putImageData(d,r.x,r.y)}
  window.art={T,circ,fill,line,arch,petal,peacock,chakor,rose,flower,lotus,vase,medal,scene,tape,border,boteh,sprig,leaf,g,put,wood};
  return{C,H};
}
