// To render: node jobs.mjs <absolute path of assets/b> jobs.json, then node render.mjs jobs.json (needs Chrome and a GPU, under a minute).
// tracer.js, mesh.js and render.mjs come from variant C; only the sky's direction in tracer.js differs.
// The road model's loose parts, seen from straight above. x right, z down the screen, y towards the viewer.
// One light for all: a soft sun high on the upper left. `turn` is how far the part will be rotated on the page (degrees,
// clockwise): the light is turned back by that much, so that the part is still lit from the upper left once it is rotated.
const SUN=[-.52,.90,-.66];
const LIGHT=(turn=0)=>{const a=turn*Math.PI/180,[x,y,z]=SUN;return{dir:[x*Math.cos(a)+z*Math.sin(a),y,-x*Math.sin(a)+z*Math.cos(a)],size:.09,sun:[2.35,2.27,2.15],sky:.62,bounce:[.55,.30,.32],exp:1.02,shade:[.12,.015,.04]}};
const VIEW={yaw:0,el:90,ground:0,spp:160,smooth:4};
function mats(S){const e=(n,c,o={})=>S.m(n,{c,rough:.34,coat:1,...o});
  e('deep','#520518',{rough:.5,coat:.2});e('deeper','#3c0712',{rough:.7,coat:.15});e('white','#fbf7f4',{rough:.45,coat:.7});e('letter','#520518',{rough:.6,coat:.1});e('crim','#c8324b');
  e('stone','#e7cfd3',{rough:.8,coat:.25});e('stone2','#d5b5bb',{rough:.8,coat:.25});e('dark','#2a1016',{rough:.7,coat:.3});
  S.m('steel',{c:'#d9d6d4',metal:1,rough:.3,coat:1});S.m('brass',{c:'#d6a24a',metal:1,rough:.28,coat:1})}
// lay an outline (x right, y up the screen) flat, from height y0, d thick
const lay=(S,out,y0,d,bev,mat,o)=>S.at({t:[0,y0,0],r:[-90,0,0]},()=>S.extrude(out,d,bev,mat,{back:false,...o}));
const ends=(x0,x1,h,rl,rr,n=10)=>[...(rl?[...arc(x0+rl,h/2-rl,rl,rl,90,180,n),...arc(x0+rl,-h/2+rl,rl,rl,180,270,n)]:[[x0,h/2],[x0,-h/2]]),...(rr?[...arc(x1-rr,-h/2+rr,rr,rr,-90,0,n),...arc(x1-rr,h/2-rr,rr,rr,0,90,n)]:[[x1,-h/2],[x1,h/2]])];

// The address bar in ems of its lettering: a lacquered carrier, an enamel strip let into it, raised letters.
const B=2.85,PAD=.46,I=B-2*PAD,FONT='700 PX Overpass';
const width=t=>{const x=document.createElement('canvas').getContext('2d');x.font='700 100px Overpass';return x.measureText(t).width/100};
const ICON={back:[[[.36,0],[-.32,0]],[[-.04,.3],[-.34,0],[-.04,-.3]]],
  reload:[Array.from({length:23},(_,i)=>{const a=(38+i*13.4)*Math.PI/180;return[.33*Math.cos(a),.33*Math.sin(a)]}),[[.36,.36],[.33,.1],[.08,.13]]],
  tune:[[[-.33,.16],[.02,.16]],[[.26,.16],[.33,.16]],[[-.33,-.16],[-.26,-.16]],[[-.02,-.16],[.33,-.16]],Array.from({length:17},(_,i)=>[.14+.12*Math.cos(i*Math.PI/8),.16+.12*Math.sin(i*Math.PI/8)]),Array.from({length:17},(_,i)=>[-.14+.12*Math.cos(i*Math.PI/8),-.16+.12*Math.sin(i*Math.PI/8)])],
  star:[Array.from({length:11},(_,i)=>{const a=(90+i*36)*Math.PI/180,r=i%2?.155:.37;return[r*Math.cos(a),r*Math.sin(a)-.02]})]};
const icon=(S,n,x,y,mat)=>S.at({t:[x,y,0]},()=>ICON[n].forEach(l=>S.tube(l.map(p=>[p[0],0,-p[1]]),.048,mat,8)));
// kind: nav (the browser's buttons), strip (where the address begins), start (phone: both ends of the strip's start rounded), mid, end (phone), last (with the star)
function wagon(S,kind,text){
  const w=width(text),q=.08,k={nav:[3.06,0],strip:[.16+1.02*I+.18,q],start:[PAD+.98*I,q],mid:[q,q],end:[q,I*.5+PAD],last:[q,I*1.2+PAD]}[kind];const L=k[0]+w+k[1];
  const l=kind==='nav'||kind==='start',r=kind==='last'||kind==='end';const j=.014; // half the joint between two wagons
  if(l||r)lay(S,ends(l?0:j,r?L:L-j,B,l?.74:0,r?.74:0),0,.62,.05,'deep');else S.at({t:[L/2,.31,0]},()=>S.rbox(L-2*j,.62,B,.05,'deep'));
  const a=kind==='strip'?.16:kind==='start'?PAD:j,cap=kind==='strip'||l,b=r?L-PAD:L-j;
  if(kind!=='nav')lay(S,ends(a,b,I,cap?I/2:0,r?I/2:0,16),.60,.10,.045,'white');
  const y=.70,x0=k[0];for(const g of letters(text,FONT,300).list)for(const p of g.parts)S.at({t:[x0+g.x,0,.3515]},()=>lay(S,p.out,y,.085,.016,'letter',{holes:p.holes,seg:2}));
  if(kind==='nav'){icon(S,'back',.98,.64,'white');icon(S,'reload',2.24,.64,'white')}
  if(cap&&kind!=='nav')icon(S,'tune',a+I*.56,.72,'letter');if(kind==='last')icon(S,'star',L-PAD-I*.60,.72,'letter');
  return L}
const MIDS={'www.wikipedia.org':['wiki','pedia'],'www.deviantart.com':['devi','ant','art'],'www.youtube.com':['yo','utu','be']};
// The same bar in one piece, for as long as the name is whole: as long as its wagons together, with the letters spread evenly.
function whole(S,text,small){
  const parts=(small?[['start','www.']]:[['nav',''],['strip','www.']]).concat(MIDS[text].map(t=>['mid',t]),[[small?'end':'last',text.slice(-4)]]);
  const q=.08,room={nav:[3.06,0],strip:[.16+1.02*I+.18,q],start:[PAD+.98*I,q],mid:[q,q],end:[q,I*.5+PAD],last:[q,I*1.2+PAD]},L=parts.reduce((n,[k,t])=>n+room[k][0]+width(t)+room[k][1],0);
  lay(S,ends(0,L,B,.74,.74),0,.62,.05,'deep');
  // Flat plates a hair above the lacquer: the long thin triangles of its top would show as dark lines.
  for(const[m,h]of[[.76,B-.12],[.56,B-.17],[.48,B-.2],[.4,B-.29],[.25,B-.49],[.12,B-.79]])S.at({t:[L/2,.6,0]},()=>S.rbox(L-2*m,.0424,h,.0004,'deep'));
  const a=small?PAD:3.06+.16;lay(S,ends(a,L-PAD,I,I/2,I/2,16),.60,.10,.045,'white');
  const x0=small?room.start[0]:3.06+room.strip[0],x1=L-room[small?'end':'last'][1],list=letters(text,FONT,300).list,gap=(x1-x0-width(text))/(list.length-1);
  list.forEach((g,i)=>{for(const p of g.parts)S.at({t:[x0+g.x+i*gap,0,.3515]},()=>lay(S,p.out,.70,.085,.016,'letter',{holes:p.holes,seg:2}))});
  if(!small){icon(S,'back',.98,.64,'white');icon(S,'reload',2.24,.64,'white');icon(S,'star',L-PAD-I*.60,.72,'letter')}
  icon(S,'tune',a+I*.56,.72,'letter');return L}
// The barrier, in road widths. The arm lies along +x from its pivot at 0,0.
const ARM=1.42,T=.125;
function arm(S){lay(S,ends(-.30,ARM,T,.02,T/2),.26,.075,.016,'white');
  const n=6,p=(ARM-.17)/n;for(let i=0;i<n;i++){const x=.17+i*p;lay(S,ends(x,x+p*.5,T-.002,0,0),.262,.0745,.012,'deep')}
  S.at({t:[-.255,.3,0]},()=>S.rbox(.17,.12,.2,.025,'deep'));}
// Round 3's barrier: the same parts, heavier.
function arm3(S){const A=1.62,t=.22;lay(S,ends(-.36,A,t,.03,t/2),.26,.09,.018,'white');
  const n=5,p=(A-.27)/n;for(let i=0;i<n;i++){const x=.27+i*p;lay(S,ends(x,x+p*.5,t-.002,0,0),.262,.0895,.014,'deep')}
  S.at({t:[-.31,.31,0]},()=>S.rbox(.22,.15,.34,.03,'deep'))}
function housing(S){S.at({t:[0,.1,0]},()=>S.rbox(.33,.2,.33,.035,'deep'));S.at({t:[0,.2,0]},()=>S.lathe([[.125,0],[.125,.05],[.11,.065],[0,.065]],'steel',48));for(const x of[-1,1])for(const z of[-1,1])S.at({t:[x*.12,.2,z*.12],s:[1,.5,1]},()=>S.ball(.017,'steel',12))}
function cap(S){S.at({t:[0,.33,0]},()=>{S.lathe([[.085,0],[.085,.03],[.07,.045],[0,.045]],'steel',48);S.at({t:[0,.045,0]},()=>S.rbox(.09,.012,.018,.004,'dark'))})}
function cradle(S){S.at({t:[0,.085,0]},()=>S.rbox(.26,.17,.26,.035,'deep'));S.at({t:[0,.19,0]},()=>S.rbox(.15,.06,.17,.018,'steel'))}
// Roofs
function booth(S,w,h){lay(S,rrect(w,h,.07),0,.34,.035,'deep');const q=.115;lay(S,rrect(w,h,.07),.34,.075,.022,'deep',{holes:[rrect(w-2*q,h-2*q,.03).reverse()]});S.at({t:[0,.33,0]},()=>S.rbox(w-2*q+.04,.034,h-2*q+.04,.002,'deeper'))}
function server(S){const w=1.16,h=1.5;lay(S,rrect(w,h,.03),0,.42,.02,'stone');lay(S,rrect(w,h,.03),.42,.06,.015,'stone',{holes:[rrect(w-.15,h-.15,.02).reverse()]});S.at({t:[0,.41,0]},()=>S.rbox(w-.1,.03,h-.1,.002,'stone2'));
  for(const[x,z]of[[-.22,-.38],[.22,-.38]]){S.at({t:[x,.42,z]},()=>{S.rbox(.36,.2,.36,.02,'stone');S.at({t:[0,.1,0]},()=>{S.lathe([[.15,0],[.15,.03],[.135,.03],[.135,-.05],[0,-.05]],'steel',40);for(let i=0;i<5;i++)S.at({r:[0,i*72,0]},()=>S.at({t:[.066,.004,0],r:[24,0,0]},()=>S.rbox(.12,.008,.055,.003,'dark')));S.lathe([[.028,0],[.028,.03],[0,.034]],'steel',16)})})}
  for(let i=0;i<3;i++)S.at({t:[0,.44,.05+i*.2]},()=>{S.rbox(.8,.1,.13,.015,'stone');for(let k=0;k<9;k++)S.at({t:[-.34+k*.085,.055,0]},()=>S.rbox(.045,.01,.085,.004,'dark'))})}

const shoot=async(S,j,o)=>{window.tris=S.pos.length/9;return render(S,{...VIEW,...o,light:LIGHT(j.turn)})};
window.jobs={
  // Without its shadow, which the page draws, because it must fall the same way whatever the wagon's angle.
  async wagon(j){const S=new Scene();mats(S);const L=wagon(S,j.part,j.text),k=j.k||72;window.info=[L,width(j.text)];return shoot(S,j,{w:Math.ceil((L+.2)*k),h:Math.ceil((B+.2)*k),span:Math.ceil((L+.2)*k)/k,at:[-.1+Math.ceil((L+.2)*k)/k/2,0,0],ground:-80})},
  async whole(j){const S=new Scene();mats(S);const L=whole(S,j.text,j.small),k=72,w=Math.ceil((L+.2)*k);window.info=[L];return shoot(S,j,{w,h:Math.ceil((B+.2)*k),span:w/k,at:[-.1+w/k/2,0,0],ground:-80})},
  async arm(j){const S=new Scene();mats(S);arm(S);const k=340;return shoot(S,j,{w:Math.round(1.96*k),h:Math.round(.3*k),span:1.96,at:[.57,0,0],ground:-80})},
  async cap(j){const S=new Scene();mats(S);cap(S);return shoot(S,j,{w:80,h:80,span:.235,at:[0,0,0],ground:-80})},
  async housing(j){const S=new Scene();mats(S);housing(S);return shoot(S,j,{w:300,h:300,span:.9,at:[.1,0,.1]})},
  async cradle(j){const S=new Scene();mats(S);cradle(S);return shoot(S,j,{w:300,h:300,span:.9,at:[.1,0,.1]})},
  async arm3(j){const S=new Scene();mats(S);arm3(S);const k=320;return shoot(S,j,{w:Math.round(2.3*k),h:Math.round(.48*k),span:2.3,at:[.7,0,0],ground:-80})},
  async cap3(j){const S=new Scene();mats(S);S.at({s:[1.4,1.2,1.4]},()=>cap(S));return shoot(S,j,{w:112,h:112,span:.33,at:[0,0,0],ground:-80})},
  async housing3(j){const S=new Scene();mats(S);S.at({s:[1.4,1.2,1.4]},()=>housing(S));return shoot(S,j,{w:420,h:420,span:1.26,at:[.12,0,.12]})},
  async cradle3(j){const S=new Scene();mats(S);S.at({s:[1.3,1.1,1.3]},()=>cradle(S));return shoot(S,j,{w:420,h:420,span:1.26,at:[.12,0,.12]})},
  async booth(j){const S=new Scene();mats(S);booth(S,3,1.4);return shoot(S,j,{w:1026,h:594,span:3.8,at:[0,0,0]})},
  async server(j){const S=new Scene();mats(S);server(S);return shoot(S,j,{w:640,h:760,span:2,at:[.1,0,.1]})},
};
