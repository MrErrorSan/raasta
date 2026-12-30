// Mesh building: everything is triangles with smooth normals and optional texture coordinates.
const V={sub:(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],add:(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]],mul:(a,s)=>[a[0]*s,a[1]*s,a[2]*s],cross:(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],dot:(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],norm:a=>{const l=Math.hypot(...a)||1;return[a[0]/l,a[1]/l,a[2]/l]}};
class Scene{
  constructor(){this.pos=[];this.nor=[];this.uv=[];this.mat=[];this.mats=[];this.ids={};this.stack=[p=>p];this.nstack=[n=>n]}
  m(name,def){if(def){this.ids[name]=this.mats.length;this.mats.push(def)}return this.ids[name]}
  // place children: translate t, rotate r (degrees, x then y then z), scale s, optional free warp
  at({t=[0,0,0],r=[0,0,0],s=[1,1,1],warp},fn){
    const [a,b,c]=r.map(x=>x*Math.PI/180);const rot=p=>{let[x,y,z]=p;[y,z]=[y*Math.cos(a)-z*Math.sin(a),y*Math.sin(a)+z*Math.cos(a)];[x,z]=[x*Math.cos(b)+z*Math.sin(b),-x*Math.sin(b)+z*Math.cos(b)];[x,y]=[x*Math.cos(c)-y*Math.sin(c),x*Math.sin(c)+y*Math.cos(c)];return[x,y,z]};
    const P=this.stack.at(-1),N=this.nstack.at(-1);
    let f=p=>V.add(rot([p[0]*s[0],p[1]*s[1],p[2]*s[2]]),t),g=n=>V.norm(rot([n[0]/s[0],n[1]/s[1],n[2]/s[2]]));
    if(warp){const w=warp;f=p=>w(p);g=(n,p)=>{const e=1e-3,o=w(p),dx=V.sub(w([p[0]+e,p[1],p[2]]),o),dy=V.sub(w([p[0],p[1]+e,p[2]]),o),dz=V.sub(w([p[0],p[1],p[2]+e]),o);return V.norm(V.add(V.add(V.mul(V.cross(dy,dz),n[0]),V.mul(V.cross(dz,dx),n[1])),V.mul(V.cross(dx,dy),n[2])))}}
    this.stack.push(p=>P(f(p)));this.nstack.push((n,p)=>N(g(n,p),f(p)));this.flip=(s[0]*s[1]*s[2]<0)!==!!this.flip;fn();this.flip=(s[0]*s[1]*s[2]<0)!==!!this.flip;this.stack.pop();this.nstack.pop()}
  tri(a,b,c,na,nb,nc,ua,ub,uc,m){const P=this.stack.at(-1),N=this.nstack.at(-1);
    this.pos.push(...P(a),...P(b),...P(c));this.nor.push(...N(na,a),...N(nb,b),...N(nc,c));this.uv.push(...(ua||[0,0]),...(ub||[0,0]),...(uc||[0,0]));this.mat.push(m)}
  quad(p,n,u,m){this.tri(p[0],p[1],p[2],n[0],n[1],n[2],u&&u[0],u&&u[1],u&&u[2],m);this.tri(p[0],p[2],p[3],n[0],n[2],n[3],u&&u[0],u&&u[2],u&&u[3],m)}
  // Rounded box centred on the origin. mat: one material, or {px,nx,py,ny,pz,nz,all}; tex: {pz:[u0,v0,u1,v1],...} atlas rectangles
  rbox(w,h,d,r,mat,tex={},seg=3,div=1){
    const H=[w/2,h/2,d/2];r=Math.min(r,...H);const mt=k=>this.ids[typeof mat==='string'?mat:(mat[k]||mat.all)];
    const list=x=>{const l=[];const mid=[];for(let i=1;i<div;i++)mid.push(-(x-r)+2*(x-r)*i/div);for(let i=seg;i>=0;i--)l.push(-(x-r)-r*Math.tan(i/seg*Math.PI/4));l.push(...mid);for(let i=0;i<=seg;i++)l.push((x-r)+r*Math.tan(i/seg*Math.PI/4));return l};
    const F=[['pz',0,1,2,1],['nz',0,1,2,-1],['px',2,1,0,1],['nx',2,1,0,-1],['py',0,2,1,1],['ny',0,2,1,-1]];
    for(const[k,iu,iv,iw,sg]of F){if(mat[k]===null)continue;const U=list(H[iu]),W=list(H[iv]);const pt=(u,v)=>{const p=[0,0,0];p[iu]=u;p[iv]=v;p[iw]=sg*H[iw];const c=p.map((x,i)=>Math.max(-(H[i]-r),Math.min(H[i]-r,x)));let n=V.norm(V.sub(p,c));if(r<1e-6){n=[0,0,0];n[iw]=sg}return[V.add(c,V.mul(n,r)),n]};
      const R=tex[k];const uvf=(p)=>{let a=(p[iu]+H[iu])/(2*H[iu]),b=(p[iv]+H[iv])/(2*H[iv]);if((k==='nz')||(k==='px'))a=1-a;if(R&&R[4])return[R[0]+(R[2]-R[0])*b,R[1]+(R[3]-R[1])*a];return R?[R[0]+(R[2]-R[0])*a,R[3]+(R[1]-R[3])*b]:[0,0]};
      for(let i=0;i<U.length-1;i++)for(let j=0;j<W.length-1;j++){if(U[i+1]-U[i]<1e-7||W[j+1]-W[j]<1e-7)continue;const q=[pt(U[i],W[j]),pt(U[i+1],W[j]),pt(U[i+1],W[j+1]),pt(U[i],W[j+1])];this.quad(q.map(x=>x[0]),q.map(x=>x[1]),q.map(x=>uvf(x[0])),mt(k))}}
  }
  // Turned shape: prof [[radius,y,crease?],...] around the y axis
  lathe(prof,mat,seg=32,a0=0,a1=2*Math.PI,texf){const m=this.ids[mat];const n=prof.length;const sn=[];for(let i=0;i<n-1;i++){const dr=prof[i+1][0]-prof[i][0],dy=prof[i+1][1]-prof[i][1],l=Math.hypot(dr,dy)||1;sn.push([dy/l,-dr/l])}
    const nr=(i,s)=>{const a=sn[s],o=s===i?sn[i-1]:sn[i];if(!o||prof[i][2]||a[0]*o[0]+a[1]*o[1]<.55)return a;const x=a[0]+o[0],y=a[1]+o[1],l=Math.hypot(x,y);return[x/l,y/l]};
    for(let s=0;s<n-1;s++)for(let k=0;k<seg;k++){const A=a0+(a1-a0)*k/seg,B=a0+(a1-a0)*(k+1)/seg;const f=(i,t)=>[prof[i][0]*Math.cos(t),prof[i][1],prof[i][0]*Math.sin(t)],g=(i,t)=>{const q=nr(i,s);return[q[0]*Math.cos(t),q[1],q[0]*Math.sin(t)]};const uv=texf&&((i,t)=>texf(prof[i][0],t,prof[i][1]));
      const q=[[s,A],[s+1,A],[s+1,B],[s,B]];this.quad(q.map(x=>f(...x)),q.map(x=>g(...x)),uv&&q.map(x=>uv(...x)),m)}}
  ball(r,mat,seg=14,sy=1){const p=[];const k=Math.max(5,seg>>1);for(let i=0;i<=k;i++){const a=-Math.PI/2+Math.PI*i/k;p.push([r*Math.cos(a),r*sy*Math.sin(a)])}this.lathe(p,mat,seg)}
  tube(path,r,mat,seg=8,closed){const m=this.ids[mat],n=path.length;let up=[.13,.98,.1];const fr=path.map((p,i)=>{const a=path[closed?(i+n-1)%n:Math.max(0,i-1)],b=path[closed?(i+1)%n:Math.min(n-1,i+1)],t=V.norm(V.sub(b,a));let u=V.sub(up,V.mul(t,V.dot(up,t)));if(Math.hypot(...u)<.05)u=V.cross(t,[1,0,0]);u=V.norm(u);up=u;return[p,u,V.cross(t,u)]});
    const rr=i=>typeof r==='function'?r(i/(n-1)):r;
    for(let i=0;i<(closed?n:n-1);i++)for(let k=0;k<seg;k++){const f=(i,k)=>{const[p,u,b]=fr[i%n],a=2*Math.PI*k/seg,d=V.add(V.mul(u,Math.cos(a)),V.mul(b,Math.sin(a)));return[V.add(p,V.mul(d,rr(i%n))),d]};const q=[f(i,k),f(i+1,k),f(i+1,k+1),f(i,k+1)];this.quad(q.map(x=>x[0]),q.map(x=>x[1]),null,m)}
    if(!closed)for(const e of[0,n-1]){const[p,u,b]=fr[e],d=V.norm(V.sub(p,path[e?n-2:1]));for(let k=0;k<seg;k++){const g=k=>{const a=2*Math.PI*k/seg;return V.add(p,V.mul(V.add(V.mul(u,Math.cos(a)),V.mul(b,Math.sin(a))),rr(e)))};this.tri(p,g(k),g(k+1),d,d,d,0,0,0,m)}}}
  // Flat outline (counter-clockwise, x/y), holes optional, pushed out along z from 0 to depth with a rounded front edge
  extrude(out,depth,bev,mat,{holes=[],uv,side,seg=3,back=true}={}){
    const m=this.ids[mat],ms=this.ids[side||mat];const ringN=(P)=>{const n=P.length;return P.map((p,i)=>{const a=P[(i+n-1)%n],b=P[(i+1)%n];const d1=norm2([p[0]-a[0],p[1]-a[1]]),d2=norm2([b[0]-p[0],b[1]-p[1]]);const n1=[d1[1],-d1[0]],n2=[d2[1],-d2[0]];let q=[n1[0]+n2[0],n1[1]+n2[1]];const l=Math.hypot(...q)||1;q=[q[0]/l,q[1]/l];const c=Math.max(.35,q[0]*n1[0]+q[1]*n1[1]);return{m:[q[0]/c,q[1]/c],n1,n2,sharp:n1[0]*n2[0]+n1[1]*n2[1]<.8,q}})};
    const off=(P,N,d)=>P.map((p,i)=>[p[0]-N[i].m[0]*d,p[1]-N[i].m[1]*d]);holes=holes.map(h=>area2(h)>0?[...h].reverse():h);const loops=[out,...holes];const caps=[];
    loops.forEach((P,li)=>{const N=ringN(P),n=P.length;const rings=[];rings.push([P,0,0]);for(let k=0;k<=seg;k++){const a=k/seg*Math.PI/2;rings.push([off(P,N,bev*(1-Math.cos(a))),depth-bev+bev*Math.sin(a),a])}
      for(let k=0;k<rings.length-1;k++)for(let i=0;i<n;i++){const j=(i+1)%n,[A,za,aa]=rings[k],[B,zb,ab]=rings[k+1];const nn=(e,a,w)=>{const q=N[e].sharp?(w?N[e].n1:N[e].n2):N[e].q;return[q[0]*Math.cos(a),q[1]*Math.cos(a),Math.sin(a)]};
        const pts=[[...A[i],za],[...A[j],za],[...B[j],zb],[...B[i],zb]];this.quad(pts,[nn(i,aa,0),nn(j,aa,1),nn(j,ab,1),nn(i,ab,0)],uv&&pts.map(p=>uv(p[0],p[1])),bev&&k>=1?m:ms)}
      caps.push(bev?rings.at(-1)[0]:P)});
    for(const t of earcut(caps[0],caps.slice(1))){const f=t.map(p=>[p[0],p[1],depth]),z=[0,0,1];this.tri(...f,z,z,z,...(uv?t.map(p=>uv(p[0],p[1])):[0,0,0]),m)}
    if(back)for(const t of earcut(out,holes)){const f=t.map(p=>[p[0],p[1],0]).reverse(),z=[0,0,-1];this.tri(...f,z,z,z,...(uv?t.map(p=>uv(p[0],p[1])).reverse():[0,0,0]),ms)}
  }
}
const norm2=a=>{const l=Math.hypot(a[0],a[1])||1;return[a[0]/l,a[1]/l]};
const area2=P=>{let s=0;for(let i=0;i<P.length;i++){const a=P[i],b=P[(i+1)%P.length];s+=a[0]*b[1]-b[0]*a[1]}return s/2};
function earcut(out,holes=[]){
  let P=out.map(p=>[p[0],p[1]]);if(area2(P)<0)P.reverse();
  const seg=(a,b,c,d)=>{const o=(p,q,r)=>(q[0]-p[0])*(r[1]-p[1])-(q[1]-p[1])*(r[0]-p[0]);return o(a,b,c)*o(a,b,d)<-1e-16&&o(c,d,a)*o(c,d,b)<-1e-16};
  for(let h of holes.map(h=>{h=h.map(p=>[p[0],p[1]]);if(area2(h)>0)h.reverse();return h}).sort((a,b)=>Math.max(...b.map(p=>p[0]))-Math.max(...a.map(p=>p[0])))){
    let bi=0;h.forEach((p,i)=>{if(p[0]>h[bi][0])bi=i});const q=h[bi];const c=P.map((p,i)=>[Math.hypot(p[0]-q[0],p[1]-q[1]),i]).sort((a,b)=>a[0]-b[0]);
    const pick=c.find(([,i])=>{for(let k=0;k<P.length;k++)if(seg(q,P[i],P[k],P[(k+1)%P.length]))return false;for(let k=0;k<h.length;k++)if(seg(q,P[i],h[k],h[(k+1)%h.length]))return false;return true})||c[0];
    const i=pick[1];P=[...P.slice(0,i+1),...h.slice(bi),...h.slice(0,bi+1),P[i],...P.slice(i+1)]}
  const T=[],I=P.map((_,i)=>i);const cr=(a,b,c)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);let guard=0,i=0;
  while(I.length>3&&guard<I.length*2){const n=I.length,a=P[I[(i+n-1)%n]],b=P[I[i%n]],c=P[I[(i+1)%n]];let ok=cr(a,b,c)>1e-12;
    if(ok)for(const k of I){const p=P[k];if(p===a||p===b||p===c||(p[0]===a[0]&&p[1]===a[1])||(p[0]===b[0]&&p[1]===b[1])||(p[0]===c[0]&&p[1]===c[1]))continue;if(cr(a,b,p)>=0&&cr(b,c,p)>=0&&cr(c,a,p)>=0){ok=false;break}}
    if(ok||(guard>I.length&&Math.abs(cr(a,b,c))<1e-9)){if(ok)T.push([a,b,c]);I.splice(i%n,1);guard=0;i=i%I.length}else{i=(i+1)%n;guard++}}
  if(I.length===3)T.push(I.map(k=>P[k]));return T;
}
// 2D outline helpers
const arc=(cx,cy,rx,ry,a0,a1,n=16)=>Array.from({length:n+1},(_,i)=>{const a=(a0+(a1-a0)*i/n)*Math.PI/180;return[cx+rx*Math.cos(a),cy+ry*Math.sin(a)]});
const rrect=(w,h,r,n=5)=>[...arc(w/2-r,-h/2+r,r,r,-90,0,n),...arc(w/2-r,h/2-r,r,r,0,90,n),...arc(-w/2+r,h/2-r,r,r,90,180,n),...arc(-w/2+r,-h/2+r,r,r,180,270,n)];

// Outline of drawn text, as polygons with holes: marching squares over a large canvas. Returns one entry per letter.
function letters(text,font,px=300,stretch=1){
  const c=document.createElement('canvas'),x=c.getContext('2d',{willReadFrequently:true});x.font=font.replace('PX',px+'px');const adv=[...text].map((_,i)=>x.measureText(text.slice(0,i)).width),W=x.measureText(text).width;const out=[];
  [...text].forEach((ch,li)=>{const w=Math.ceil(x.measureText(ch).width)+40,h=Math.ceil(px*1.5);c.width=w;c.height=h;x.font=font.replace('PX',px+'px');x.fillText(ch,20,px*1.05);const d=x.getImageData(0,0,w,h).data,v=(i,j)=>d[(j*w+i)*4+3]/255-.5;
    const segs=new Map(),key=p=>p[0].toFixed(3)+','+p[1].toFixed(3);const lerp=(a,b)=>a/(a-b);
    for(let j=0;j<h-1;j++)for(let i=0;i<w-1;i++){const a=v(i,j),b=v(i+1,j),e=v(i+1,j+1),f=v(i,j+1);const k=(a>0)|(b>0)<<1|(e>0)<<2|(f>0)<<3;if(!k||k===15)continue;
      const T=[i+lerp(a,b),j],Rr=[i+1,j+lerp(b,e)],B=[i+lerp(f,e),j+1],L=[i,j+lerp(a,f)];const add=(p,q)=>segs.set(key(p),[p,q]);
      ({1:()=>add(L,T),2:()=>add(T,Rr),3:()=>add(L,Rr),4:()=>add(Rr,B),5:()=>{add(L,T);add(Rr,B)},6:()=>add(T,B),7:()=>add(L,B),8:()=>add(B,L),9:()=>add(B,T),10:()=>{add(T,Rr);add(B,L)},11:()=>add(B,Rr),12:()=>add(Rr,L),13:()=>add(Rr,T),14:()=>add(T,L)})[k]()}
    const loops=[];while(segs.size){let k=segs.keys().next().value;const l=[];while(segs.has(k)){const[p,q]=segs.get(k);segs.delete(k);l.push(p);k=key(q)}if(l.length>8)loops.push(l)}
    const rdp=(P,e)=>{const f=(s,t)=>{let mx=0,mi=0;const[a,b]=[P[s],P[t]],L=Math.hypot(b[0]-a[0],b[1]-a[1])||1e-9;for(let i=s+1;i<t;i++){const q=Math.abs((b[0]-a[0])*(a[1]-P[i][1])-(a[0]-P[i][0])*(b[1]-a[1]))/L;if(q>mx){mx=q;mi=i}}return mx>e?[...f(s,mi),...f(mi,t)]:[P[s]]};const h=P.length>>1;return[...f(0,h),...f(h,P.length-1),P.at(-1)]};
    const L=loops.map(l=>rdp(l,.45).filter((p,i,a)=>{const q=a[(i+1)%a.length];return Math.hypot(p[0]-q[0],p[1]-q[1])>2.2}).map(p=>[(p[0]-20)/px,(px*1.05-p[1])/px*stretch]));
    const outs=L.filter(l=>area2(l)*area2(L.reduce((a,b)=>Math.abs(area2(a))>Math.abs(area2(b))?a:b))>0).map(l=>area2(l)<0?[...l].reverse():l),holes=L.filter(l=>area2(l)*area2(L.reduce((a,b)=>Math.abs(area2(a))>Math.abs(area2(b))?a:b))<0);
    out.push({ch,x:adv[li]/px,w:x.measureText(ch).width/px,parts:outs.map((o,i)=>({out:o,holes:outs.length===1||i===outs.reduce((b,l,k)=>Math.abs(area2(l))>Math.abs(area2(outs[b]))?k:b,0)?holes:[]}))})});
  return{list:out,width:W/px};
}
