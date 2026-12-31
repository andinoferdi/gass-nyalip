
struct Frame{vp:mat4x4f,vpN:mat4x4f,vpP:mat4x4f,sunR:mat4x4f,sunW:mat4x4f,rm:mat4x4f,rmP:mat4x4f,
 cam:vec4f,camP:vec4f,cR:vec4f,cU:vec4f,cF:vec4f,pR:vec4f,pU:vec4f,pF:vec4f,
 sun:vec4f,sunE:vec4f,res:vec4f,t:vec4f,ex:vec4f,brd:vec4f,sunS:vec4f,dbg:vec4f,siz:vec4f,shw:vec4f,
 hurt:vec4f, // where a body has fallen onto a car: across and along it, how much of the dent is there by now, which car
 rush:vec4f, // blur toward the edges of the picture: how much more, from where, to where, and how much more everywhere
 mid:vec4f, // the point each shadow map fades out round, in that map: the wide one, the fine one
 free:array<vec4f,3>,
 sunN:mat4x4f,shn:vec4f, // the fine shadow map close to the camera: texel size x, y, bias, on
 bod:array<vec4f,6>, // a body that lies or rolls on the ground: hips, chest, head, a knee, feet as balls. radius 0: nobody has fallen
 sunR2:mat4x4f,who:vec4f,mate:array<vec4f,2>, // the other rider: the light's view of him, shadow tile order (xyz) and camera car (w), where his board is and which way it points
 loo:vec4f,lo:array<vec4f,12>, // stones and cones on the road: a ball round all of them (radius 0: none), then each: middle and radius, or for a standing cone its middle and -1
 wx:array<vec4f,4>, // the weather of a run, see run_coast.rs
 carA:array<vec4f,20>,carB:array<vec4f,20>,carC:array<vec4f,20>, // traffic, the nearest first: place and heading now, one frame ago, paint and slope. z below -9000 = no car. z of carC below zero: a model from kendaraan.rs, then x is 2 under braking and y the speed
 rig:array<vec4f,80>, // four for each of those: two boxes for its shade (half width, back, front, bottom, top) and its wheels (front axle, rear axle, radius, half track, half tyre), see armada.rs, and a number of its own from 0 to 1
 suspension:array<vec4f,40>, // paired sines and cosines of wheel steer, brake dive, body roll, wheel rotation
 bdy:array<vec4f,8>, // and his other knee, shoulders, elbows, wrists and one foot
 sunR3:mat4x4f,
 bn:array<vec4u,256>, // 64 x 64 dither values, a byte each
 // from light.rs, see there. prb: the soft light round the three riders and twenty cars, six colours low and six high above the road. key: where most of it comes from, and how much of the road's share that is
 // bar: eighteen bars with round ends per rider, the last four his wheels. dck: his board as a plate. rnd: a ball round it all
 prb:array<vec4f,276>,key:array<vec4f,3>,bar:array<vec4f,108>,dck:array<vec4f,12>,rnd:array<vec4f,3>};
@group(0) @binding(0) var<uniform> F:Frame;
@group(0) @binding(1) var sL:sampler; @group(0) @binding(2) var sW:sampler; @group(0) @binding(3) var sC:sampler_comparison;
@group(0) @binding(4) var skyT:texture_2d<f32>; @group(0) @binding(5) var envT:texture_2d_array<f32>;
@group(0) @binding(6) var shR:texture_depth_2d; @group(0) @binding(7) var shW:texture_depth_2d;
@group(0) @binding(8) var tG:texture_2d_array<f32>; // ground: 0 asphalt 1 stony soil 2 rock wall 3 dead grass 4 cracked rock 5 gravel 6 smoother asphalt
@group(0) @binding(9) var tGN:texture_2d_array<f32>; // the same, their relief. 7 = waves: slope x, slope y, height. 8 = distance to the shore
@group(0) @binding(10) var tSkyD:texture_2d<f32>; @group(0) @binding(11) var shN:texture_depth_2d;
@group(0) @binding(12) var tCl:texture_2d_array<f32>; @group(0) @binding(13) var tClN:texture_2d_array<f32>; // the big rock scans
@group(0) @binding(15) var tProp:texture_2d_array<f32>; @group(0) @binding(16) var tPropN:texture_2d_array<f32>;
@group(0) @binding(17) var tArt:texture_2d_array<f32>; // 0 shirt print, then relief and colour of jeans, canvas trousers and arms (bl/skinmaps.py)
@group(0) @binding(18) var tTree:texture_2d_array<f32>; @group(0) @binding(19) var tTreeN:texture_2d_array<f32>; // sheets of scanned leaves: colour and cover, then relief x y, openness, leaf or bark
const PI=3.14159265;
fn sat(x:f32)->f32{return clamp(x,0.,1.);}
fn h21(p:vec2f)->f32{var q=fract(p*vec2f(123.34,456.21));q+=dot(q,q+45.32);return fract(q.x*q.y);}
fn vn2(p:vec2f)->f32{let i=floor(p);var f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h21(i),h21(i+vec2f(1,0)),f.x),mix(h21(i+vec2f(0,1)),h21(i+vec2f(1,1)),f.x),f.y);}
// on a slow card: fewer looks into the shadow maps, and two layers of noise instead of four, just as bright. layar.rs sets it
const HEMAT=false;
const LAPIS=select(4,2,HEMAT);const CARI=select(4,2,HEMAT);const RSUN=select(12,5,HEMAT);const LANGKAH=select(1,2,HEMAT);
fn fb2(p0:vec2f)->f32{var p=p0;var s=0.;var a=select(.5,.625,HEMAT);for(var i=0;i<LAPIS;i++){s+=a*vn2(p);p=p*2.03+17.;a*=.5;}return s;}
fn ign(p:vec2f)->f32{return fract(52.9829189*fract(dot(p,vec2f(.06711056,.00583715))));}
fn noiseT(p:vec2f)->f32{let q=vec2u(p)&vec2u(63u);let i=q.y*64u+q.x;let w=F.bn[i>>4u][(i>>2u)&3u];return fract((f32((w>>((i&3u)*8u))&255u)+.5)/256.+.61803399*f32(u32(F.t.w)%64u));} // each pixel walks evenly through its range, so a few frames together leave no pattern
fn sph(d:vec3f)->vec2f{return vec2f(fract(atan2(d.x,d.y)/(2.*PI)),0);}
fn sky(d:vec3f)->vec3f{let el=asin(clamp(d.z,-1.,1.));return textureSampleLevel(skyT,sW,vec2f(sph(d).x,.5+.5*sign(el)*sqrt(abs(el)/(PI*.5))),0.).rgb;}
var<private> stn:i32=0;
fn near_(x:f32,j:f32){stn=clamp(i32(floor(x+j)),0,i32(F.brd.y)-1);}
fn env(d:vec3f,l:i32)->vec3f{return textureSampleLevel(envT,sW,vec2f(sph(d).x,(f32(l+6*(stn%2))+clamp(.5+asin(clamp(d.z,-1.,1.))/PI,.02,.98))/12.),stn/2,0.).rgb;}
fn envR(d:vec3f,r:f32)->vec3f{let x=1.+clamp(r,0.,1.)*4.;let i=i32(floor(min(x,4.999)));return mix(env(d,i),env(d,min(i+1,5)),fract(min(x,4.999)));}
fn fog(c:vec3f,P:vec3f)->vec3f{let v=P-F.cam.xyz;let d=length(v);let dir=v/max(d,1e-3);let low=mix(1.,2.18,smoothstep(68.,-150.,P.z)*smoothstep(265.,1570.,d));let to=sat(dot(dir.xy,F.sun.xy)/max(length(dir.xy)*length(F.sun.xy),1e-4));let g=to*to*to;let hi=smoothstep(-149.,-125.,P.z);let e=mix(vec3f(5.2e-5,6.6e-5,9.5e-5),vec3f(5.6e-5,6.5e-5,8.0e-5),hi)*2.35*low*d*mix(1.,mix(.40,.78,g),hi*(1.-smoothstep(900.,5500.,d)))*(1.-.62*smoothstep(.30,.95,dot(dir.xy,F.sun.xy)/max(length(dir.xy)*length(F.sun.xy),1e-4)));let k=1.-exp(-e);var hz=sky(normalize(vec3f(dir.xy,max(dir.z,.015))));let land=hi*smoothstep(150.,900.,d);hz=mix(hz,dot(hz,vec3f(.2126,.7152,.0722))*vec3f(.78,.965,1.19)*mix(1.,1.19,sat(dot(dir.xy,F.sun.xy)*1.5)),land*(.66-.34*g));return mix(c,mix(hz,dot(hz,vec3f(.2126,.7152,.0722))*vec3f(1.02,1.,.94),.80*g)*(1.-.32*g),k);}
// a direction, or d where there is none. two unit vectors can also be a hair more than one apart in their dot product: whoever takes a power of 1-dot clamps it first, or some phones get no number at all
fn arah(v:vec3f,d:vec3f)->vec3f{let l=dot(v,v);return select(d,v*inverseSqrt(max(l,1e-30)),l>1e-30);}
fn D_ggx(nh:f32,a:f32)->f32{let a2=a*a;let d=nh*nh*(a2-1.)+1.;return a2/(PI*d*d);}
fn V_ggx(nl:f32,nv:f32,a:f32)->f32{let a2=a*a;return .5/max(nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2),1e-5);}
fn fres(f0:vec3f,u:f32)->vec3f{return f0+(1.-f0)*pow(1.-u,5.);}
fn envB(f0:vec3f,r:f32,nv:f32)->vec3f{let c0=vec4f(-1.,-.0275,-.572,.022);let c1=vec4f(1.,.0425,1.04,-.04);let q=r*c0+c1;let a=min(q.x*q.x,exp2(-9.28*nv))*q.x+q.y;let ab=vec2f(-1.04,1.04)*a+q.zw;return f0*ab.x+ab.y;}
fn rot2(a:f32)->mat2x2f{let c=cos(a);let s=sin(a);return mat2x2f(c,s,-s,c);}
const PD=array<vec2f,12>(vec2f(-.326,-.406),vec2f(-.840,-.074),vec2f(-.696,.457),vec2f(-.203,.621),vec2f(.962,-.195),vec2f(.473,-.480),vec2f(.519,.767),vec2f(.185,-.893),vec2f(.507,.064),vec2f(.896,.412),vec2f(-.322,-.933),vec2f(-.792,-.598));
// rider's shadow: softens with distance from the caster, as the real sun's does. y = metres of blocker behind the surface
var<private> soft_:f32=.0021;
fn shadowR(P:vec3f,N:vec3f,px:vec2f)->vec2f{let nl=dot(N,F.sun.xyz);let P1=vec4f(P+N*(.004+.010*(1.-sat(nl))),1.);
 // the map holds three views side by side, one round each rider
 for(var k=0;k<3;k++){var q:vec4f;if(k==0){q=F.sunR*P1;}else if(k==1){q=F.sunR2*P1;}else{q=F.sunR3*P1;}if(any(abs(q.xy)>vec2f(.99))||q.z>1.){continue;}let uv=vec2f((q.x*.5+.5+F.who[k])/3.,q.y*-.5+.5);let R=rot2(noiseT(px)*6.283);let S=vec2f(1./3.,1.)/F.sunS.zw;var bz=0.;var bn=0.;let dim=vec2f(textureDimensions(shR));
  for(var i=0;i<RSUN;i++){let o=R*PD[i*LANGKAH]*min(.035,.012+q.z*F.sunS.y*.004)*S;let z=textureLoad(shR,vec2i(clamp((uv+o)*dim,vec2f(0.),dim-1.)),0);if(z<q.z-.0002){bz+=z;bn+=1.;}}
  if(bn<.5){continue;}bz/=bn;let dist=(q.z-bz)*F.sunS.y;let rad=clamp(dist*.0047,soft_,.09)*S;var s=0.;for(var i=0;i<RSUN;i++){s+=textureSampleCompareLevel(shR,sC,uv+R*PD[i*LANGKAH]*rad,q.z-.0002);}return vec2f(s/f32(RSUN),dist);}
 return vec2f(1.,0.);}
// sun on the still world: a fine shadow map close to the rider, a wide one round that, the traced value stored in the ground further off.
// the sun is half a degree wide, so a tree forty metres away throws a soft shade and a stone beside the wheel a sharp one. edge*: x = how wide the soft edge is here, from how far off the thing is
// that stands in the light. yz = how the ground runs on in the light's own frame, so that a wide look doesn't take the ground itself for something in the way
fn tilt(M:mat4x4f,N:vec3f,deep:f32)->vec2f{return vec2f(dot(N,normalize(vec3f(M[0][0],M[1][0],M[2][0]))),-dot(N,normalize(vec3f(M[0][1],M[1][1],M[2][1]))))/(max(dot(N,F.sun.xyz),.11)*deep);}
fn dalam(t:texture_depth_2d,uv:vec2f)->f32{let n=vec2f(textureDimensions(t));return textureLoad(t,vec2i(clamp(uv*n,vec2f(0.),n-1.)),0);}
// from HILANG on a map has faded out altogether, so nothing is looked up in it there
const HILANG=vec2f(.80,.64);
fn edgeF(P:vec3f,N:vec3f,j:f32)->vec3f{let v=P-F.cam.xyz;let q=F.sunW*vec4f(P+N*.05,1.);if(dot(v,v)>4900.||max(abs(q.x),abs(q.y))>.985||q.z>1.||q.z<0.||rim(q.xy-F.mid.xy)>=HILANG.x){return vec3f(.1,0.,0.);}let g=tilt(F.sunW,N,320.);let uv=q.xy*vec2f(.5,-.5)+.5;let R=rot2(j*6.283);var b=vec2f(0.);
 for(var i=0;i<CARI;i++){let p=(R*PD[i*3])*.28;let z=dalam(shW,uv+p*F.shw.xy/.11);let f=q.z+dot(p,g)-F.shw.z;if(z<f){b+=vec2f(f-z,1.);}}return vec3f(select(.10,clamp(b.x/max(b.y,1.)*1.8,.05,.30),b.y>.5),g);}
fn edgeN(P:vec3f,N:vec3f,j:f32)->vec3f{if(F.shn.w<.5){return vec3f(0.);}let q=F.sunN*vec4f(P+N*.010,1.);if(max(abs(q.x),abs(q.y))>.985||q.z>1.||q.z<0.||rim(q.xy-F.mid.zw)>=HILANG.y){return vec3f(.024,0.,0.);}let g=tilt(F.sunN,N,90.);let uv=q.xy*vec2f(.5,-.5)+.5;let R=rot2(j*6.283);var b=vec2f(0.);
 for(var i=0;i<CARI;i++){let p=(R*PD[i*3])*.07;let z=dalam(shN,uv+p*F.shn.xy/vec2f(.024,.020));let f=q.z+dot(p,g)-F.shn.z;if(z<f){b+=vec2f(f-z,1.);}}return vec3f(select(.024,clamp(b.x/max(b.y,1.)*.5,.014,.085),b.y>.5),g);}
fn rim(q:vec2f)->f32{return max(abs(q.x),abs(q.y)*.8);}
fn shadowN(P:vec3f,N:vec3f,j:f32,n_:i32,h:vec3f)->f32{let n=select(n_,3,HEMAT);if(F.shn.w<.5){return 1.;}let q=F.sunN*vec4f(P+N*.010,1.);let e=max(abs(q.x),abs(q.y));let r=rim(q.xy-F.mid.zw);if(e>.985||q.z>1.||q.z<0.||r>=HILANG.y){return 1.;}let uv=q.xy*vec2f(.5,-.5)+.5;let R=rot2(j*6.283);var s=0.;for(var i=0;i<n;i++){let p=(R*PD[i*2])*h.x;s+=textureSampleCompareLevel(shN,sC,uv+p*F.shn.xy/vec2f(.024,.020),q.z+dot(p,h.yz)-F.shn.z);}return mix(s/f32(n),1.,smoothstep(.42,HILANG.y,r));}
fn shadowF(P:vec3f,N:vec3f,j:f32,n_:i32,far:f32,h:vec3f)->f32{let n=select(n_,3,HEMAT);let q=F.sunW*vec4f(P+N*.05,1.);let e=max(abs(q.x),abs(q.y));let r=rim(q.xy-F.mid.xy);if(e>.985||q.z>1.||q.z<0.||r>=HILANG.x){return far;}let uv=q.xy*vec2f(.5,-.5)+.5;let R=rot2(j*6.283);var s=0.;for(var i=0;i<n;i++){let p=(R*PD[i])*h.x;s+=textureSampleCompareLevel(shW,sC,uv+p*F.shw.xy/.11,q.z+dot(p,h.yz)-F.shw.z);}return mix(s/f32(n),far,smoothstep(.58,HILANG.x,r));}
fn shadowW(P:vec3f,N:vec3f,j:f32,n:i32,far:f32)->f32{let s=shadowF(P,N,j,n,far,edgeF(P,N,j));if(s<.004){return s;}return s*shadowN(P,N,j,5,edgeN(P,N,j));}
// ---------- traffic: a car as two boxes, for its shadow and for the dark ground under it
fn carP(i:i32,d:vec3f)->vec3f{let a=F.carA[i].w;let s=sin(a);let c=cos(a);let y=d.x*s+d.y*c;return vec3f(d.x*c-d.y*s,y,d.z+F.carC[i].w*y);}
fn slab(p:vec3f,l:vec3f,lo:vec3f,hi:vec3f)->f32{let a=(lo-p)/l;let b=(hi-p)/l;let m=min(a,b);let k=max(a,b);return select(0.,1.,min(min(k.x,k.y),k.z)>max(max(max(m.x,m.y),m.z),0.));}
// so many of them, the nearest, throw shade and stir the grass
const TEDUH=8;
fn carNear(i:i32,P:vec3f)->bool{let a=F.carA[i];let d=P.xy-a.xy;return a.z>-9e3&&dot(d,d)<340.;}
fn isRig(i:i32)->bool{return F.carC[i].z<0.;}
// a motorbike leans into the bend: what stands upright beside it, seen from the bike
fn unlean(i:i32,p:vec3f)->vec3f{let s=F.suspension[2*i].z;let c=F.suspension[2*i+1].z;return vec3f(p.x*c-p.z*s,p.y,p.z*c+p.x*s);}
// how far a ray runs through a truck, a van or a motorbike: two boxes and the wheels
fn rigS(i:i32,p_:vec3f,l_:vec3f,e:f32)->f32{let a=F.rig[i*4];let b=F.rig[i*4+1];let c=F.rig[i*4+2];let d=F.rig[i*4+3];let p=unlean(i,p_);let l=unlean(i,l_);
 var q=chord(p,l,vec3f(-a.x,a.y,a.w),vec3f(a.x,a.z,b.x),e)+chord(p,l,vec3f(-b.y,b.z,c.x),vec3f(b.y,b.w,c.y),e);
 for(var k=0;k<4;k++){if(d.y<.01&&k>1){break;}let y=select(c.w,c.z,(k&1)==1);let x=d.y*select(-1.,1.,k>1);let r=d.x*.88;q+=chord(p,l,vec3f(x-d.z,y-r,-.05),vec3f(x+d.z,y+r,d.x*1.85),e);}return q;}
// does the way to the sun come by this car at all
fn carWay(i:i32,P:vec3f)->bool{if(!carNear(i,P)){return false;}let g=isRig(i);let d=F.carA[i].xyz+vec3f(0.,0.,select(.65,1.2,g))-P;let t=dot(d,F.sun.xyz);return t>select(-2.7,-3.6,g)&&dot(d,d)-t*t<select(7.,12.,g);}
// the soft edge of a car's shadow, worked out from how far the ray runs through its two boxes: no grain, whatever the angle. the boxes grow with the distance to the car, so that the middle of the edge lies where a sharp one would
fn chord(p:vec3f,l:vec3f,lo:vec3f,hi:vec3f,e:f32)->f32{let a=(lo-e-p)/l;let b=(hi+e-p)/l;let m=min(a,b);let k=max(a,b);return max(min(min(k.x,k.y),k.z)-max(max(max(m.x,m.y),m.z),0.),0.);}
// the lesser of two, with the corner between them rounded over k
fn smn(a:f32,b:f32,k:f32)->f32{let h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
// the same way through the body, whose edges are all round
fn chordR(p:vec3f,l:vec3f,lo:vec3f,hi:vec3f,e:f32)->f32{let a=(lo-e-p)/l;let b=(hi+e-p)/l;let m=min(a,b);let k=max(a,b);return max(smn(smn(k.x,k.y,.55),k.z,.55)-max(-smn(smn(-m.x,-m.y,.55),-m.z,.55),0.),0.);}
// the cabin leans in on all sides, a surfboard lies on its roof, and a sun this low shines through between floor and road past the four wheels
fn cabin(p:vec3f,l:vec3f,e:f32)->f32{var a=-99.;var b=99.;let N=array<vec4f,6>(vec4f(.969,0.,.247,1.003),vec4f(-.969,0.,.247,1.003),vec4f(0.,.479,.878,1.383),vec4f(0.,-.796,.605,2.371),vec4f(0.,0.,1.,1.398),vec4f(0.,0.,-1.,-.90));
 for(var i=0;i<6;i++){let n=N[i];let k=dot(n.xyz,l);let t=(n.w+e-dot(n.xyz,p))/select(min(k,-1e-5),max(k,1e-5),k>0.);if(k>0.){b=smn(b,t,.35);}else{a=-smn(-a,-t,.35);}}return max(b-max(a,0.),0.);}
fn carS(P:vec3f)->f32{var v=1.;for(var i=0;i<TEDUH;i++){if(!carWay(i,P)){continue;}let p=carP(i,P-F.carA[i].xyz);let l=carP(i,F.sun.xyz);let e=.0065*max(dot(vec3f(0.,0.,.65)-p,l),0.)+.002;if(isRig(i)){v*=1.-smoothstep(0.,e*6.,rigS(i,p,l,e));continue;}
  var q=chordR(p,l,vec3f(-.85,-2.29,.15),vec3f(.85,2.31,.92),e)+cabin(p,l,e);for(var k=0;k<4;k++){let s=select(-1.,1.,(k&1)==1);let y=select(-1.32,1.36,k>1);q+=chord(p,l,vec3f(s*.735-.085,y-.27,-.05),vec3f(s*.735+.085,y+.27,.55),e);}
  v*=1.-smoothstep(0.,e*7.,q);let t=(1.52-p.z)/l.z;let h=length((p.xy+l.xy*t-vec2f(0.,-.62))/vec2f(.262,1.24));let w=e*5.+.03;v*=1.-smoothstep(1.+w,1.-w,h)*step(0.,t)*min(1.,.05/e);}return v;}
// the fallen rider's trunk as one round bar from hips to shoulders: under the hollow of the waist a sun this low would shine through, where cloth and flesh in truth close the gap
fn bodS(P:vec3f)->f32{if(F.bod[0].w<=0.){return 1.;}let a=F.bod[0].xyz;let w=P-a;if(dot(w,w)>16.){return 1.;}let v=F.bod[1].xyz-a;let L=F.sun.xyz;let B=dot(L,v);let C=dot(v,v);let D=dot(L,w);let E=dot(v,w);let k=clamp((E-B*D)/max(C-B*B,1e-4),-.45,1.);let q=a+v*k-P;let t=dot(q,L);return mix(1.,smoothstep(.10,.15,length(q-L*t)),step(0.,t));}
// how much sun and sky the stones and cones on the road take from the ground
fn looS(P:vec3f)->f32{let R=F.loo.w;if(R<=0.){return 1.;}let L=F.sun.xyz;let g=F.loo.xyz-P;let t0=dot(g,L);if(t0<-R||length(g-L*t0)>R){return 1.;}var v=1.;
 for(var i=0;i<12;i++){let b=F.lo[i];if(b.w==0.){break;}let w=b.xyz-P;if(b.w<0.){let t=dot(w.xy,L.xy)/dot(L.xy,L.xy);let h=(P.z+L.z*t-b.z)/.72+.5;let d=abs(w.x*L.y-w.y*L.x)/length(L.xy);let e=.006+max(t,0.)*.0055;let r=select(mix(.150,.028,h),.19,h<.045);v*=1.-(1.-smoothstep(r-e,r+e,d))*step(.02,t)*(1.-smoothstep(.98-e,1.+e,h));continue;}
  let t=dot(w,L);let q=w-L*t;let d=length(q);let e=.006+max(t,0.)*.0055;let a=atan2(q.z,dot(q.xy,vec2f(L.y,-L.x)));let r=b.w*(1.02+.09*sin(a*3.+f32(i)*2.)+.05*sin(a*5.+f32(i)*4.));v*=1.-(1.-smoothstep(r-e,r+e,d))*smoothstep(-.5,.1,t/b.w);}return v;}
fn looAO(P:vec3f,N:vec3f)->f32{if(F.loo.w<=0.){return 1.;}let g=P-F.loo.xyz;if(dot(g,g)>(F.loo.w+1.2)*(F.loo.w+1.2)){return 1.;}var v=1.;for(var i=0;i<12;i++){let b=F.lo[i];if(b.w==0.){break;}if(b.w<0.){let d=max(length(P.xy-b.xy)-.17,0.);v*=1.-.45*exp(-d*d/.008);continue;}let d=b.xyz-P;let l=dot(d,d)+1e-4;v*=1.-.85*sat(dot(N,d)/sqrt(l)*.7+.3)*min(b.w*b.w*1.35/l,1.);}return v;}
fn carAO(P:vec3f)->f32{var v=1.;for(var i=0;i<TEDUH;i++){if(!carNear(i,P)){continue;}let p=carP(i,P-F.carA[i].xyz);
  if(isRig(i)){let a=F.rig[i*4];let b=F.rig[i*4+1];let c=F.rig[i*4+2];let d=F.rig[i*4+3];let y0=min(a.y,b.z);let y1=max(a.z,b.w);let y=p.y-(y0+y1)*.5;let hl=(y1-y0)*.5;let hw=max(a.x,b.y);let h=max(min(a.w,c.x)-p.z,.05);
   let q=vec2f(max(abs(abs(p.x)-d.y)-d.z,0.),max(min(abs(p.y-c.z),abs(p.y-c.w))-.10,0.));let w=dot(q,q);let u=length(max(vec2f(abs(p.x)-hw,abs(y)-hl),vec2f(0.)));
   v*=(1.-.93*edge2(p.x,h,hw)*edge2(y,h,hl))*(1.-.75*exp(-w/.006))*(1.-.26*exp(-u*u/.45)*sat(hw*1.3));continue;}
  let h=max(.21-p.z,.05);let q=abs(p.xy)-vec2f(.70,1.33);let w=length(vec2f(max(abs(q.x)-.09,0.),max(abs(q.y)-.13,0.))); // the floor a hand's breadth above the road, and the four places where the tyres stand
  v*=(1.-.97*edge2(p.x,h,.84)*edge2(p.y,h,2.15))*(1.-.75*exp(-w*w/.006));let u=max(length(max(abs(p.xy)-vec2f(.80,2.1),vec2f(0.))),0.);v*=1.-.30*exp(-u*u/.45);}return v;}
// ---------- soft light and the shade bodies throw into it
// what a surface facing n gets of the light traced round him (k 0), the other rider (1) or a car (2 to 4)
fn soft(k:u32,P:vec3f,n:vec3f)->vec3f{let o=k*12u;let q=n*n;let x=o+select(1u,0u,n.x>0.);let y=o+select(3u,2u,n.y>0.);let z=o+select(5u,4u,n.z>0.);let h=sat((P.z-F.prb[o].w)*F.prb[o+1u].w);
 return mix(F.prb[x].rgb*q.x+F.prb[y].rgb*q.y+F.prb[z].rgb*q.z,F.prb[x+6u].rgb*q.x+F.prb[y+6u].rgb*q.y+F.prb[z+6u].rgb*q.z,h);}
// the same as it falls on a rider: what turns toward the bright side stands out from what turns away, as far as the place's own light says (its mean is kept in the picture's data), so that back, waist and sleeve have form in shade
// sky blue counts half, as on the road; what road and lit banks throw back keeps its warmth
// the bright ground just ahead and beside him, finer than the traced points can hold, comes on top from below: faint on shin, forearm and chin
// 1 where hardly any light gets down to him, as between the walls of a gorge, 0 in shade under an open sky. GLOOM: where it begins. the darkest place on the coast has .086. layar.rs puts in what the run says
const GLOOM=.084;
fn deep(k:u32)->f32{return smoothstep(GLOOM,.060,F.prb[k*12u+3u].w);}
fn lit(k:u32,P:vec3f,n:vec3f)->vec3f{let e=soft(k,P,n)+F.prb[k*12u+11u].rgb*vec3f(1.15,1.,.8)*1.5*pow(sat(.62-.62*n.z),1.5);let l=dot(e,vec3f(.2126,.7152,.0722));let warm=smoothstep(-.05,.35,(e.r-e.b)/max(e.r,1e-5));
 return mix(e,l*vec3f(1.10,.955,1.),mix(.42,0.,warm))*mix(clamp(pow(l/max(F.prb[k*12u+3u].w,1e-5),1.15),.42,2.0),1.,.7*deep(k));}
// what a bar with round ends leaves of the light at a point. b.w: its length squared. x: of an even sky, taken as a ball at the bar's nearest place, more the longer it is
// y: of the bright part of the sky in direction K, sharp where the bar touches, wide and faint far below it
fn barL(P:vec3f,N:vec3f,K:vec3f,a:vec4f,b:vec4f)->vec2f{let v=b.xyz-a.xyz;let w=P-a.xyz;let C=b.w;let E=dot(v,w);let r=a.w;let d=v*sat(E/C)-w;let l2=dot(d,d)+1e-6;let l=sqrt(l2);
 let B=dot(K,v);let q=v*sat((E-B*dot(K,w))/max(C-B*B,1e-4))-w;let t=dot(q,K);let s=max(t,0.)*.42+.004;let e=q-K*t;
 return 1.-vec2f(min(r/l*sqrt((r*r+.25*C)/(l2+.25*C)),1.)*sat((dot(d,N)+r*.4)/(l+r*.4)),min(1.,r/s)*(1.-smoothstep(max(r-s,0.),r+s,sqrt(dot(e,e))))*sat(t/(1.3*r)+.77));}
fn edge2(x:f32,h:f32,w:f32)->f32{let a=w-x;let b=w+x;return .5*(a/sqrt(a*a+h*h)+b/sqrt(b*b+h*h));}
// where a wheel stands on the road neither sun nor sky gets in: black at the line it touches, gone a hand's breadth away. under() leaves it here
var<private> touch_:f32=1.;
// what is left of the soft light on the ground under and beside a rider
fn under(P:vec3f,N:vec3f)->f32{var o=1.;for(var k=0u;k<3u;k++){let c=F.rnd[k];let g=P-c.xyz;let gg=dot(g,g);if(c.w<=0.||gg>c.w*c.w){continue;}
  // a car's floor a hand's breadth above the ground, and the four places where its tyres stand
  let D=F.dck[k*4u].xyz;let X=F.dck[k*4u+1u];let Y=F.dck[k*4u+2u];let Z=F.dck[k*4u+3u].xyz;let ax=vec2f(F.dck[k*4u+3u].w,F.dck[k*4u].w);let d=P-D;let x=dot(d,X.xyz);let y=dot(d,Y.xyz);let h=max(abs(dot(d,Z)),.05);let up=smoothstep(.5,.9,Z.z);
  var s=(1.-.97*edge2(x,h,X.w)*edge2(y,h,Y.w));let q=vec2f(max(abs(abs(x)-ax.x)-.070,0.),max(abs(abs(y)-ax.y)-.050,0.));let w=dot(q,q);let low=smoothstep(.30,.20,h)*up;s*=1.-.75*exp(-w/.006)*low;touch_*=mix(1.,(1.-.90*exp(-w/.00045))*(1.-.45*exp(-w/.0042)),low);
  let u=length(max(abs(vec2f(x,y))-vec2f(X.w-.02,Y.w+.03),vec2f(0.)));s*=1.-.30*exp(-u*u/.45)*low;o*=mix(1.,s,smoothstep(c.w,c.w-.45,sqrt(gg)));}return o;}
// how much sun still gets under someone who lies on the ground: where his soft shade is deepest, flesh and cloth press on it and close the gap that bones and mesh leave
fn pressed(ao:f32)->f32{return select(1.,smoothstep(.06,.42,ao),F.bod[0].w>0.);}
// the same between the parts of one body. own: the bars this place itself belongs to
// x: of the whole sky, y: of its bright part
fn among(k:u32,P:vec3f,N:vec3f,own:u32)->vec2f{var s=1.;var u=1.;let K=F.key[k].xyz;for(var i=0u;i<14u;i++){if(((own>>i)&1u)==1u){continue;}let q=barL(P,N,K,F.bar[k*36u+i*2u],F.bar[k*36u+i*2u+1u]);s*=q.x;u*=q.y;}return vec2f(s,u);}
struct Mat{alb:vec3f,rough:f32,f0:vec3f,sheen:vec3f,sr:f32,coat:f32,tr:vec3f,occ:f32};
fn sunSpec(N:vec3f,V:vec3f,L:vec3f,r:f32,f0:vec3f)->vec3f{let H=normalize(V+L);let nl=sat(dot(N,L));let nv=max(abs(dot(N,V)),1e-3);let nh=sat(dot(N,H));let a=max(r*r,.002);return fres(f0,sat(dot(V,H)))*min(D_ggx(nh,a),4000.)*V_ggx(nl,nv,a)*nl;}
