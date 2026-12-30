// The model: truck, road, booth and barrier. Metres. x across the road, y up, z along it (the truck drives towards +z).
const VIEW={yaw:33,el:20};
const LIGHT={dir:[.10,.80,.72],size:.085,sun:[2.55,2.45,2.28],sky:.62,bounce:[.72,.70,.70],exp:1.04,shade:[.13,.03,.07]};
const CR={y:2.74,h:1.26,arch:.40,w0:1.36,w1:1.66,z0:.66,d:1.86,lean:.17};           // crown
const PL={w:3.02,h:.72,v:.47};                                                   // the name plank on it
const crownWarp=([u,v,w])=>{const k=v/CR.h,x=u*(CR.w0+(CR.w1-CR.w0)*k);return[x,CR.y+v*(1+CR.arch/CR.h*(1-u*u)),CR.z0+w+CR.lean*v]};
// Any point on the plank: a = metres right of its centre, b = metres above it, c = metres in front
const plank=(a,b,c=0)=>{const l=Math.hypot(1,CR.lean),up=[0,1/l,CR.lean/l],n=[0,-CR.lean/l,1/l];const o=[0,CR.y+PL.v,CR.z0+CR.d+CR.lean*PL.v+.05];return[o[0]+a,o[1]+up[1]*b+n[1]*c,o[2]+up[2]*b+n[2]*c]};
function materials(S){
  const e=(n,c,o={})=>S.m(n,{c,rough:.3,coat:1,...o});
  e('crim','#b91d36');e('deep','#5e1020');e('wh','#f6f1e8');e('mari','#f7a81b');e('yel','#ffd040');e('fer','#12a5a8');e('ferd','#0a6a72');e('em','#118a53');e('cob','#1f4fae');e('pink','#f28bb0');e('ink','#1b1416');e('letter','#6b0a1f');e('wall','#e9e4e6',{rough:.55,coat:.6});e('grey','#b9b1b4',{rough:.8,coat:.3});e('panel','#170b10',{rough:.35});
  S.m('chrome',{c:'#dcdfe2',metal:1,rough:.16,coat:1});S.m('brass',{c:'#d9a441',metal:1,rough:.25,coat:1});
  S.m('rubber',{c:'#232123',rough:.75,coat:.5});S.m('under',{c:'#1d181a',rough:.8,coat:.3});S.m('glass',{c:'#10191d',rough:.05,coat:1.6});
  S.m('lens',{c:'#c3cfd1',rough:.06,coat:1.6});S.m('amber',{c:'#f28a12',rough:.12,coat:1.4});S.m('red',{c:'#d3202f',rough:.12,coat:1.4});
  S.m('paint',{tex:1,rough:.3,coat:1});S.m('carve',{tex:1,rough:.42,coat:.8,bump:.035});S.m('cloth',{c:'#1a6b4a',rough:.9,coat:.12});S.m('rope',{c:'#e9dcc0',rough:.9,coat:.1});
  S.m('thread',{c:'#1c1518',rough:.9,coat:.2});S.m('tpink',{c:'#e23f73',rough:.9,coat:.2});S.m('tfer',{c:'#0d9a9c',rough:.9,coat:.2});
  S.m('roadw',{c:'#f3efec',rough:.7,coat:.35});S.m('roadc',{c:'#b3243c',rough:.7,coat:.35});
  // the wheels' rims and caps stay last, so that they can be photographed alone and laid over the turning disc
  S.m('wpaint',{tex:1,rough:.3,coat:1});S.m('wnut',{c:'#dcdfe2',metal:1,rough:.16,coat:1});S.m('wcrim',{c:'#b91d36',rough:.3,coat:1});S.m('wchrome',{c:'#dcdfe2',metal:1,rough:.16,coat:1});
}
const R=n=>REG[n].uv,strip=(n,len,ht,from=0)=>{const r=REG['s_'+n]||REG[n];const w=Math.min(r.w,len/ht*r.h);return[(r.x+from)/AT,(r.y+1)/AT,(r.x+from+w)/AT,(r.y+r.h-1)/AT]};
const vert=u=>[...u,1];

function pendant(S,p,i,s=1){ // a short chain with a leaf-shaped drop
  S.at({t:p,s:[s,s,s]},()=>{const c=['chrome','chrome'][i%2];for(let k=0;k<3;k++)S.at({t:[0,-.02-k*.028,0]},()=>S.ball(.0125,c,8));
    S.at({t:[0,-.128,0],s:[1,1.5,.4]},()=>S.ball(.031,['crim','fer','yel'][i%3],10));S.at({t:[0,-.182,0]},()=>S.ball(.011,'chrome',7))})}
function tassel(S,p,s=1,cols=['tpink','thread','tfer']){
  S.at({t:p,s:[s,s,s]},()=>{S.at({t:[0,-.05,0]},()=>S.ball(.05,cols[0],16));S.at({t:[0,-.115,0]},()=>S.ball(.033,'yel',12));
    S.at({t:[0,-.175,0]},()=>S.ball(.05,cols[2],16));
    const n=26;for(let i=0;i<n;i++){const a=i*2.39996,r=.045*Math.sqrt(i/n);const x=Math.cos(a)*r,z=Math.sin(a)*r;S.tube([[x*.7,-.19,z*.7],[x*1.35,-.27,z*1.35],[x*1.6,-.40-.03*Math.sin(i*5.1),z*1.6]],.010,i%5===0?cols[0]:cols[1],5)}})}
function wheel(S,x,z,r=.5,w=.3,steer=0){
  S.at({t:[x,r,z],r:[0,steer,0]},()=>S.at({r:[0,0,-90]},()=>{const h=w/2; // lathe axis is y -> points to +x
    S.lathe([[r*.62,-h],[r*.9,-h],[r*.985,-h+.03],[r,-h+.075],[r,-.045],[r*.965,-.035,1],[r*.965,-.012,1],[r,-.002],[r,h-.075],[r*.985,h-.03],[r*.93,h-.002],[r*.80,h+.004],[r*.68,h-.006],[r*.64,h-.03]],'rubber',56);
    S.lathe([[r*.655,h-.045],[r*.655,h-.012],[r*.62,h-.004],[r*.585,h-.02],[r*.56,h-.075]],'wcrim',48);
    const g=REG.hub,tx=(q,t)=>[(g.x+g.w/2+Math.cos(t)*q/(r*.56)*g.w*.49)/AT,(g.y+g.h/2+Math.sin(t)*q/(r*.56)*g.w*.49)/AT];
    S.lathe([[r*.56,h-.075],[r*.44,h-.05],[r*.26,h-.02],[r*.20,h-.02]],'wpaint',48,0,Math.PI*2,tx);
    S.lathe([[r*.2,h-.02],[r*.2,h+.045],[r*.17,h+.06],[r*.0,h+.066]],'wchrome',28);
    for(let i=0;i<8;i++){const a=i*Math.PI/4;S.at({t:[Math.cos(a)*r*.36,h-.025,Math.sin(a)*r*.36]},()=>S.ball(.026,'wnut',8))}}))}
// A run of alternating studs along a path
function studs(S,path,gap,r,cols,fl=[1,1,1]){let left=0,i=0;for(let k=0;k<path.length-1;k++){const a=path[k],b=path[k+1],d=V.sub(b,a),l=Math.hypot(...d);let s=left;while(s<l){S.at({t:V.add(a,V.mul(d,s/l)),s:fl},()=>S.ball(r,cols[i%cols.length],10));i++;s+=gap}left=s-l}}

function truck(S){
  // chassis and wheels
  S.at({t:[0,.72,-.15]},()=>S.rbox(1.5,.26,5.9,.03,'under'));S.at({t:[0,.98,-1.12]},()=>S.rbox(2.3,.16,4.2,.03,'under'));
  for(const s of[1,-1]){for(const z of[-2.42,-1.34])wheel(S,s*1.04,z,.5,.34);wheel(S,s*1.06,2.02,.5,.3)}
  for(const z of[-2.42,-1.34,2.02])S.at({t:[0,.5,z],r:[0,0,90]},()=>S.lathe([[.09,-1],[.09,1]],'under',12));

  // cargo body
  const y0=1.06,y1=3.06,z0=-3.22,z1=.94,L=z1-z0,mz=(z0+z1)/2,my=(y0+y1)/2;
  S.at({t:[0,my,mz]},()=>S.rbox(2.36,y1-y0,L,.02,{all:'deep',px:'paint',nx:'paint',pz:'crim',nz:'paint'},{px:R('side'),nx:R('side'),nz:R('rear')}));
  for(const s of[1,-1]){const X=s*1.2;
    for(let i=0;i<=6;i++){const z=z1-.03-(L-.06)*i/6;S.at({t:[X+s*.03,my,z]},()=>S.rbox(.12,y1-y0+.02,.105,.014,{all:'mari',px:'paint',nx:'paint'},{px:vert(strip('dots',2.0,.105)),nx:vert(strip('dots',2.0,.105))}));
      for(const y of[y0+.40,y0+1.53])S.at({t:[X+s*.115,y,z],s:[.6,1,1]},()=>S.ball(.042,'chrome',12))}
    for(const[y,k,h]of[[y0+.40,'dia',.09],[y0+1.53,'dia',.09]])S.at({t:[X+s*.022,y,mz]},()=>S.rbox(.13,h,L,.012,{all:'crim',px:'paint',nx:'paint'},{px:strip(k,L,h),nx:strip(k,L,h)}));
    // sill and top rail
    S.at({t:[X+s*.02,y0-.02,mz]},()=>S.rbox(.2,.13,L+.04,.02,{all:'crim',px:'paint',nx:'paint'},{px:strip('chev',2.05*1.6,.13),nx:strip('chev',3.3,.13)}));
    S.at({t:[X+s*.02,y1+.03,mz]},()=>S.rbox(.2,.15,L+.06,.02,{all:'crim',px:'paint',nx:'paint'},{px:strip('flow',L,.15),nx:strip('flow',L,.15)}));
    // a crest of little arches along the top
    const n=24;for(let i=0;i<n;i++){const w=L/n,z=z1-w*(i+.5);S.at({t:[X+s*.075,y1+.1,z],r:[0,90,0]},()=>{S.extrude([...arc(0,.02,w*.46,.125,0,180,10)],.035,.008,['fer','yel','crim'][i%3]);S.at({t:[0,.06,.036],s:[1,1,.5]},()=>S.ball(.024,'wh',8))})}
    // skirt with wheel openings, chains hanging from it
    const sx=z=>-(z-mz),out=[[-L/2,.02],[-L/2,-.46]];const ax=sx(-1.88);out.push([ax-1.18,-.46],...arc(ax-.0,-.52,1.16,.50,176,4,18).map(p=>[p[0],Math.min(.0-.045,p[1])]),[ax+1.18,-.46]);const o2=[[-L/2,-.46]];
    const poly=[[-L/2,-.46],[ax-1.17,-.46],...arc(ax,-.46,1.17,.42,180,0,24).slice(1,-1),[ax+1.17,-.46],[L/2,-.46],[L/2,0],[-L/2,0]];
    const uv=(x,y)=>{const r=REG.skirt;return[(r.x+(x+L/2)/L*r.w)/AT,(r.y+(-y/.46)*r.h)/AT]};
    S.at({t:[s*1.17,y0-.08,mz],r:[0,90,0],s:s<0?[1,1,1]:[1,1,1]},()=>S.at({t:[0,0,s>0?0:-.05]},()=>S.extrude(poly,.05,.01,'paint',{uv,side:'crim'})));
    for(let i=0;i<34;i++){const z=z1-.06-i*(L-.12)/33,q=Math.abs(z+1.88);if(q<1.2)continue;pendant(S,[s*1.2,y0-.54,z],i,.8)}
    for(let i=0;i<=20;i++){const a=Math.PI*(i/20);S.at({t:[s*1.225,y0-.54+Math.sin(a)*.42,-1.88+Math.cos(a)*1.17]},()=>S.ball(.021,i%2?'wh':'red',8))}
    S.at({t:[s*1.0,.42,-3.08],r:[6,0,0]},()=>S.rbox(.5,.5,.02,.005,'under'));
  }
  // the back: posts, lamps, tail board
  for(const s of[1,-1]){S.at({t:[s*1.2,my,z0-.03]},()=>S.rbox(.13,y1-y0+.1,.12,.015,{all:'mari',nz:'paint'},{nz:vert(strip('dots',2.1,.13))}));
    S.at({t:[s*.98,.80,z0-.12],r:[-90,0,0]},()=>{S.lathe([[.1,0],[.1,.04],[.085,.06],[0,.06]],'chrome',28);S.lathe([[.083,.05],[.06,.085],[0,.1]],'red',28)});S.at({t:[s*.72,.80,z0-.12],r:[-90,0,0]},()=>{S.lathe([[.08,0],[.08,.04],[.066,.055],[0,.055]],'chrome',24);S.lathe([[.064,.045],[.04,.075],[0,.085]],'amber',24)})}
  S.at({t:[0,y1+.05,z0-.03]},()=>S.rbox(2.6,.17,.14,.02,{all:'crim',nz:'paint'},{nz:strip('flow',2.6,.17)}));
  S.at({t:[0,y0-.02,z0-.05]},()=>S.rbox(2.6,.14,.16,.02,{all:'crim',nz:'paint'},{nz:strip('chev',2.6,.14)}));
  S.at({t:[0,.80,z0-.05]},()=>S.rbox(2.5,.32,.14,.03,{all:'crim',nz:'paint'},{nz:[(REG.skirt.x+240*2)/AT,(REG.skirt.y+58)/AT,(REG.skirt.x+240*2+1)/AT,(REG.skirt.y+59)/AT]}));
  S.at({t:[0,.80,z0-.125]},()=>S.rbox(.64,.24,.02,.008,{all:'chrome',nz:'paint'},{nz:R('plate')}));
  for(let i=0;i<25;i++)pendant(S,[-1.2+i*.1,.62,z0-.09],i,.95);
  for(let i=0;i<13;i++)S.at({t:[-1.2+i*.2,y1+.13,z0-.04]},()=>{S.extrude(arc(0,0,.092,.15,0,180,10),.035,.008,['fer','yel','crim'][i%3]);S.at({t:[0,.065,-.002],s:[1,1,.5]},()=>S.ball(.026,'wh',8))});
  // tarpaulin over hoops
  {const n=22,m=9,H=.44,W=1.14;const f=(i,j)=>{const a=Math.PI*i/n,sag=.035*Math.pow(Math.sin(j*Math.PI/1),2);const q=j%2?.955:1;return[W*Math.cos(a)*(q),y1+.02+H*Math.pow(Math.sin(a),.8)*q,z1-.05-(L-.1)*j/(m*2)]};
    const id=S.ids.cloth;const nr=(i,j)=>V.norm([Math.cos(Math.PI*i/n)*H,Math.sin(Math.PI*i/n)*W+.02,(j%2?0:0)]);
    const J=m*2;for(let i=0;i<n;i++)for(let j=0;j<J;j++){const q=[[i,j],[i+1,j],[i+1,j+1],[i,j+1]];const sl=(j%2?-1:1)*.13;S.quad(q.map(x=>f(...x)),q.map(x=>{const v=nr(...x);return V.norm(V.add(v,[0,0,0]))}),null,id)}
    for(const j of[0,J]){const c=[0,y1,f(0,j)[2]],d=[0,0,j?-1:1];for(let i=0;i<n;i++)S.tri(c,f(i,j),f(i+1,j),d,d,d,0,0,0,id)}
    for(let j=0;j<=J;j+=2)S.tube(Array.from({length:n+1},(_,i)=>{const p=f(i,j);return[p[0]*1.005,p[1]+.006,p[2]]}),.022,j%4?'yel':'crim',8);
  }
  // cab
  const prof=[[1.02,.86],[1.30,.86],...arc(2.02,.5,.70,.66,150,30,16),[2.80,.86],[2.86,.92],[2.86,1.72],[2.74,2.62],[2.66,2.72],[1.10,2.72],[1.02,2.64]]; // z,y
  for(const s of[1,-1])S.at({r:[0,s*90,0]},()=>S.extrude(s>0?prof.map(([z,y])=>[-z,y]).reverse():prof.map(([z,y])=>[z,y]),1.2,.085,'crim',{back:false,seg:5}));
  S.at({t:[0,1.0,1.95]},()=>S.rbox(1.7,.5,1.7,.02,'under'));
  for(const s of[1,-1]){const X=s*1.2;
    // carved door, window, hinges, handle
    S.at({t:[X,1.90,1.86]},()=>S.rbox(.07,1.36,1.06,.02,{all:'carve',px:'carve',nx:'carve'},{px:R('door'),nx:R('door'),pz:R('wood'),nz:R('wood'),py:R('wood')}));
    S.at({t:[X+s*.03,2.265,1.86],r:[0,s*90,0]},()=>{S.extrude(rrect(.86,.50,.07),.028,.01,'brass',{holes:[rrect(.77,.41,.045)]});S.extrude(rrect(.79,.43,.05),.012,.0,'glass',{back:false})});
    for(const y of[1.42,1.86,2.4])S.at({t:[X+s*.04,y,2.35]},()=>{S.rbox(.02,.09,.11,.004,'brass')});
    S.at({t:[X+s*.055,1.93,1.46]},()=>{S.rbox(.03,.05,.17,.012,'brass')});
    // strips of tape down the cab's corners
    for(const[z,h]of[[1.20,1.62],[2.53,1.40]])S.at({t:[X+s*.004,2.62-h/2,z]},()=>S.rbox(.02,h,.11,.004,{all:'wh',px:'paint',nx:'paint'},{px:vert(strip('dia',h,.11)),nx:vert(strip('dia',h,.11))}));
    // trim over the wheel
    S.tube(arc(2.02,.5,.735,.695,150,30,18).map(([z,y])=>[X+s*.0,y,z]),.032,'yel',10);
    // corner lamp
    S.at({t:[s*1.10,1.52,2.80],r:[0,s*38,0]},()=>S.rbox(.2,.17,.12,.03,'amber'));
    // mirror on its arm, with tassels
    S.tube([[s*1.1,2.6,2.78],[s*1.3,2.66,2.98],[s*1.5,2.6,3.06],[s*1.54,2.42,3.06]],.018,'chrome',8);S.tube([[s*1.14,2.02,2.86],[s*1.4,2.0,3.02],[s*1.54,2.1,3.06]],.014,'chrome',8);
    S.at({t:[s*1.54,2.25,3.06],r:[0,-s*8,0]},()=>{S.rbox(.24,.42,.07,.03,'crim');S.at({t:[0,0,-.03]},()=>S.rbox(.2,.38,.02,.01,'chrome'));S.at({t:[0,0,.036],s:[1,1,.4]},()=>S.ball(.06,'yel',14));studs(S,[...rrect(.19,.37,.03,3),[.095-.0,-.155]].map(p=>[...p,.036]),.062,.012,['wh'])});
    tassel(S,[s*1.54,2.04,3.06],.95);
  }
  // front of the cab leans back a little from the waist: work in that plane
  const lean=Math.atan(.12/.9)*180/Math.PI;
  S.at({t:[0,1.72,2.86],r:[-lean,0,0]},()=>{
    S.at({t:[0,.50,0]},()=>{S.extrude(rrect(2.08,.76,.12,8),.035,.014,'yel',{holes:[rrect(1.94,.62,.08,8)]});S.at({t:[0,0,.0]},()=>S.extrude(rrect(1.96,.64,.09,8),.012,0,'glass',{back:false}));
      S.at({t:[0,0,.02]},()=>S.rbox(.045,.64,.03,.01,'yel'));
      studs(S,[...rrect(2.01,.69,.1,6),rrect(2.01,.69,.1,6)[0]].map(p=>[...p,.036]),.096,.013,['wh','crim']);
      for(const s of[-1,1])S.tube([[s*.16,-.3,.04],[s*.3,-.24,.05],[s*.72,-.13,.035]],.011,'ink',6)});
    S.at({t:[0,.965,.035]},()=>S.rbox(2.2,.15,.12,.02,{all:'crim',pz:'paint'},{pz:R('visor')}));
  });
  // grille, painted bar in front of it
  S.at({t:[0,1.47,2.87]},()=>S.rbox(1.86,.46,.05,.015,{all:'yel',pz:'paint'},{pz:R('grille')}));
  // bumper
  const by=.86,bh=.74,bz=3.02;
  S.at({t:[0,by,bz]},()=>S.rbox(2.66,bh,.36,.05,{all:'crim',pz:'paint',px:'paint',nx:'paint'},{pz:R('bump'),px:[0,(1080)/AT,360*.7/AT,(1500)/AT],nx:[0,(1080)/AT,360*.7/AT,(1500)/AT]},4));
  S.at({t:[0,by-bh/2-.03,bz+.02]},()=>S.rbox(2.6,.1,.3,.02,{all:'deep',pz:'paint',px:'paint',nx:'paint'},{pz:R('apron'),px:[R('apron')[0],R('apron')[1],R('apron')[0]+.03,R('apron')[3]],nx:[R('apron')[0],R('apron')[1],R('apron')[0]+.03,R('apron')[3]]}));
  for(let i=0;i<27;i++)pendant(S,[-1.27+i*2.54/26,by-bh/2-.08,bz+.17],i,.95);
  for(let i=1;i<4;i++)for(const s of[1,-1])pendant(S,[s*1.28,by-bh/2-.08,bz+.17-i*.09],i,.95);
  S.at({t:[0,by+bh/2+.05,bz+.04]},()=>{const N=22;for(let i=0;i<N;i++)S.at({t:[-1.21+(i+.5)*2.42/N,0,0],r:[0,0,-90]},()=>S.lathe([[0,-.0551],[.05,-.055],[.058,-.045],[.058,.045],[.05,.055],[0,.0551]],['crim','wh','fer','wh','mari','wh'][i%6],18))});
  for(const s of[-1,1]){S.at({t:[s*1.23,by+bh/2+.05,bz+.04]},()=>S.ball(.07,'chrome',16));
    S.at({t:[s*.735,by+.01,bz+.18],r:[90,0,0]},()=>{S.lathe([[.18,0],[.18,.05],[.168,.082],[.148,.088],[.14,.07]],'chrome',44);S.lathe([[.142,.055],[.10,.03],[.05,.015],[0,.01]].reverse().map(q=>q).reverse(),'chrome',32);S.lathe([[.143,.066],[.1,.092],[.05,.102],[0,.105]],'lens',36);for(let i=-3;i<=3;i++)S.tube([[i*.036,.075+.02*(1-Math.abs(i)/3.4),-.125*Math.sqrt(1-(i/3.9)**2)],[i*.036,.104-.012*Math.abs(i)/2,0],[i*.036,.075+.02*(1-Math.abs(i)/3.4),.125*Math.sqrt(1-(i/3.9)**2)]],.007,'lens',5)});
    S.at({t:[s*.735,by+.02,bz+.19]},()=>S.extrude([...arc(0,0,.225,.23,15,165,16),...arc(0,.0,.185,.185,165,15,16)],.07,.012,'yel'));
    S.at({t:[s*1.13,by+.0,bz+.18],r:[90,0,0]},()=>{S.lathe([[.095,0],[.095,.03],[.08,.045],[.0,.045]],'chrome',24);S.lathe([[.078,.04],[.06,.065],[0,.078]],'amber',24)})}
  // plate
  S.at({t:[0,by,bz+.18]},()=>{S.extrude(rrect(.64,.3,.04),.03,.01,'chrome',{});S.at({t:[0,0,.03]},()=>S.rbox(.58,.25,.02,.004,{all:'deep',pz:'paint'},{pz:R('plate')}))});
  for(let i=0;i<15;i++){const x=-1.22+i*2.44/14;S.at({t:[x,by-.3,bz+.18],s:[1,1,.55]},()=>S.ball(.036,'red',12))}

  // crown
  S.at({warp:crownWarp},()=>S.at({t:[0,CR.h/2,CR.d/2]},()=>S.rbox(2,CR.h,CR.d,.012,{all:'crim',pz:'paint',px:'paint',nx:'paint',py:'paint',ny:'ferd'},{py:R('roof'),pz:R('crown'),px:R('crownside'),nx:R('crownside')},2,24)));
  const edge=(z,gr=0)=>{const p=[];for(let i=0;i<=10;i++)p.push([-1-gr,CR.h*i/10,z]);for(let i=1;i<32;i++)p.push([-1-gr+2*(1+gr)*i/32,CR.h+gr,z]);for(let i=10;i>=0;i--)p.push([1+gr,CR.h*i/10,z]);return p.map(crownWarp)};
  S.tube([...edge(CR.d-.01),],.055,'crim',12);
  S.tube([crownWarp([-1,0,CR.d-.01]),crownWarp([1,0,CR.d-.01])],.055,'crim',12);
  const fe=edge(CR.d-.01).map(p=>V.add(p,[0,0,.05]));studs(S,fe,.108,.03,['wh','yel']);
  studs(S,edge(CR.d-.01).map((p,i,a)=>{const c=[0,CR.y+.6,p[2]],d=V.norm(V.sub(p,c));return V.add(p,V.mul(d,.05))}),.135,.027,['fer','wh']);
  // leaf-shaped points standing along the top
  {const N=27;for(let i=0;i<N;i++){const u=-1+2*(i+.5)/N,p=crownWarp([u,CR.h,CR.d-.06]);const big=1+.5*(1-u*u)+(i===13?.7:0);S.at({t:[p[0],p[1]+.03,p[2]],r:[0,0,-u*17],s:[big*.9,big,1]},()=>{const q=[[-.032,0],[.032,0],[.052,.05],[.034,.1],[0,.155],[-.034,.1],[-.052,.05]];S.extrude(q,.03,.008,['mari','fer','crim'][i%3]);S.at({t:[0,.058,.03],s:[1,1,.5]},()=>S.ball(.019,'wh',8))})}}
  for(const s of[1,-1]){const N=13;for(let i=0;i<N;i++){const p=crownWarp([s,CR.h,CR.d*(i+.5)/N-.02]);S.at({t:[p[0]-s*.03,p[1]+.02,p[2]],r:[0,90,0]},()=>S.extrude(arc(0,0,.066,.12,0,180,10),.03,.008,['yel','crim','fer'][i%3]))}
    S.tube([crownWarp([s,0,0]),crownWarp([s,0,CR.d])],.045,'crim',10);S.tube([crownWarp([s,CR.h,0]),crownWarp([s,CR.h,CR.d])],.04,'crim',10);S.tube([crownWarp([s,0,0]),crownWarp([s,CR.h,0])],.04,'crim',10);
    for(let i=0;i<15;i++){const p=crownWarp([s,0,CR.d-.1-i*(CR.d-.2)/14]);pendant(S,[p[0]+s*.0,p[1]-.04,p[2]],i,1)}
    // painted struts from the cab to the crown
    const a=[s*1.12,2.7,2.55],b=crownWarp([s*.93,0,CR.d-.1]);}
  for(let i=0;i<29;i++){const p=crownWarp([-.97+1.94*i/28,0,CR.d]);pendant(S,[p[0],p[1]-.045,p[2]+.02],i,1.05)}
  for(const s of[1,-1]){const p=crownWarp([s*.985,0,CR.d]);tassel(S,[p[0]+s*.03,p[1]-.05,p[2]+.03],1.25)}
  // a red lamp row on the roof, under the crown
  // the plank that carries the name
  {const l=Math.atan(CR.lean)*180/Math.PI,o=plank(0,0,0);S.at({t:o,r:[l,0,0]},()=>{S.rbox(PL.w,PL.h,.09,.016,{all:'crim',pz:'paint'},{pz:R('plank')});
    for(const x of[-1,1])for(const y of[-1,1])S.at({t:[x*(PL.w/2-.045),y*(PL.h/2-.045),.045],s:[1,1,.5]},()=>S.ball(.022,'chrome',10))})}
}

// ---- the set. The road's middle line is x=0, the arm swings in the plane z=0
// how the name comes apart, two ways: first letter, how many, right, up, turn
const SPLITS=[[[0,4,-.085,.06,-4],[4,3,-.03,-.075,5],[7,3,.035,.07,-5],[10,4,.085,-.06,4]],[[0,2,-.09,-.07,5],[2,5,-.045,.07,-3],[7,5,.03,-.07,4],[12,2,.09,.06,-6]]];
const ARM={x:-2.12,y:1.12,len:4.35};
const DISP={x:-3.98,y:1.62,z:.62,w:2.72,h:.92};                                   // the panel on the booth that shows what was read
function booth(S,side=-1){const cx=side*3.98,w=3.1,d=1.75,cz=-.3,h=2.62;
  S.at({t:[cx,.09,cz]},()=>S.rbox(w+.5,.18,d+.5,.03,'grey'));
  S.at({t:[cx,.18+h/2,cz]},()=>S.rbox(w,h,d,.04,'wall'));
  S.at({t:[cx,.42,cz]},()=>S.rbox(w+.04,.46,d+.04,.03,'crim'));
  S.at({t:[cx,.69,cz]},()=>S.rbox(w+.05,.05,d+.05,.015,'mari'));
  // roof
  S.at({t:[cx,.18+h+.08,cz+.1]},()=>S.rbox(w+.56,.17,d+.7,.04,'crim'));S.at({t:[cx,.18+h+.185,cz+.1]},()=>S.rbox(w+.44,.05,d+.58,.02,'deep'));
  // panel
  S.at({t:[cx,DISP.y,DISP.z-.03]},()=>{S.rbox(DISP.w,DISP.h,.1,.03,'deep');S.at({t:[0,0,.045]},()=>S.rbox(DISP.w-.12,DISP.h-.12,.02,.006,side>0?{all:'panel',pz:'paint'}:'panel',{pz:R('disp')}))});
  // window and door towards the road
  S.at({t:[cx-side*(w/2+.005),1.72,cz-.02],r:[0,-side*90,0]},()=>{S.extrude(rrect(1.36,1.0,.05),.05,.012,'crim',{holes:[rrect(1.2,.84,.03)]});S.extrude(rrect(1.24,.88,.03),.015,0,'glass',{back:false});S.at({t:[0,0,.02]},()=>S.rbox(.05,.86,.04,.01,'crim'));S.at({t:[0,-.55,.08]},()=>S.rbox(1.5,.07,.2,.015,'mari'))});
  // sign on the roof
  S.at({t:[cx,3.52,cz+.55]},()=>{S.rbox(2.72,.88,.1,.025,{all:'deep',pz:'paint'},{pz:R('sign')});for(const x of[-1,1])S.at({t:[x*1.0,-.5,-.04]},()=>S.rbox(.08,.3,.06,.01,'chrome'))});
  // the reader: a camera on the corner of the roof, looking up the road at the boards
  S.at({t:[cx-side*(w/2+.02),3.02,cz-.2]},()=>{S.lathe([[.05,-.12],[.05,.18]],'chrome',14);S.at({t:[.16,.26,-.05],r:[8,-26,0]},()=>{S.rbox(.26,.24,.62,.05,'wall');S.at({t:[0,.14,-.02]},()=>S.rbox(.3,.03,.72,.012,'crim'));S.at({t:[0,0,-.33],r:[-90,0,0]},()=>S.lathe([[.1,-.03],[.1,.03],[.07,.045],[0,.03]],'panel',24))})});
}
function post(S){ // the arm's own machine, on the far side
  S.at({t:[ARM.x-.02,.06,-.0]},()=>S.rbox(.62,.12,.66,.02,'grey'));S.at({t:[ARM.x-.02,.62,-.17]},()=>S.rbox(.42,1.06,.32,.045,'mari'));S.at({t:[ARM.x-.02,1.17,-.17]},()=>S.rbox(.47,.07,.37,.025,'deep'));
  S.at({t:[ARM.x-.02,.62,-.0]},()=>S.rbox(.26,.5,.02,.01,'deep'));
}
function rest(S){S.at({t:[2.12,.05,0]},()=>S.rbox(.4,.1,.4,.02,'grey'));S.at({t:[2.12,.5,0]},()=>S.rbox(.13,.92,.13,.03,'mari'));for(const z of[-1,1])S.at({t:[2.12,1.03,z*.085]},()=>S.rbox(.13,.22,.035,.012,'deep'))}
function arm(S,deg){S.at({t:[ARM.x,ARM.y,.02],r:[0,0,deg]},()=>{const n=9,a=.1,L=ARM.len-a,w=L/n;
  for(let i=0;i<n;i++)S.at({t:[a+w*(i+.5),0,0]},()=>S.rbox(w+.001,.21-.05*i/n,.09,i===0||i===n-1?.02:.012,i%2?'wh':'deep'));
  S.at({t:[-.36,0,0]},()=>S.rbox(.62,.24,.16,.03,'deep'));S.at({r:[90,0,0]},()=>S.lathe([[0,-.07],[.13,-.07],[.13,.08],[.1,.1],[0,.1]],'chrome',28));S.at({t:[ARM.len+.01,0,0]},()=>S.ball(.075,'red',14));
  // a no-entry disc in the middle of the arm
  S.at({t:[ARM.len*.5,0,.045],r:[90,0,0]},()=>{S.lathe([[.36,0],[.36,.03],[.345,.045],[.31,.045]],'wh',56);S.lathe([[.31,.045],[.31,.05],[0,.05]],'red',56)});S.at({t:[ARM.len*.5,0,.1]},()=>S.rbox(.42,.12,.02,.006,'wh'))})}
function blocks(S){ // a closed road: concrete blocks from edge to edge
  for(let i=0;i<4;i++){S.at({t:[-1.42+i*.95,0,(i%2)*.06],r:[0,[2,-3,1.5,-2][i],0]},()=>{const q=[[-.4,0],[.4,0],[.4,.14],[.19,.42],[.14,1.3],[-.14,1.3],[-.19,.42],[-.4,.14]];S.at({r:[0,90,0],t:[-.45,0,0]},()=>S.extrude(q,.9,.03,'grey',{side:'grey'}));
    S.at({t:[0,1.0,.17],r:[-4,0,0]},()=>S.rbox(.9,.26,.012,.004,i%2?'wh':'crim'))})}}
// A piece of road with ends, like a piece of model railway: from z=a to z=b
function piece(S,a,b,from=a+.55){S.at({t:[0,-.07,(a+b)/2]},()=>S.rbox(3.7,.14,b-a,.03,'roadw'));for(let z=from;z+1.27<b-.2;z+=2.43)S.at({t:[0,.001,z+.63]},()=>S.rbox(.74,.004,1.27,.001,'roadc'))}
// The site itself: a small painted house with its name over the door
function site(S){const w=3.5,d=2.2,h=1.9;S.at({t:[0,-.02,0]},()=>S.rbox(w+.5,.24,d+.5,.03,'grey'));S.at({t:[0,.1+h/2,0]},()=>S.rbox(w,h,d,.04,'wall'));S.at({t:[0,.34,0]},()=>S.rbox(w+.04,.48,d+.04,.03,'fer'));S.at({t:[0,.1+h+.08,0]},()=>S.rbox(w+.4,.16,d+.4,.04,'fer'));
  S.at({t:[-.95,1.0,d/2+.01]},()=>{S.rbox(.86,1.6,.07,.02,'crim');S.at({t:[0,.1,.03]},()=>S.rbox(.66,1.2,.03,.01,{all:'carve',pz:'carve'},{pz:R('door')}))});
  S.at({t:[.65,1.14,d/2+.01]},()=>{S.extrude(rrect(1.5,.86,.04),.05,.012,'crim',{holes:[rrect(1.34,.7,.03)]});S.extrude(rrect(1.36,.72,.03),.015,0,'glass',{back:false})});
  S.at({t:[0,2.72,d/2-.1]},()=>S.rbox(3.9,.94,.12,.03,{all:'crim',pz:'paint'},{pz:R('dest')}))}
function signpost(S){S.at({t:[0,.03,0]},()=>S.rbox(.6,.16,.6,.02,'grey'));S.at({t:[0,1.7,0]},()=>S.lathe([[.075,-1.7],[.075,1.75],[.0,1.8]],'mari',18));S.at({t:[0,3.48,0]},()=>S.ball(.12,'crim',18));
  const uv=(x,y)=>{const r=REG.wrong;return[(r.x+(x+1.72)/4.0*r.w)/AT,(r.y+(.52-y)/1.04*r.h)/AT]};S.at({t:[.25,2.7,.08]},()=>{S.extrude([[-1.7,-.5],[1.62,-.5],[2.26,0],[1.62,.5],[-1.7,.5]],.08,.015,'paint',{uv,side:'crim'})})}
// The first screen: the truck alone, seen from lower down and nearer its face
function hero(S){truck(S);name(S,'deviantart.com')}
// Will it work? Three small models
function yes(S){piece(S,-9.2,5.6);booth(S,1);S.at({s:[-1,1,1]},()=>{post(S);rest(S);arm(S,79)});S.at({t:[0,0,-1.5]},()=>{truck(S);name(S,'deviantart.com',{groups:SPLITS[0]})})}
function closed(S){piece(S,-8.4,7.2);blocks(S);S.at({t:[-3.9,0,4.0]},()=>site(S));S.at({t:[0,0,-4.6]},()=>{truck(S);name(S,'deviantart.com')})}
function wrongway(S){piece(S,-6.2,8.2,-4.4);S.at({r:[0,90,0]},()=>piece(S,1.85,11.6,2.2));S.at({t:[-4.0,0,5.4]},()=>site(S));S.at({t:[-2.6,0,-1.6]},()=>signpost(S));S.at({t:[6.6,0,0],r:[0,90,0]},()=>{truck(S);name(S,'deviantart.com')})}

const FONT='900 PX Overpass';
async function fonts(){const f=new FontFace('Overpass','url(../../fonts/overpass.woff2)',{weight:'100 900'});await f.load();document.fonts.add(f);const n=new FontFace('NastaliqRaasta','url(../../fonts/nastaliq-raasta.woff2)');await n.load();document.fonts.add(n)}
// The name, as cut-out letters fixed to the plank. only: a single letter
function name(S,text,{h=.34,stretch=1.42,max=2.68,only,groups}={}){const L=letters(text,FONT,300,stretch),k=Math.min(h/.52,max/L.width),l=Math.atan(CR.lean)*180/Math.PI,W=L.width*k;
  L.list.forEach((g,i)=>{if(only!=null&&only!==i)return;const fix=()=>g.parts.forEach(p=>S.extrude(p.out,.028,.004,'letter',{holes:p.holes,seg:2}));const q=groups&&groups.find(q=>i>=q[0]&&i<q[0]+q[1]);
    if(!q)return S.at({t:plank(g.x*k-W/2,-k*.35*stretch,.045),r:[l,0,0]},()=>S.at({s:[k,k,1]},fix));
    const a=L.list[q[0]].x*k,z=L.list[q[0]+q[1]-1],b=(z.x+z.w)*k,m=(a+b)/2;S.at({t:plank(m-W/2+q[2],q[3],.045),r:[l,0,0]},()=>S.at({r:[0,0,q[4]]},()=>S.at({t:[g.x*k-m,-k*.35*stretch,0],s:[k,k,1]},fix)))})}
let _sheet;const newScene=()=>{const S=new Scene();materials(S);_sheet??=sheet();S.color=_sheet.C;S.height=_sheet.H;return S};
const shoot=async(S,j)=>{window.tris=S.pos.length/9;const o={...VIEW,ground:0,spp:64,at:[0,2,0],span:8,...j,light:{...LIGHT,...(j.light||{})}};return[await render(S,o),o]};
const over=(c,col)=>{if(!col)return c;const r=document.createElement('canvas');r.width=c.width;r.height=c.height;const x=r.getContext('2d');x.fillStyle=col;x.fillRect(0,0,c.width,c.height);x.drawImage(c,0,0);return r};
// Cut a picture to what is in it. info: its size in metres and where the world's origin lies, measured from its top left corner
const trim=(c,o,th=0)=>{const x=c.getContext('2d'),d=x.getImageData(0,0,c.width,c.height).data;let a=c.width,b=c.height,e=0,f=0;for(let y=0;y<c.height;y++)for(let i=0;i<c.width;i++)if(d[(y*c.width+i)*4+3]>th){if(i<a)a=i;if(i>e)e=i;if(y<b)b=y;if(y>f)f=y}
  a=Math.max(0,a-2);b=Math.max(0,b-2);e=Math.min(c.width,e+3);f=Math.min(c.height,f+3);const r=document.createElement('canvas');r.width=e-a;r.height=f-b;r.getContext('2d').drawImage(c,-a,-b);const k=o.w/o.span,z=camera(o).px([0,0,0]);
  return[r,{w:+((e-a)/k).toFixed(4),h:+((f-b)/k).toFixed(4),ox:+((z[0]-a)/k).toFixed(4),oy:+((z[1]-b)/k).toFixed(4),pw:e-a,ph:f-b}]};
const PARTS={truck,booth:S=>booth(S),post,rest,arm:(S,j)=>arm(S,j.deg||0),hero,yes,closed,wrongway,road:S=>{S.at({t:[0,-.05,0]},()=>S.rbox(3.7,.1,40,.02,'roadw'));for(let i=-9;i<9;i++)S.at({t:[0,.001,i*2.43]},()=>S.rbox(.74,.004,1.27,.001,'roadc'))}};
window.jobs={
  sheet:async()=>{await fonts();const{C}=sheet();const c=document.createElement('canvas');c.width=c.height=2048;const x=c.getContext('2d');x.fillStyle='#444';x.fillRect(0,0,2048,2048);x.drawImage(C,0,0,2048,2048);return c},
  // any parts together: {parts:['truck','booth'], z: where the truck stands, name, bg, trim}
  shot:async j=>{await fonts();const S=newScene();for(const n of j.parts){S.at({t:n==='truck'?[0,0,j.z||0]:[0,0,0]},()=>{PARTS[n](S,j);if(n==='truck'&&j.name)name(S,j.name)})}
    let[c,o]=await shoot(S,j);if(j.trim){const r=trim(c,o,j.th||0);c=r[0];window.info=r[1]}return over(c,j.bg)},
  // a name's letters, each a picture of its own with the shadow it throws on the plank, packed in one strip
  letters:async j=>{await fonts();const pics=[],meta=[];const n=j.name.length;for(let i=0;i<n;i++){const S=newScene();name(S,j.name,{only:i});const m=S.m('catch',{c:'#ffffff',rough:1,coat:0});const l=Math.atan(CR.lean)*180/Math.PI;S.at({t:plank(0,0,.045),r:[l,0,0]},()=>S.rbox(8,4,.0001,0,'catch'));
      const[c,o]=await shoot(S,{...j,catch:m});const[p,q]=trim(c,o,0);pics.push(p);meta.push({ch:j.name[i],...q})}
    const W=pics.reduce((a,p)=>a+p.width+4,0),H=Math.max(...pics.map(p=>p.height));const c=document.createElement('canvas');c.width=W;c.height=H;let x=0;pics.forEach((p,i)=>{c.getContext('2d').drawImage(p,x,0);meta[i].x=x;x+=p.width+4});const o={...VIEW,w:1000,h:1000,span:10,at:[0,0,0]},a=camera(o).px([0,0,0]);
    const v=(p,q)=>{const s=camera(o).px(p),e=camera(o).px(q);return[+((e[0]-s[0])/100).toFixed(4),+((e[1]-s[1])/100).toFixed(4)]};
    window.info={W,H,ppu:j.w/j.span,letters:meta,right:v(plank(0,0),plank(1,0)),up:v(plank(0,0),plank(0,1))};return c},
  // what stands in front of the three turning discs: rim and cap. And the disc itself, seen straight on
  wheels:async j=>{await fonts();const S=newScene();truck(S);const[c,o]=await shoot(S,{...j,only:S.m('wcrim')});const k=o.w/o.span,r=Math.ceil(.37*k),list=[],disc=[],W=r*2;const q=document.createElement('canvas');q.width=(W+4)*3;q.height=W;const O=camera(o).px([0,0,0]);
    [[1.06+.15,2.02],[1.04+.17,-1.34],[1.04+.17,-2.42]].forEach(([x,z],i)=>{const[a,b]=camera(o).px([x-.03,.5,z]).map(Math.round);q.getContext('2d').drawImage(c,a-r,b-r,W,W,i*(W+4),0,W,W);list.push([+((a-O[0])/k).toFixed(4),+((b-O[1])/k).toFixed(4)]);const d=camera(o).px([x-.055,.5,z]);disc.push([+((d[0]-O[0])/k).toFixed(4),+((d[1]-O[1])/k).toFixed(4)])});window.info={W:q.width,H:W,ppu:k,disc,d:.56,r:+(r/k).toFixed(4),step:+((W+4)/k).toFixed(4),at:list};return q},
  disc:async j=>{await fonts();const{C}=sheet(),r=REG.hub,n=j.w,c=document.createElement('canvas');c.width=c.height=n;const x=c.getContext('2d');x.beginPath();x.arc(n/2,n/2,n/2,0,7);x.clip();x.drawImage(C,r.x+r.w*.01,r.y+r.h*.01,r.w*.98,r.h*.98,0,0,n,n);x.fillStyle='rgba(40,10,20,.12)';x.fillRect(0,0,n,n);
    for(let i=0;i<8;i++){const a=i*Math.PI/4,X=n/2+Math.cos(a)*n*.321,Y=n/2+Math.sin(a)*n*.321;for(const[d,q,o]of[['#5b4148',.05,0],['#b9b9bd',.044,0],['#f4f4f6',.02,.012]]){x.fillStyle=d;x.beginPath();x.arc(X-o*n,Y-o*n,q*n,0,7);x.fill()}}window.info={w:n};return c},
  // where things are on the picture plane, in metres
  geo:async()=>{const o={...VIEW,w:1000,h:1000,span:10,at:[0,0,0]};const P=p=>camera(o).px(p).map(x=>+((x-500)/100).toFixed(4));window.info={splits:SPLITS,x:P([1,0,0]),y:P([0,1,0]),z:P([0,0,1]),disp:P([DISP.x-DISP.w/2+.06,DISP.y+DISP.h/2-.06,DISP.z+.03]),dispSize:[DISP.w-.12,DISP.h-.12],plank:P(plank(-PL.w/2,PL.h/2,.046)),plankSize:[PL.w,PL.h]};const c=document.createElement('canvas');c.width=c.height=2;return c},
};
