
// how much longer than the shutter things streak: more so toward the edges, and the more the faster the ride. at the height of the road most, there the speed is felt. above it hardly, or trees and rocks beside the road smear until neither trunk nor mass is left
fn wide_(u:vec2f)->f32{let k=smoothstep(.48,.74,u.y);return 1.+F.rush.w*mix(.12,1.,k)+F.rush.x*mix(.12,.62,k)*smoothstep(F.rush.y,F.rush.z,length((u-vec2f(.5,.46))*vec2f(1.,.72)));}

@group(0) @binding(0) var<uniform> F:Frame;@group(0) @binding(1) var s:sampler;@group(0) @binding(2) var a:texture_2d<f32>;@group(0) @binding(3) var b:texture_2d<f32>;@group(0) @binding(4) var v:texture_2d<f32>;@group(0) @binding(5) var z:texture_depth_2d;@group(0) @binding(6) var lo:texture_2d<f32>;
struct O{@builtin(position) p:vec4f,@location(0) uv:vec2f};
@vertex fn vs(@builtin(vertex_index) i:u32)->O{var o:O;let q=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);o.p=vec4f(q,0.,1.);o.uv=q*vec2f(.5,-.5)+.5;return o;}
// what is no number becomes nothing, what is without end becomes hi. told by the bits: a card may take it for granted that neither ever happens, and then min, max and every comparison let both through.
// one such dot in the picture before this one would spread from there over the whole screen, black
fn bersih(c:vec3f,hi:f32)->vec3f{let b=bitcast<vec3u>(c)&vec3u(0x7fffffffu);return select(min(c,vec3f(hi)),select(vec3f(0.),vec3f(hi),b==vec3u(0x7f800000u)),b>=vec3u(0x7f800000u));}
fn utuh(c:vec3f)->bool{return all((bitcast<vec3u>(c)&vec3u(0x7fffffffu))<vec3u(0x7f800000u));}
fn lum(c:vec3f)->f32{return dot(c,vec3f(.2126,.7152,.0722));}
fn tmw(c:vec3f)->vec3f{return c/(1.+lum(c)*F.ex.x);}fn itm(c:vec3f)->vec3f{return c/max(1.-lum(c)*F.ex.x,1e-3);}
fn ycc(c:vec3f)->vec3f{return vec3f(dot(c,vec3f(.25,.5,.25)),dot(c,vec3f(.5,0.,-.5)),dot(c,vec3f(-.25,.5,-.25)));}fn iyc(c:vec3f)->vec3f{return vec3f(c.x+c.y-c.z,c.x+c.z,c.x-c.y-c.z);}
fn cat(uv:vec2f)->vec3f{let r=vec2f(textureDimensions(b));let sp=uv*r;let t1=floor(sp-.5)+.5;let f=sp-t1;let g=1.-f;let w0=-.65*f*g*g;let w3=-.65*f*f*g;let w1=1.+f*f*(1.35*f-2.35);let w2=1.-w0-w1-w3;let w12=w1+w2;let o=w2/w12;let t0=(t1-1.)/r;let t3=(t1+2.)/r;let tm=(t1+o)/r;
 var c=textureSampleLevel(b,s,vec2f(tm.x,t0.y),0.).rgb*w12.x*w0.y+textureSampleLevel(b,s,vec2f(t0.x,tm.y),0.).rgb*w0.x*w12.y+textureSampleLevel(b,s,tm,0.).rgb*w12.x*w12.y+textureSampleLevel(b,s,vec2f(t3.x,tm.y),0.).rgb*w3.x*w12.y+textureSampleLevel(b,s,vec2f(tm.x,t3.y),0.).rgb*w12.x*w3.y;let w=w12.x*w0.y+w0.x*w12.y+w12.x*w12.y+w3.x*w12.y+w12.x*w3.y;return max(c/w,vec3f(0.));}
// where the screen has more pixels than are drawn, every picture is drawn shifted by another part of a pixel, and this pass puts what they saw where it belongs on the finer grid: up: shown / drawn width
// how much a dot counts by its distance: a little sharper than round, with a rim below nothing, so that weave and grit survive
fn lobe(x:vec3f)->vec3f{let a=abs(x);return select(((-.5*a+2.5)*a-4.)*a+2.,(1.5*a-2.5)*a*a+1.,a<vec3f(1.))*step(a,vec3f(2.));}
// the fourth value keeps two things: how far off the surface is, to one part in 64, and in how many pictures in a row it has been seen, up to 15
fn keep_(z:f32,n:f32)->f32{let e=exp2(floor(log2(z)));return e*(1.+floor((z/e-1.)*64.)/64.+n/1024.);}
fn seen(q:f32)->vec2f{let e=exp2(floor(log2(max(q,1e-3))));let i=u32((q/e-1.)*1024.+.5);return vec2f(e*(1.+(f32(i>>4u)+.5)/64.),f32(i&15u));}
@fragment fn taa(o:O)->@location(0) vec4f{let hd_=vec2f(textureDimensions(b));let up=hd_.x/F.res.x;let pd=o.uv*F.res.xy;let p=vec2i(pd);let off=vec2f(p)+.5-pd;let mx=vec2i(F.res.xy)-1;var m1=vec3f(0.);var m2=vec3f(0.);var bz=0.;var bp=p;var wsum=0.;var cur=vec3f(0.);var wd=0.;var cw=vec3f(0.);var best=0.;var ws=0.;var cs=vec3f(0.);var mn=vec3f(1e9);var mx_=vec3f(-1e9);let ox=vec3f(-1.,0.,1.)+off.x+F.ex.z;let oy=vec3f(-1.,0.,1.)+off.y+F.ex.w;let Ax=lobe(ox*up);let Ay=lobe(oy*up);let Bx=exp(-2.9*ox*ox);let By=exp(-2.9*oy*oy);
 for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let q=clamp(p+vec2i(x,y),vec2i(0),mx);let raw=bersih(textureLoad(a,q,0).rgb,3000.);let c=ycc(tmw(raw));m1+=c;m2+=c*c;mn=min(mn,c);mx_=max(mx_,c);let d=textureLoad(z,q,0);if(d>bz){bz=d;bp=q;}let e2=ox[x+1]*ox[x+1]+oy[y+1]*oy[y+1];let w=Ax[x+1]*Ay[y+1];cur+=c*w;wsum+=w;best=max(best,w);let w1=Bx[x+1]*By[y+1];cw+=c*w1;wd+=w1;let w2=max(1.-e2*.36,0.);cs+=c*w2*w2;ws+=w2*w2;}}
 cur=clamp(cur/max(wsum,.05),mn,mx_);cw/=wd;cs/=ws;m1/=9.;m2/=9.;let sg=sqrt(max(m2-m1*m1,vec3f(0.)));let vb=textureLoad(v,bp,0);let dc=textureLoad(z,p,0);let zc=.05/max(dc,1e-6);let beside=bz>dc*1.12+1e-7;let lf=abs(vb.z-.97)<.004;let quick=beside&&!lf&&abs(vb.z-.985)>.004&&bz>5.5e-5&&length(vb.xy*F.res.xy)>4.;var vl=select(vb,textureLoad(v,p,0),quick);let fast=length(vl.xy*F.res.xy);
 // tar streaming past close by: its own marks are already streaked, while the rider's shadow lies still on it, so it is averaged where it is seen, not where it came from
 var keep=.86;if(vl.z==0.){let g=smoothstep(7.,16.,fast);vl=vec4f(vl.xy*(1.-g),vl.zw);keep=mix(.86,.965,g*smoothstep(9.,5.,zc));}let uv=o.uv-vl.xy;if(F.t.w<1.||any(uv<vec2f(0.))||any(uv>vec2f(1.))){return vec4f(itm(iyc(cw)),keep_(zc,0.));}
 // leaves (marked .97): what shows through a gap one frame is covered the next, so the gaps are blended along with the leaves around them, or bright ground sparkles through every crown
 // ground or sky that something nearer covered one frame ago has no past worth keeping; without this outlines are dragged along behind things.
 // (only what stands within 900 m counts as nearer: the sea against the sky is no outline that covers anything)
 // next to an outline that holds still the outline's own motion is used, so it stays smooth; one that streaks past is left to the motion blur
 if(!beside||quick||lf){let zr=select(zc,.05/max(bz,1e-6),lf);let hp=vec2i(uv*hd_);var hz=1e9;for(var i=0;i<5;i++){let e=array<vec2i,5>(vec2i(0,0),vec2i(2,0),vec2i(-2,0),vec2i(0,2),vec2i(0,-2))[i];hz=min(hz,seen(textureLoad(b,clamp(hp+e,vec2i(0),vec2i(hd_)-1),0).a).x);}if(hz<zr*keep-mix(.05,.01,step(.9,keep))&&(hz<14.||quick)){return vec4f(itm(iyc(mix(cw,cs,select(.75,.3,quick)))),keep_(zc,0.));}}
 // moving leaves are looked up in the past again and again and turn to mush, so the faster they go the more the newest picture counts
 let quickL=clamp(fast/12.,0.,1.);let was=cat(uv);var h=select(cw,ycc(tmw(was)),utuh(was));let g=select(1.15,mix(1.15,.88,quickL),lf);let lo=max(m1-sg*g,mn);let hi=min(m1+sg*g,mx_);let ce=.5*(lo+hi);let ex=.5*(hi-lo)+1e-5;let q=h-ce;let u=abs(q/ex);let mm=max(u.x,max(u.y,u.z));if(mm>1.){h=ce+q/mm;}
 // the finer grid fills up dot by dot. where a place has only just come into view, or leaves rush past, the dots would show: there all of them take the smooth picture alike
 let sp=fast;let age=seen(textureLoad(b,clamp(vec2i(uv*hd_),vec2i(0),vec2i(hd_)-1),0).a).y;let even=max(max(1.-age*.125,0.),select(smoothstep(12.,45.,sp)*.6,max(quickL,.6),lf)); // leaves are single dots at best: on the finer grid each would stand alone as a dark speck, so they always share some
 // every picture a place has been seen in counts the same, until there are enough of them
 let k=max(select(mix(.12,.25,clamp(sp/30.,0.,1.)),mix(.09,.32,quickL),lf),1./(min(age,F.t.w)+2.))*select(1.,mix(1.35*best/(best+.25),1.,even),up>1.02);return vec4f(max(bersih(itm(iyc(mix(h,select(cur,mix(cur,cw,even),up>1.02),k))),3000.),vec3f(0.)),keep_(zc,min(age+1.,15.)));}
// screen blur only for what really streaks past: slow drift, such as the rider's own, stays sharp
// the riders (marked .985) may wander through the picture and stay sharp. everything else streaks sooner the faster the ride, so that a bend sweeps past. counted in points of a picture 1920 wide, whatever the size it is drawn at
fn mv(q:vec4f)->vec2f{let own=abs(q.z-.985)<.004;let m=q.xy*select(q.z,1.,own);let k=select(min(F.rush.w*2.23,1.),0.,own);return m*smoothstep(mix(3.,1.6,k),mix(18.,7.,k),length(m*F.res.xy)*F.t.z*select(1.,1920./F.res.x,F.rush.x>1.1));}
// longest motion in each tile of TILE pixels, then spread to the neighbours, RING tiles each way. a dot only hears of what moves within those, so nothing may streak further than they reach, to either side of where it is (McGuire 2012, Guertin 2014).
// cut off anywhere else, it ends in a hard square: a car going by close to the camera that looks back streaked over half the picture
const TILE=16;const RING=9;const STREAK=f32(2*RING*TILE);
@fragment fn tile(o:O)->@location(0) vec4f{let p=vec2i(o.p.xy)*TILE;let mx=vec2i(F.res.xy)-1;var m=vec2f(0.);var l=0.;for(var y=0;y<TILE;y+=2){for(var x=0;x<TILE;x+=2){let q=textureLoad(v,min(p+vec2i(x,y),mx),0);let w=mv(q);let d=dot(w*F.res.xy,w*F.res.xy);if(d>l){l=d;m=w;}}}return vec4f(m,0.,1.);}
@fragment fn near(o:O)->@location(0) vec4f{let p=vec2i(o.p.xy);let mx=vec2i(textureDimensions(a))-1;var m=vec2f(0.);var l=0.;let wd=F.t.z*wide_(o.uv)*.5;for(var y=-RING;y<=RING;y++){for(var x=-RING;x<=RING;x++){let q=textureLoad(a,clamp(p+vec2i(x,y),vec2i(0),mx),0).xy;let px=q*F.res.xy*wd;let d=dot(px,px);if(d<=l){continue;}let rc=vec2f(f32(x),f32(y))*f32(TILE);let reach=sqrt(d)+24.;if(length(rc)<=reach){l=d;m=q;}}}return vec4f(m,0.,1.);}
// what each pixel saw while the shutter was open. at every moment it shows whatever streaks across in front of it, otherwise its own surface at that moment
fn zl(q:vec2i)->f32{return .05/max(textureLoad(z,q,0),1e-7);}
// what stands still in the picture, such as the rider. the road doesn't: it draws its own streaks and so asks for no blur, but it rushes by like the grass beside it. taken for still, it left tufts at its rim standing sharp
fn rests(q:vec2i,r:vec2f)->bool{let w=textureLoad(v,q,0);return length(mv(w)*r)*F.t.z<1.5&&length(w.xy*r)*F.t.z<9.;}
@fragment fn blur(o:O)->@location(0) vec4f{let p=vec2i(o.p.xy);let r=F.res.xy;let mx=vec2i(r)-1;let c0=textureLoad(a,p,0).rgb;let sp=F.t.z*wide_(o.uv);let nm=textureSampleLevel(b,s,o.uv,0.).xy*sp;let pl=length(nm*r);if(pl<1.5){return vec4f(c0,-1.);}
 let dv=nm*min(1.,STREAK/pl);let len=length(dv*r);let ov0=mv(textureLoad(v,p,0))*sp;let z0=zl(p);let ol=length(ov0*r);let ov=ov0*min(1.,STREAK/max(ol,1.));let j=.5+.3*(ign(o.p.xy)-.5);let n=select(12,clamp(i32(pl*.28)+5,6,22),F.rush.x>1.1);let two=length((ov-dv)*r)>2.;var c=vec4f(0.);var cw=0.;var g=vec4f(0.);var gw=0.;
 // two sums. what passes in front counts for as much of the moment as it really was there: the readings are spread over the longest streak round about, and a slower blade meets few of them. the dot's own surface, and what shows behind it, is read along its own way.
 // in one sum the gaps between blades kept their own dark and stood still in the smear
 for(var i=0;i<n;i++){let t=(f32(i)+j)/f32(n)-.5;let u1=o.uv+dv*t;var hit=false;
  if(all(u1>vec2f(0.))&&all(u1<vec2f(1.))){let q=min(vec2i(u1*r),mx);let zq=zl(q);if(zq<z0*.9){let m=length(mv(textureLoad(v,q,0))*r)*sp;if(m>2.&&m*.5+1.>abs(t)*len){let w=clamp(len/m,1.,6.);g+=vec4f(min(textureLoad(a,q,0).rgb,vec3f(60.)),smoothstep(45.,120.,zq))*w;gw+=w;hit=true;}}}
  if(!hit&&ol>1.5){let u2=clamp(select(u1,o.uv+ov*t,two),vec2f(0.),vec2f(.9999));let q=vec2i(u2*r);let zq=zl(q);if(zq>=z0*.9){c+=vec4f(min(textureLoad(a,q,0).rgb,vec3f(60.)),smoothstep(45.,120.,zq));cw+=1.;}}}
 let own=select(vec4f(min(c0,vec3f(60.)),smoothstep(45.,120.,z0)),c/max(cw,1.),cw>0.);let all_=mix(own,g/max(gw,1e-3),min(gw/f32(n),1.));
 // a dot that took no moment at all, neither passing nor its own, is told apart by a fourth value below nothing: two less than it is
 return select(all_,vec4f(all_.rgb,all_.a-2.),cw+gw==0.);}
fn far_(k:f32)->f32{return select(k,k+2.,k<0.);}
// the grain between those moments, smoothed along the same streak, in steps of most of a dot at least, or a short streak would keep it. the moments are all but the same for every dot: the nine readings here fall between them almost evenly and fill the gaps. full noise there left a weave of dots that no reading along the streak could take out. the trace that is left covers what still lies between, and stays the same from picture to picture. fourth value: 0 to 1 how much of the pixel streaks, and up to 1 more for how much of what it shows is far away
@fragment fn blur2(o:O)->@location(0) vec4f{let p=vec2i(o.p.xy);let r=F.res.xy;let mx=vec2i(r)-1;let a0=textureLoad(a,p,0);let c0=a0.rgb;let sp=F.t.z*wide_(o.uv);let nm=textureSampleLevel(b,s,o.uv,0.).xy*sp;let pl=length(nm*r);if(pl<1.5){return vec4f(c0,0.);}let am=smoothstep(1.5,4.5,pl);
 let ow=mv(textureLoad(v,p,0))*sp;let own=length(ow*r);let z0=zl(p);if(z0<9.&&rests(p,r)){return vec4f(c0,0.);}let ed=edge(p,z0,mx);
 // the grain is only where moments were taken. without them, and with none taken beside it, the dot stays as it is: smoothed all the same, everything that stands still in the tiles round a fast car smeared its way, in a hard square
 let bare=a0.a<0.;if(pl<8.){return vec4f(over(c0,ed),select(am*(1.+a0.a),0.,bare));}
 let st=select(nm*min(1.,STREAK/pl),ow*min(1.,STREAK/max(own,1.)),z0<9.&&own>3.&&own<pl*.4)/12.*max(1.,2.2/max(min(pl,STREAK)/12.,.1));var c=tk(c0);var far=far_(a0.a);var w=1.;var near_hit=!bare;let sd=normalize(st*r+vec2f(1e-6,0.));let ha=sd/r*.5;let ac=vec2f(-sd.y,sd.x)/r*.35*smoothstep(8.,20.,pl);
 for(var i=-4;i<=4;i++){let g=select(-1.,1.,(i&1)!=0);let u=o.uv+st*f32(i)*.30+ha*g+ac*select(-1.,1.,(i&3)==1||(i&3)==2);if(any(u<vec2f(0.))||any(u>vec2f(1.))){continue;}let q=min(vec2i(u*r),mx);if(zl(q)<9.&&rests(q,r)){continue;}let t=textureLoad(a,q,0).a;near_hit=near_hit||t>=0.;c+=tk(textureSampleLevel(a,s,u,0.).rgb);far+=far_(t);w+=1.;}
 if(!near_hit){return vec4f(over(c0,ed),0.);}
 return vec4f(over(utk(c/w),ed),1.+far/w);}
// the finer picture brought down to the size the blur works at
@fragment fn low(o:O)->@location(0) vec4f{let e=.25/F.res.xy;return vec4f(.25*(textureSampleLevel(a,s,o.uv+e,0.).rgb+textureSampleLevel(a,s,o.uv-e,0.).rgb+textureSampleLevel(a,s,o.uv+vec2f(e.x,-e.y),0.).rgb+textureSampleLevel(a,s,o.uv+vec2f(-e.x,e.y),0.).rgb),1.);}
struct UO{@location(0) c:vec4f,@builtin(frag_depth) d:f32};
// the finer picture where things hold still, the blurred one where they streak, and the depth for what is drawn on top
@fragment fn both(o:O)->UO{var u:UO;let q=textureSampleLevel(b,s,o.uv,0.);var c=textureLoad(a,vec2i(o.p.xy),0).rgb;if(q.a>.01){c=mix(c,max(cat(o.uv),q.rgb*.5),min(q.a,1.));}u.c=vec4f(c,q.a);u.d=textureLoad(z,vec2i(o.uv*F.res.xy),0);return u;}
// how much of this pixel belongs to the nearer, still thing beside it, read from the smoothed picture before the blur: its colour, and the share
fn edge(p:vec2i,z0:f32,mx:vec2i)->vec4f{var d=vec2f(0.);for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let q=clamp(p+vec2i(x,y),vec2i(0),mx);let zq=zl(q);if(zq<9.&&zq<z0*.85&&rests(q,F.res.xy)){d+=vec2f(f32(x),f32(y));}}}
 if(dot(d,d)<.5){return vec4f(0.);}let o=vec2i(round(normalize(d)*1.7));let T=tmw(textureLoad(lo,p,0).rgb);let R=textureLoad(lo,clamp(p+o,vec2i(0),mx),0).rgb;let r=tmw(R);let g=tmw(textureLoad(lo,clamp(p-o,vec2i(0),mx),0).rgb);let e=r-g;return vec4f(R,clamp(dot(T-g,e)/max(dot(e,e),1e-6),0.,1.));}
fn over(c:vec3f,e:vec4f)->vec3f{return itm(mix(tmw(c),tmw(e.rgb),e.a));}
fn tk(c:vec3f)->vec3f{return c/(1.+lum(c)*F.ex.x);}fn utk(c:vec3f)->vec3f{return c/max(1.-lum(c)*F.ex.x,1e-3);}
@fragment fn down(o:O)->@location(0) vec4f{let t=1./vec2f(textureDimensions(a));var c=vec3f(0.);let P=array<vec3f,13>(vec3f(0,0,.125),vec3f(-1,-1,.125),vec3f(1,-1,.125),vec3f(-1,1,.125),vec3f(1,1,.125),vec3f(-2,-2,.03125),vec3f(2,-2,.03125),vec3f(-2,2,.03125),vec3f(2,2,.03125),vec3f(0,-2,.0625),vec3f(-2,0,.0625),vec3f(2,0,.0625),vec3f(0,2,.0625));for(var i=0;i<13;i++){c+=bersih(textureSampleLevel(a,s,o.uv+P[i].xy*t,0.).rgb,45.)*P[i].z;}return vec4f(c,1.);}
@fragment fn up(o:O)->@location(0) vec4f{let t=1./vec2f(textureDimensions(b));var c=vec3f(0.);for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let w=f32((2-abs(x))*(2-abs(y)))/16.;c+=textureSampleLevel(b,s,o.uv+vec2f(f32(x),f32(y))*t,0.).rgb*w;}}return vec4f(textureSampleLevel(a,s,o.uv,0.).rgb+c*F.dbg.y,1.);}
fn wn(p:vec2f,f:f32)->f32{var h=(u32(p.x)*1597334677u)^(u32(p.y)*3812015801u)^((u32(f)+1u)*2798796415u);h=(h^(h>>16u))*2654435769u;h=(h^(h>>15u))*2246822519u;return f32((h^(h>>13u))&0xffffffu)/16777215.;}
fn aces(c0:vec3f)->vec3f{let m1=mat3x3f(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777);let m2=mat3x3f(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602);let c=m1*c0;let q=(c*(c+.0245786)-.000090537)/(c*(.983729*c+.4329510)+.238081);return clamp(m2*q,vec3f(0.),vec3f(1.));}
struct CO{@builtin(position) p:vec4f,@location(0) uv:vec2f,@location(1) @interpolate(flat) sn:vec4f,@location(2) @interpolate(flat) core:f32};
fn meter()->f32{var l=0.;var w=0.;for(var y=0;y<5;y++){for(var x=0;x<7;x++){let u=vec2f((f32(x)+.5)/7.,(f32(y)+.5)/5.);let k=(.25+smoothstep(.75,.1,length(u-vec2f(.5,.62))))*mix(.30,1.,smoothstep(.15,.5,u.y));l+=k*log2(lum(textureSampleLevel(v,s,u,0.).rgb)*F.cam.w+1e-4);w+=k;}}let q=-1.30-l/w;return clamp(exp2(q*select(.36,.70,q>0.)),.75,3.6);}
// how much of the sun's disc is clear of rock and leaves, from 49 looks at the depth picture
fn sunAt()->vec4f{return F.vpN*vec4f(F.cam.xyz+F.sun.xyz*1e5,1.);}
fn sunOpen()->f32{let S=sunAt();if(S.w<=0.){return 0.;}let c=S.xy/S.w*vec2f(.5,-.5)+.5;var n=0.;for(var k=0;k<49;k++){let q=c+(vec2f(f32(k%7),f32(k/7))-3.)*vec2f(.0011*F.res.y/F.res.x,.0011);if(all(q>vec2f(0.))&&all(q<vec2f(1.))){n+=select(0.,1./49.,textureLoad(z,vec2i(q*F.res.xy),0)<=1e-7);}}return n;}
// how much of the sky within about four degrees of the sun is open, the nearest part counting most: the bright air round it reaches the lens before the disc does
fn sunNear()->f32{let S=sunAt();if(S.w<=0.){return 0.;}let c=S.xy/S.w*vec2f(.5,-.5)+.5;var n=0.;var w=0.;for(var k=0;k<64;k++){let a=f32(k)*2.3999632;let r=(f32(k)+.5)/64.;let q=c+vec2f(cos(a)*F.res.y/F.res.x,sin(a))*sqrt(r)*.072;let g=1.-r*.8;w+=g;if(all(q>vec2f(0.))&&all(q<vec2f(1.))){n+=g*select(0.,1.,textureLoad(z,vec2i(q*F.res.xy),0)<=1e-7);}}let x=n/w;return x*x;}
// deep in a gorge (deep() above) the camera opens by a third of a stop
// x: exposure, y: how much light the sun throws into the lens, z: how much of its disc shows. all ease, so the picture never jumps, but a covered disc is gone at once
@fragment fn adapt(o:O)->@location(0) vec4f{let n=meter()*exp2(.33*smoothstep(.084,.060,F.prb[u32(F.who.w)*12u+3u].w));let w=sunOpen();let hz_=max(w,.16*sunNear());let p=textureLoad(lo,vec2i(0),0);if(F.cU.w<0.||!utuh(p.xyz)||!(p.x>.1&&p.x<9.)){return vec4f(n,w,w,1.);}return vec4f(exp2(mix(log2(p.x),log2(n),1.-exp(-F.cU.w/select(.50,.24,n<p.x)))),mix(p.y,hz_,1.-exp(-F.cU.w/select(.12,.27,hz_>p.y))),min(w,mix(p.z,w,1.-exp(-F.cU.w/.085))),1.);}
@vertex fn vsC(@builtin(vertex_index) i:u32)->CO{var o:CO;let q=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);o.p=vec4f(q,0.,1.);o.uv=q*vec2f(.5,-.5)+.5;let S=sunAt();let c=S.xy/S.w*vec2f(.5,-.5)+.5;let k=textureLoad(v,vec2i(0),0);let e=max(abs(c.x-.5),abs(c.y-.5));o.core=select(0.,k.z*(1.-smoothstep(.49,.55,e)),S.w>0.);o.sn=vec4f(c,select(0.,k.y*(1.-smoothstep(.49,.55,e)),S.w>0.),select(k.x,F.pU.w,F.pU.w>0.));return o;}
fn tl(c:vec3f)->f32{let l=lum(c)*F.cam.w*1.6;return l/(1.+l);}
fn sq_(c:vec3f)->vec3f{return c/(1./(F.cam.w*1.6)+lum(c));}fn un_(c:vec3f)->vec3f{return c/max(1.-lum(c),1e-3)/(F.cam.w*1.6);} // squeezed like tl, so a bright neighbour does not take over the average
// the middle of the picture is seen a twentieth larger through the lens. read with four neighbours a side, or all of it would go soft once more
fn pc(uv:vec2f)->vec3f{let r=vec2f(textureDimensions(a));let sp=uv*r;let t1=floor(sp-.5)+.5;let f=sp-t1;let w0=f*(-.5+f*(1.-.5*f));let w1=1.+f*f*(-2.5+1.5*f);let w2=f*(.5+f*(2.-1.5*f));let w3=f*f*(-.5+.5*f);let w12=w1+w2;let t0=(t1-1.)/r;let t3=(t1+2.)/r;let tm=(t1+w2/w12)/r;
 let m=textureSampleLevel(a,s,tm,0.).rgb;let c=textureSampleLevel(a,s,vec2f(tm.x,t0.y),0.).rgb*w12.x*w0.y+textureSampleLevel(a,s,vec2f(t0.x,tm.y),0.).rgb*w0.x*w12.y+m*w12.x*w12.y+textureSampleLevel(a,s,vec2f(t3.x,tm.y),0.).rgb*w3.x*w12.y+textureSampleLevel(a,s,vec2f(tm.x,t3.y),0.).rgb*w12.x*w3.y;let w=w12.x*w0.y+w0.x*w12.y+w12.x*w12.y+w3.x*w12.y+w12.x*w3.y;return clamp(c/w,m*.6,m*1.6);}
fn px(uv:vec2f)->vec3f{let e=1.5/vec2f(textureDimensions(a));return textureSampleLevel(a,s,clamp(uv,e,1.-e),0.).rgb;}
@fragment fn comp(o:CO)->@location(0) vec4f{let as_=F.res.x/F.res.y;var d=(o.uv-.5)*vec2f(as_,1.);let r2=dot(d,d);let k=(1.+F.dbg.z*r2)/(1.+F.dbg.z*(as_*as_*.25+.25));var uv=.5+(d*k)/vec2f(as_,1.);let ca=(uv-.5)*r2*.00035;let e=1./vec2f(textureDimensions(a));
 let m=pc(uv);var c=m;if(max(abs(ca.x)/e.x,abs(ca.y)/e.y)>.12){c=vec3f(px(uv+ca).r,m.g,px(uv-ca).b);}
 // outlines: where one thing ends before another and the edge runs in steps, look along it and average, so the rider stands clean against a road that streaks past. a print or a seam is no outline and stays sharp
 let es=1./F.res.xy;let q0=px(uv-es);let q1=px(uv+vec2f(es.x,-es.y));let q2=px(uv+vec2f(-es.x,es.y));let q3=px(uv+es);let a0=tl(q0);let a1=tl(q1);let a2=tl(q2);let a3=tl(q3);let am=tl(m);let el=min(am,min(min(a0,a1),min(a2,a3)));let eh=max(am,max(max(a0,a1),max(a2,a3)));let jag=smoothstep(.06,.16,(eh-el)/max(eh,.12));var crisp=1.;
 if(jag>0.){var g=vec2f((a2+a3)-(a0+a1),(a0+a2)-(a1+a3));g=clamp(g/(min(abs(g.x),abs(g.y))+max((a0+a1+a2+a3)*.03125,.0078)),vec2f(-6.),vec2f(6.))*es;
  let s1=.5*(sq_(px(uv-g/6.))+sq_(px(uv+g/6.)));let s2=.5*s1+.25*(sq_(px(uv-g*.5))+sq_(px(uv+g*.5)));let l2=lum(s2);let f=un_(select(s2,s1,l2<el||l2>eh));
  let zz=vec2i(uv*F.res.xy);let nr=min(min(zl(zz),zl(zz+vec2i(1,1))),min(zl(zz+vec2i(-1,1)),min(zl(zz+vec2i(1,-1)),zl(zz-vec2i(1,1)))));let z2=min(nr,min(min(zl(zz+vec2i(2,0)),zl(zz-vec2i(2,0))),min(zl(zz+vec2i(0,2)),zl(zz-vec2i(0,2)))));let fr=max(max(zl(zz+vec2i(2,0)),zl(zz-vec2i(2,0))),max(zl(zz+vec2i(0,2)),zl(zz-vec2i(0,2))));let k2=jag*mix(.35,1.,smoothstep(11.,8.,nr))*smoothstep(select(1.04,1.018,z2<9.),select(1.14,1.042,z2<9.),max(fr,nr)/z2);c=mix(c,f+c-m,k2);crisp=1.-.85*k2;}
 // sharpen: as far as the four neighbours allow without ringing. a pixel that differs from all four is noise, and is left as it is
 {let n0=tl(px(uv+vec2f(0.,-e.y)));let n1=tl(px(uv+vec2f(-e.x,0.)));let n2=tl(px(uv+vec2f(e.x,0.)));let n3=tl(px(uv+vec2f(0.,e.y)));let l0=tl(m);let mn=min(min(n0,n1),min(n2,n3));let mx=max(max(n0,n1),max(n2,n3));let lb=max(-.1875,min(max(-mn/max(4.*mx,1e-4),(1.-mx)/min(4.*mn-4.,-1e-4)),0.))*F.shw.w*crisp*(1.-.85*smoothstep(.42,.90,abs(.25*(n0+n1+n2+n3)-l0)/max(max(mx,l0)-min(mn,l0),1e-4)));let ql=min(mn,l0);let qh=max(mx,l0);let l1=clamp((lb*(n0+n1+n2+n3)+l0)/(4.*lb+1.),max(ql-.12*(qh-ql),0.),min(qh+.12*(qh-ql),.995));c*=clamp((l1/(1.-l1))/max(l0/(1.-l0),1e-5),.5,2.);}
 let bl=textureSampleLevel(b,s,uv,0.).rgb;c=mix(c,bl,F.ex.y);
 // star rays and glare when the sun is in view
 let q=(uv-o.sn.xy)*vec2f(as_,1.);let l=length(q);let an=atan2(q.y,q.x);let E=F.sunE.rgb;if(o.sn.z>0.){// rays run out to a point, some long, some short. they stand out most while something covers part of the disc
  let ak=round((an+.31)*2.5464791);let da=an+.31-ak/2.5464791;let hr=fract(sin((ak+7.)*12.9898)*43758.5453);let ln=mix(.10,.27,hr*hr)*(1.+.25*sin(an*2.+1.));let st=exp(-pow(abs(l*sin(da))/(.0021+.0034*exp(-l*30.)),2.))*pow(max(1.-l/ln,0.),1.6);let half_=4.*o.sn.z*(1.-o.sn.z);let vz=pow(o.sn.z,.92);let Ew=mix(E,vec3f(lum(E)),.62);c+=Ew*(o.core*st*(.15+.58*half_)+vz*.0085/(1.+l*l*130.))+Ew*o.core*(6.*exp(-l*l*1480.)+1.1/pow(1.+l*l*278.,2.1)); // the disc, and round it glare that thins out without an end. a rim would make a ball of it
  var gh=vec3f(0.);
  // specks on the front glass, far out of focus: they stay where they are in the picture and light up as the sun comes near them
  for(var i=0;i<6;i++){let k=array<vec3f,6>(vec3f(.085,.120,.026),vec3f(.196,.352,.016),vec3f(.405,.062,.013),vec3f(.560,.245,.020),vec3f(.300,.205,.010),vec3f(.745,.130,.023))[i];let d_=length((uv-k.xy)*vec2f(as_,1.));if(d_<k.z){let far_=length((k.xy-o.sn.xy)*vec2f(as_,1.));gh+=vec3f(1.,.90,.74)*smoothstep(k.z,k.z*.84,d_)*(.55+.45*smoothstep(k.z*.35,k.z*.9,d_))*.0105*exp(-far_*3.4);}}
  c+=E*gh*vz;}
 // the way a camera develops a scene: shade is lifted and sky held back a little by their own surroundings
 let wd=textureSampleLevel(lo,s,uv,0.).rgb;let la=lum(wd)*.313*F.cam.w*o.sn.w;c*=clamp(pow(max(la,.01)/.24,-F.camP.w*.0062*mix(.72,.42,o.sn.z)),.75,1.45);
 // one white balance for what is near in sun, one for what is near in shade, one for the distance. which of them holds is read from the light round about, never from the paint of the single dot, or a yellow line in shade turns blue
 // where a near twig streaks across the sea, most of what shows is sea (the picture's fourth value past 1), whatever the depth says
 let zc_=zl(vec2i(uv*F.res.xy));let hue=(wd.b-wd.r)/max(max(wd.b,wd.r),1e-5);let near_=smoothstep(120.,45.,zc_)*(1.-select(0.,clamp(textureSampleLevel(a,s,uv,0.).a*1.5-1.5,0.,1.),F.rush.x>1.1));let shd=near_*smoothstep(-.45,.05,hue);
 c*=F.cam.w*o.sn.w*1.05*mix(1.,.84,o.sn.z)*(1.-.26*pow(r2/.95,1.35));
 // far away: blue air over sea and hills. what is blue already takes less of it, the sky all
 let sk=smoothstep(2000.,9000.,zc_);let cool=smoothstep(.30,-.10,(c.b-c.r)/max(c.b,1e-5));let tf=mix(vec3f(.97,1.,1.06),vec3f(.79,1.,1.35),smoothstep(.015,.30,lum(c))*mix(mix(.35,1.,cool),1.12,sk));
 c*=mix(tf,mix(vec3f(.925,1.,1.13),vec3f(.96,1.018,1.05),shd),near_)*(1.+.10*shd);
 // contrast of a finished film: below middle grey everything falls faster, so that shade is dark and paint is rich
 {let lc=vec3f(lum(c));c=c*pow(min(mix(c,lc,.6)/.36,vec3f(1.)),vec3f(mix(.23,.19,o.sn.z)));}
 let cl=c;var g=aces(c*1.06);
 let y=lum(g);let co=clamp((g.b-g.r)/(g.b+.001),0.,1.);let wb=(sk+.4*(1.-sk)*(1.-near_))*smoothstep(.02,.22,co); // open blue sky, and less so the sea under it, is a full blue without violet. white haze round the sun is not touched
 g=max(vec3f(y)+(g-y)*mix(.80,1.10,smoothstep(.004,.12,y))*mix(1.,.74,smoothstep(.60,.97,y))*(1.-.30*smoothstep(.35,.85,co)*(1.-.75*sk)+.10*sk)*(1.+.45*wb),vec3f(0.));
 g*=vec3f(1.-co*(.12*(1.-near_)+.25*wb),1.+.02*co*(1.-near_),1.);
 let nz=wn(o.p.xy,F.t.w)+wn(o.p.xy+71.,F.t.w)-1.;g+=nz*.003*(1.-.6*y)*sqrt(y+.02);
 // a screen that can go past white (up to so many times): what was brighter than the film can hold gets its light back, the sun most, a wet glint a little
 let pk=abs(F.pR.w);if(pk>1.){g*=1.+(pk-1.)*(1.-exp(-max(lum(cl)-1.1,0.)/7.));if(F.pR.w<0.){g*=.28;}}
 var out=select(1.055*pow(max(g,vec3f(0.)),vec3f(1./2.4))-.055,g*12.92,g<vec3f(.0031308));
 return vec4f(out,1.);}