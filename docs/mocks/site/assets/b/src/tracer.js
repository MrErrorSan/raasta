// A small path tracer in a WebGL2 fragment shader: triangles in a BVH, orthographic camera, a soft sun and a soft sky.
// The ground is only a shadow catcher: it comes out transparent, darkened where something stands in the light.
const VS=`#version 300 es
void main(){vec2 p=vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.;gl_Position=vec4(p,0,1);}`;
const FS=`#version 300 es
precision highp float;precision highp int;precision highp sampler2D;precision highp isampler2D;
uniform sampler2D tTri,tShade,tNode,tMat,tCol,tHgt;
uniform vec2 uRes;uniform vec3 uR,uU,uF,uC;uniform float uSpan;uniform int uFrame;uniform vec2 uTile;
uniform vec3 uSun,uSunCol;uniform float uSunSize,uGround,uSky;uniform vec3 uBounce;uniform int uCatch,uOnly;
layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;
uint st;
float rnd(){st=st*747796405u+2891336453u;uint w=((st>>((st>>28u)+4u))^st)*277803737u;return float((w>>22u)^w)/4294967296.;}
uint hash(uvec3 v){v=v*1664525u+1013904223u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;v^=v>>16u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;return v.x^v.y^v.z;}
#define TX(t,i) texelFetch(t,ivec2((i)&2047,(i)>>11),0)
vec3 env(vec3 d){
  float h=max(d.y,0.);
  vec3 c=mix(vec3(.80,.83,.86),vec3(1.0,1.03,1.08),smoothstep(0.,.75,h))*uSky;
  // one large soft window in the sky, on the sun's side, so that enamel and chrome have something to reflect
  vec3 k=normalize(vec3(-.52,.70,-.60));float w=smoothstep(.80,.93,dot(d,k));
  c+=w*vec3(2.1,2.05,1.95)*uSky;
  if(d.y<0.)c=uBounce*.55;
  return c;
}
struct Hit{float t;int tri;float u,v;};
bool box(vec3 a,vec3 b,vec3 o,vec3 inv,float tm,out float tn){vec3 t0=(a-o)*inv,t1=(b-o)*inv;vec3 l=min(t0,t1),h=max(t0,t1);tn=max(max(l.x,l.y),max(l.z,0.));float f=min(min(h.x,h.y),min(h.z,tm));return tn<=f;}
bool trace(vec3 o,vec3 d,inout Hit h,bool any){
  vec3 inv=1./(abs(d)+1e-12)*sign(d+1e-20);int stack[28];int sp=0;int n=0;bool got=false;
  for(int it=0;it<1200;it++){
    vec4 A=TX(tNode,n*2),B=TX(tNode,n*2+1);int cnt=int(B.w),f=int(A.w);
    if(cnt>0){
      for(int i=f;i<f+cnt;i++){
        vec3 v0=TX(tTri,i*3).xyz,e1=TX(tTri,i*3+1).xyz,e2=TX(tTri,i*3+2).xyz;
        vec3 p=cross(d,e2);float det=dot(e1,p);if(abs(det)<1e-14)continue;float id=1./det;vec3 s=o-v0;float u=dot(s,p)*id;if(u<-2e-5||u>1.00002)continue;
        vec3 q=cross(s,e1);float v=dot(d,q)*id;if(v<-2e-5||u+v>1.00002)continue;float t=dot(e2,q)*id;
        if(t>1e-5&&t<h.t){h.t=t;h.tri=i;h.u=u;h.v=v;got=true;if(any)return true;}
      }
      if(sp==0)break;n=stack[--sp];
    }else{
      int l=f,r=f+1;float tl,tr;
      bool hl=box(TX(tNode,l*2).xyz,TX(tNode,l*2+1).xyz,o,inv,h.t,tl),hr=box(TX(tNode,r*2).xyz,TX(tNode,r*2+1).xyz,o,inv,h.t,tr);
      if(hl&&hr){if(tl>tr){int s=l;l=r;r=s;}stack[sp++]=r;n=l;}
      else if(hl)n=l;else if(hr)n=r;else{if(sp==0)break;n=stack[--sp];}
    }
  }
  return got;
}
void basis(vec3 n,out vec3 t,out vec3 b){float s=n.z>=0.?1.:-1.;float a=-1./(s+n.z),c=n.x*n.y*a;t=vec3(1.+s*n.x*n.x*a,s*c,-s*n.x);b=vec3(c,s+n.y*n.y*a,-n.y);}
vec3 cosine(vec3 n){float r=sqrt(rnd()),p=6.2831853*rnd();vec3 t,b;basis(n,t,b);return normalize(t*r*cos(p)+b*r*sin(p)+n*sqrt(max(0.,1.-r*r)));}
vec3 sunDir(){vec3 t,b;basis(uSun,t,b);float r=uSunSize*sqrt(rnd()),p=6.2831853*rnd();return normalize(uSun+t*r*cos(p)+b*r*sin(p));}
vec3 lin(vec3 c){return mix(c/12.92,pow((c+.055)/1.055,vec3(2.4)),step(.04045,c));}
struct Surf{vec3 p,n,g,c;float rough,metal,coat;};
void surf(Hit h,vec3 o,vec3 d,out Surf s){
  int i=h.tri*4;vec4 a=TX(tShade,i),b=TX(tShade,i+1),c=TX(tShade,i+2),e=TX(tShade,i+3);
  float w=1.-h.u-h.v;s.p=o+d*h.t;
  vec3 e1=TX(tTri,h.tri*3+1).xyz,e2=TX(tTri,h.tri*3+2).xyz;
  s.g=normalize(cross(e1,e2));s.n=normalize(a.xyz*w+b.xyz*h.u+c.xyz*h.v);
  if(dot(s.g,s.n)<0.)s.g=-s.g;
  if(dot(s.g,d)>0.){s.g=-s.g;s.n=-s.n;}
  int m=int(e.w);vec4 m0=TX(tMat,m*2),m1=TX(tMat,m*2+1);
  s.c=m0.rgb;s.rough=m1.x;s.metal=m1.y;s.coat=m1.z;
  if(m0.w>.5){
    vec2 uv0=vec2(a.w,b.w),uv1=vec2(c.w,e.x),uv2=e.yz,uv=uv0*w+uv1*h.u+uv2*h.v;
    vec4 t=textureLod(tCol,uv,0.);s.c=lin(t.rgb);
    if(t.a<.9){s.metal=.55;s.rough=.28;s.coat=1.;}          // reflective tape
    if(m1.w>0.){
      vec2 du=uv1-uv0,dv=uv2-uv0;float det=du.x*dv.y-du.y*dv.x;
      if(abs(det)>1e-12){
        vec3 T=(e1*dv.y-e2*du.y)/det,B=(e2*du.x-e1*dv.x)/det;float px=1./4096.;
        float hx=textureLod(tHgt,uv+vec2(px,0),0.).r-textureLod(tHgt,uv-vec2(px,0),0.).r;
        float hy=textureLod(tHgt,uv+vec2(0,px),0.).r-textureLod(tHgt,uv-vec2(0,px),0.).r;
        float lt=length(T)*px*2.,lb=length(B)*px*2.;
        s.n=normalize(s.n-m1.w*(hx/lt*normalize(T)+hy/lb*normalize(B)));
      }
    }
  }
  if(dot(s.n,d)>-.02)s.n=normalize(s.n-d*(dot(s.n,d)+.03));
}
float G1(float a,float c){float a2=a*a;return 2.*c/(c+sqrt(a2+(1.-a2)*c*c));}
vec3 half_(vec3 n,vec3 v,float a){ // visible normals (Heitz)
  vec3 t,b;basis(n,t,b);vec3 V=vec3(dot(v,t),dot(v,b),dot(v,n));vec3 H=normalize(vec3(a*V.xy,V.z));
  float l=dot(H.xy,H.xy);vec3 A=l>0.?vec3(-H.y,H.x,0)/sqrt(l):vec3(1,0,0),B=cross(H,A);
  float r=sqrt(rnd()),p=6.2831853*rnd(),x=r*cos(p),y=r*sin(p),s=.5*(1.+H.z);y=mix(sqrt(max(0.,1.-x*x)),y,s);
  vec3 N=x*A+y*B+sqrt(max(0.,1.-x*x-y*y))*H;N=normalize(vec3(a*N.xy,max(0.,N.z)));return normalize(t*N.x+b*N.y+n*N.z);}
vec3 path(vec3 o,vec3 d,Hit h,bool hit){
  vec3 L=vec3(0),T=vec3(1);
  for(int k=0;k<6;k++){
    if(k>0){h=Hit(1e9,-1,0.,0.);hit=trace(o,d,h,false);}
    float tg=(uGround-o.y)/d.y;bool gr=tg>1e-4&&tg<h.t;
    if(!hit&&!gr){L+=T*env(d);break;}
    Surf s;
    if(gr){s.p=o+d*tg;s.n=s.g=vec3(0,1,0);s.c=uBounce;s.rough=1.;s.metal=0.;s.coat=0.;}else surf(h,o,d,s);
    vec3 v=-d;float nv=max(dot(s.n,v),.02);float a=max(.02,s.rough*s.rough);
    vec3 F0=mix(vec3(.045*s.coat),s.c,s.metal);
    vec3 F=F0+(max(vec3(s.coat*(1.-s.rough*.6)),F0)-F0)*pow(1.-nv,5.);
    vec3 dif=s.c*(1.-s.metal)*(1.-F);
    vec3 q=s.p+s.g*2e-4;
    vec3 l=sunDir();float nl=dot(s.n,l);
    if(nl>0.&&dot(s.g,l)>0.){
      vec3 H=normalize(l+v);float nh=max(dot(s.n,H),0.);float as=max(a,.035);float den=nh*nh*(as*as-1.)+1.;
      float D=as*as/(3.14159*den*den);vec3 Fh=F0+(1.-F0)*pow(1.-max(dot(H,v),0.),5.)*s.coat;
      vec3 sp=s.coat+s.metal>0.?Fh*min(D*G1(as,nl)*G1(as,nv)/(4.*nl*nv),k==0?30.:2.):vec3(0);
      vec3 f=(dif/3.14159+sp)*nl*uSunCol;
      Hit z=Hit(1e9,-1,0.,0.);if(!trace(q,l,z,true))L+=T*f;
    }
    float ps=clamp(max(F.x,max(F.y,F.z)),0.,1.);float pd=max(dif.x,max(dif.y,dif.z));ps=ps<=0.?0.:clamp(ps/(ps+pd+1e-5),.12,1.);
    if(rnd()<ps){vec3 H=half_(s.n,v,a);d=reflect(d,H);if(dot(d,s.g)<=0.)break;vec3 Fr=F0+(max(vec3(s.coat*(1.-s.rough*.6)),F0)-F0)*pow(1.-max(dot(H,v),0.),5.);T*=Fr*G1(a,max(dot(s.n,d),.001))/ps;}
    else{d=cosine(s.n);if(dot(d,s.g)<=0.)break;T*=dif/(1.-ps);}
    o=q;
    if(k>1){float p=min(.95,max(T.x,max(T.y,T.z)));if(rnd()>p)break;T/=p;}
  }
  return L;
}
void main(){
  vec2 px=gl_FragCoord.xy;st=hash(uvec3(uvec2(px),uint(uFrame)));
  o0=vec4(0);o1=vec4(0);
  // tent filter
  float a=2.*rnd(),b=2.*rnd();vec2 j=vec2(a<1.?sqrt(a)-1.:1.-sqrt(2.-a),b<1.?sqrt(b)-1.:1.-sqrt(2.-b))*.85;
  vec2 q=(px+j-.5*uRes)*uSpan/uRes.x;
  vec3 o=uC+uR*q.x+uU*q.y-uF*60.,d=uF;
  Hit h=Hit(1e9,-1,0.,0.);bool hit=trace(o,d,h,false);
  bool ct=false;vec3 cn=vec3(0,1,0);if(hit&&uCatch>=0){Surf s;surf(h,o,d,s);if(int(TX(tShade,h.tri*4+3).w)==uCatch){ct=true;cn=s.g;}}
  if(uOnly>=0&&(!hit||int(TX(tShade,h.tri*4+3).w)<uOnly))return; // only what is painted with the last materials
  if(!hit&&uCatch>=0)return;
  if(!hit||ct){
    vec3 p=ct?o+d*h.t+cn*2e-4:o+d*((uGround-o.y)/d.y)+vec3(0,2e-4,0);
    vec3 l=sunDir();vec3 e=uSunCol/3.14159*max(dot(l,cn),0.);float dn=dot(e,vec3(.3,.6,.1));vec3 nm=vec3(0);
    Hit z=Hit(1e9,-1,0.,0.);if(!trace(p,l,z,true))nm+=e;
    vec3 c=cosine(cn);vec3 s=env(c);dn+=dot(s,vec3(.3,.6,.1));
    z=Hit(1e9,-1,0.,0.);bool hh=trace(p,c,z,false);nm+=hh?min(path(p,c,z,true),vec3(4)):s;
    o1=vec4(dot(nm,vec3(.3,.6,.1)),dn,1,0);
  }else{o0=vec4(min(path(o,d,h,true),vec3(12)),1);}
}`;
const OUT=`#version 300 es
precision highp float;uniform sampler2D a,b;uniform float uN,uExp;uniform vec3 uShade;uniform int uSm;out vec4 o;
vec3 tone(vec3 x){x*=uExp;return mix(x,1.-exp(-(x-.6)/.4)*.4,step(.6,x));}
vec3 srgb(vec3 c){c=clamp(c,0.,1.);return mix(c*12.92,1.055*pow(c,vec3(1./2.4))-.055,step(.0031308,c));}
void main(){ivec2 p=ivec2(gl_FragCoord.xy);vec4 A=texelFetch(a,p,0),B=texelFetch(b,p,0);
 float co=A.a/uN,cg=B.z/uN,sh=B.y>0.?clamp(1.-B.x/B.y,0.,1.):0.;
 // shadow only: smooth what is left of the grain, but not across edges
 if(cg>0.&&uSm>0){float s=0.,w=0.;for(int y=-uSm;y<=uSm;y++)for(int x=-uSm;x<=uSm;x++){ivec2 q=p+ivec2(x,y);if(q.x<0||q.y<0||q.x>=textureSize(b,0).x||q.y>=textureSize(b,0).y)continue;vec4 v=texelFetch(b,q,0);if(v.z<=0.||v.y<=0.)continue;float k=clamp(1.-v.x/v.y,0.,1.),d=(k-sh)/.07,g=exp(-float(x*x+y*y)/(.5*float(uSm*uSm))-d*d)*v.z/uN;s+=k*g;w+=g;}if(w>0.)sh=s/w;}
 sh*=smoothstep(.006,.075,sh);{vec2 r=vec2(textureSize(b,0)),e=min(gl_FragCoord.xy,r-gl_FragCoord.xy)/(.1*r.x);sh*=smoothstep(0.,1.,e.x)*smoothstep(0.,1.,e.y);} // a shadow never ends at the picture's edge
 vec3 c=A.a>0.?srgb(tone(A.rgb/A.a)):vec3(0);
 float al=co+cg*sh;vec3 pm=c*co+uShade*cg*sh;if(co<=0.)al=floor(al*127.+.5)/127.;o=vec4(co>0.?pm/al:al>0.?uShade:vec3(0),al);}`;

function bvh(tri){ // tri: Float32Array, 9 per triangle -> {nodes, order}
  const n=tri.length/9,ord=new Uint32Array(n),cen=new Float32Array(n*3),bb=new Float32Array(n*6);
  for(let i=0;i<n;i++){ord[i]=i;for(let k=0;k<3;k++){const a=tri[i*9+k],b=tri[i*9+3+k],c=tri[i*9+6+k];bb[i*6+k]=Math.min(a,b,c)-1e-5;bb[i*6+3+k]=Math.max(a,b,c)+1e-5;cen[i*3+k]=(bb[i*6+k]+bb[i*6+3+k])/2}}
  const N=[];const area=(m)=>{const a=m[3]-m[0],b=m[4]-m[1],c=m[5]-m[2];return a*b+b*c+c*a};
  const bound=(s,e)=>{const m=[1e9,1e9,1e9,-1e9,-1e9,-1e9];for(let i=s;i<e;i++){const o=ord[i]*6;for(let k=0;k<3;k++){if(bb[o+k]<m[k])m[k]=bb[o+k];if(bb[o+3+k]>m[3+k])m[3+k]=bb[o+3+k]}}return m};
  N.push({s:0,e:n,m:bound(0,n)});const q=[[0,0]];
  while(q.length){const [id,dep]=q.pop(),x=N[id],c=x.e-x.s;if(c<=3||dep>25)continue;
    let best=1e18,ax=-1,at=0;const B=16;
    for(let k=0;k<3;k++){let lo=1e9,hi=-1e9;for(let i=x.s;i<x.e;i++){const v=cen[ord[i]*3+k];if(v<lo)lo=v;if(v>hi)hi=v}if(hi-lo<1e-6)continue;
      const bins=Array.from({length:B},()=>[1e9,1e9,1e9,-1e9,-1e9,-1e9,0]);
      for(let i=x.s;i<x.e;i++){const o=ord[i],b=bins[Math.min(B-1,(cen[o*3+k]-lo)/(hi-lo)*B|0)];b[6]++;for(let j=0;j<3;j++){if(bb[o*6+j]<b[j])b[j]=bb[o*6+j];if(bb[o*6+3+j]>b[3+j])b[3+j]=bb[o*6+3+j]}}
      const L=[],R=[];let m=[1e9,1e9,1e9,-1e9,-1e9,-1e9],cn=0;for(let i=0;i<B-1;i++){const b=bins[i];cn+=b[6];for(let j=0;j<3;j++){m[j]=Math.min(m[j],b[j]);m[3+j]=Math.max(m[3+j],b[3+j])}L.push(cn?area(m)*cn:0)}
      m=[1e9,1e9,1e9,-1e9,-1e9,-1e9];cn=0;for(let i=B-1;i>0;i--){const b=bins[i];cn+=b[6];for(let j=0;j<3;j++){m[j]=Math.min(m[j],b[j]);m[3+j]=Math.max(m[3+j],b[3+j])}R[i-1]=cn?area(m)*cn:0}
      for(let i=0;i<B-1;i++){const v=L[i]+R[i];if(v<best&&L[i]&&R[i]){best=v;ax=k;at=lo+(hi-lo)*(i+1)/B}}}
    if(ax<0||best>area(x.m)*c*1.0&&c<8)continue;
    let i=x.s,j=x.e-1;while(i<=j){if(cen[ord[i]*3+ax]<at)i++;else{const t=ord[i];ord[i]=ord[j];ord[j]=t;j--}}
    if(i===x.s||i===x.e)continue;
    x.l=N.length;N.push({s:x.s,e:i,m:bound(x.s,i)},{s:i,e:x.e,m:bound(i,x.e)});q.push([x.l,dep+1],[x.l+1,dep+1]);}
  const out=new Float32Array(N.length*8);N.forEach((x,i)=>out.set([x.m[0],x.m[1],x.m[2],x.l??x.s,x.m[3],x.m[4],x.m[5],x.l?0:x.e-x.s],i*8));
  return{nodes:out,ord,n:N.length};
}
// scene: {pos,nor,uv,mat (per triangle), mats:[{c,tex,rough,metal,coat,bump}], color:canvas, height:canvas}
async function render(scene,o){
  const cv=document.createElement('canvas');cv.width=o.w;cv.height=o.h;
  const gl=cv.getContext('webgl2',{alpha:true,premultipliedAlpha:false,preserveDrawingBuffer:true,antialias:false,powerPreference:'high-performance'});
  gl.getExtension('EXT_color_buffer_float');gl.getExtension('OES_texture_float_linear');gl.getExtension('EXT_float_blend');
  const dbg=gl.getExtension('WEBGL_debug_renderer_info');window.gpu=dbg?gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL):'';
  const prog=(f)=>{const p=gl.createProgram();for(const[t,s]of[[gl.VERTEX_SHADER,VS],[gl.FRAGMENT_SHADER,f]]){const x=gl.createShader(t);gl.shaderSource(x,s);gl.compileShader(x);if(!gl.getShaderParameter(x,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(x));gl.attachShader(p,x)}gl.linkProgram(p);if(!gl.getProgramParameter(p,gl.LINK_STATUS))throw Error('link '+gl.getProgramInfoLog(p));return p};
  const P=prog(FS),Q=prog(OUT);
  const nt=scene.pos.length/9;const {nodes,ord}=bvh(new Float32Array(scene.pos));
  const ft=(data)=>{const n=data.length/4,h=Math.ceil(n/2048),d=new Float32Array(2048*h*4);d.set(data);const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,2048,h,0,gl.RGBA,gl.FLOAT,d);for(const k of[gl.TEXTURE_MIN_FILTER,gl.TEXTURE_MAG_FILTER])gl.texParameteri(gl.TEXTURE_2D,k,gl.NEAREST);return t};
  const T=new Float32Array(nt*12),S=new Float32Array(nt*16),p=scene.pos,nn=scene.nor,uv=scene.uv;
  for(let i=0;i<nt;i++){const s=ord[i],a=s*9;for(let k=0;k<3;k++){T[i*12+k]=p[a+k];T[i*12+4+k]=p[a+3+k]-p[a+k];T[i*12+8+k]=p[a+6+k]-p[a+k]}
    const u=s*6;S.set([nn[a],nn[a+1],nn[a+2],uv[u],nn[a+3],nn[a+4],nn[a+5],uv[u+1],nn[a+6],nn[a+7],nn[a+8],uv[u+2],uv[u+3],uv[u+4],uv[u+5],scene.mat[s]],i*16)}
  const lin=h=>{const v=parseInt(h.slice(1),16);return[v>>16&255,v>>8&255,v&255].map(x=>{x/=255;return x<.04045?x/12.92:((x+.055)/1.055)**2.4})};
  const M=[];for(const m of scene.mats)M.push(...lin(m.c||'#ffffff'),m.tex?1:0,m.rough??.5,m.metal??0,m.coat??1,m.bump??0);
  const img=(c,ch)=>{const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,gl.RGBA,gl.UNSIGNED_BYTE,c);for(const k of[gl.TEXTURE_MIN_FILTER,gl.TEXTURE_MAG_FILTER])gl.texParameteri(gl.TEXTURE_2D,k,gl.LINEAR);for(const k of[gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T])gl.texParameteri(gl.TEXTURE_2D,k,gl.CLAMP_TO_EDGE);return t};
  const blank=()=>{const c=document.createElement('canvas');c.width=c.height=2;return c};
  const tex=[ft(T),ft(S),ft(nodes),ft(M),img(scene.color||blank()),img(scene.height||blank())];
  const acc=[0,1].map(()=>{const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,o.w,o.h,0,gl.RGBA,gl.FLOAT,null);for(const k of[gl.TEXTURE_MIN_FILTER,gl.TEXTURE_MAG_FILTER])gl.texParameteri(gl.TEXTURE_2D,k,gl.NEAREST);return t});
  const fb=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,fb);acc.forEach((t,i)=>gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0+i,gl.TEXTURE_2D,t,0));gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
  if(gl.checkFramebufferStatus(gl.FRAMEBUFFER)!==gl.FRAMEBUFFER_COMPLETE)throw Error('fb');
  gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);
  gl.viewport(0,0,o.w,o.h);gl.useProgram(P);const U=n=>gl.getUniformLocation(P,n);
  ['tTri','tShade','tNode','tMat','tCol','tHgt'].forEach((n,i)=>{gl.activeTexture(gl.TEXTURE0+i);gl.bindTexture(gl.TEXTURE_2D,tex[i]);gl.uniform1i(U(n),i)});
  const c=camera(o);gl.uniform2f(U('uRes'),o.w,o.h);gl.uniform3fv(U('uR'),c.R);gl.uniform3fv(U('uU'),c.U);gl.uniform3fv(U('uF'),c.F);gl.uniform3fv(U('uC'),o.at);gl.uniform1f(U('uSpan'),o.span);
  const L=o.light;const sv=L.dir,sl=Math.hypot(...sv);gl.uniform3fv(U('uSun'),sv.map(x=>x/sl));gl.uniform3fv(U('uSunCol'),L.sun);gl.uniform1f(U('uSunSize'),L.size);gl.uniform1f(U('uSky'),L.sky);gl.uniform1f(U('uGround'),o.ground??0);gl.uniform3fv(U('uBounce'),L.bounce);gl.uniform1i(U('uCatch'),o.catch??-1);gl.uniform1i(U('uOnly'),o.only??-1);
  gl.enable(gl.BLEND);gl.blendFunc(gl.ONE,gl.ONE);gl.enable(gl.SCISSOR_TEST);
  const ti=o.tile||512,px=new Float32Array(4);
  const t0=performance.now();
  for(let f=0;f<o.spp;f++){gl.uniform1i(U('uFrame'),f+(o.seed||0));
    for(let y=0;y<o.h;y+=ti)for(let x=0;x<o.w;x+=ti){gl.scissor(x,y,ti,ti);gl.drawArrays(gl.TRIANGLES,0,3);gl.flush()}
    if(f%4===3){gl.readPixels(0,0,1,1,gl.RGBA,gl.FLOAT,px);await new Promise(r=>{const m=new MessageChannel();m.port1.onmessage=r;m.port2.postMessage(0)})}
    window.progress=f+1;}
  gl.readPixels(0,0,1,1,gl.RGBA,gl.FLOAT,px);
  window.secs=(performance.now()-t0)/1000;
  gl.disable(gl.BLEND);gl.disable(gl.SCISSOR_TEST);gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.useProgram(Q);
  acc.forEach((t,i)=>{gl.activeTexture(gl.TEXTURE0+i);gl.bindTexture(gl.TEXTURE_2D,t);gl.uniform1i(gl.getUniformLocation(Q,'ab'[i]),i)});
  gl.uniform1f(gl.getUniformLocation(Q,'uN'),o.spp);gl.uniform1f(gl.getUniformLocation(Q,'uExp'),L.exp);gl.uniform1i(gl.getUniformLocation(Q,'uSm'),o.smooth??6);gl.uniform3fv(gl.getUniformLocation(Q,'uShade'),L.shade);
  gl.drawArrays(gl.TRIANGLES,0,3);
  const e=gl.getError();if(e||gl.isContextLost())throw Error('gl '+e+' lost '+gl.isContextLost());
  const r=document.createElement('canvas');r.width=o.w;r.height=o.h;r.getContext('2d').drawImage(cv,0,0);
  gl.getExtension('WEBGL_lose_context')?.loseContext();
  return r;
}
// yaw: degrees from the truck's front towards its side; el: degrees above the ground
function camera(o){const a=o.yaw*Math.PI/180,e=o.el*Math.PI/180;const F=[-Math.sin(a)*Math.cos(e),-Math.sin(e),-Math.cos(a)*Math.cos(e)],R=[Math.cos(a),0,-Math.sin(a)],U=[-Math.sin(a)*Math.sin(e),Math.cos(e),-Math.cos(a)*Math.sin(e)];
  return{F,R,U,px:(p)=>{const q=p.map((x,i)=>x-o.at[i]),d=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],k=o.w/o.span;return[o.w/2+d(q,R)*k,o.h/2-d(q,U)*k]}}}
