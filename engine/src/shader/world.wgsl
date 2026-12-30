
const DEEP=false; // whether land far toward the sun, on other legs of the road or on the hills behind it, throws its shade as well. layar.rs puts in what the run says (RUN.SHADE)
const LINE=0.; // the metre of the road the finish is painted on. layar.rs puts in that of the run
struct VI{@location(0) p:vec3f,@location(1) n:vec3f,@location(2) a:vec4f};
struct IN{@location(3) i0:vec4f,@location(4) i1:vec4f,@location(5) l:vec4f,@location(6) fd:f32};
struct VO{@invariant @builtin(position) p:vec4f,@location(0) w:vec3f,@location(1) n:vec3f,@location(2) a:vec4f,@location(3) c:vec4f,@location(4) q:vec4f,@location(5) sd:vec3f,@location(6) l:vec4f,@location(7) @interpolate(flat) fd:f32};
struct FO{@location(0) c:vec4f,@location(1) v:vec4f};
fn fin(P:vec3f,n:vec3f,a:vec4f,sd:vec3f,l:vec4f)->VO{var o:VO;o.fd=1.;o.l=l;let W=vec4f(P,1.);o.p=F.vp*W;o.w=P;o.n=n;o.a=a;o.c=F.vpN*W;o.q=F.vpP*W;o.sd=sd;return o;}
@vertex fn vs(v:VI,@location(5) l:vec4f)->VO{return fin(v.p,v.n,v.a,vec3f(0.),l);}
// what stands nearer to the sun than the wide shade map reaches is laid flat on its near side, so that its shade is not lost
fn wideP(p:vec3f)->vec4f{var o=F.sunW*vec4f(p,1.);if(DEEP){o.z=max(o.z,0.);}return o;}
@vertex fn vsS(v:VI)->@builtin(position) vec4f{return wideP(v.p);}
@vertex fn vsN(v:VI)->@builtin(position) vec4f{return F.sunN*vec4f(v.p,1.);}
fn turn(i:IN,q:vec3f)->vec3f{let c=cos(i.i1.x*6.2831853);let s=sin(i.i1.x*6.2831853);return vec3f(q.x*c-q.y*s,q.x*s+q.y*c,q.z);}
// guardrail, drains and tape follow the grade of the road: for those the fourth number of the light is 1.75 and the grade on top (build/raise.rs)
fn inst(v:VI,i:IN)->vec3f{var q=v.p*i.i0.w;if(i.l.w>1.4){return turn(i,q)+i.i0.xyz+vec3f(0.,0.,q.y*(i.l.w-1.75));}if(v.a.z>5.9&&v.a.z<6.3){q.z*=min(1.36,(.64+.72*fract(i.i1.y*7.31))*mix(.62,1.50,.5+.5*sin(i.i0.x*.47+1.9*sin(i.i0.y*.37+i.i0.x*.11))));q=vec3f(q.xy*(.8+.5*fract(i.i1.y*13.7)),q.z);}let k=max(q.z,0.);return turn(i,q+vec3f((i.i1.w-.50196)*.75*k*(.6+.05*k),(fract(i.i1.y*9.7)-.5)*abs(i.i1.w-.50196)*.5*k,0.))+i.i0.xyz;}
fn windo(P:vec3f,h:f32)->vec3f{let t=F.t.x;return vec3f(sin(t*2.3+P.x*.7+P.y*.4)+.5*sin(t*5.1+P.y*1.7),cos(t*1.9+P.y*.6)+.4*sin(t*6.3+P.x*2.1),0.)*h*h*.10;}
// gusts run over the slopes from the sea, and everything that rushes past drags the grass at the road's edge along with it. xy: how far a blade a metre tall is pushed, z: how hard the gust blows here
fn gust(P:vec2f)->f32{return smoothstep(.46,.80,vn2((P-vec2f(.80,.60)*F.t.x*7.5)*vec2f(.085,.13))*.72+vn2((P-vec2f(.80,.60)*F.t.x*9.)*.31+5.)*.28);}
fn sway(P:vec2f)->vec2f{let g=gust(P);var o=vec2f(.80,.60)*g*(.30+.07*sin(F.t.x*9.+P.x*1.3+P.y*.9));
 let go=F.cam.xy-F.camP.xy;let sp=length(go)/max(F.cU.w,.004);if(sp>4.&&F.cU.w>0.){let f=normalize(go);let e=P-F.rm[3].xy;let a=dot(e,f);let c=abs(e.x*f.y-e.y*f.x);let k=exp(-sq2(c/2.6))*smoothstep(1.2,-.6,a)*smoothstep(-11.,-1.5,a)*min(sp/26.,1.2);o+=f*k*(.42+.16*sin(F.t.x*31.+P.x*5.+P.y*3.));}
 for(var i=0;i<TEDUH;i++){let q=F.carA[i];if(q.z<-9e3){continue;}let f=vec2f(sin(q.w),cos(q.w));let e=P-q.xy;let a=dot(e,f);let c=abs(e.x*f.y-e.y*f.x);if(c<6.&&a<4.&&a>-16.){o+=f*exp(-sq2(c/3.6))*smoothstep(3.4,1.,a)*smoothstep(-15.,-2.5,a)*(.55+.2*sin(F.t.x*27.+P.x*4.+P.y*3.));}}return o;}
fn sq2(x:f32)->f32{return x*x;}
// blade of grass: a = height 0..1, random, 6, half width with sign. never thinner than about a pixel, and turned a little to face the camera, so a field stays full far away. from four to sixty metres the tip keeps half a pixel too, or seed heads float as loose dots over a stalk that is not there
// how much of a thing shows, 0 to 1: pixels are left out by the dice each has for this picture, and the pictures after one another make it an even veil. below zero it takes the pixels that the other version of the same thing leaves
fn gone(k:f32,px:vec2f)->bool{if(k>=1.){return false;}let n=noiseT(px+vec2f(23.,41.));return select(n>=k,n< -k,k<0.);}
@vertex fn vsI(v:VI,i:IN)->VO{var o=things(v,i);o.fd=i.fd;return o;}
fn things(v:VI,i_:IN)->VO{var i=i_;var P=inst(v,i);if(i.l.w>1.4){i.l.w=i.i1.z;}var a=v.a;var z=i.i0.w;
 if(a.z>99.5){a.z-=100.;return fin(P,turn(i,v.n),a,vec3f(i.i1.y,i.i1.z,z),i.l);} // wheels of vehicles that stand still
 if(v.a.z>5.9&&v.a.z<6.3){let T=turn(i,vec3f(-v.n.y,v.n.x,0.)/max(length(v.n.xy),1e-4));let W0=v.a.w*i.i0.w;P-=T*W0;let e=F.cam.xyz-P;let d=length(e);let W=W0*mix(.62,1.,smoothstep(2.,9.,d));let F_=cross(e/d,vec3f(0.,0.,1.));let tt=normalize(T+F_*select(-.8,.8,dot(T,F_)>=0.));let w=max(abs(W),d*F.cR.w*.62*(1.-.8*v.a.x+.42*v.a.x*smoothstep(4.,9.,d)*smoothstep(60.,35.,d)));P+=tt*sign(W)*w+windo(i.i0.xyz,v.p.z*i.i0.w);if(d<70.){let h=max(v.p.z*i.i0.w,0.);let y=sway(i.i0.xy)*(1.-smoothstep(45.,70.,d));P+=vec3f(y*h,-.42*dot(y,y)*h);}}
 if(F.bod[0].w>0.&&v.a.z>5.9&&v.a.z<6.3){let b0=i.i0.xyz;let q=b0.xy-F.bod[0].xy;if(dot(q,q)<6.){var dm=9.;var aw=vec2f(0.);for(var j=0;j<6;j++){let e=b0.xy-F.bod[j].xy;let l=length(e)-F.bod[j].w;if(l<dm){dm=l;aw=e;}}let k=1.-smoothstep(.10,.62,dm);let h=max(P.z-b0.z,0.);P+=vec3f(normalize(aw+vec2f(1e-4))*h*.75*k,-h*.93*k);}
  // and between the body and the camera it is pushed down as far as the view needs, or seed heads speckle whoever lies in it
  let m=(F.bod[0].xyz+F.bod[1].xyz+F.bod[3].xyz)/3.;let g=F.cam.xyz-m;let L=max(length(g.xy),.1);let u=g.xy/L;let e=b0.xy-m.xy;let al=dot(e,u);if(al>0.&&al<min(L,3.6)){let k=(1.-smoothstep(.55,1.05,abs(e.x*u.y-e.y*u.x)))*smoothstep(0.,.35,al)*(1.-smoothstep(2.6,3.6,al));let h=max(P.z-b0.z,0.);let r=max(m.z-.12+g.z*al/L-b0.z,.05);if(h>r){P+=vec3f(-u.yx*vec2f(1.,-1.)*sign(e.x*u.y-e.y*u.x+1e-4)*(h-r)*.6*k,-(h-r)*k);}}}
 var N=turn(i,v.n);
 if(v.a.z>9.9&&v.a.z<20.){let k=max(P.z-i.i0.z,0.);P+=vec3f(sin(F.t.x*1.3+i.i0.x*.7)+.4*sin(F.t.x*4.1+P.x*1.7+P.z*2.1),cos(F.t.x*1.1+i.i0.y*.6)+.4*cos(F.t.x*3.7+P.y*1.9),0.)*.0035*k;}
 if(abs(v.a.z-27.)<.1){
   // Runoff falls under gravity. Offset the phase for each tile and house.
   let age=fract(F.t.x*(.68+.31*v.a.y)+i.i1.y+v.a.y);
   P.z-=min(v.a.w+1.,4.905*age*age);
 }
 if(abs(v.a.z-24.)<.1){
   let wave=sin(F.t.x*2.3+P.x*.74+P.y*.6)+.28*sin(F.t.x*4.9+P.y*1.8);
   P+=vec3f(.036,.011,.054)*wave*v.a.x*v.a.x*z;
 }
 if(abs(v.a.z-9.3)<.05 || abs(v.a.z-25.)<.1){let t=F.t.x*6.3+i.i0.x*1.7;let q=v.a.x*4.4-t;let k=v.a.x*(.35+.65*v.a.x);let d=k*(.115*sin(q+v.a.y*1.6)+.045*sin(q*1.9+v.a.y*7.+1.));let dd=(k*(.51*cos(q+v.a.y*1.6)+.37*cos(q*1.9+v.a.y*7.+1.))+.13*sin(q+v.a.y*1.6))/.78;P+=turn(i,vec3f(0.,d,0.))*z;N=turn(i,normalize(vec3f(dd,-1.,.25*k*cos(q*1.9+v.a.y*7.+1.))));}
 if(v.a.z>39.5&&v.a.z<59.5){let e=normalize(vec3f(F.cam.xy-i.i0.xy,0.));let R=vec3f(-e.y,e.x,0.);P=i.i0.xyz+R*v.p.x*z+vec3f(0.,0.,v.p.z*z);N=normalize(R*v.n.x*.95+vec3f(0.,0.,v.n.y*1.25-.25)+e*.55);}
 return fin(P,N,a,vec3f(i.i1.y,i.i1.z,z),i.l);}
@vertex fn vsIS(v:VI,i:IN)->@builtin(position) vec4f{return wideP(inst(v,i));}
@vertex fn vsIN(v:VI,i:IN)->@builtin(position) vec4f{return F.sunN*vec4f(inst(v,i),1.);}
// stones and cones: turned any way about their own middle (c), and where they were one picture ago
struct LI{@location(3) a:vec4f,@location(4) q:vec4f,@location(5) b:vec4f,@location(6) qb:vec4f,@location(7) c:vec4f};
fn rq(q:vec4f,v:vec3f)->vec3f{let t=2.*cross(q.yzw,v);return v+q.x*t+cross(q.yzw,t);}
@vertex fn vsLoose(v:VI,i:LI)->VO{let p=(v.p-i.c.xyz)*i.a.w;var o=fin(i.a.xyz+rq(i.q,p),rq(i.q,v.n),v.a,vec3f(i.c.w,1.,-1.),vec4f(vec3f(up0()),1.));o.q=F.vpP*vec4f(i.b.xyz+rq(i.qb,p),1.);return o;}
// a cone that has stood on roads for years: faded orange, two white bands that throw the light back, scuffs, a black foot
@fragment fn fsCone(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;let N=normalize(o.n);near_(F.brd.x,.5);let h=o.a.x;let foot=o.a.w>1.5;let q=vec2f(o.a.y*9.+o.sd.x*31.,h*6.);let n=fb2(q*2.1);let n2=vn2(q*vec2f(9.,31.));
 let band=select(0.,1.,!foot&&((h>.44&&h<.60)||(h>.70&&h<.82)));var alb=mix(vec3f(.62,.105,.018),vec3f(.66,.62,.56),band);alb=mix(alb,vec3f(lum3(alb))*vec3f(1.1,.92,.78),.16+.22*n);alb*=1.-.55*smoothstep(.62,.86,n2*.6+n*.55);alb=mix(alb,vec3f(.21,.165,.115),smoothstep(.30,.02,h)*(.35+.5*n));if(foot){alb=mix(vec3f(.030,.029,.028),vec3f(.17,.14,.10),.25+.5*fb2(o.w.xy*14.));}
 let nl=dot(N,L);let sh=shadowW(o.w,N,noiseT(o.p.xy),6,1.)*shadowR(o.w,N,o.p.xy).x*carS(o.w);let nv=clamp(dot(N,V),.03,1.);let rg=select(select(.46,.30,band>.5),.78,foot);let f0=vec3f(.04);let op=select(.62+.38*smoothstep(0.,.5,h),.5,foot);
 let am=alb*env(N,0)*op;var c=(alb/PI*sat(nl)+sunSpec(N,V,L,rg,f0))*E*sh+am+envR(reflect(-V,N),rg)*envB(f0,rg,nv)*op;
 if(!foot){c+=alb*alb*E/PI*.16*sat(-nl)*sh;} // thin plastic: the lit side glows through a little
 c+=band*vec3f(.80,.78,.72)*E/PI*pow(sat(dot(V,L)),24.)*sh*.8;
 var fo:FO;fo.v=vel(o,1.,shr(am,c));fo.c=vec4f(fog(c,o.w),1.);return fo;}
// leaves let light through their gaps: the shadow maps draw them with the holes
struct LS{@builtin(position) p:vec4f,@location(0) uv:vec3f};
@vertex fn vsLS(v:VI,i:IN)->LS{var o:LS;o.p=wideP(inst(v,i));o.uv=v.a.xyz;return o;}
@vertex fn vsLN(v:VI,i:IN)->LS{var o:LS;o.p=F.sunN*vec4f(inst(v,i),1.);o.uv=v.a.xyz;return o;}
@fragment fn fsLS(o:LS){let a=textureSample(tTree,sW,o.uv.xy,i32(clamp(o.uv.z-9.5,0.,9.))).a;if(o.uv.z<19.5&&a<.08+.84*ign(o.p.xy)){discard;}}
fn vel(o:VO,k:f32,sh:f32)->vec4f{let a=o.c.xy/o.c.w;let b=o.q.xy/max(o.q.w,1e-3);return vec4f((a-b)*vec2f(.5,-.5),k,sh);}
// where on the ground this pixel was looking one frame ago; the blur follows the true path of the camera
fn drift(P:vec3f,n:vec3f,c:vec4f)->vec3f{let nd=c.xy/c.w;let d=F.pF.xyz+F.pR.xyz*nd.x+F.pU.xyz*nd.y;let dn=dot(d,n);if(abs(dn)<1e-5){return vec3f(0.);}let t=dot(P-F.camP.xyz,n)/dn;if(t<=0.){return vec3f(0.);}var m=P-(F.camP.xyz+d*t);let l=length(m);return m*min(1.,3./max(l,1e-3))*F.t.z;}
fn lum3(c:vec3f)->f32{return dot(c,vec3f(.2126,.7152,.0722));}
fn shr(a:vec3f,c:vec3f)->f32{return sat(lum3(a)/max(lum3(c),1e-6));} // how much of the light here is soft light, which the corner shading may take away
fn up0()->f32{return lum3(env(vec3f(0.,0.,1.),0));}
// a bank in shade close by is lit by the sunny half of the road as well: warmer and brighter than the sky alone makes it. there the blur is halved too, or the wall beside the rider turns into a dark smear
fn close(P:vec3f)->f32{return smoothstep(26.,7.,distance(F.cam.xyz,P));}
fn dim(l:vec3f)->f32{return smoothstep(.95,.35,lum3(l)/up0());} // 1 in deep shade, 0 under the open sky
// earth and dry grass are yellow, the open sky's light is blue, and the two multiplied make green. in truth the sunny slopes round about light every shade as well and take the blue out of it
fn calm(l:vec3f,k:f32)->vec3f{return mix(l,lum3(l)*vec3f(1.09,.99,.90),k);}
fn lift(l:vec3f,P:vec3f)->vec3f{let far=distance(F.cam.xyz,P);let mid=smoothstep(2.,14.,far)*smoothstep(260.,110.,far); // dry grass and stones under an evening sky are grey, never teal
 return l*mix(vec3f(1.),vec3f(1.12,1.01,.88),mid)*mix(vec3f(1.),vec3f(2.60,1.94,1.38),smoothstep(75.,16.,distance(F.cam.xyz,P))*dim(l))+up0()*vec3f(.085,.060,.038)*dim(l)*smoothstep(75.,16.,distance(F.cam.xyz,P));}
fn gd(l:i32,uv:vec2f,ga:vec2f,gb:vec2f)->vec3f{return textureSampleGrad(tG,sW,uv,l,ga,gb).rgb;}
fn gn(l:i32,uv:vec2f,ga:vec2f,gb:vec2f)->vec3f{return textureSampleGrad(tGN,sW,uv,l,ga,gb).rgb*2.-1.;}
fn frameOf(P:vec3f,N:vec3f,uv:vec2f)->mat3x3f{let a=dpdx(P);let b=dpdy(P);let u=dpdx(uv);let v=dpdy(uv);let p=cross(b,N);let q=cross(N,a);let T=p*u.x+q*v.x;let B=p*u.y+q*v.y;let k=inverseSqrt(max(max(dot(T,T),dot(B,B)),1e-20));return mat3x3f(T*k,B*k,N);}
// what faces the ground is lit by warm earth and road, what faces up by the sky: relief that shows in the shade too
fn facing(z:f32)->vec3f{return mix(vec3f(1.22,1.,.76),vec3f(.93,1.,1.10),sat(z*.5+.5));}
// small scanned rocks, bushes, the parked car
// a second, finer rock laid over a scan from three sides, so that a big one holds up close by. xyz: the normal with its relief, w: light and dark
fn grit(P:vec3f,N0:vec3f,near:f32,gx:vec3f,gy:vec3f)->vec4f{let q=P/2.1;if(near<=.01){return vec4f(N0,1.);}var w=pow(abs(N0),vec3f(6.));w/=w.x+w.y+w.z;var h=vec3f(0.);var t=vec3f(0.);
  if(w.x>.08){t+=w.x*gd(4,q.yz,gx.yz,gy.yz);let k=gn(4,q.yz,gx.yz,gy.yz);h+=w.x*vec3f(0.,k.x,k.y);}
  if(w.y>.08){t+=w.y*gd(4,q.xz,gx.xz,gy.xz);let k=gn(4,q.xz,gx.xz,gy.xz);h+=w.y*vec3f(k.x,0.,k.y);}
  if(w.z>.08){t+=w.z*gd(4,q.xy,gx.xy,gy.xy);let k=gn(4,q.xy,gx.xy,gy.xy);h+=w.z*vec3f(k.x,k.y,0.);}
  return vec4f(normalize(N0+(h-N0*dot(h,N0))*.75*near),mix(1.,clamp(lum3(t)/.165,.35,1.7),.75*near));}
// what stands between the camera and a fallen rider, or right in front of the lens, is left out pixel by pixel
fn inTheWay(w:vec3f,px:vec2f)->bool{if(F.bod[0].w<=0.){return false;}let c=w-F.cam.xyz;let b=(F.bod[0].xyz+F.bod[1].xyz)*.5-F.cam.xyz;let L=length(b);let u=b/L;let al=dot(c,u);let k=min(smoothstep(1.1,2.6,length(c)),1.-.97*smoothstep(1.15,.55,length(c-u*al))*smoothstep(.22,.60,L-al)*step(0.,al));return k<.5+.34*(noiseT(px)-.5);} // a narrow seam, and nothing left beyond it: a few stray dots of a thing gone by would dance on him
// stones have nothing cut out of them. kept apart from the plants, a card that looks what is in front before it colours in can leave out all they hide
// which picture a kind of thing wears: most have none of their own and borrow the fifth (mulai.rs, PROPS)
var<private> BENDA:array<i32,19>=array<i32,19>(0,1,2,3,4,4,4,4,4,4,5,4,6,4,7,4,8,9,10);
@fragment fn fsRock(o:VO,@builtin(front_facing) ff:bool)->FO{if(gone(o.fd,o.p.xy)){discard;}return prop(o,ff,false);}
@fragment fn fsProp(o:VO,@builtin(front_facing) ff:bool)->FO{let plant=i32(o.a.w+.5)==6;if(gone(o.fd,o.p.xy)||(plant&&inTheWay(o.w,o.p.xy))){discard;}return prop(o,ff,plant);}
fn prop(o:VO,ff:bool,plant:bool)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;var G=normalize(o.n);let ly=i32(o.a.w+.5);let uv=o.a.xy;let M3=frameOf(o.w,G,uv);if(plant&&!ff){G=-G;}let wx=dpdx(o.w)*F.cF.w/2.1;let wy=dpdy(o.w)*F.cF.w/2.1;
 let tx=textureSampleBias(tProp,sW,uv,BENDA[ly],F.pF.w).rgb;let tn=textureSampleBias(tPropN,sW,uv,BENDA[ly],F.pF.w).rgb*2.-1.;let lo=o.sd.z<0.;var N=normalize(M3*vec3f(tn.xy*select(1.25,.75,lo),max(tn.z,.15)));if(plant&&!ff){N=-N;}near_(F.brd.x,.5);
 var alb=tx*(.86+.30*o.sd.x);var gr_=1.;
 // a stone fallen from the slope carries the fine grain of its break with it, and earth in patches
 let gx=dpdx(uv)*F.cF.w*2.7;let gy=dpdy(uv)*F.cF.w*2.7;if(lo){let q=uv*2.7+o.sd.x*5.;let k=gn(4,q,gx,gy);N=normalize(N+M3*vec3f(k.xy,0.)*.70);gr_=clamp(lum3(gd(4,q,gx,gy))/.165,.45,1.6);}
 if(ly<4){alb=mix(vec3f(lum3(alb))*vec3f(1.12,1.,.83),alb,.16);alb=alb*mix(vec3f(1.12,1.10,1.06),vec3f(1.08,.97,.84),o.sd.x)*(.72+.5*fract(o.sd.x*7.3));let du=smoothstep(.35,.95,N.z)*.35;alb=mix(alb,vec3f(.30,.232,.158),du);alb=mix(alb,vec3f(.150,.118,.082),smoothstep(.25,-.45,G.z)*.65*step(1.5,f32(ly))*select(1.,0.,lo)); // dust on top, earth at the foot
  if(lo){alb=mix(alb*1.25*gr_,vec3f(.27,.195,.120)*(.6+.4*gr_),smoothstep(.42,.68,fb2(uv*4.3+o.sd.x*17.))*.6);}
 
  // living rock on the slope: weathered grey with rust and lichen, and dirt in its hollows
  if(ly<2&&o.sd.z>.9){let g=grit(o.w,N,1.-smoothstep(30.,95.,distance(F.cam.xyz,o.w)),wx,wy);N=g.xyz;let lu=lum3(tx);let pat=fb2(vec2f(dot(o.w.xy,vec2f(.83,.56))*.55,o.w.z*.62)+9.);let str_=vn2(vec2f(dot(o.w.xy,vec2f(.83,.56))*.95,o.w.z*.16+3.));let sp=vn2(o.w.xy*3.1+o.w.z*2.3);
   alb=mix(vec3f(lu)*mix(vec3f(1.02,1.,.97),vec3f(1.10,.99,.86),o.sd.x),tx,.12)*(.74+.34*fract(o.sd.x*7.3))*g.w;alb*=mix(vec3f(1.),vec3f(.52,.49,.47),smoothstep(.50,.80,str_)*.8);alb*=mix(vec3f(1.),vec3f(1.07,.93,.79),smoothstep(.50,.68,pat)*.7);alb=mix(alb,vec3f(.225,.225,.175)*(.7+.6*sp),smoothstep(.58,.78,sp*.5+pat*.62)*.5);alb*=1.-.45*smoothstep(.55,.15,lu/.24);alb=mix(alb,vec3f(.31,.235,.145)*(.6+.8*sp),smoothstep(.70,.95,N.z)*.6);}}
 let nl=dot(N,L);let sh=shadowW(o.w,G,noiseT(o.p.xy),6,o.sd.y)*shadowR(o.w,G,o.p.xy).x;let nv=clamp(dot(N,V),.03,1.);let rg=select(select(.82,.62,ly==5),.7,plant);let f0=vec3f(.035);
 let op=clamp(lum3(o.l.rgb)/up0(),.30,1.25);let cav=.55+.45*tn.z*sat(lum3(tx)*4.+.35);
 // a stone that rolls over the road takes the light traced there, as the riders do
 var en=env(N,0);if(ly<4){en=calm(en,.35);}let am=select(alb*en*op*cav*(1.+.45*(1.-sh))*mix(vec3f(1.),vec3f(1.16,1.,.82),(1.-sh)*.8),alb*calm(soft(u32(F.who.w),o.w,N),.45)*cav*mix(.22,1.35,smoothstep(-.85,.25,N.z)),lo);// a low sun just grazes the flat top of a small stone: lit in full it would shine out of shaded ground like a disc in the air
 let flat_=select(smoothstep(.55,.85,G.z)*step(o.sd.z,.9),0.,plant||lo);var c=(alb/PI*sat(nl)*(1.-.55*flat_)+sunSpec(N,V,L,rg,f0)*(1.-.85*flat_))*E*sh+am;if(plant){c+=alb*vec3f(1.1,1.2,.6)/PI*E*sat(-nl)*.6*sh;}
 c+=envR(reflect(-V,N),rg)*envB(f0,rg,nv)*op*cav*.8;var fo:FO;fo.v=vel(o,1.,shr(am,c));fo.c=vec4f(fog(c,o.w),1.);return fo;}
// space broken into blocks: xyz how the nearest block's face leans, w how far its edge is
// cliffs: big scans with light traced to every corner beforehand, and a second, finer rock laid over them so they hold up close by
@fragment fn fsCliff(o:VO)->FO{if(gone(o.fd,o.p.xy)){discard;}let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;let G=normalize(o.n);let ly=i32(o.a.w+.5);let uv=o.a.xy;let M3=frameOf(o.w,G,uv);let d=distance(F.cam.xyz,o.w);
 let bq=vec3f(o.w.x,o.w.y,o.w.z+.16*o.w.x+.07*o.w.y+.5*vn2(o.w.xy*.21+o.sd.x*9.))/3.4+o.sd.x*5.;var bw=pow(abs(G),vec3f(5.));bw/=bw.x+bw.y+bw.z;let bx_=dpdx(bq)*F.cF.w;let by_=dpdy(bq)*F.cF.w;var tx=vec3f(0.);var bh=vec3f(0.);var bz=0.;
 if(bw.x>.04){tx+=bw.x*textureSampleGrad(tCl,sW,vec2f(bq.y,-bq.z),ly,bx_.yz*vec2f(1.,-1.),by_.yz*vec2f(1.,-1.)).rgb;let k=textureSampleGrad(tClN,sW,vec2f(bq.y,-bq.z),ly,bx_.yz*vec2f(1.,-1.),by_.yz*vec2f(1.,-1.)).rgb*2.-1.;bh+=bw.x*vec3f(0.,k.x,k.y);bz+=bw.x*k.z;}
 if(bw.y>.04){tx+=bw.y*textureSampleGrad(tCl,sW,vec2f(bq.x,-bq.z),ly,bx_.xz*vec2f(1.,-1.),by_.xz*vec2f(1.,-1.)).rgb;let k=textureSampleGrad(tClN,sW,vec2f(bq.x,-bq.z),ly,bx_.xz*vec2f(1.,-1.),by_.xz*vec2f(1.,-1.)).rgb*2.-1.;bh+=bw.y*vec3f(k.x,0.,k.y);bz+=bw.y*k.z;}
 if(bw.z>.04){tx+=bw.z*textureSampleGrad(tCl,sW,bq.xy,ly,bx_.xy,by_.xy).rgb;let k=textureSampleGrad(tClN,sW,bq.xy,ly,bx_.xy,by_.xy).rgb*2.-1.;bh+=bw.z*vec3f(k.x,-k.y,0.);bz+=bw.z*k.z;}
 let tn=vec3f(0.,0.,bz);var N=normalize(G+(bh-G*dot(bh,G))*1.25);near_(F.brd.x,.5);
 let q=o.w/2.6+o.sd.x*7.;let gx=dpdx(q)*F.cF.w;let gy=dpdy(q)*F.cF.w;let near=1.-smoothstep(22.,70.,d);var dl=1.;
 if(near>.01){var w=pow(abs(N),vec3f(6.));w/=w.x+w.y+w.z;var h=vec3f(0.);var t=vec3f(0.);
  if(w.x>.08){t+=w.x*gd(4,q.yz,gx.yz,gy.yz);let k=gn(4,q.yz,gx.yz,gy.yz);h+=w.x*vec3f(0.,k.x,k.y);}
  if(w.y>.08){t+=w.y*gd(4,q.xz,gx.xz,gy.xz);let k=gn(4,q.xz,gx.xz,gy.xz);h+=w.y*vec3f(k.x,0.,k.y);}
  if(w.z>.08){t+=w.z*gd(4,q.xy,gx.xy,gy.xy);let k=gn(4,q.xy,gx.xy,gy.xy);h+=w.z*vec3f(k.x,k.y,0.);}
  dl=mix(1.,clamp(lum3(t)/.165,.35,1.7),.72*near);N=normalize(N+(h-N*dot(h,N))*.62*near);}
 let sd_=dot(o.w.xy,vec2f(.83,.56));let str_=vn2(vec2f(sd_*.95+.5*vn2(vec2f(sd_*.4,o.w.z*.5)),o.w.z*.13+3.));let pat=fb2(vec2f(sd_*.55,o.w.z*.62)+9.);let spk=vn2(vec2f(sd_*7.,o.w.z*7.5));let lu=lum3(tx);let deep_=smoothstep(.62,.20,lu/.24);
 // one kind of stone all the way down the road: the scans bring their light and dark, and only a hint of their own colours, which are pink, teal and orange side by side
 var alb=min(mix(vec3f(lu)*mix(vec3f(1.05,.99,.89),vec3f(1.13,.985,.82),o.sd.x),tx,.13)*(.68+.20*o.sd.x)*dl,vec3f(.60));alb*=mix(vec3f(1.),vec3f(.52,.49,.46),smoothstep(.52,.80,str_)*.85);alb*=mix(vec3f(1.),vec3f(1.07,.93,.79),smoothstep(.50,.68,pat)*.75);alb=mix(alb,vec3f(.235,.228,.180)*(.7+.6*spk),smoothstep(.60,.78,spk*.55+pat*.62)*.45);alb*=1.-.55*deep_;
 // Exposed limestone and moss on the ledges
 // Chalkier beds alternate with iron-stained seams along the cut.
 let bed=vn2(vec2f(o.w.x*.074+o.w.y*.022,(o.w.z+.17*o.w.y)*1.84));
 let chalk=smoothstep(.23,.75,bed)*smoothstep(.04,.46,lu);
 alb*=mix(vec3f(1.24,1.25,1.09),vec3f(1.84,1.85,1.75),chalk);
 let top=smoothstep(.62,.92,N.z);alb=mix(alb,vec3f(.119,.161,.044)*(.6+.8*vn2(o.w.xy*9.)),top*.55);
 let nl=dot(N,L);var sh=0.;if(dot(G,L)>=-.05){sh=shadowW(o.w,G,noiseT(o.p.xy),6,o.l.w)*shadowR(o.w,G,o.p.xy).x;}let nv=clamp(dot(N,V),.03,1.);
 let dir=clamp(lum3(env(N,0))/max(lum3(env(G,0)),1e-5),.45,1.9);let cav=.45+.55*tn.z;let li=lift(o.l.rgb,o.w);let am=alb*mix(vec3f(lum3(li))*vec3f(1.07,1.,.90),li,.35)*facing(N.z)*dir*cav*(1.+.75*(1.-sh));
 var c=(alb/PI*sat(nl)+sunSpec(N,V,L,.80,vec3f(.035)))*E*sh+am;c+=envR(reflect(-V,N),.8)*envB(vec3f(.035),.8,nv)*sat(lum3(o.l.rgb)/up0())*cav*.7;
 var fo:FO;fo.v=vel(o,1.-.62*close(o.w),shr(am,c)*.8);fo.c=vec4f(fog(c,o.w),1.);if(F.dbg.x==3.){fo.c=vec4f(o.l.rgb,1.);}return fo;}
// a stripe of half width w seen through a slit of half width e: how much of the slit it fills. true as well where the stripe is thinner than a pixel, or where speed draws the picture out
fn stripe(d:f32,w:f32,e:f32)->f32{return (clamp(d+w,-e,e)-clamp(d-w,-e,e))/(2.*e);}
fn boxOf(d:vec2f,w:vec2f,e:vec2f)->f32{return stripe(d.x,w.x,e.x)*stripe(d.y,w.y,e.y);}
// one point of the road surface: colour, how much of it is paint, how much it shines
struct Rd{a:vec3f,p:f32,k:f32};
// q: along and across the road. e: half of what the pixel and the movement cover there. ms: the movement. det: the stones, 1 on average. h: their height. gx, gy: the pixel's sides. j: a dice for this pixel. the clouds and cracks lie in picture 6 of the reliefs (build/road.py)
fn roadAt(q:vec2f,e:vec2f,ms:vec2f,gx:vec2f,gy:vec2f,det:vec3f,h:f32,j:f32)->Rd{var o:Rd;var whole=1.;let px=max(abs(gx),abs(gy));let ay=abs(q.y);let sd=sign(q.y);let gm=gx+ms*select(-1.,1.,dot(gx,ms)>=0.); // gm: the pixel's side with the movement in it, so that dirt is drawn out like the stones
 let c1=gn(6,vec2f(q.y/11.+.2,q.x/83.),gx.yx/vec2f(11.,83.),gy.yx/vec2f(11.,83.));let c2=gn(6,vec2f(q.y/2.9+.4,q.x/17.3),gx.yx/vec2f(2.9,17.3),gy.yx/vec2f(2.9,17.3));
 // each lane was laid in lengths of its own, some older, some darker. where two lengths meet runs a seam
 let z=(q.x+31.+sd*17.)/87.;let zb=round(z);let zd=(z-zb)*87.;let old=mix(h21(vec2f(zb-1.,sd+4.)),h21(vec2f(zb,sd+4.)),sat(.5+zd/(2.*e.x)));
 // tyres have worn two tracks into each lane: darker, smoother, with more shine than the rough stone between them. oil has dripped in the middle
 let tw=ay-1.85+.13*c1.z;let trk=exp(-sq((abs(tw)-.78)/.33))*(.75+.5*c1.x);let oil=exp(-sq(tw/.25));let base=vec3f(.18,.18,.176)*mix(det,vec3f(1.),.30*trk);
 var a=base*(.80+.34*old)*(1.+.25*c1.x+.16*c2.z)*(1.-.46*trk)*(1.-.15*oil*(1.+.8*c2.x))*(1.-.35*stripe(zd,.02,e.x));o.k=1.+.7*trk;
 // repairs: squares of another age with a sealed edge
 let id=floor(q.x/19.);if(h21(vec2f(id,3.1))<.55){let rc=vec2f((id+.32+.36*h21(vec2f(id,7.7)))*19.,select(-1.95,1.95,h21(vec2f(id,5.3))>.5));let rs=vec2f(1.6+4.2*h21(vec2f(id,9.1)),1.05+.75*h21(vec2f(id,1.9)));let d=q-rc+vec2f(.012*sin(q.y*1.9),.008*sin(q.x*1.1)+.012*c2.x);
  // the younger ones are nearly black, the old ones paler than the road, and neither shares its tracks and cracks
  let in_=boxOf(d,rs,e);let ed=boxOf(d,rs+.022,e)-boxOf(d,rs-.012,e);let v=fract(h21(vec2f(id,4.7))*7.31);let t=select(.40+.42*v,1.12+.18*v,v>.70);a=mix(a,base*t*(1.+.14*c1.x+.10*c2.z)*(1.-.12*trk),in_);a=mix(a,vec3f(.036,.035,.034),sat(ed)*sat(.66+.5*c2.x+.4*c2.z));o.k=mix(o.k,1.,in_);whole=1.-in_;}
 // cracks: long ones and joints across the road, both sealed with tar in a wide dark band that wanders, and in a few places crazed asphalt where the wheels have run
 let sw_=sin(q.x*.037+1.3)+.7*sin(q.x*.091+.4);let on=whole*max(smoothstep(.30,.60,sw_),smoothstep(-.62,-.90,sw_));if(on>0.){let w=vec4f(.049,.117,.53,1.37)*q.x+vec4f(.7,2.1,0.,1.);let y=sign(sw_)*dot(sin(w),vec4f(1.25,.8,.15,.05));let sl=sign(sw_)*dot(cos(w),vec4f(.0613,.0936,.0795,.0685));let d=q.y-y;
  if(abs(d)<.3+e.y+.2*abs(ms.x)){let jg=gn(6,vec2f(q.x/4.6,.13),vec2f((abs(gx.x)+abs(gy.x)+abs(ms.x)+.16)/4.6,0.),vec2f(0.));let t=stripe(d+.040*jg.x+.02*jg.z,.023+.012*jg.z,e.y+.5*abs(ms.y-sl*ms.x))*on;a=mix(a,vec3f(.030,.029,.028),t*.90);o.k=mix(o.k,1.5,t);}}
 {let t=stripe((fract(q.x/13.7+.012*sin(q.y*1.7)+.004*sin(q.y*5.3+q.x*.1)+.002*c2.x)-.5)*13.7,.024+.010*c2.z,e.x)*whole;if(t>0.){let v=gn(6,vec2f(q.y/11.+.2,q.x/83.),vec2f(.125,0.),vec2f(0.,.125)).z;a=mix(a,vec3f(.030,.029,.028),t*.88*smoothstep(-.1,.3,v+.3*sin(q.x*.21)));}} // looked up coarsely, so that a joint is there over a whole lane or not at all
 // the shutter draws them out with the stones: they are looked up at four places along the movement
 let cz=whole*smoothstep(.34,.52,c1.z*.8+c2.z*.30+.20*trk)*smoothstep(.022,.007,px.y);if(cz>0.){var k=0.;let n=select(1,4,abs(ms.x)>px.x*.5+.008);for(var i=0;i<n;i++){let c=gn(6,(q+ms*((f32(i)+j)/f32(n)-.5)).yx/4.2,gx.yx/4.2,gy.yx/4.2).y*.032+.032;k+=1.-smoothstep(.0015,.0045+px.y*.55,c);}a*=1.-.62*cz*k/f32(n);}
 // dust the wind has left along the edge
 let du=smoothstep(2.75,3.85,ay+.55*c2.x+.5*c1.x)*.60;a=mix(a,vec3f(.262,.232,.190)*mix(vec3f(1.),det,.6),du);
 // paint: tyres and sun have worn it thin, the stones come through
 let yl=stripe(q.y,.084,e.y);let wl=stripe(ay-3.38,.055,e.y);if(yl+wl>0.){let w=sat(.90-.30*smoothstep(-.1,.6,c2.x+.6*c1.z)-1.1*max(det.g-1.05,0.)-.30*max(h,0.)-.45*smoothstep(.25,.6,c2.z));let k=max(yl,wl)*w;
  let pigment=mix(vec3f(.65,.646,.614),vec3f(.96,.52,.036),yl);
  a=mix(a,pigment*(.86+.14*det.g)*(1.+.12*c2.x),k);o.p=k;}
 // the finish: four rows of checks from line to line
 if(abs(q.x-(LINE+.9))<1.3){var ck=0.;for(var i=0;i<4;i++){let b=vec2f((q.x+ms.x*(f32(i)-1.5)*.25-LINE)/.45,(q.y+3.38)/.4507);ck+=.25*step(0.,b.x)*step(b.x,4.)*select(-1.,1.,fract(floor(b.x)*.5+floor(b.y)*.5)<.5);}let k=stripe(q.y,3.38,e.y)*(.86+.2*c2.x);a=mix(a,vec3f(.58,.57,.53)*(.8+.2*det.g),max(ck,0.)*k);a=mix(a,vec3f(.022),max(-ck,0.)*k);}
 // the edge: broken asphalt, gravel and blown sand
 if(ay>2.5){let b1=gn(6,vec2f(q.y/7.+sd*.2,q.x/8.3),gm.yx/vec2f(7.,8.3),gy.yx/vec2f(7.,8.3));let b2=gn(6,vec2f(q.y/2.1,q.x/2.6+.3),gm.yx/2.3,gy.yx/2.3);let cut=.26*b1.x+.17*b1.z+.09*b2.x+.33*smoothstep(.15,.65,b1.z);let rim=smoothstep(3.76,4.03,ay+.10*(cut+.1));let eg=ay-3.84+cut+.75*rim;
  if(eg>-.6){let ga=gm.yx/1.5;let t5=gd(5,q.yx/1.5,ga,gy.yx/1.5);let l5=max(lum3(t5),.01);let g=smoothstep(-.34-e.y-1.1*abs(ms.x),.02+e.y+1.1*abs(ms.x),eg+(l5-.25)*.8);
   // single stones have rolled in from there, and the asphalt breaks off in a dark lip
   let grit=smoothstep(.17,.34,l5)*smoothstep(-.60,-.12,eg+.30*b2.z);a=mix(a,t5*min(1.,.40/l5)*vec3f(1.05,.95,.82),grit*.75);a*=1.-.28*smoothstep(-.40,-.20,eg)*(1.-g);
   var gr=mix(t5*min(1.,.42/l5)*vec3f(.80,.70,.58),vec3f(.250,.226,.190)*(.72+1.7*l5),.80*(1.-rim)); // what lies on the asphalt is dry dust and grit, paler than the earth it comes from
   let gt=t5*min(1.,.20/l5);gr=mix(gr,mix(vec3f(lum3(gt)),gt,.56)*vec3f(1.55,1.36,1.10),rim*.9);a=mix(a,gr,g);o.k*=1.-.8*g;o.p*=1.-g;}}
 o.a=a;return o;}
@fragment fn fsRoad(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let N0=normalize(o.n);let hd=normalize(o.a.zw);let fw=vec3f(hd,-dot(N0.xy,hd)/N0.z);let rt=vec3f(hd.y,-hd.x,0.);near_(o.a.x*.05,noiseT(o.p.xy+17.));let L=F.sun.xyz;
 let M=drift(o.w,N0,o.c)*mix(.34,.92,smoothstep(1.6,6.5,length(o.w.xy-F.rm[3].xy)));let ms=vec2f(dot(M,fw),dot(M,rt));let su=o.a.xy;let gx=dpdx(su)*F.cF.w;let gy=dpdy(su)*F.cF.w;let j=noiseT(o.p.xy);
 let ml=length(ms);let px=max(abs(gx),abs(gy));let e=px*.55+abs(ms)*.5+1e-4;let foot=max(px.x,px.y);
 // the stones. at speed they come from a picture that already is drawn out along the road, as long as the shutter stays open: one look at it gives lines without gaps or grain. standing still they lie there sharp. in between one gives way to the other
 let still=1.-smoothstep(.025,.085,ml);let fast=smoothstep(.09,.22,ml);let us=vec2f(2.1,51.2);let st=gd(6,su.yx/us,gx.yx/us,gy.yx/us);var det=vec3f(1.+(mix(st.r,st.g,fast)-.5)*.80);var rel=vec2f(0.);var h=0.;var gl=st.b*10.;
 if(still>0.){let dir=select(vec2f(1.,0.),ms/max(ml,1e-6),ml>1e-4);let cr=vec2f(-dir.y,dir.x);let ga=dir.yx*max(max(abs(dot(gx,dir)),abs(dot(gy,dir))),ml)/2.1;let gb=cr.yx*max(abs(dot(gx,cr)),abs(dot(gy,cr)))/2.1;let t=gd(0,su.yx/2.1,ga,gb)/.16;let k=gn(0,su.yx/2.1,ga,gb);det=mix(det,t,still);rel=k.xy*still;h=k.z*still;gl=mix(gl,t.g*t.g*t.g*.7,still);}
 let m=roadAt(su,e,ms,gx,gy,det,h,j);let E=F.sunE.rgb;let lh=vec3f(L.xy/length(L.xy),0.);let rl=dot(rt*rel.x+fw*rel.y,lh)*(1.-.7*m.p);
 // the sun: shade is looked up along the movement as well
 let hF=edgeF(o.w+M*(j-.5),N0,j);var hN=vec3f(0.);var fine_=false;var sh=0.;let n=select(1,2,ml>foot*.6);
 for(var i=0;i<n;i++){let Sp=o.w+M*((f32(i)+j)/f32(n)-.5);let j2=fract(j+f32(i)*.618);var s=1.;s=shadowF(Sp,N0,j2,2,o.l.w,hF);if(s>0.){if(!fine_){hN=edgeN(o.w+M*(j-.5),N0,j);fine_=true;}s*=shadowN(Sp,N0,j2,3,hN)*carS(Sp);}sh+=s;}
 sh/=f32(n);var sr=1.;if(sh>0.){sr=shadowR(o.w,N0,o.p.xy).x;sh*=sr*bodS(o.w)*looS(o.w+M*(j-.5));}
 // its path on the road: a strip toward it that ends well before the camera. dry stone shines grain by grain, so the strip is made of the few stones that face the sun, and speed draws each into a line. against the light the stones turn their shaded sides to the camera
 // sky light, dimmed under and beside the riders by their own bodies
 var ao=under(o.w,N0);let press=pressed(ao);
 var c=vec3f(0.);if(sh>0.){let vh=-V.xy/max(length(V.xy),1e-4);let to=clamp(dot(vh,lh.xy),-1.,1.);let az=acos(to);let path=(.04+.96*exp(-sq(az/.145)))*(.09+1.3*exp(-V.z*12.));
  c=(m.a/PI*sat(dot(N0,L))*(1.-.24*to)*clamp(1.+3.*rl,.15,2.5)*E+m.k*sunSpec(N0,V,L,.58,vec3f(.045))*mix(E,vec3f(lum3(E)),.40)*path*1.30*mix(1.,gl,mix(.12,.32,smoothstep(.022,.007,px.y)))*mix(1.,.30,smoothstep(120.,180.,distance(F.cam.xyz,o.w))))*sh;}
 // in the sun his lit side throws back most of the sky light he takes: sunny road beside him stays grey instead of turning amber
 c*=press;ao=mix(ao,1.,.72*min(sh,1.)*press);let tw=touch_;c*=tw;ao*=tw*carAO(o.w)*looAO(o.w,N0);
 // in shade the stones still show, because the sky is brightest on the sun's side. what the sky gives the road is taken half as blue as it is, in the sun as in the shade, because the sunny ground around gives light as well. beside the road the shade is as warm as on the ground it runs into
 let dark=1.-min(sh,1.);let wm=smoothstep(2.9,4.0,abs(su.y))*dark*smoothstep(110.,40.,distance(F.cam.xyz,o.w));let dk=smoothstep(.55,1.,dark);let big=dk*(1.-o.l.w);let ye=m.p*smoothstep(.3,.7,1.-m.a.b/max(m.a.r,1e-3))*dk;let sk=mix(o.l.rgb,lum3(o.l.rgb)*mix(vec3f(1.05,.99,.95),mix(vec3f(1.12,.965,.93),vec3f(1.17,.945,.90),ye),max(big,ye)),mix(.45+.17*big,.85,ye))*(1.+.50*big);let am=clamp(1.+1.5*rl*dark,.55,1.6)*mix(vec3f(1.),vec3f(1.34,1.06,.70),wm)*m.a*mix(vec3f(1.),det,.35*dark)*sk*ao;c+=am;
 let ev=envR(normalize(reflect(-V,N0)+vec3f(0.,0.,.10)),.62)*envB(vec3f(.04),.62,max(dot(N0,V),.02))*ao*.45*m.k;c+=ev;
 // The crown dries first. Only hollows at the verge retain a shallow film.
 let verge=smoothstep(1.65,3.52,abs(su.y))*(1.-smoothstep(3.55,3.83,abs(su.y)));
 let pools=fb2(su*vec2f(.42,1.45)+2.7)+.14*vn2(su*3.2);
 let wet=smoothstep(.54,.71,pools+.29*verge-.07)*(1.-.88*m.p);
 let film=wet*verge*(1.-smoothstep(.05,.35,foot));
 let reflection=reflect(-V,normalize(N0+.15*(fw*rel.y+rt*rel.x)));
 let fres=.024+.76*pow(1.-sat(dot(N0,V)),5.);
 let reflected=envR(reflection,mix(.43,.14,film));
 c=c*(1.-.32*wet)+ao*wet*fres*(.25+.66*film)*reflected;
 c+=sh*film*min(vec3f(.56),sunSpec(N0,V,L,.32,vec3f(.025))*E)*.48;
 var fo:FO;fo.v=vel(o,0.,shr(am+ev,c)*sat(distance(o.w,F.rm[3].xyz)*.7-.6));fo.c=vec4f(fog(c,o.w),1.);return fo;}
@fragment fn fsTerr(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);near_(o.a.x*.05,.5);let L=F.sun.xyz;let G=normalize(o.n);var N=G;let ru=vec2f(o.a.x,o.a.z);let P1=o.w;let vv=vel(o,1.,0.);
 // smear the texture along the direction of travel as well, so the speed blur stays smooth
 let mvs=length(F.cam.xyz-F.camP.xyz)*F.t.z;let bl=mvs*sat(length(vv.xy)*F.res.x*F.t.z/40.);
 // the ground is laid out along the road and up the slope. round a tight bend that draws it out on the outside and squeezes it on the inside: where it does, it lies by the map instead
 let ax=dpdx(o.a.xy);let ay=dpdy(o.a.xy);let px=dpdx(P1.xy);let py=dpdy(P1.xy);let gx=dpdx(ru)*F.cF.w;let gy=dpdy(ru)*F.cF.w;let det=ax.x*ay.y-ay.x*ax.y;let ex=select(length(px*ay.y-py*ax.y)/abs(det),1.,abs(det)<1e-12);let mapped=smoothstep(1.22,1.6,max(ex,1./max(ex,.05)))>noiseT(o.p.xy+29.);
 var uv=ru;var ga=vec2f(max(max(abs(gx.x),abs(gy.x)),bl*.22),0.);var gb=vec2f(0.,max(abs(gx.y),abs(gy.y)));let d=abs(o.a.y)-4.1;
 if(mapped){uv=P1.xy;let go=F.cam.xy-F.camP.xy;let t=select(vec2f(1.,0.),go/max(length(go),1e-6),length(go)>1e-4);let n=vec2f(-t.y,t.x);ga=t*max(max(abs(dot(px,t)),abs(dot(py,t)))*F.cF.w,bl*.22);gb=n*max(abs(dot(px,n)),abs(dot(py,n)))*F.cF.w;}
 // a face too steep for either is papered from the side
  let gz=max(abs(dpdx(P1.z)),abs(dpdy(P1.z)))*F.cF.w;if(smoothstep(.66,.50,G.z)>noiseT(o.p.xy+61.)){uv=vec2f(ru.x,P1.z*1.1);ga=vec2f(max(max(abs(gx.x),abs(gy.x)),bl*.22),0.);gb=vec2f(0.,gz*1.1);}
  let wide=length(ga);
 let n1=fb2(uv*vec2f(.55,.85)+30.);let n2=fb2(uv*1.9+3.);let nz=fb2(uv*.35);
 // what lies here: gravel by the road, then thatch and stony soil, bare rock where it is steep and nowhere else: laid on flat ground its layers look like grained wood
 let rk=smoothstep(.40,.62,(1.-N.z)*1.1+(nz-.45)*1.3)*step(0.,o.a.y)*smoothstep(.10,.24,1.-G.z)*smoothstep(.7,1.7,d+(n2-.5)*1.4);let gv=(1.-smoothstep(.25,1.5,d+(n2-.5)*1.7))*(1.-rk);let st=smoothstep(.36,.54,n1+.10*(n2-.5))*(1.-gv)*(1.-rk);let so=max(1.-rk-gv-st,0.);
 var alb=vec3f(0.);var nn=vec3f(0.);var w=0.;
 if(gv>.02){let gu=uv/1.5+vec2f(0.,.52);var t=gd(5,gu,ga/1.5,gb/1.5);t*=min(1.,.20/max(lum3(t),.01));let k=gv*(.25+1.5*lum3(t));alb+=t*mix(vec3f(1.95,1.76,1.52),vec3f(1.15,1.02,.86),smoothstep(.35,.65,n2))*k;nn+=gn(5,gu,ga/1.5,gb/1.5)*k;w+=k;} // shifted, so that along the rim lies its fine gravel and not its slabs
 if(st>.02){let t=gd(3,uv/1.7,ga/1.7,gb/1.7);let k=st*(.25+1.5*lum3(t));alb+=t*mix(vec3f(1.30,1.23,1.14),vec3f(1.05,1.08,.93),smoothstep(.52,.80,vn2(P1.xy*.071+vec2f(41.,7.)))*.7)*(.62+.44*n2)*k;nn+=gn(3,uv/1.7,ga/1.7,gb/1.7)*k;w+=k;}
 if(so>.02){let t=gd(1,uv/2.4,ga/2.4,gb/2.4);let k=so*(.25+1.5*lum3(t));alb+=t*vec3f(1.12,1.10,1.06)*(.75+.5*nz)*k;nn+=gn(1,uv/2.4,ga/2.4,gb/2.4)*k;w+=k;}
 if(rk>.02){let t=gd(2,uv/3.7+.3,ga/3.7,gb/3.7);let k=rk*(.25+1.5*lum3(t));alb+=mix(vec3f(lum3(t)),t,.42)*vec3f(1.10,1.,.88)*k;nn+=gn(2,uv/3.7+.3,ga/3.7,gb/3.7)*k;w+=k;}
 alb/=w;nn/=w;alb=mix(vec3f(lum3(alb))*vec3f(1.06,1.,.88),alb,.28);
 let stp=smoothstep(.05,.26,1.-N.z)*(1.-gv)*step(0.,o.a.y)*smoothstep(.5,1.9,d+(n2-.5)*1.2);if(stp>.01){let q=vec2f(ru.x+.55*fb2(ru*.45),ru.y);let r0=vn2(q*vec2f(1.7,.20))+.5*vn2(q*vec2f(4.3,.42)+9.);let r1=vn2((q+vec2f(.05,0.))*vec2f(1.7,.20))+.5*vn2((q+vec2f(.05,0.))*vec2f(4.3,.42)+9.);alb*=mix(1.,.62+.55*r0,stp*.8);let t0=normalize(vec3f(-N.y,N.x,0.)+vec3f(1e-4));N=normalize(N+t0*(r1-r0)*3.4*stp*exp(-max(wide-.05,0.)*3.)*smoothstep(3.,22.,distance(F.cam.xyz,P1)));}
 if(stp>.01){let q=vec2f(uv.x+.8*fb2(uv*.31+7.),P1.z*2.1);let ly=vn2(vec2f(q.x*.11,q.y*1.9))*.6+vn2(vec2f(q.x*.35,q.y*5.3)+4.)*.4;alb=mix(alb,mix(vec3f(lum3(alb)),alb,.62)*vec3f(.86,.83,.80),stp*.8)*mix(1.,.60+.72*ly,stp*.75*smoothstep(.13,.34,1.-G.z));
  let far_=smoothstep(.55,.10,wide);let c0=uv*vec2f(1.35,1.75);let ci=floor(c0);var bd=9.;var br=vec2f(0.);var bi=0.;if(far_>0.){let wb=.18*vec2f(vn2(c0*5.)-.5,vn2(c0*5.+9.)-.5);for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let c=ci+vec2f(f32(x),f32(y));let h=h21(c+13.);if(h<.45){continue;}let ce=c+.25+.5*vec2f(h21(c+3.),h21(c+8.));let e=(c0-ce)*vec2f(1.,1.25)/(.12+.26*fract(h*7.7));let d=length(e+wb);if(d<bd){bd=d;br=e;bi=h;}}}}
  let k=(1.-smoothstep(.86,1.02,bd))*stp*far_;if(bd<1.35){alb*=1.-.42*(1.-smoothstep(1.,1.35,bd))*(1.-k)*stp*far_;}if(k>.01){let t4=gd(4,uv/1.3,ga/1.3,gb/1.3);alb=mix(alb,mix(vec3f(.205,.190,.172),vec3f(.120,.108,.098),fract(bi*17.))*clamp(lum3(t4)/.157,.4,1.8),k);nn+=vec3f(gn(4,uv/1.3,ga/1.3,gb/1.3).xy*1.4+br*.95*bd,0.)*k;}}
 // steep ground is broken rock at the size of an outcrop, so it does not turn smooth from afar: one scan laid down large, its dark cracks and its relief
 let ou=sat(max(stp*1.25-.12,rk))*step(0.,o.a.y);if(ou>.02){let m=vec2f(11.3,8.1);let q=uv/m+vec2f(.17+.05*n1,.31);let t=pow(lum3(gd(4,q,ga/m,gb/m))/.157,1.35);let k=gn(4,q,ga/m,gb/m);let m2=vec2f(4.1,3.1);let t2=lum3(gd(2,uv/m2+.6,ga/m2,gb/m2))/.111;let k2=gn(2,uv/m2+.6,ga/m2,gb/m2);
  alb*=mix(1.,clamp(t*mix(1.,t2,.6),.30,1.6)*.80,ou*.9);nn+=vec3f(k.xy*1.5+k2.xy*.8,0.)*ou;}
 // right before the camera the same earth lies once more, four times finer: crumbs and cracks where the big picture has run out of dots
 let fine=smoothstep(24.,5.,distance(F.cam.xyz,P1))*smoothstep(.04,.012,wide);if(fine>.01){let gr=n2+.30*(noiseT(o.p.xy+5.)-.5)>.52;let l=select(1,5,gr);let m=select(vec2f(.61,.57),vec2f(.83,.79),gr);let q=uv/m+vec2f(.31*n1,.43);let t=lum3(gd(l,q,ga/m,gb/m))/select(.215,.150,gr);alb*=mix(1.,clamp(t,.38,2.1),fine);nn+=vec3f(gn(l,q,ga/m,gb/m).xy*1.25*fine,0.);}
 // the outer slope below the road as it is seen across a bend; somebody who falls down it has real plants round him and sees it from so near that painted brush would look like holes torn in the slope (sunE.w: how far down he is). under the rim a strip of broken earth, then dry grass in patches, brush that stands up out of it with its shadow on the ground, and pale stones between. laid out along the road and down the slope, so nothing is drawn out on the steep parts
 var bs=0.;var bn=vec3f(0.);let bx=dpdx(P1);let by=dpdy(P1);let ux=dpdx(ru);let uy=dpdy(ru);let ba=smoothstep(1.6,3.6,d+(n2-.5)*2.2)*step(o.a.y,0.)*smoothstep(.05,.17,1.-G.z)*smoothstep(38.,75.,distance(F.cam.xyz,P1));if(ba>.01){let pw=distance(F.cam.xyz,P1)*F.cR.w*F.cF.w;let sg=select(-1.,1.,ux.x*uy.y-uy.x*ux.y>0.);let ta=normalize((bx*uy.y-by*ux.y)*sg+vec3f(1e-7));let tb=normalize((by*ux.x-bx*uy.x)*sg+vec3f(1e-7));
  let hw=vn2(ru*.085+11.)*.62+n2*.38;let ed=1.-smoothstep(1.2,2.6,d-1.8-2.6*vn2(vec2f(ru.x*.42,3.))+(n2-.5)*2.);let gs=smoothstep(.34,.56,hw+.30*(vn2(ru*.8+5.)-.5)-.25*smoothstep(.45,.75,1.-G.z))*(1.-ed);let fd=smoothstep(.55,.14,pw);  let tu=mix(.5,vn2(ru*vec2f(1.5,.95))*.55+vn2(ru*vec2f(3.9,2.3)+7.)*.45,fd);alb=mix(alb,vec3f(.318,.232,.112)*(.42+1.15*tu)*(.75+.5*n1),gs*ba*.82);alb=mix(alb,alb*vec3f(.72,.60,.50),ed*ba*.8);
  let to=-normalize(vec2f(dot(L,ta),dot(L,tb))+vec2f(1e-4));let ey=-normalize(vec2f(dot(V,ta),dot(V,tb))+vec2f(1e-4));let st=clamp(1./max(dot(G,V),.05),1.,2.4);let wb=ru+(n2-.5)*.9;let th=smoothstep(.30,.68,vn2(ru*.055+31.)*.6+n1*.4);
  let ey3=vec2f(0.,select(-1.,1.,ey.y>0.));let bd_=ba*(1.-F.sunE.w);let c1=scrub(wb/3.1,(.10+.58*th)*bd_,to,ey,st,pw/3.6)*smoothstep(1.4,.6,pw);let c2=scrub(wb/7.3+4.,.58*th*bd_,to,ey,st,pw/8.5);let c3=scrub(ru/1.7+9.,(.03+.26*sat(1.-gs))*bd_,to,ey3,1.,pw/1.9)*smoothstep(.7,.25,pw);
  bs=max(max(c1.y,c2.y),c3.y*.8);alb=mix(alb,vec3f(.250,.205,.150)*(.7+.6*n2),c3.x*.9);bn+=(ta*(c3.z*ey3.y+c3.w*ey3.x)+tb*(c3.w*ey3.y-c3.z*ey3.x))*.6*c3.x;
  var cr=c1;if(c2.x>c1.x){cr=c2;}alb=mix(alb,mix(vec3f(.070,.076,.033),vec3f(.140,.110,.053),vn2(ru*.21+3.))*(.40+1.2*mix(.5,vn2(ru*3.1+P1.z),fd)),cr.x*.90);bs*=1.-cr.x;bn=mix(bn,(ta*(cr.z*ey.y+cr.w*ey.x)+tb*(cr.w*ey.y-cr.z*ey.x))*.75+vec3f(0.,0.,.35),cr.x);}
 let T=select(normalize(vec3f(-N.y,N.x,0.)+vec3f(1e-4)),normalize(vec3f(1.,0.,0.)-N*N.x),mapped);let B=cross(N,T);N=normalize(N*max(nn.z,.2)+(T*nn.x+B*nn.y)*1.35+bn);
 alb=mix(alb,lum3(alb)*mix(vec3f(.36,.68,.17),vec3f(.71,.83,.31),vn2(P1.xy*.24)),smoothstep(.46,.9,G.z)*.88);
 let sh=shadowW(P1,G,noiseT(o.p.xy),8,o.l.w)*carS(P1)*looS(P1);let un=under(P1,G);let sr=shadowR(P1,N,o.p.xy).x*bodS(P1)*pressed(un);let E=F.sunE.rgb;var c=alb/PI*E*sat(dot(N,L))*sh*sr*(1.-.85*bs);let oc=(.55+.45*nn.z)*mix(un,1.,.72*sh*sr)*looAO(P1,G)*(1.-.40*bs);let li=lift(o.l.rgb,P1);let am=alb*mix(vec3f(lum3(li))*vec3f(1.05,1.,.92),li,.35)*oc*mix(vec3f(1.),mix(vec3f(1.40,1.01,.74),vec3f(1.16,1.,.84),gv),(1.-sh*sr)*smoothstep(110.,40.,distance(F.cam.xyz,P1)));let nv=clamp(dot(N,V),.04,1.);let ev=envR(reflect(-V,N),.88)*envB(vec3f(.035),.88,nv)*sat(lum3(o.l.rgb)/up0())*oc*.8;c+=am+ev; // dry soil and stones throw back a little sky as well, else the shade beside a shining road is black
 var fo:FO;fo.c=vec4f(fog(c,P1),1.);fo.v=vec4f(vv.xy,vv.z*(1.-.5*close(P1)),shr(am+ev,c));return fo;}
const SW3=vec2f(0.7431,-0.6691);const SW1=vec2f(0.8988,-0.4384);const SW2=vec2f(0.5150,-0.8572);
// rocks that stand in the sea: middle, radius, height (written in from world.json). 1 = nothing in the way in that direction
const NSTK=0;const STK=array<vec4f,1>(vec4f(0.));const STKB=vec4f(0.); //STACKS
fn past_(P:vec2f,dir:vec3f,w:f32)->f32{let n=max(length(dir.xy),1e-4);let h=dir.xy/n;let e=dir.z/n;var c=1.;for(var i=0;i<NSTK;i++){let k=STK[i];let q=k.xy-P;let t=dot(q,h);if(t<0.){continue;}let l=abs(dot(q,vec2f(-h.y,h.x)))-k.z;let a=w*t*.35+1.;let b=w*t+1.;if(l<a&&t*e-k.w<b){c*=1.-(1.-smoothstep(-a,a,l))*(1.-smoothstep(-b,b,t*e-k.w));}}return c;}
// whitecaps: every cell of the sea breaks once in a few seconds if the wind there is strong enough. a cap comes up fast, runs a little way with its wave and thins out behind it. one too small for the pixel keeps its share of white
fn caps(P:vec2f,cell:vec2f,sz:vec2f,g:f32,t:f32,f:vec2f,lace:f32,seed:f32)->f32{let q=vec2f(dot(P,SW1),dot(P,vec2f(-SW1.y,SW1.x)))/cell;let far=max(smoothstep(.22,.5,f.x/cell.x),smoothstep(.22,.5,f.y/cell.y));let pr=clamp((g-.56)*.62,.008,.6);var c=0.;
 if(far<1.){let i=floor(q-.5);for(var a=0;a<2;a++){for(var b=0;b<2;b++){let j=i+vec2f(f32(a),f32(b));let r0=h21(j+seed);let life=t/(6.+4.*r0)+r0*7.;let k=floor(life);let u=life-k;let r1=h21(j*1.7+k*3.1+seed+5.);if(r1>pr){continue;}
   let r2=h21(j+k*7.3+seed+11.);let r3=h21(j*2.3+k*1.9+seed+23.);let at=j+.5+(vec2f(r2,r3)-.5)*vec2f(.44,.40);var d=(q-at)*cell;d.x-=1.7*sz.x*(1.-exp(-u*5.))+(r1-.3)*d.y*.3-d.y*d.y*.018/sz.x;let z=sz*(.55+.9*r3)*vec2f(1.+1.6*u,1.);let w=sqrt(z*z+f*f*.36);let env_=smoothstep(0.,.07,u)*pow(1.-smoothstep(.12,.95,u),1.5);let e=min(exp(-dot(d/w,d/w)*1.3)*1.7*z.x*z.y/(w.x*w.y),1.);
   let near=1.-smoothstep(.25,1.2,max(f.x/z.x,f.y/z.y));c+=env_*mix(e,smoothstep(.18+.42*u,.62+.2*u,e*(.35+1.15*lace)),near);}}}
 return mix(c,pr*.36*sz.x*sz.y*3./(cell.x*cell.y),far);}
// the open sea. waves are one tile of real sea spectrum laid down at three sizes; what a pixel is too coarse to show becomes roughness
@fragment fn fsSea(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;near_(F.brd.x,.5);let d=distance(F.cam.xyz,o.w);let P=o.w.xy;let t=F.t.x;var fo:FO;
 let u1=(P+vec2f(5.5,-3.1)*t)/410.;let u2=(rot2(.7)*P+vec2f(-1.9,3.4)*t)/97.;let u3=(rot2(-1.1)*P+vec2f(1.3,1.6)*t)/23.;
 let a=textureSampleBias(tGN,sW,u1,7,F.pF.w).rgb*2.-1.;let b=textureSampleBias(tGN,sW,u2,7,F.pF.w).rgb*2.-1.;let e=textureSampleBias(tGN,sW,u3,7,F.pF.w).rgb*2.-1.;
 let g1=length(fwidth(u1))*1024.*F.cF.w;let g2=length(fwidth(u2))*1024.*F.cF.w;let g3=length(fwidth(u3))*1024.*F.cF.w;let lost=vec3f(smoothstep(1.,90.,g1),smoothstep(1.,60.,g2),smoothstep(1.,40.,g3));
 let gust=.42+.95*smoothstep(.22,.80,fb2(P*.0011+vec2f(t*.004,0.)))+.16*(vn2(P*vec2f(.011,.006)+vec2f(t*.03,0.))-.5);let sl=(a.xy*.30+(b.xy*rot2(.7))*.26+(e.xy*rot2(-1.1))*.22)*gust;
 // the long swell from far out, in sets that rise and die away: two trains a little across each other. where a wave is narrower than a pixel only its roughness is left
 let q1=vn2(P*.0034+vec2f(t*.006,0.));let q2=vn2(P*.0105+vec2f(3.,t*.012));let sw0=3.4*q1+2.1*q2;let sa=dot(P,SW1)*.0698+sw0;let sb=dot(P,SW2)*.1083-sw0*1.4;let set1=smoothstep(.25,.80,q1*.55+q2*.45);let set2=smoothstep(.30,.80,(1.-q1)*.5+q2*.5);let ka=1.-smoothstep(.5,2.4,fwidth(sa)*F.cF.w);let kb=1.-smoothstep(.5,2.4,fwidth(sb)*F.cF.w);
 let ha=sin(sa-t*.83);let hb_=sin(sb-t*1.03);let sc=dot(P,SW3)*.235+sw0*2.1+1.6*vn2(P*.031);let kc=1.-smoothstep(.5,2.4,fwidth(sc)*F.cF.w);let set3=smoothstep(.25,.75,vn2(P*.0062+vec2f(-t*.02,9.)));let ct=cos(sc-t*1.52);
 let swl=SW1*cos(sa-t*.83)*(.010+.064*set1)*ka+SW2*cos(sb-t*1.03)*(.006+.044*set2)*kb+SW3*ct*(.012+.050*set3)*(.72+.28*ct)*kc;let up_=ha*set1*.6*ka+hb_*set2*.4*kb;
 var N=normalize(vec3f(-sl-swl,1.));
 let ms=(.0040+.010*lost.x+.012*lost.y+.012*lost.z)*gust*gust;let nv=clamp(dot(N,V),.03,1.);let R0=reflect(-V,N);let rf=sqrt(sqrt(ms*2.));
 // seen this flat, the far waves show mostly their near faces: tilt the mirror up with roughness
 let R=normalize(vec3f(R0.xy,abs(R0.z)+1.25*sqrt(ms)+.03));let fr=.02+.98*pow(1.-max(nv,sqrt(ms)*.55),5.);
 // the shore map counts as land some ground beside the rock that lies under water. from the road one never looks there; to somebody who has fallen down the bank it is water, not a sheet of foam. from high on the bank the water seen beyond a sunlit slope would be black: there it is lifted
 let su=(P-1500.)/8000.+.5;let dp0=select(200.,textureSampleLevel(tGN,sW,su,8,0.).r*200.,all(abs(su-.5)<vec2f(.495)));let dp=mix(dp0,max(dp0,9.),F.sunE.w*smoothstep(3.,.4,dp0));// Attenuate warm sediment colour first as the path through the water grows.
 let optical=dp/max(.46,sqrt(.435+.565*nv*nv));
 let bed=vec3f(.108,.155,.088)*(.72+.56*vn2(P*.036+e.xy*.2));
 let deep=vec3f(.003,.032,.052)+bed*exp(-optical*vec3f(.34,.132,.096));let body=deep*(env(vec3f(0.,0.,1.),0)*1.25+E*L.z*.8)+vec3f(.004,.020,.016)*E*sat(a.z*.5+.1)*pow(sat(dot(-V,L)*.5+.5),4.)*.35;
 let f0=fwidth(P);let fq=vec2f(abs(SW1.x)*f0.x+abs(SW1.y)*f0.y,abs(SW1.y)*f0.x+abs(SW1.x)*f0.y)*F.cF.w;
 // the rocks out there stand mirrored in the swell, drawn out toward the eye, and keep the sun off a long strip of water
 var mir=1.;var sunny=1.;if(NSTK>0&&all(P>STKB.xy)&&all(P<STKB.zw)){mir=past_(P,R,.10);sunny=past_(P,L,.012);}
 let sk_=mix(vec3f(.030,.031,.034),sky(R),mix(1.,mir,.86));var c=mix(body,mix(sk_,vec3f(lum3(sk_)),.30)*vec3f(.76,.86,.86),fr)+sunSpec(N,V,L,rf,vec3f(.02))*E*o.l.w*.9*sunny;c*=1.+1.6*F.sunE.w*smoothstep(.02,.2,V.z);
 // foam: caps on the highest waves where it gusts, and lines of surf that run in to the shore
 var lc=fb2(P*.42+e.xy*.6);if(d<900.){let l2=fb2(P*1.7+e.xy*1.5+b.xy);lc=mix(lc,sat((lc*.45+l2*.75-.60)*2.1+.42),smoothstep(900.,350.,d));} // torn into strands and holes, or from the slope above they look like lily pads
 let Pc=P+e.xy*2.2+b.xy*3.;let cap=min(caps(Pc,vec2f(38.,46.),vec2f(2.4,9.),gust,t,fq,lc,0.)+caps(Pc,vec2f(17.,21.),vec2f(1.,3.1),gust,t,fq,lc,40.),1.);let far=sat(d/2600.);var ln=0.;
 if(dp<34.){let wsh=dp*mix(.53,.34,far)+t*.72+3.4*vn2(P*.012)+1.3*vn2(P*.041+7.);ln=pow(sat(sin(wsh)*.5+.5),mix(5.,2.6,far))*smoothstep(9.+21.*far,1.,dp)*(.55+.75*smoothstep(.30,.62,vn2(P*.0085+t*.01)))+smoothstep(2.6+15.*far*(.25+1.3*vn2(P*.013)),.2,dp);if(NSTK>0&&all(P>STKB.xy)&&all(P<STKB.zw)){ln*=.03+1.2*smoothstep(.50,.70,vn2(P*.045+vec2f(t*.05,3.))*.6+vn2(P*.17-vec2f(t*.09))*.4);}} // round a rock the surf breaks here and there, not on every side
 // A second broken line lingers behind each running breaker.
 let recede=sin(dp*.59+t*.72+2.6*vn2(P*.028));
 let wash=smoothstep(.36,.93,recede)*smoothstep(19.,1.,dp)*(.20+.34*lc);
 ln=sat(ln+wash);
 var foam=0.;if(ln+cap>.004){let lace=fb2(P*.09+a.xy*2.);foam=sat(cap+sat(ln*1.5)*smoothstep(.30-.22*far,.62-.18*far,lace+.22*ln));}
 let fa=vec3f(.76,.79,.80);c=mix(c,fa/PI*mix(E,vec3f(lum3(E)),.55)*(sat(L.z)*.9+.17+.30*pow(sat(dot(-V,L)),4.))*o.l.w*sunny+fa*env(vec3f(0.,0.,1.),0)*.9,foam*.92);
 fo.v=vel(o,1.,0.);fo.c=vec4f(mix(c,fog(c,o.w),mix(.50,.86,smoothstep(5000.,16000.,d))),1.);return fo;}
// the mountains along the coast. a = height above the sea, how much grows here, 5, bare rock
// noise in the volume, so that nothing is drawn out along a steep face
fn vn3(p:vec3f)->f32{let i=floor(p.z);let f=p.z-i;return mix(vn2(p.xy+i*17.31),vn2(p.xy+(i+1.)*17.31),f*f*(3.-2.*f));}
// the same noise together with the way it rises: x = height, yzw = slope. e: how far apart two points are that are to be told apart, so that what is finer fades out
fn vn2d(p:vec2f)->vec3f{let i=floor(p);let f=p-i;let u=f*f*(3.-2.*f);let w=6.*f*(1.-f);let a=h21(i);let b=h21(i+vec2f(1.,0.))-a;let c=h21(i+vec2f(0.,1.))-a;let k=h21(i+vec2f(1.,1.))-a-b-c;return vec3f(a+b*u.x+c*u.y+k*u.x*u.y,w.x*(b+k*u.y),w.y*(c+k*u.x));}
fn fb3d(p0:vec3f,e0:f32)->vec4f{var p=p0;var e=e0*1.3;var s=vec4f(0.);var a=.535;var q=1.;for(var i=0;i<3;i++){let z=floor(p.z);let f=p.z-z;let l=vn2d(p.xy+z*17.31);let h=vn2d(p.xy+(z+1.)*17.31);let v=mix(l,h,f*f*(3.-2.*f));s+=a*vec4f(v.x,vec3f(v.yz,(h.x-l.x)*6.*f*(1.-f))*q/(1.+e*e));p=p*2.03+17.;q*=2.03;e*=2.03;a*=.5;}return s;}
fn fb3(p0:vec3f)->f32{var p=p0;var s=0.;var a=.535;for(var i=0;i<3;i++){s+=a*vn3(p);p=p*2.03+17.;a*=.5;}return s;}
// shrubs seen from across the valley: round tops of very different size, as many as dens asks for. ey: level direction away from the eye, st: how much longer than wide a round top covers the slope as seen from there, so that it stands up and does not lie flat. x: covered by a crown, y: in the shadow of one, zw: where on the crown, across and up
fn scrub(p:vec2f,dens:f32,to:vec2f,ey:vec2f,st:f32,w:f32)->vec4f{let b=floor(p-.5);let rag=(vn2(p*11.)-.5)*.75;var o=vec4f(0.);for(var i=0;i<4;i++){let c=b+vec2f(f32(i&1),f32(i>>1u));let h=h21(c+3.7);if(h>dens){continue;}let g=h21(c*1.7+19.3);let r=.085+.20*g*g+.08*(1.-h/max(dens,.01));let q=p-c-.5-(vec2f(fract(h*57.3+g),fract(g*91.7))-.5)*.62;let u=vec2f(dot(q,vec2f(ey.y,-ey.x)),dot(q,ey)/st-r*.55)/r;let ln_=length(u)+rag;let k=1.-smoothstep(1.-w/r,1.+w/r,ln_);if(k>o.x){o=vec4f(k,o.y,u);}let t=(q-to*r)/r;o.y=max(o.y,1.-smoothstep(.55,1.15+w/r,length(vec2f(dot(t,to)*.52,dot(t,vec2f(-to.y,to.x))))));}return o;}
@fragment fn fsFar(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;let G=normalize(o.n);near_(F.brd.x,.5);let d=distance(F.cam.xyz,o.w);let px=d*F.cR.w*F.cF.w;var N=G;
 let P=o.w;let n1=fb2(P.xy*.012);let n2=fb2(P.xy*.055+vec2f(P.z*.02,0.));let n3=fb3(P*.23);
 // brush and trees: clumps with their own round tops and shaded sides
 let e=max(1.2,px);let cd=fb3d(P*.16,e*.16);let ch=cd.x;
 let sl=G.xy/max(G.z,.15);let ls=max(length(sl),1e-4);let stk=o.a.z>5.5;
 let big=fb2(P.xy*.0033+7.); // the shape of the land carries the ridges and valleys, what grows on it is all that is drawn here
 // brush: thick where water gathers and on slopes turned from the sun, thinning out in patches of every size toward the ridges
 let grow=o.a.y*2.05+.09+(big-.5)*1.05+(n1-.5)*.66+(n2-.5)*.34;var veg=smoothstep(.66,.84,grow+(n3-.5)*.42);let dens=smoothstep(.08,.74,grow);var rock=smoothstep(.50,.66,o.a.w+(n2-.5)*.75+(n3-.5)*.35+.55*smoothstep(.62,.74,fb2(P.xy*.0085+63.))*smoothstep(.25,.6,ls))*(1.-veg*.6);
 if(stk){veg=0.;rock=1.;}
 let st=vn2(vec2f(P.z*.16+n1*9.,dot(P.xy,vec2f(.02,.013))));let kin=vn2(P.xy*.031+n3*2.+77.);
 // dry grass, longer and darker in the dips, worn down to the soil in places
 var alb=mix(vec3f(.325,.216,.078),vec3f(.205,.144,.058),sat(n2*.7+big*.6-.15))*(.80+.40*n3);let tf0=smoothstep(1.5,.45,px);if(tf0>.01&&!stk){let tu=smoothstep(.50,.72,vn2(P.xy*.62+n2*3.)*.6+vn2(P.xy*1.63+9.)*.4);alb*=1.+.10*tf0-.42*tu*tf0*(.45+.55*smoothstep(.35,.6,n1));}alb=mix(alb,vec3f(.262,.176,.102)*(.8+.4*n3),smoothstep(.56,.70,vn2(P.xy*.019+13.)*.55+n2*.30+ls*.28)*.8);
 let lb=mix(mix(vec3f(.046,.052,.026),vec3f(.090,.086,.042),n3),mix(vec3f(.105,.102,.066),vec3f(.118,.084,.044),smoothstep(.35,.65,n2)),smoothstep(.46,.68,kin)*.85);alb=mix(alb,lb,veg*.90);
 var cr=vec4f(0.);if(!stk&&px<9.){let to=-L.xy/max(length(L.xy),.01);let ey=-V.xy/max(length(V.xy),.01);let st=clamp(1./max(dot(G,V),.05),1.,2.6);let wb=P.xy+(n3-.5)*2.6;let f1=smoothstep(2.6,1.1,px);let f2=smoothstep(9.,4.,px)*smoothstep(260.,480.,d);if(f1>.01){cr=scrub(wb/7.5,dens*.92*(1.-.7*rock),to,ey,st,px/9.)*f1;}let c2=scrub(wb/23.+5.,dens*dens*.85*(1.-.7*rock),to,ey,st,px/28.)*f2;if(c2.x>cr.x){cr=vec4f(c2.x,max(cr.y,c2.y),c2.zw);}else{cr.y=max(cr.y,c2.y);}}
 cr=vec4f(cr.x*(1.-.6*veg),cr.y*(1.-.6*veg),cr.zw*cr.x);alb=mix(alb,lb*(.55+.75*vn2(P.xy*1.9+P.z)),cr.x*.95);
 alb=mix(alb,mix(vec3f(.265,.225,.170),vec3f(.150,.125,.098),st)*(.7+.6*n3),rock*(1.-.8*cr.x));
 // a dirt track that climbs along the slope, cut into its upper side
 var cutb=0.;if(!stk){let lv=P.z+62.-.045*dot(P.xy,vec2f(.62,.78))-26.*(vn2(P.xy*.0042+3.)-.5);let td=lv/max(ls,.10);let on=smoothstep(.08,.16,ls)*smoothstep(4200.,2600.,d)*smoothstep(14.,30.,o.a.x);let tw=2.1;let tr=(1.-smoothstep(tw-px*.7,tw+px*.7+.3,abs(td)))*min(1.,tw*1.5/px)*on;cutb=(1.-smoothstep(1.4,2.2+px*.5,abs(td-tw-1.6)))*min(1.,2./px)*on;alb=mix(alb,vec3f(.34,.25,.155),tr*.9);alb=mix(alb,vec3f(.240,.165,.100),cutb*.7);cr*=1.-tr;veg*=1.-tr;}
 let shore=smoothstep(7.,1.5,o.a.x);alb=mix(alb,vec3f(.33,.28,.20)*(.8+.3*n3),shore*(1.-rock));alb*=1.-.45*smoothstep(2.4,.4,o.a.x);
 // on the rocks in the sea birds have whitened the brow and the ledges, weed darkens the foot, and the swell runs up and falls back white
 var surf=0.;if(stk){let hi=fract(o.a.z);let run_=vn2(vec2f((P.x+P.y)*.55,(P.x-P.y)*.55+P.z*.07));
  // beds of harder and softer stone, tilted, the soft ones worn back into dark grooves under pale ledges
  let bz=P.z+.21*(P.x*.8+P.y*.6)*.5+2.2*(n2-.5)+1.1*(n3-.5);let H=max(.95*o.a.x/max(hi,.02),4.);let bk=min(1.,24./H);let b1=vn2(vec2f(bz*.30*bk,3.+n2*1.3));let b2=vn2(vec2f(bz*.95*bk,17.+n2*2.));let bd_=b1*.58+b2*.42;let grv=smoothstep(.30,.62,bd_);alb*=.30+1.15*grv;alb*=1.-.45*smoothstep(.56,.72,vn2(vec2f((P.x-P.y)*.21*bk+n3*1.5,P.z*.05*bk+9.)));N=normalize(N+vec3f(0.,0.,(vn2(vec2f((bz-1.2/bk)*.30*bk,3.+n2*1.3))-b1)*2.2));alb*=mix(vec3f(.92,.97,1.04),vec3f(1.16,1.,.80),smoothstep(.35,.65,b1));
  alb=mix(alb,vec3f(.42,.40,.36)*(.75+.5*n3),.65*sat(smoothstep(.45,.85,hi+(n2-.5)*.5)*smoothstep(.15,.75,G.z+(n3-.5)*.5)+.42*smoothstep(.35,.8,hi)*smoothstep(.52,.74,run_)));alb*=mix(vec3f(1.),vec3f(.20,.21,.19),smoothstep(1.25,.80,(o.a.x+(n3-.5)*3.2+(n2-.5)*4.)/clamp(.16*H,3.4,9.))); // wet to where the last swell reached
  let t=F.t.x;let ph=sin(-t*.55+3.4*vn2(P.xy*.012)+1.3*vn2(P.xy*.041+7.)+.9)*.5+.5;let top=-1.2+5.2*ph*(.25+1.3*vn2(P.xy*.17+t*.12))*smoothstep(.46,.72,vn2(P.xy*.055*bk+vec2f(t*.05,3.)));surf=smoothstep(top,top-1.1,o.a.x+(n3-.5)*1.8);let drip=smoothstep(4.6,1.,o.a.x)*smoothstep(.52,.70,vn2(vec2f((P.x-P.y)*1.1,P.z*.22-t*.35)));surf=max(surf,drip*.55);}
 // where these hills come within a few hundred metres, behind the crest of the roadside slope, they get the broken ground of the slope itself, laid on from three sides
 let q=P/9.;let ga=dpdx(q)*F.cF.w;let gb=dpdy(q)*F.cF.w;let nr=smoothstep(900.,240.,d);var nn=vec3f(0.);if(nr>.01){var t=0.;var t2=0.;var w=pow(abs(G),vec3f(5.));w=max(w/(w.x+w.y+w.z)-.06,vec3f(0.));w/=w.x+w.y+w.z;
  if(w.x>0.){let u=q.yz;let a=ga.yz;let b=gb.yz;t+=w.x*lum3(gd(4,u,a,b));t2+=w.x*lum3(gd(2,u*2.7+.6,a*2.7,b*2.7));let k=gn(4,u,a,b).xy*1.4+gn(2,u*2.7+.6,a*2.7,b*2.7).xy*.9;nn+=w.x*vec3f(0.,k);}
  if(w.y>0.){let u=q.xz;let a=ga.xz;let b=gb.xz;t+=w.y*lum3(gd(4,u,a,b));t2+=w.y*lum3(gd(2,u*2.7+.6,a*2.7,b*2.7));let k=gn(4,u,a,b).xy*1.4+gn(2,u*2.7+.6,a*2.7,b*2.7).xy*.9;nn+=w.y*vec3f(k.x,0.,k.y);}
  if(w.z>0.){let u=q.xy;let a=ga.xy;let b=gb.xy;t+=w.z*lum3(gd(4,u,a,b));t2+=w.z*lum3(gd(2,u*2.7+.6,a*2.7,b*2.7));let k=gn(4,u,a,b).xy*1.4+gn(2,u*2.7+.6,a*2.7,b*2.7).xy*.9;nn+=w.z*vec3f(k,0.);}
  alb=mix(alb,mix(alb,vec3f(.235,.205,.160)*(.8+.4*n3),.75*veg)*clamp(t/.157*mix(1.,t2/.111,.65),.30,1.7),nr);nn*=nr;
  // a wall across a gully, less than two hundred metres off, shows its soil and single tufts of grass, each with a dark foot below it
  let cl=smoothstep(190.,80.,d);if(cl>.01){var t3=0.;var k3=vec3f(0.);let m3=max(lum3(textureSampleLevel(tG,sW,vec2f(.5),1,12.).rgb),.01);
   if(w.x>0.){t3+=w.x*lum3(gd(1,q.yz*6.9,ga.yz*6.9,gb.yz*6.9));k3+=w.x*vec3f(0.,gn(1,q.yz*6.9,ga.yz*6.9,gb.yz*6.9).xy);}
   if(w.y>0.){t3+=w.y*lum3(gd(1,q.xz*6.9,ga.xz*6.9,gb.xz*6.9));let k=gn(1,q.xz*6.9,ga.xz*6.9,gb.xz*6.9).xy;k3+=w.y*vec3f(k.x,0.,k.y);}
   if(w.z>0.){t3+=w.z*lum3(gd(1,q.xy*6.9,ga.xy*6.9,gb.xy*6.9));k3+=w.z*vec3f(gn(1,q.xy*6.9,ga.xy*6.9,gb.xy*6.9).xy,0.);}
   alb*=mix(1.,clamp(t3/m3,.45,1.7),cl*.85);nn+=k3*1.1*cl;
   let dw=sl/ls*.42;let c0=P.xy*1.05+vec2f(P.z*.31,P.z*.17);let fine_=smoothstep(.9,.25,px);let tf=smoothstep(.57,.68,vn2(c0)*.55+vn2(c0*2.7+7.)*.45);let ft=smoothstep(.57,.68,vn2(c0+dw)*.55+vn2((c0+dw)*2.7+7.)*.45);let on=cl*fine_*smoothstep(.35,.62,G.z)*(1.-.6*rock);
   alb*=1.-.55*ft*(1.-tf)*on;alb=mix(alb,mix(vec3f(.265,.225,.135),vec3f(.115,.120,.062),smoothstep(.45,.75,vn2(c0*.21+3.)))*(.65+.7*vn2(c0*9.)),tf*on*.85);}}
 if(!stk){
   let green=mix(vec3f(.26,.62,.175),vec3f(.64,.9,.33),n2);
   alb=mix(alb,green*lum3(alb),smoothstep(.20,.74,G.z)*smoothstep(3.,18.,o.a.x)*.94);
   // Volcanic grains below Dlodo give way to a warmer strand at Gemah.
   let strand=smoothstep(6.8,1.2,o.a.x)*smoothstep(.58,.92,G.z);
   let sand=mix(vec3f(.054,.048,.043),vec3f(.49,.324,.158),smoothstep(-160.,710.,P.x));
   alb=mix(alb,sand*(.72+.53*n3)*mix(.4,1.,smoothstep(.2,2.2,o.a.x)),strand);
 }
 N=normalize(N-cd.yzw*(2.3*veg+.22+1.7*rock)*.256+nn*mix(.55,1.,rock)+(vec3f(-V.y,V.x,0.)*cr.z+vec3f(0.,0.,cr.w))*1.1);
 let sh=o.l.w*smoothstep(-.02,.06,dot(G,L));let am=alb*select(calm(o.l.rgb,mix(.88,.34,smoothstep(1100.,5200.,d))),calm(o.l.rgb,.72)*(.62+.45*sat(dot(N,vec3f(L.xy*.8,.6)))),stk)*mix(1.,.58+.90*sat(dot(N,normalize(vec3f(L.xy*.75,.6)))*.55+.45),select(smoothstep(3200.,700.,d)*.9,0.,stk))*(1.-.35*max(cr.y*(1.-cr.x),cutb*.6))*(1.-.30*veg*smoothstep(.62,.30,ch))*clamp(1.+1.15*dot(nn,vec3f(-.45,-.45,.55)),.45,1.75)*mix(vec3f(1.),vec3f(1.12,.96,.70),nr*select(1.,0.,stk));var c=alb/PI*E*sat(dot(N,L))*sh*(1.-.78*cr.y*(1.-cr.x))+am;if(surf>0.){c=mix(c,vec3f(.74,.76,.77)*(E/PI*(.10+.55*sat(dot(G,L)*.6+.4)*o.l.w)+env(vec3f(0.,0.,1.),0)*.95),surf*.92);}var fo:FO;fo.v=vel(o,1.,0.);let fg=fog(c,select(o.w,vec3f(o.w.xy,-150.),stk));fo.c=vec4f(select(fg,mix(c,mix(fg,lum3(fg)*vec3f(1.04,1.,.97),.6),.60),stk),1.);return fo;} // the haze before the sea rocks has the colour of the horizon behind them, not the blue of the hills, and is thin enough to show their beds
// gulls: thirteen triangles each, gliding in slow circles over the sea with a few wingbeats now and then. x = how far along the wing (0 shoulder, 1 wrist, 2 tip), y = forward, z = side; w = 0: a point of the body as it is
const GU=array<vec4f,39>(vec4f(0.,0.15,1.,1.),vec4f(1.,0.22,1.,1.),vec4f(1.,-0.035,1.,1.),
 vec4f(0.,0.15,1.,1.),vec4f(1.,-0.035,1.,1.),vec4f(0.,-0.15,1.,1.),
 vec4f(1.,0.22,1.,1.),vec4f(1.55,0.1,1.,1.),vec4f(1.,-0.035,1.,1.),
 vec4f(1.55,0.1,1.,1.),vec4f(2.,-0.1,1.,1.),vec4f(1.,-0.035,1.,1.),
 vec4f(0.,0.15,-1.,1.),vec4f(1.,0.22,-1.,1.),vec4f(1.,-0.035,-1.,1.),
 vec4f(0.,0.15,-1.,1.),vec4f(1.,-0.035,-1.,1.),vec4f(0.,-0.15,-1.,1.),
 vec4f(1.,0.22,-1.,1.),vec4f(1.55,0.1,-1.,1.),vec4f(1.,-0.035,-1.,1.),
 vec4f(1.55,0.1,-1.,1.),vec4f(2.,-0.1,-1.,1.),vec4f(1.,-0.035,-1.,1.),
 vec4f(0.,.32,0.,0.),vec4f(-.065,.07,0.,0.),vec4f(.065,.07,0.,0.),vec4f(.065,.07,0.,0.),vec4f(-.065,.07,0.,0.),vec4f(0.,-.26,0.,0.),vec4f(0.,.32,0.,0.),vec4f(0.,.07,.060,0.),vec4f(0.,.07,-.075,0.),vec4f(0.,.07,-.075,0.),vec4f(0.,.07,.060,0.),vec4f(0.,-.26,0.,0.),vec4f(0.,-.15,0.,0.),vec4f(-.10,-.37,0.,0.),vec4f(.10,-.37,0.,0.));
// h.y 0: one that stands on the road's edge until somebody comes too close, then beats its way up and out to sea. g.w: when it leaves the ground, h.x: which way
fn gullUp(q:vec4f,g:vec4f,h:vec4f,t0:f32)->vec3f{let t=max(t0-g.w,0.);let e=smoothstep(0.,.16,t);let f=vec3f(sin(h.x),cos(h.x),0.);let rt=vec3f(f.y,-f.x,0.);let ph=t0*(27.+3.*h.w)+h.w*6.;let be=mix(1.,.45,smoothstep(1.6,3.2,t));let w1=.25+be*.95*sin(ph);let w2=w1-.35+be*.75*sin(ph-1.1);
 var p=vec3f(q.xyz);if(q.w>.5){let k=clamp(q.x,0.,1.);let m=max(q.x-1.,0.);let open=vec3f(q.z*(.045+.33*k*cos(w1)+.39*m*cos(w2)),q.y,.33*k*sin(w1)+.39*m*sin(w2));let fold=vec3f(q.z*(.055+.025*k-.03*m),q.y*.55-.10*k-.17*m,.045-.02*m);p=mix(fold,open,e);}
 let nose=mix(.10+.12*sin(t0*1.3+h.w*9.)*step(t,.001),.62*(1.-smoothstep(.2,1.5,t))+.12,e);let F2=f*cos(nose)+vec3f(0.,0.,sin(nose));let U2=vec3f(0.,0.,cos(nose))-f*sin(nose);let sp=2.2*t*t/(1.+.42*t)+1.2*t*e;
 let rise=e*(2.9*t*smoothstep(-.1,.5,t)/(1.+.22*t)+.05*sin(ph+1.6)*be);return g.xyz+f*sp+vec3f(0.,0.,.17+rise)+(rt*p.x+F2*p.y+U2*p.z)*h.z;}
fn gull(i:u32,g:vec4f,h:vec4f,t:f32)->vec3f{let q=GU[i];if(h.y==0.){return gullUp(q,g,h,t);}let a=h.x+h.y*t;let r=vec3f(cos(a),sin(a),0.);let f=vec3f(-r.y,r.x,0.)*sign(h.y);let b=.24+.07*sin(t*.8+h.w);let up=vec3f(0.,0.,cos(b))-r*sin(b);let rt=cross(f,up);
 let beat=smoothstep(.15,.75,sin(t*.75+h.w*5.));let w1=.13+beat*.60*sin(t*17.+h.w*9.);let w2=w1-.30+beat*.42*sin(t*17.+h.w*9.-1.2);var p=vec3f(q.x,q.y,q.z);
 if(q.w>.5){let k=clamp(q.x,0.,1.);let m=max(q.x-1.,0.);p=vec3f(q.z*(.045+.33*k*cos(w1)+.39*m*cos(w2)),q.y,.33*k*sin(w1)+.39*m*sin(w2));}
 return g.xyz+r*g.w+vec3f(0.,0.,1.1*sin(t*.5+h.w*2.))+(rt*p.x+f*p.y+up*p.z)*h.z*smoothstep(152.,122.,length(g.xyz-F.cam.xyz));} // farther off they would be white dashes before the hills
@vertex fn vsGull(@builtin(vertex_index) i:u32,@location(3) g:vec4f,@location(4) h:vec4f)->VO{var o:VO;let P=vec4f(gull(i,g,h,F.t.x),1.);o.p=F.vp*P;o.w=P.xyz;o.n=vec3f(0.,0.,1.);let q=GU[i];o.a=vec4f(q.x*q.w,q.w,0.,0.);o.c=F.vpN*P;o.q=F.vpP*vec4f(gull(i,g,h,F.t.x-max(F.cU.w,0.)),1.);o.sd=vec3f(0.);o.l=vec4f(1.);return o;}
@fragment fn fsGull(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;near_(F.brd.x,.5);var N=arah(cross(dpdx(o.w),dpdy(o.w)),V);if(dot(N,V)<0.){N=-N;}let nl=dot(N,L);
 let alb=mix(vec3f(.70,.70,.68),vec3f(.045),smoothstep(1.62,1.80,o.a.x));let c=alb/PI*E*(sat(nl)+sat(-nl)*.30*o.a.y)+alb*env(N,0);var fo:FO;fo.v=vel(o,1.,0.);fo.c=vec4f(fog(c,o.w),1.);return fo;}
// the bend warning: a black rule round a yellow diamond, and an arrow that goes up and leans over
fn seg(p:vec2f,a:vec2f,b:vec2f)->f32{let q=p-a;let e=b-a;return length(q-e*clamp(dot(q,e)/dot(e,e),0.,1.));}
fn plate(p:vec2f,e:f32)->vec3f{let d=abs(p.x)+abs(p.y);let rule=1.-smoothstep(.0085-e,.0085+e,abs(d-.527)*.7071);let A=vec2f(-.115,-.27);let B=vec2f(-.115,-.07);let C=vec2f(-.092,.015);let D=vec2f(-.030,.085);let T=vec2f(.045,.150);
 var a=min(min(seg(p,A,B),seg(p,B,C)),min(seg(p,C,D),seg(p,D,T)))-.041;let f=normalize(T-D);let r=p-T;let u=dot(r,f);let v=abs(r.x*f.y-r.y*f.x);a=min(a,max(-u,(v-.125+u*.83)*.77));let ink=max(rule,1.-smoothstep(-e,e,a));
 let dirt=fb2(p*vec2f(9.,3.)+3.);return mix(vec3f(.60,.325,.016)*(.80+.35*dirt),vec3f(.014),ink*.96);}
// the arrow boards round a hairpin: one fat black arrow on yellow. x runs the way it points
fn arrow(p:vec2f,e:f32)->vec3f{let x=p.x+abs(p.y)*.66;let ink=smoothstep(-.045-e,-.045+e,x)*(1.-smoothstep(.185-e,.185+e,x));let rim=max(smoothstep(.288-e,.288+e,abs(p.x)),smoothstep(.378-e,.378+e,abs(p.y)));
 let dirt=fb2(p*vec2f(11.,4.)+7.);return mix(vec3f(.66,.365,.018)*(.80+.35*dirt),vec3f(.014),max(ink,rim)*.96);}
// the sails at the finish: burnt orange running to ember red, half a low sun cut by slits, checks at the foot
fn sail(q:vec2f,e:f32)->vec3f{let p=vec2f(q.x*.78,q.y*3.6);var c=mix(vec3f(.62,.060,.018),vec3f(.80,.235,.020),smoothstep(.55,2.9,p.y));let d=p-vec2f(.40,1.42);let sun_=1.-smoothstep(.285-e,.285+e,length(d));let y=d.y/.285;let sl=smoothstep(-.16-e*5.,-.16+e*5.,sin(y*17.+.9)*.5+.30+y*.55);c=mix(c,vec3f(.86,.73,.47),sun_*step(0.,d.y)*sl);
 let b=p/.13;let ck=step(.5,fract(floor(b.x)*.5+floor(b.y)*.5));let cs=1.-smoothstep(.78-e,.78+e,p.y);c=mix(c,mix(vec3f(.80,.78,.72),vec3f(.018),ck),cs);c*=1.-.7*smoothstep(.028,.012,q.x*.78)*(1.-cs);return c;}
// The finely built things beside the road (build/bentuk.rs). The whole part of a.z is what they are made of, the fraction behind it how much of the sky they hide from themselves.
// Filter metallic flakes out before the footprint grows past their size.
fn enamel(p:vec3f,px:f32)->f32{
 let uv=vec2f(p.x+.74*p.y,p.z+.57*p.y);
 let peel=vn2(uv*68.)-.5;
 let chip=vn2(uv*238.)-.5;
 return (peel+chip*(1.-smoothstep(.001,.004,px)))*(1.-smoothstep(.005,.016,px));
}
struct Bahan{m:Mat,n:vec3f,e:vec3f};
// w: the place the pattern is drawn from: that in the world, or for what drives that in the vehicle
fn bahan(k:i32,o:VO,w_:vec3f,N0:vec3f,dx:vec2f,dy:vec2f)->Bahan{
 var r:Bahan;var m:Mat;m.f0=vec3f(.04);m.rough=.6;let d=distance(F.cam.xyz,o.w);let px=d*F.cR.w;var N=N0;let c=vec3f(o.a.x,o.a.y,o.a.w);let T=normalize(vec3f(-N.y,N.x,0.)+vec3f(1e-4,0.,0.));let st=vec2f(dot(w_.xy,T.xy),mix(w_.z,dot(w_.xy,vec2f(T.y,-T.x)),smoothstep(.6,.9,abs(N.z))));
 let up=sat(N.z);let dirt=fb2(st*1.9+o.sd.x*17.);let fine=1.-smoothstep(.002,.012,px);
 if(k==4||k==5){m.alb=textureSampleGrad(tArt,sW,vec2f(o.a.x,o.a.y),k-4,dx,dy).rgb*(.80+.26*dirt)*.92;m.rough=.46+.35*o.a.w;m.tr=m.alb*o.a.w;
   if(o.a.w>.1){let w=sin(st.x*9.+3.*fb2(st*1.3))*.09*sat(1.-px*22.);N=normalize(N+T*w);}}
 else if(k==7){m.alb=c*.10;let ru=smoothstep(.60,.80,fb2(st*vec2f(5.,3.)));m.f0=mix(c,vec3f(.05),ru*.7);m.alb=mix(m.alb,vec3f(.13,.055,.022),ru*.8);m.rough=mix(.24,.72,ru);}
 else if(k==8||k==62){
   let cell=abs(fract(st*vec2f(91.,66.))-.5);
   let prism=1.-fine*.31*smoothstep(.25,.50,max(cell.x,cell.y));
   m.alb=c*prism*.36;
   r.e=c*prism*select(.29,3.2,k==8);
   m.rough=.106;m.f0=vec3f(.055);
 }
 else if(k==60){
   let metal=enamel(w_,px);
   let spray=(1.-smoothstep(.20,.93,w_.z))*(.18+.46*dirt);
   m.alb=mix(c*(.96+.09*dirt+.08*metal),vec3f(.18,.131,.08),spray);
   m.rough=.215+.21*spray+.045*metal;
   m.f0=vec3f(.058+.011*metal);
   N=normalize(N+.008*metal*T);
 }
 else if(k==61){
   let grit=vn2(st*140.)*fine;
   m.alb=c*(.69+.55*dirt+.18*grit);
   m.rough=.72+.12*grit;m.f0=vec3f(.029);
 }
 else if(k==30){let chip=smoothstep(.70,.78,fb2(st*vec2f(7.,5.)+3.));m.alb=mix(c*(.86+.22*dirt),mix(c,vec3f(.17,.12,.08),.55),chip*.55);m.alb=mix(m.alb,vec3f(.33,.27,.19),up*.22*dirt);m.rough=.34+.25*dirt;}
 else if(k==31){ // plaster: patches of old limewash, rain tracks below the edges, red splashes of soil at the foot
   let g=fb2(st*.75+5.);let run=fb2(vec2f(st.x*6.,w_.z*.35));m.alb=c*(.80+.30*g)*mix(1.,.74+.36*run,.55*(1.-up));
   if(fine>0.){let q=st*vec2f(46.);let a=vn2(q);let b=vn2(q+vec2f(.6,0.));let e=vn2(q+vec2f(0.,.6));N=normalize(N+(T*(a-b)+vec3f(0.,0.,1.)*(a-e))*.20*fine);m.alb*=1.-.10*fine*(1.-a);}m.rough=.86;}
 else if(k==32){let g=fb2(st*7.);let moss=smoothstep(.52,.74,fb2(w_.xy*.9+2.))*sat(N.z*1.4);m.alb=mix(c*(.70+.55*g),vec3f(.052,.066,.030),moss*.55);
   if(fine>0.){let q=st*70.;let a=vn2(q);N=normalize(N+(T*(a-vn2(q+vec2f(.6,0.)))+vec3f(0.,0.,1.)*(a-vn2(q+vec2f(0.,.6))))*.16*fine);}m.rough=.72+.15*g;}
 else if(k==33||k==34){let u=select(st.y,st.x,k==33);let w=select(st.x,st.y,k==33);let f=fb2(vec2f(u*58.,w*2.4)+o.sd.x*9.);let knot=fb2(vec2f(u*9.,w*1.1)+4.);
   m.alb=c*(.52+.72*f)*(.82+.34*knot);let g=vn2(vec2f(u*150.,w*5.));m.alb*=mix(1.,.72+.42*g,fine);let ax=select(vec3f(0.,0.,1.),T,k==33);N=normalize(N+ax*(f-.5)*.34*fine);m.rough=.62+.2*f;}
 else if(k==35){m.alb=c*(.72+.5*fb2(st*5.));m.tr=m.alb*vec3f(.8,1.05,.45)*.5;m.rough=.38;}
 else if(k==36){let ru=smoothstep(.46,.70,fb2(st*vec2f(1.7,.9)+o.sd.x*5.)+.10*vn2(st*13.));m.alb=mix(c*.32,mix(vec3f(.21,.085,.030),vec3f(.11,.042,.018),fb2(st*6.)),ru);m.f0=mix(c*.62,vec3f(.04),ru);m.rough=mix(.36,.82,ru);}
 else if(k==37){m.alb=c*(.84+.24*dirt);m.tr=m.alb*.35;m.rough=.86;let w=sin(st.x*14.+4.*fb2(st*1.7))*.10*sat(1.-px*26.);N=normalize(N+T*w);if(fine>0.){m.alb*=1.-.16*fine*vn2(st*420.);}}
 else if(k==38){
   let streak=vn2(st*vec2f(96.,3.))*fine;
   m.alb=c*(.43+.12*streak);m.rough=.06+.042*streak;m.f0=vec3f(.071);
   N=normalize(N+.018*T*sin(st.x*3.4));
 }
 else{let bl=fb2(st*9.);m.alb=c*mix(vec3f(.92,.86,.82),vec3f(1.06,1.03,1.),bl);m.tr=m.alb*vec3f(.05,.020,.012);m.f0=vec3f(.030);m.rough=.46;}
 r.m=m;r.n=N;return r;}
@fragment fn fsMisc(o:VO,@builtin(front_facing) ff:bool)->FO{let dax=dpdx(o.a.xy);let day=dpdy(o.a.xy);if(gone(o.fd,o.p.xy)||inTheWay(o.w,o.p.xy)){discard;}let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;var N=normalize(o.n);let E=F.sunE.rgb;var fo:FO;
 if(!ff){N=-N;}near_(select(F.brd.x,o.a.x*.05,o.a.z==2.),.5);let N0=N;let rig=o.sd.z<-.5;let ci=u32(max(-o.sd.z-.5,0.));var m:Mat;m.f0=vec3f(.04);m.rough=.7;let q=vec2f(o.a.x,o.a.y);var glow=1.;var wd=0.;var ao=1.;var em=vec3f(0.);let kd=i32(floor(o.a.z+.002));
 let bahan_=(kd>=30&&kd<40)||(kd>=60&&kd<=62)||kd==4||kd==5||kd==7||kd==8;if(bahan_){if(rig){let i=i32(ci);let h=F.carA[i].w;let s=sin(h);let c=cos(h);let r=bahan(kd,o,carP(i,o.w-F.carA[i].xyz),vec3f(N.x*c-N.y*s,N.x*s+N.y*c,N.z),dax,day);m=r.m;N=vec3f(r.n.x*c+r.n.y*s,r.n.y*c-r.n.x*s,r.n.z);em=r.e;}else{let r=bahan(kd,o,o.w,N,dax,day);m=r.m;N=r.n;em=r.e;}ao=1.-sat((o.a.z-f32(kd))/.45);}
 else if(o.a.z==2.){let ru=fb2(vec2f(q.x*1.2,q.y*14.));m.alb=mix(vec3f(.05),vec3f(.13,.06,.025),smoothstep(.55,.75,ru));m.f0=mix(vec3f(.46,.47,.47),vec3f(.05),smoothstep(.55,.75,ru)*.8);m.rough=.42+.2*ru;}
 else if(abs(o.a.z-27.)<.1){
   m.alb=vec3f(.53,.69,.77);m.tr=vec3f(.8);m.rough=.12;
 }
 else if(abs(o.a.z-29.)<.1){
   // the rivers: slow brown water under the bridges, with the sky and the banks on it
   let t=F.t.x;let far=smoothstep(12.,140.,distance(F.cam.xyz,o.w));
   let a=vn2(o.w.xy*vec2f(1.7,2.1)+vec2f(t*.45,-t*.31));let b=vn2(o.w.yx*vec2f(4.3,3.7)-vec2f(t*.62,t*.4)+9.);
   N=normalize(vec3f((a-.5)*.16+(b-.5)*.10,(b-.5)*.15-(a-.5)*.08,1.)*vec3f(1.-.8*far,1.-.8*far,1.));
   let still=fb2(o.w.xy*.19);m.alb=mix(vec3f(.118,.094,.052),vec3f(.066,.078,.046),smoothstep(.35,.65,still));
   m.f0=vec3f(.021);m.rough=mix(.07,.24,far);
 }
 else if(o.a.z>20.5 && o.a.z<26.5){
   // Hipped tiles, retaining stone, plaster, foliage, cloth, palm bark.
   let kind=i32(o.a.z+.5);
   let px=distance(F.cam.xyz,o.w)*F.cR.w;
   let u=dot(o.w.xy, normalize(vec2f(N.y,-N.x)+vec2f(.0001)));
   let st=vec2f(u,o.w.z);
   let grime=fb2(st*2.7);
   m.alb=vec3f(q,o.a.w)*(.78+.28*grime+.18*o.sd.x);
   if(kind==21){
     let uv=st*vec2f(5.,6.4);
     let lip=smoothstep(.68,.96,fract(uv.y));
     let detail=1.-smoothstep(.026,.16,px);
     let ridge=sin(uv.x*6.283);
     m.alb*=mix(.88,.88+.2*ridge-.29*lip+.22*(h21(floor(uv))-.5),detail);
     N=normalize(N+detail*(vec3f(N.y,-N.x,0.)*ridge*.24+vec3f(0.,0.,lip*.21)));
     m.rough=.51+.12*grime;
   }else if(kind==22){
     let uv=st*vec2f(2.6,4.)+.095*grime;
     let b=vec2f(uv.x+.5*floor(uv.y),uv.y);
     let edge=abs(fract(b)-.5);
     let mortar=smoothstep(.41,.49,max(edge.x,edge.y));
     m.alb*=mix(.92,(.66+.65*h21(floor(b)))*(1.-mortar*.54),1.-smoothstep(.02,.14,px));
   }else if(kind==23){
     m.alb*=.87+.24*grime;
   }else if(kind==24){
     let tint=mix(vec3f(.039,.123,.019),vec3f(.215,.36,.048),o.a.w);
     m.alb=tint*(.71+.38*q.x+.20*o.sd.x)*(.85+.15*q.y);
     m.tr=m.alb*vec3f(.84,1.12,.57)*.87;
     m.rough=.36+.15*q.y;
     glow=1.15;
   }else if(kind==25){
     m.alb=select(vec3f(.88,.87,.79),vec3f(.72,.012,.008),q.y>.5);
     m.tr=m.alb*.54;
   }else{
     m.alb*=.81+.24*sin(o.w.z*33.+2.*grime);
   }
 }
 else if(abs(o.a.z-28.)<.1){m.alb=vec3f(o.a.x,o.a.y,o.a.w);m.rough=.42;glow=2.35;}
 else if(abs(o.a.z-9.)<.1){m.alb=vec3f(o.a.x,o.a.y,o.a.w);m.rough=.45;} // painted
 else if(abs(o.a.z-9.5)<.1){m.alb=plate(q,distance(F.cam.xyz,o.w)*F.cR.w*.8);m.rough=.42;glow=2.5;}   // the yellow sheet of a real sign is bright even in the shade
 else if(abs(o.a.z-9.7)<.05){m.alb=arrow(q,distance(F.cam.xyz,o.w)*F.cR.w*.8);m.rough=.42;glow=2.5;}
 else if(abs(o.a.z-9.3)<.05){m.alb=sail(q,distance(F.cam.xyz,o.w)*F.cR.w*.8);m.rough=.75;m.tr=m.alb*mix(m.alb/max(m.alb.r,.01),vec3f(1.),.30)*.62;}
 else{let g=fb2(o.w.xy*vec2f(37.,37.)+vec2f(o.w.z*1.3,0.));m.alb=vec3f(.165,.135,.105)*(.45+1.0*g);m.rough=.85;
  // old wood from close by: long fibres, dry cracks that run up it, silver grey where the weather gets at it
  let cl=smoothstep(11.,3.5,distance(F.cam.xyz,o.w));if(cl>0.){let tu=vec2f(-N.y,N.x);let u=atan2(N.y,N.x)*.15;let z=o.w.z;let f=vn2(vec2f(u*310.,z*11.))*.55+vn2(vec2f(u*120.+7.,z*3.6))*.45;let k=vec2f(u*38.+.5*vn2(vec2f(z*2.1,u*9.)),z*1.25);let c0=abs(vn2(k)-.5);let c1=abs(vn2(k+vec2f(.16,0.))-.5);let cr=smoothstep(.045,.0,c0);
   m.alb=mix(m.alb,mix(vec3f(.115,.088,.066),vec3f(.265,.238,.205),f)*(.75+.5*g)*(1.-.82*cr),cl);N=normalize(N+vec3f(tu*((f-.5)*.55+(c1-c0)*2.2*smoothstep(.14,.0,c0)),0.)*cl);}
  wd=1.;}
 // whether the sun gets here only matters where a side faces it, or lets it through
 var sh=0.;if(dot(N,L)>0.||max(m.tr.r,max(m.tr.g,m.tr.b))>0.){sh=shadowW(o.w,N0,noiseT(o.p.xy),6,1.)*shadowR(o.w,N0,o.p.xy).x;if(rig&&bahan_){sh*=smoothstep(.10,.42,ao);}}
 let nv=clamp(dot(N,V),.02,1.);// sunny ground all round throws warm light on the side of a post that lies in its own shade
 // what drives carries the light of the place it is at with it, as the family cars do
 var en=env(N,0)*.8;if(rig){en=soft(ci+3u,o.w,N);}
 let am=m.alb*(en*glow*mix(vec3f(1.,.86,.70)*ao,vec3f(1.),ao)+wd*vec3f(1.25,1.,.66)*up0()*1.35*sat(.6-.5*N.z)*clamp(lum3(o.l.rgb)/up0(),.15,1.))+em;var c=(m.alb/PI*E*sat(dot(N,L))+m.tr/PI*E*sat(-dot(N,L))+sunSpec(N,V,L,m.rough,m.f0)*E)*sh+am+envR(reflect(-V,N),m.rough)*envB(m.f0,m.rough,nv)*.8*(.25+.75*ao);
 if(kd==60||kd==38){
   let gloss=select(.043,.085,kd==38);
   let coat=gloss+(1.-gloss)*pow(1.-sat(nv),5.);
   let R=reflect(-V,N);
   let outside=mix(envR(R,.065),sky(R),smoothstep(.13,.55,R.z)*.48);
   c=mix(c,outside,coat*ao)+sunSpec(N,V,L,.115,vec3f(.035))*E*sh;
 }
 fo.v=vel(o,select(1.,.4,rig),shr(am,c));fo.c=vec4f(fog(c,o.w),1.);return fo;}
@fragment fn fsLeaf(o:VO)->FO{if(gone(o.fd,o.p.xy)){discard;}let b=o.sd.x;near_(F.brd.x,.5);let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;var fo:FO;
 // ground cover: new grass and dry seed heads, in drifts; pale seed heads; darker towards the root
 let r=o.a.y;let dr=vn2(o.w.xy*.16+3.);let mo=vn2(o.w.xy*.47+20.);let gp=vn2(o.w.xy*.071+vec2f(41.,7.));var alb=mix(vec3f(.470,.440,.385),vec3f(.350,.320,.268),b);alb=mix(alb,vec3f(.372,.350,.298),smoothstep(.40,.72,dr)*.85);alb=mix(alb,vec3f(.225,.232,.150),smoothstep(.52,.80,gp)*(.40+.35*b));let dc=distance(F.cam.xyz,o.w);let nf=smoothstep(4.,20.,dc);alb=mix(alb,vec3f(.560,.530,.470),step(.80,r)*mix(.8,.35,nf));alb=mix(alb,vec3f(.250,.165,.090),step(r,.12)*.65);alb=mix(alb,vec3f(.175,.186,.100),max(step(.86,fract(b*7.3)),smoothstep(.62,.85,mo))*(1.-.75*o.a.x)*.8);
 if(o.a.z>6.1){alb=mix(vec3f(.100,.130,.046),vec3f(.190,.200,.090),r)*(.8+.4*b);}else if(o.a.z>6.02){alb=mix(alb,vec3f(.290,.262,.168),.40);}
 // farther than a few metres single blades are thinner than a pixel: their own differences only make noise there, and what shows is the tufts, light on top and dark between
 let tuft=vn2(o.w.xy*2.3+7.)*.62+vn2(o.w.xy*5.9+3.)*.38;alb*=mix(.70+.55*fract(r*17.3),.965,nf*.72)*mix(1.,mix(.34,1.46,smoothstep(.28,.70,tuft)),smoothstep(2.,10.,dc)*mix(.95,.60,smoothstep(.1,.9,o.a.x)))*mix(vec3f(.50,.50,.44),vec3f(1.05),smoothstep(0.,.55,o.a.x));let ff=mix(smoothstep(10.,46.,dc),smoothstep(5.,17.,dc),dim(o.l.rgb));let ao=mix(.24+.76*smoothstep(0.,.75,o.a.x),.70,ff*.72);
 if(o.a.z<6.1){alb=mix(alb,mix(mix(vec3f(.350,.328,.285),vec3f(.300,.284,.242),smoothstep(.40,.72,dr)),vec3f(.205,.212,.142),smoothstep(.52,.80,gp)*.62)*mix(.70,1.03,smoothstep(0.,.6,o.a.x)),ff*.80);}
 // what grows here changes every few metres: straw, bleached dead stalks, rust-brown seed stems and low green, each a little darker than the straw
 if(o.a.z<6.1){let l=lum3(alb);alb=mix(alb,l*vec3f(1.,.98,.96)*.66,smoothstep(.55,.70,dr)*.85);alb=mix(alb,l*vec3f(.86,1.08,.56)*.60,smoothstep(.43,.29,dr)*(1.-.45*smoothstep(.5,.9,r))*.85);alb=mix(alb,l*vec3f(1.08,.83,.62)*.52,smoothstep(.38,.27,mo+.12*(b-.5))*smoothstep(.15,.45,r)*.85);}
 alb=mix(alb,lum3(alb)*mix(vec3f(.29,.61,.107),vec3f(.66,.84,.22),dr),.84-.31*step(.85,r));
 alb*=1.+(gust(o.w.xy)-.30)*.42*smoothstep(.15,.7,o.a.x)*step(o.a.z,6.1); // bent over it shows its pale side, so the gusts are seen running up the slope
 let N=normalize(mix(normalize(o.n),vec3f(0.,0.,1.),max(ff*.6,nf*.45)));let nl=dot(N,L);let sh=shadowW(o.w,vec3f(0.,0.,1.),noiseT(o.p.xy),4,o.sd.y)*shadowR(o.w,vec3f(0.,0.,1.),o.p.xy).x;
 alb=mix(alb,mix(vec3f(lum3(alb)),alb,.4)*vec3f(.85,1.07,.57),.41*max(dim(o.l.rgb),1.-sh)*smoothstep(110.,40.,dc)); // straw stays straw in the shade: under a blue sky its grey share alone would show
 let am=alb*lift(mix(o.l.rgb,env(normalize(N+vec3f(0.,0.,.7)),0)*clamp(lum3(o.l.rgb)/up0(),.35,1.3),.5),o.w)*ao*mix(vec3f(1.),vec3f(1.38,1.10,.76),max(dim(o.l.rgb),1.-sh)*smoothstep(90.,30.,dc)); // the sunlit road throws warm light into the straw
 let tr=alb*vec3f(1.0,.99,.93);var c=(alb*sat(nl*.8+.2)+tr*sat(-nl*.8+.2)*1.1+tr*.40*pow(sat(dot(-V,L)),6.))/PI*E*sh*mix(.35,1.,ao)+am;
 c+=vec3f(.04)*pow(1.-abs(dot(N,V)),4.)*E*.10*sh*(1.-ff);fo.v=vel(o,1.,shr(am,c)*.6);
 // stalks close by keep their shape: the blur still says speed, but does not wipe them out. small tufts at the asphalt's rim go with the ground they stand in
 fo.v.z=mix(1.,.72*(1.-.4*close(o.w)),smoothstep(.45,.75,o.sd.z));fo.c=vec4f(fog(c,o.w),1.);return fo;}
// waxy green leaves, shifting from old to new growth, a little different on every tree and every spray
fn leafy(c:vec3f,uv:vec2f,b:f32,lf:f32)->vec3f{let k=vn2(uv*34.+b*61.);var a=c*mix(vec3f(.84,.95,1.08),vec3f(1.16,1.00,.92),b*b)*(.80+.34*fract(b*13.7));a=mix(vec3f(lum3(a))*mix(vec3f(1.),vec3f(.93,1.02,.84),lf),a,mix(.72,.50,lf));let kd=fract(b*7.9);a*=mix(vec3f(1.),select(select(vec3f(.94,.92,.90),vec3f(.80,.92,1.02),kd<.70),vec3f(.56,.68,.60),kd<.36),lf);a=mix(a,vec3f(lum3(a))*vec3f(1.04,1.02,.86),.26*lf);a=mix(a,lum3(a)*mix(vec3f(.46,1.04,.24),vec3f(.74,1.28,.35),kd),lf*.84);return a*mix(vec3f(1.),mix(vec3f(.80,.86,.98),vec3f(1.24,1.12,.92),k),lf);}
// right before the camera a scanned leaf is eight dots long and melts into a blob. there single leaves are drawn into the green instead: pointed, each turned its own way and folded along its middle.
// x: how far outside the nearest leaf, yz: which way that leaf leans on the card, w: its number
fn leaf1(uv:vec2f)->vec4f{let p=uv*vec2f(330.);let b=floor(p-.5);var o=vec4f(9.,0.,0.,0.);for(var i=0;i<4;i++){let c=b+vec2f(f32(i&1),f32(i>>1u));for(var k=0;k<2;k++){let h=h21(c*1.31+f32(k)*17.+3.);let g=h21(c*2.17+f32(k)*31.+9.);let a=h*6.2831853;let e=p-c-.5-vec2f(cos(g*40.),sin(g*40.))*.34;let q=vec2f(e.x*cos(a)+e.y*sin(a),e.y*cos(a)-e.x*sin(a));let l=.74+.34*g;let d=abs(q.y)-.27*l*(1.-sq2(q.x/l))*(1.+.35*q.x/l);if(d<o.x&&abs(q.x)<l){let f=clamp(q.y*9.,-1.,1.)*.42;o=vec4f(d,vec2f(-sin(a),cos(a))*f+vec2f(cos(g*70.),sin(g*70.))*.38,g);}}}return o;}
fn near1(gx:vec2f,gy:vec2f,mo:f32,j:f32)->bool{return -.5*log2(max(max(dot(gx,gx),dot(gy,gy))*4194304.,1e-9))-mo*3.>.75+j*.6;}
// scanned trees and scrub: cards of real leaves, with bark on the limbs
// a crown is boughs with air between them, not one ball: whole sprays are left away, always the same ones
fn air(P:vec3f)->bool{return sin(P.x*2.1+1.6*sin(P.y*1.7+P.z*.6))*sin(P.z*2.3+1.4*sin(P.x*1.3+P.y*1.1))>.38;}
// cut out first, coloured in afterwards: this pass only says where there is a leaf, so that of all the leaves behind one another only the front one is lit, and nothing behind a crown is
@fragment fn fsTreeZ(o:VO){let V=normalize(F.cam.xyz-o.w);let uv=o.a.xy;let gx=dpdx(uv)*F.cF.w;let gy=dpdy(uv)*F.cF.w;let G=arah(cross(dpdx(o.w),dpdy(o.w)),V);if(gone(o.fd,o.p.xy)||inTheWay(o.w,o.p.xy)){discard;}if(o.a.z>19.5){return;}
 let ly=i32(o.a.z-9.5);let mo=smoothstep(1.5,9.,length((o.c.xy/o.c.w-o.q.xy/o.q.w)*F.res.xy)*.5);let gk=mix(.35,.80,mo); // what rushes past is never seen twice in one place, so its dots can't average out: there the leaf is drawn softer and cut cleaner
 let t=textureSampleGrad(tTree,sW,uv,ly,gx*gk,gy*gk);let mip=max(0.,.5*log2(max(dot(gx,gx),dot(gy,gy))*4194304.)); // farther off the picture shrinks and its cover thins: make up for it
 if(near1(gx,gy,mo,noiseT(o.p.xy+11.))&&t.g>t.r*.9){if(t.a*smoothstep(.14,.42,abs(dot(G,V)))<.16||air(o.w)||leaf1(uv).x>0.){discard;}return;}
 if(min(t.a*(1.+.22*mip),1.)*smoothstep(.14,.42,abs(dot(G,V)))<mix(.42,mix(.22+.46*noiseT(o.p.xy),.34+.14*noiseT(o.p.xy),mo),sat(mip*.7+.15))||air(o.w)){discard;}}
@fragment fn fsTree(o:VO)->FO{let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;near_(F.brd.x,.5);let uv=o.a.xy;let gx=dpdx(uv)*F.cF.w;let gy=dpdy(uv)*F.cF.w;var G=arah(cross(dpdx(o.w),dpdy(o.w)),V);G*=select(-1.,1.,dot(G,V)>0.);let M=frameOf(o.w,G,uv);var fo:FO;let b=o.sd.x;
 if(o.a.z>19.5){let ly=i32(o.a.z-19.5);let G2=normalize(o.n);let M2=mat3x3f(M[0],M[1],G2);let t=textureSampleGrad(tProp,sW,uv,BENDA[ly],gx,gy).rgb;let n=textureSampleGrad(tPropN,sW,uv,BENDA[ly],gx,gy).rgb*2.-1.;let N=normalize(M2*vec3f(n.xy*1.2,max(n.z,.2)));let alb=t*(.80+.35*b);let sh=shadowW(o.w,G2,noiseT(o.p.xy),6,o.sd.y)*shadowR(o.w,G2,o.p.xy).x;let ao=clamp(o.a.w*1.5,.30,1.);let am=alb*mix(o.l.rgb,env(N,0)*clamp(lum3(o.l.rgb)/up0(),.35,1.3),.6)*ao*(.6+.4*n.z);
  // where boughs fork the bark is a few broad flat faces. right beside the road one of them in full sun would streak past as an orange blot: there it is as grey and dim as the crown round it
  let by=smoothstep(24.,10.,distance(F.cam.xyz,o.w));let c=(mix(alb,vec3f(lum3(alb)),.55*by)/PI*sat(dot(N,L))+sunSpec(N,V,L,.8,vec3f(.035)))*E*sh*(1.-.86*by)+am;fo.v=vel(o,1.,shr(am,c)*.8);fo.c=vec4f(fog(c,o.w),1.);return fo;}
 let ly=i32(o.a.z-9.5);let mo=smoothstep(1.5,9.,length((o.c.xy/o.c.w-o.q.xy/o.q.w)*F.res.xy)*.5);let gk=mix(.35,.80,mo); // what rushes past is never seen twice in one place, so its dots can't average out: there the leaf is drawn softer and cut cleaner
 let t=textureSampleGrad(tTree,sW,uv,ly,gx*gk,gy*gk);let mip=max(0.,.5*log2(max(dot(gx,gx),dot(gy,gy))*4194304.)); // farther off the picture shrinks and its cover thins: make up for it
 let q=textureSampleGrad(tTreeN,sW,uv,ly,gx*.45,gy*.45);let xy=q.xy*2.-1.;let U=M[0];let W=-M[1];var N=normalize(U*xy.x+W*xy.y+normalize(cross(U,W))*sqrt(max(1.-dot(xy,xy),.04)));if(dot(N,V)<0.){N=-N;}var own=1.;if(near1(gx,gy,mo,.35)&&t.g>t.r*.9){let l=leaf1(uv);if(l.x<9.){N=normalize(N+(U*l.y+W*l.z)*1.1);own=(.72+.56*l.w)*(1.+.35*smoothstep(.02,.0,abs(l.x+.27)));}}
 // far off one card is the whole tree: its light goes round the crown as round a ball, and with the sun behind it the middle is in its own shade
 let wh=smoothstep(60.,125.,distance(F.cam.xyz,o.w));let C=normalize(normalize(o.n)+V*.45*wh);let S=normalize(N*.62+C*.55);let self_=mix(1.,.30+.70*smoothstep(-.70,.40,dot(C,L)),wh);
 let lf=smoothstep(.84,.94,t.g/max(t.r,1e-4));let alb=leafy(t.rgb,uv,b,lf)*.92*own;let tr=alb*vec3f(.88,1.08,.50)*lf;let ao=clamp(q.z*1.35,.12,1.);
 // with the sun behind it a crown glows where it is thin, along its edge, and stays dark in the middle, where the light has many leaves to pass
 let thin=smoothstep(.30,.92,1.-abs(dot(normalize(o.n),V)));
 let sh=shadowW(o.w,vec3f(0.,0.,1.),noiseT(o.p.xy),4,o.sd.y)*shadowR(o.w,vec3f(0.,0.,1.),o.p.xy).x;let nl=dot(N,L);
 let dk=max(dim(o.l.rgb),(1.-sh)*.6)*smoothstep(80.,20.,distance(F.cam.xyz,o.w)); // scrub on a shaded bank is lit by the sunny half of the road as well, or its grey leaves turn teal
 let am=alb*mix(vec3f(1.),vec3f(3.30,2.95,1.95),dk)*mix(o.l.rgb,env(normalize(S+vec3f(0.,0.,.35)),0)*clamp(lum3(o.l.rgb)/up0(),.42,1.3),.6)*mix(ao,max(ao,.45),dk);
 let Es=E*sh*self_;var c=(alb*sat(dot(S,L)*.85+.15)*smoothstep(-.35,.25,nl)*1.34+tr*sat(-nl*.8+.25)*mix(.55,1.05,thin)+tr*mix(.20,1.25,thin)*pow(sat(dot(-V,L)),5.))/PI*Es*(.22+.78*ao)+am;
 // a hard, waxy leaf: a glint of the sun, and a little of the sky along its flat side, which is what turns these trees grey-green
 let gl=sat(mip*.55); // farther off the glints of a thousand leaves average out to little, or sunlit crowns turn white
 c+=(min(sunSpec(N,V,L,mix(.34,.56,gl),vec3f(.04)),vec3f(mix(.095,.014,gl)))*Es+o.l.rgb*(.012+.10*pow(1.-abs(dot(N,V)),4.)))*ao*(.25+.75*lf);
 fo.v=vel(o,1.,shr(am,c)*.6);fo.v.z=.97;fo.c=vec4f(fog(c,o.w),1.);return fo;}
// the same plants as flat pictures, on the hills
@fragment fn fsFarT(o:VO)->FO{let L=F.sun.xyz;let E=F.sunE.rgb;near_(F.brd.x,.5);let ly=i32(o.a.z-39.5);let gx=dpdx(o.a.xy)*F.cF.w;let gy=dpdy(o.a.xy)*F.cF.w;let t=textureSampleGrad(tTree,sW,o.a.xy,ly,gx,gy);let mip=max(0.,.5*log2(max(dot(gx,gx),dot(gy,gy))*4194304.));if(min(t.a*(1.+.25*mip),1.)<.06+.88*noiseT(o.p.xy)){discard;}
 let q=textureSampleGrad(tTreeN,sW,o.a.xy,ly,gx,gy);let V=normalize(F.cam.xyz-o.w);let C=normalize(o.n);let xy=q.xy*2.-1.;let U=normalize(vec3f(-V.y,V.x,1e-5));let N=normalize(U*xy.x+vec3f(0.,0.,xy.y)+normalize(vec3f(V.xy,1e-5))*sqrt(max(1.-dot(xy,xy),.04)));let S=normalize(N*.55+C*.7);
 let lf=smoothstep(.84,.94,t.g/max(t.r,1e-4));let b=o.sd.x;let alb=leafy(t.rgb,o.a.xy,b,lf)*.92;let ao=clamp(q.z*1.3,.08,1.)*(.35+.65*smoothstep(0.,.45,o.a.w));let nl=dot(S,L);
 let sh=o.l.w;let am=alb*mix(o.l.rgb,env(normalize(S+vec3f(0.,0.,.35)),0)*clamp(lum3(o.l.rgb)/up0(),.35,1.3),.5)*ao;let back=pow(sat(dot(-V,L)),5.);let thin=smoothstep(.30,.92,1.-abs(dot(C,V)));
 let c=(alb*sat(nl*.85+.15)+alb*vec3f(.98,1.12,.55)*lf*(mix(.16,.34,thin)*sat(-nl*.7+.3)+mix(.14,1.15,thin)*back))/PI*E*sh*(.30+.70*smoothstep(-.70,.40,dot(C,L)))*(.20+.80*ao)+am;var fo:FO;fo.v=vel(o,1.,0.);fo.v.z=.97;fo.c=vec4f(fog(c,o.w),1.);return fo;}
// ---------- the MPV and the goods truck: everything on the shell is drawn from where the point sits on the car
struct CV{@builtin(position) p:vec4f,@location(0) w:vec3f,@location(1) n:vec3f,@location(2) r:vec3f,@location(3) rn:vec3f,@location(4) c:vec4f,@location(5) q:vec4f,@location(6) @interpolate(flat) k:vec3f};
fn carW(a:vec4f,g:f32,p:vec3f)->vec3f{let s=sin(a.w);let c=cos(a.w);let f=normalize(vec3f(s,c,-g));let r=vec3f(c,-s,0.);return a.xyz+r*p.x+f*p.y+cross(r,f)*p.z;}
// Work in vehicle space (+y forward). Only the sprung body pitches and rolls.
// Bike frames and wheels bank together about the line through the contact patches.
struct AxlePose {p:vec3f,n:vec3f};
fn axlePose(i:i32,pos:vec3f,normal:vec3f,wheel:bool)->AxlePose{
 let snA=F.suspension[2*i];let csA=F.suspension[2*i+1];let axle=F.rig[i*4+2].zw;let tyre=F.rig[i*4+3].xy;let bike=tyre.y<.01;
 var p=pos;var n=normal;
 if(wheel){
  let front=abs(p.y-axle.x)<abs(p.y-axle.y);
  let hub=vec3f(sign(p.x)*tyre.y,select(axle.y,axle.x,front),tyre.x);
  p-=hub;
  let c=csA.w;let s=snA.w;
  p=vec3f(p.x,p.y*c+p.z*s,p.z*c-p.y*s);n=vec3f(n.x,n.y*c+n.z*s,n.z*c-n.y*s);
  if(front){
   let cs=csA.x;let sn=snA.x;
   p=vec3f(p.x*cs+p.y*sn,p.y*cs-p.x*sn,p.z);n=vec3f(n.x*cs+n.y*sn,n.y*cs-n.x*sn,n.z);
  }
  p+=hub;
 }else{
  let c=csA.y;let s=snA.y;
  p=vec3f(p.x,p.y*c+(p.z-tyre.x)*s,tyre.x+(p.z-tyre.x)*c-p.y*s);n=vec3f(n.x,n.y*c+n.z*s,n.z*c-n.y*s);
 }
 if(bike||!wheel){
  let h=select(tyre.x,0.,bike);let s=snA.z;let c=csA.z;
  p=vec3f(p.x*c+(p.z-h)*s,p.y,h+(p.z-h)*c-p.x*s);n=vec3f(n.x*c+n.z*s,n.y,n.z*c-n.x*s);
 }
 return AxlePose(p,n);
}
fn trafficFade(ii:u32)->f32{
 let much=ii>>5u;
 if(much==0u){return 1.;}
 return f32(much&127u)/127.*select(1.,-1.,much>127u);
}
@vertex fn vsCar(v:VI,@builtin(instance_index) ii:u32)->CV{
 var o:CV;let i=i32(ii&31u);let a=F.carA[i];let g=F.carC[i].w;
 let pose=axlePose(i,v.p,v.n,v.a.x==1.);
 let W=vec4f(carW(a,g,pose.p),1.);o.w=W.xyz;o.p=F.vp*W;o.c=F.vpN*W;o.q=F.vpP*vec4f(carW(F.carB[i],g,pose.p),1.);
 o.n=carW(vec4f(0.,0.,0.,a.w),g,pose.n);o.r=v.p;o.rn=v.n;o.k=vec3f(v.a.x,f32(i),trafficFade(ii));return o;
}
// The roadside models are built facing -y. A hundred added to the material tags a wheel.
fn rangka(v:VI,ii:u32)->VO{
 let i=i32(ii&31u);let a=F.carA[i];let C=F.carC[i];let stop=step(1.,C.x);
 var m=v.a;let wheel=m.z>99.5;if(wheel){m.z-=100.;}
 var local=vec3f(-v.p.xy,v.p.z);
 // Loose fodder tips trail and flutter, with no motion under the lashings.
 if(m.z>35. && m.z<35.5){
  let loose=(m.z-35.)/.375;
  let speed=smoothstep(0.,18.,C.y);
  let phase=F.t.x*(4.+speed*9.)+dot(v.p,vec3f(7.,3.,5.));
  let flutter=sin(phase)+.37*sin(phase*1.67);
  local+=loose*vec3f(.011*flutter*(speed+.2),-.033*speed,.018*flutter*(speed+.15));
  m.z=35.;
 }
 let pose=axlePose(i,local,vec3f(-v.n.xy,v.n.z),wheel);
 let p=pose.p;let n=pose.n;
 if(m.z>7.9&&m.z<8.9&&m.x>.2&&m.y<.05){m=vec4f(m.xy*mix(.55,3.4,stop),m.z,m.w*mix(.55,3.4,stop));}
 var o=fin(carW(a,C.w,p),carW(vec4f(0.,0.,0.,a.w),C.w,n),m,vec3f(F.rig[i*4+3].w,1.,-1.-f32(i)),vec4f(vec3f(up0()),1.));o.q=F.vpP*vec4f(carW(F.carB[i],C.w,p),1.);o.fd=trafficFade(ii);return o;}
@vertex fn vsRig(v:VI,@builtin(instance_index) ii:u32)->VO{return rangka(v,ii);}
// vs, vsI and vsRig in one, for WebGL: there every pair of vertices and dots is compiled by itself, and fsMisc, which all three draw with, is the slowest of all (KEMBAR in shaders.ts)
@vertex fn vsSemua(v:VI,i:IN,@builtin(instance_index) ii:u32,@location(15) cara:f32)->VO{if(cara<.5){return fin(v.p,v.n,v.a,vec3f(0.),i.l);}if(cara<1.5){var o=things(v,i);o.fd=i.fd;return o;}return rangka(v,ii);}
fn bx(p:vec2f,c:vec2f,h:vec2f,r:f32)->f32{let q=abs(p-c)-h+r;return length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.)-r;}
fn ln(x:f32,w:f32,e:f32)->f32{return 1.-smoothstep(w-e,w+e,abs(x));}
// what the paint and glass of a car mirror. d is seen from the car: x to its right, y forward. below the horizon the road it drives on, with the line in its middle, the car's own shade and the grass beyond;
// above it the sky of this place, with a dark uneven row of brush and trees standing against it
fn mirror(ci:i32,p:vec3f,d:vec3f,R:vec3f,r:f32)->vec3f{let up=env(vec3f(0.,0.,1.),0);
 // outside the glare of the sun the sky is warm only in a low band and turns blue above it, so paint and glass show that band and do not take one colour all over
 let sk=mix(envR(R,r),up*vec3f(.92,1.02,1.12),smoothstep(.95,.35,dot(R.xy,F.sun.xy))*smoothstep(.0,.20+r*.3,d.z)*.90);
 let az=atan2(d.x,d.y);let sc=F.carA[ci].xy;let v=az*5.5+dot(sc,vec2f(.021,.017));let tl=.030+.085*sq(vn2(vec2f(v,3.)))+.085*smoothstep(.55,.9,vn2(vec2f(v*.43,9.)))+.022*vn2(vec2f(v*5.3,1.))+smoothstep(.30,.75,abs(d.x))*(.03+.10*vn2(vec2f(v*.8,5.)));let w=.012+r*.25;
 var c=mix(sk,mix(vec3f(.030,.027,.016),vec3f(.075,.060,.030),vn2(vec2f(v*9.,d.z*40.)))*(up*.9+F.sunE.rgb*.05),(1.-smoothstep(tl-w,tl+w,d.z))*smoothstep(.02,.35,abs(d.x))*.9);
 if(d.z<.03){let t=(p.z+.02)/max(-d.z,.004);let h=p.xy+d.xy*t;let b=.02+r*t*.5;let m=h.x+2.10;var g=mix(vec3f(.075,.070,.066),vec3f(.185,.150,.090),smoothstep(1.62-b,1.90+b,h.x)+smoothstep(-5.75+b,-6.0-b,h.x))*(.80+.4*vn2(vec2f(h.x*3.,h.y*.35+sc.y)));
  g=mix(g,vec3f(.52,.29,.035),(1.-smoothstep(.05,.05+b,abs(abs(m)-.105)))*min(1.,.06/b));g=mix(g,vec3f(.42,.41,.38),(1.-smoothstep(.05,.05+b,abs(h.x-1.28)))*min(1.,.06/b));
  let l=carP(ci,F.sun.xyz);let H=vec3f(h,-.02);let sh=1.-max(slab(H,l,vec3f(-.86,-2.27,.10),vec3f(.86,2.29,.93)),slab(H,l,vec3f(-.67,-1.98,.92),vec3f(.67,.66,1.385)));
  let q=abs(h)-vec2f(.70,2.0);let ao=smoothstep(-.4,.7,length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.));let gr=g*(F.sunE.rgb*sat(F.sun.z)/PI*sh+up*ao*.85)+F.sunE.rgb*sh*.014*pow(sat(dot(R*vec3f(1.,1.,-1.),F.sun.xyz)),24.);c=mix(gr,c,smoothstep(-.03,.03,d.z));}
 // the car going by slides along the doors: its body and whoever sits in it, as round bars
 let rp_=F.rm[3].xyz-F.carA[ci].xyz;if(F.bod[0].w<=0.&&dot(rp_,rp_)<60.){let a=carP(ci,rp_);let f=carP(ci,F.rm[1].xyz);let D=normalize(d);let li=up*.9+F.sunE.rgb*.05;
  c=mix(c,vec3f(.16,.20,.23)*li,.85*near2(p,D,a+vec3f(0.,0.,.44)-f*1.55,a+vec3f(0.,0.,.44)+f*1.55,.40,.10));c=mix(c,vec3f(.18,.16,.14)*li,.8*near2(p,D,a+vec3f(0.,0.,.92)-f*.42,a+vec3f(0.,0.,1.12)-f*.38,.13,.05));}
 return c;}
fn sq(x:f32)->f32{return x*x;}
// how much of a round bar with a soft edge a ray meets: 1 through its middle, 0 beside it
fn near2(o:vec3f,d:vec3f,a:vec3f,b:vec3f,r:f32,w:f32)->f32{let u=b-a;let v=a-o;let B=dot(u,d);let A=dot(u,u);let k=sat((B*dot(d,v)-dot(u,v))/max(A-B*B,1e-5));let q=v+u*k;let t=dot(q,d);return (1.-smoothstep(r-w,r+w,length(q-d*t)))*step(0.,t);}
// where a ray meets a round bar from a to b, and how far along it: for the driver's arms and neck. behind the eye when it misses
fn bar(o:vec3f,d:vec3f,a:vec3f,b:vec3f,r:f32)->vec2f{let ba=b-a;let oa=o-a;let bb=dot(ba,ba);let bd=dot(ba,d);let bo=dot(ba,oa);let A=bb-bd*bd;let B=bb*dot(d,oa)-bo*bd;let h=B*B-A*(bb*dot(oa,oa)-bo*bo-r*r*bb);if(h<0.){return vec2f(-1.);}let t=(-B-sqrt(h))/A;let y=bo+t*bd;if(y<0.||y>bb){return vec2f(-1.);}return vec2f(t,y/bb);}
// the same for an egg with half-axes e
fn egg(o:vec3f,d:vec3f,c:vec3f,e:vec3f)->f32{let q=(o-c)/e;let k=d/e;let A=dot(k,k);let B=dot(q,k);let h=B*B-A*(dot(q,q)-1.);if(h<0.){return -1.;}return (-B-sqrt(h))/A;}
const GLY=array<u32,36>(0xa33ae62eu,0x3u,0x884210c4u,0x3u,0xc226422eu,0x7u,0xa306422eu,0x3u,0x11f4a988u,0x2u,0xa3083c3fu,0x3u,0xa317842eu,0x3u,0x8422221fu,0x0u,0xa317462eu,0x3u,0xa10f462eu,0x3u,0x52519531u,0x4u,0xc2108421u,0x7u,0x5257c62fu,0x4u,0x842109fu,0x1u,0x1518c631u,0x1u,0x631fc631u,0x4u,0x631fc62eu,0x4u,0xa31e862eu,0x3u);
fn gly(i:u32,p:vec2f)->f32{if(p.x<0.||p.x>4.||p.y<0.||p.y>6.){return 0.;}let k=u32(p.y)*5u+u32(p.x);return f32((GLY[i*2u+k/32u]>>(k%32u))&1u);}
// AG, four digits and a local suffix. p: metres from its upper left corner as one reads it
fn plateC(ci:i32,p:vec2f,e:f32)->vec3f{let q=vec2f(p.x/.256*8.,p.y/.062);let ce=floor(q.x);let f=vec2f((fract(q.x)-.5)*6.6+2.,q.y*7.-.5);var ink=0.;if(ce>=0.&&ce<8.){let u=h21(vec2f(f32(ci)*17.+3.,ce*7.+1.));let gi=select(select(u32(u*9.99),10u+u32(u*5.99),ce>5.5),16u+u32(ce),ce<2.);
    let b0=floor(f);let fr=f-b0;let v=mix(mix(gly(gi,b0),gly(gi,b0+vec2f(1.,0.)),fr.x),mix(gly(gi,b0+vec2f(0.,1.)),gly(gi,b0+vec2f(1.,1.)),fr.x),fr.y);ink=smoothstep(.36,.50,v);}return mix(vec3f(.60,.58,.50),vec3f(.02,.035,.09),ink*smoothstep(.02,.006,e));}
// the bonnet a body has fallen onto: sheet metal gives way in a few flat faces that meet in sharp creases. xy: how steep the face is here, z: how deep
fn hollow(p:vec2f)->vec3f{let D=.046*F.hurt.z;let q=p-F.hurt.xy+(vec2f(vn2(p*4.3+3.),vn2(p*4.3+17.))-.5)*.17+(vec2f(vn2(p*13.+5.),vn2(p*13.+31.))-.5)*.022;
 // xy: which way a face rises, z: how steeply, w: how far it lies from the middle, so that they meet along lines and not in one point
 let C=array<vec4f,5>(vec4f(.95,.31,.15,-.004),vec4f(-.30,.95,.17,.003),vec4f(-.98,-.18,.085,.010),vec4f(-.34,-.94,.16,-.006),vec4f(.62,-.78,.11,.006));
 var m=-9.;for(var i=0;i<5;i++){m=max(m,dot(q,C[i].xy)*C[i].z+C[i].w);}var g=vec2f(0.);var k=0.;for(var i=0;i<5;i++){let w=exp((dot(q,C[i].xy)*C[i].z+C[i].w-m)*1100.);g+=C[i].xy*C[i].z*w;k+=w;}
 // its rim runs out softly on one side and stands as an edge on the other. one crease goes on from there toward the wing
 let so=mix(.004,.030,smoothstep(-.12,.16,q.x*.8-q.y*.6));let f=vec2f(dot(q,vec2f(.86,.51)),dot(q,vec2f(-.51,.86))+.03);let r=smoothstep(-.005,.005,f.y)*2.-1.;
 return vec3f(g/k*smoothstep(0.,so,D-m)-vec2f(-.51,.86)*r*exp(-abs(f.y)*24.)*smoothstep(.16,.26,f.x)*smoothstep(.62,.30,f.x)*F.hurt.z*.075,max(D-m,0.));}
@fragment fn fsCar(o:CV,@builtin(front_facing) ff_:bool)->FO{if(gone(o.k.z,o.p.xy)){discard;}let r=o.r;let ax=abs(r.x);var rn=normalize(o.rn);let kd=i32(o.k.x+.5);let ff=ff_;let ci=i32(o.k.y+.5);let yw=select(-1.32,1.36,r.y>0.);let wd=length(vec2f(r.y-yw,r.z-.318));
 let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;var N=normalize(o.n);if(!ff){N=-N;}let e=distance(F.cam.xyz,o.w)*F.cR.w+.0004;near_(F.prb[ci*12+38].w,.5);if(kd==0&&ax>.50&&r.z<.72&&wd<.366&&ff){discard;} // the far side stays whole seen from within, or one looks through both wheel arches at the road beyond
 let stp=step(1.5,F.carC[ci].r);var alb=F.carC[ci].rgb-vec3f(2.*stp,0.,0.);var rg=.40;var film=0.;var f0=vec3f(.04);var coat=1.;var emi=vec3f(0.);var occ=mix(.62,1.,smoothstep(.10,.80,r.z));var flat_=vec4f(0.);var thru=vec3f(0.);var gl=0.;
 if(kd==0){let side=smoothstep(.45,.65,abs(rn.x));let spl=smoothstep(.80,.25,wd)*step(r.y,yw+.1)+smoothstep(.55,.20,abs(r.z-.36))*.4;let dn=fb2(r.yz*vec2f(2.2,8.)+vec2f(r.x,f32(ci)*7.));alb*=.78;let dirt=sat(smoothstep(.80,.22,r.z)*(.25+.95*dn)*.85+spl*side*(.35+.6*fb2(r.yz*vec2f(6.,17.)+3.))*.55+.16*fb2(r.yx*5.)*(1.-side)+.10*vn2(r.yz*90.)*side);alb=mix(alb,vec3f(.27,.215,.150),dirt*.52);rg=mix(.38,.78,sat(dirt));coat=1.-.8*sat(dirt);
  var k=max(max(ln(r.y-.72,.0032,e),ln(r.y+.44,.0032,e)),ln(r.y+1.16,.0032,e))*side*step(.30,r.z);k=max(k,ln(r.z-.305,.0030,e)*side*step(.41,wd)*step(abs(r.y),2.12));k=max(k,ln(r.y-1.13,.0032,e)*step(.6,rn.z));
  let fl=bx(vec2f(r.y,r.z),vec2f(-1.66,.800),vec2f(.075,.065),.02);k=max(k,ln(fl,.0022,e)*side*step(0.,r.x));k=max(k,ln(ax-.700+.02*(r.y-1.13),.0030,e)*step(1.14,r.y)*step(.6,rn.z)*.9);k*=min(1.,.0044/e+.25); // a gap thinner than a dot is a faint line, not a black one
  {var g=9.;var gn_=vec2f(0.);let dl=vec3f(r.y-.72,r.y+.44,r.y+1.16);for(var i=0;i<3;i++){if(abs(dl[i])<abs(g)&&r.z>.30){g=dl[i];gn_=vec2f(1.,0.);}}if(abs(r.z-.305)<abs(g)){g=r.z-.305;gn_=vec2f(0.,1.);}
   occ*=1.-.40*exp(-sq(g/.011))*side;let lip=exp(-sq((abs(g)-.0062)/.0026))*side*sign(g)*(1.-smoothstep(.0015,.005,e));N=normalize(N-carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(0.,gn_.x*lip*.30,gn_.y*lip*.30)));
   // doors and wings bulge: below their widest line they mirror the road, above it bank and sky, and the horizon runs along them. sheet metal is never quite flat, so it wavers
   let pw=vec2f(r.y*2.1+f32(ci)*3.,r.z*4.7);N=normalize(N+carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(0.,.011*sin(pw.x*2.7+pw.y*.8),.011*sin(pw.y*1.6-pw.x*1.9)+(r.z-.60)*.95*step(r.z,.93)))*side);}
  let rs=bx(vec2f(r.z,0.),vec2f(.520,0.),vec2f(.017,1.),.004);let rub=(1.-smoothstep(-e,e,rs))*side*step(.40,wd);let ml=(1.-smoothstep(-e,e,bx(vec2f(r.y,r.z),vec2f(select(-2.02,1.93,r.y>0.),.600),vec2f(.045,.019),.006)))*side;
  alb*=1.-.94*k;coat*=1.-k;f0*=1.-.9*k;occ*=1.-.85*k;if(rub>.01){alb=mix(alb,vec3f(.016),rub);rg=mix(rg,.55,rub);coat*=1.-.85*rub;}if(ml>.01){alb=mix(alb,select(vec3f(.42,.012,.008),vec3f(.60,.20,.012),r.y>0.),ml);rg=mix(rg,.18,ml);}
  let hr=min(bx(r.yz,vec2f(-.27,.829),vec2f(.074,.036),.03),bx(r.yz,vec2f(-1.02,.829),vec2f(.074,.036),.03))+(1.-side);{let dp=1.-smoothstep(-.012,.006+e,hr);alb*=1.-.75*dp;occ*=1.-.65*dp;coat*=1.-.8*dp;}
  let ch=ln(r.z-.664,.0060,e)*side*step(.405,wd);
  // creases: along the flank under the handles, and two that run up the bonnet
  {let cr=(r.z-.742)/.012;let k1=exp(-cr*cr)*side;let hd=(ax-.40+.05*(r.y-1.13))/.018;let k2=exp(-hd*hd)*step(1.14,r.y)*step(.6,rn.z);N=normalize(N+carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(sign(r.x)*k2*.17,0.,-k1*.34)));}
  if(F.hurt.z>0.&&i32(F.hurt.w)==ci&&r.y>1.14&&rn.z>.5){let h=hollow(r.xy);flat_=vec4f(N,sat(h.z*60.));N=normalize(N-carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(h.xy,0.)));occ*=1.-.25*sat(h.z*14.);rg=min(rg+.13*sat(h.z*60.),.8);} // stretched paint goes dull
  let flake=enamel(r,e);
  alb*=1.+.08*flake;rg=clamp(rg-.055+.046*flake,.12,.86);
  f0+=vec3f(.01*flake);
  // glass, seen as where the windows are cut out of the shell
  let yf=.34+(1.628-r.z)*1.15;let yr=-1.93-(1.623-r.z)*.47;var g=1.;if(abs(rn.x)>.55){g=max(max(.968-r.z,r.z-1.545),max(r.y-yf+.19,yr+.19-r.y));g=max(g,max(.056-abs(r.y+.44),.052-abs(r.y+1.16)));}else if(rn.y>.18&&r.y<1.14){g=max(max(.990-r.z,r.z-1.59),ax-.742+.30*(r.z-.975));}else if(rn.y<-.2&&r.z>.96){g=max(max(1.03-r.z,r.z-1.562),ax-.725+.30*(r.z-.975));}
  gl=1.-smoothstep(-e,e,g);let ru=(1.-smoothstep(.021-e,.021+e,g))*(1.-gl);
  if(ch>.01){N=normalize(N+vec3f(0.,0.,.55*ch));alb=mix(alb,vec3f(.02),ch);f0=mix(f0,vec3f(.58,.57,.55),ch);rg=mix(rg,.22,ch);coat*=1.-ch;}
  if(ru>.01){alb=mix(alb,vec3f(.012),ru);rg=mix(rg,.7,ru);coat*=1.-ru;}
  if(r.y>2.19){let p=vec2f(ax,r.z);let pan=bx(p,vec2f(0.,.700),vec2f(.790,.098),.03);let lc=p-vec2f(.612,.701);let lr=length(lc);let gr=bx(p,vec2f(0.,.700),vec2f(.500,.076),.012);let ts=bx(p,vec2f(.745,.701),vec2f(.030,.076),.012);let itk=bx(p,vec2f(0.,.312),vec2f(.46,.034),.015);
   if(pan<0.||itk<0.){alb=vec3f(.050,.048,.046);f0=vec3f(.04);rg=.42;coat=.35;occ*=.9;if(itk<0.){alb*=.4;occ*=.5;}}
   let W0=vec4f(0.,0.,0.,F.carA[ci].w);let D0=-carP(ci,V);let sl0=D0.xz/max(-D0.y,.15);
   // the grille: six satin bars, each rounded, with the dark of the radiator behind them. what lies deeper is looked up where the eye's ray gets to, so the gaps open and close as the car comes
   if(gr<0.){let pt=.02533;let y=(r.z-.624)/pt;let v=(fract(y)-.5)*2.;let w=.62;let sl=1.-smoothstep(w-e*70.,w+e*70.,abs(v));let up=clamp(v/w,-1.,1.);let yb=(r.z+sl0.y*.030-.624)/pt;let bk=ln(fract(yb)-.5,.30,e*40.);let xb=r.x+sl0.x*.045;let fin=.6+.4*sin(xb*900.)*(1.-smoothstep(.001,.004,e));
    let post=ln(abs(r.x)-.250,.006,e)+ln(r.x,.007,e);let front=max(sl,sat(post));alb=mix(vec3f(.016,.015,.014)*fin*(1.-.55*bk),vec3f(.215,.210,.200),front);f0=mix(vec3f(.015),vec3f(.50,.49,.47),front);rg=.36;coat=0.;occ*=mix(.30,mix(.62,1.,sat(up*.5+.5)),front);N=normalize(N+carW(W0,0.,vec3f(0.,0.,up*.95))*sl);
    occ*=.5+.5*smoothstep(0.,.018,.776-r.z);let bd=length(vec2f(r.x,r.z-.700));if(bd<.044){let sun_=step(bd,.030)*step(0.,r.z-.694);alb=mix(vec3f(.02,.05,.09),vec3f(.62,.24,.03),sun_);f0=mix(vec3f(.04),vec3f(.58),step(.037,bd));rg=.2;occ=.9;coat=.5;}}
   if(ts<0.){let fl=.80+.30*sin(r.z*620.)*(1.-smoothstep(.002,.007,e));alb=vec3f(.92,.30,.018)*fl;f0=vec3f(.05);rg=.12;occ=1.;coat=.8;emi=vec3f(1.,.33,.025)*E.g*.028*fl;}
   // the lamps: a chrome ring, then clear glass over a hollow mirror with the bulb in its middle. by day the mirror shows sky below and road above, and the light is only a point in it
   if(lr<.104){let sx=sign(r.x);let q=lc/.094;if(lr>.094){alb*=.35;occ*=.45;}
    else if(lr<.080){let rk=1.-smoothstep(.002,.008,e);let x=vec2f(lc.x*sx,lc.y);let deep_=.050*(1.-sq(lr/.080));let p2=x+sl0*deep_+vec2f(sin(r.x*430.)*.0035*rk,0.);let n2=normalize(vec3f(-p2.x*7.5,1.,-p2.y*7.5));let rr_=reflect(D0,n2);let sk2=mirror(ci,r,rr_,normalize(carW(W0,F.carC[ci].w,rr_)),.12);let l2=length(p2);
     alb=vec3f(.012);f0=vec3f(.05);rg=.06;occ=1.;coat=1.;N=normalize(carW(W0,F.carC[ci].w,vec3f(q.x*sx*.34,1.,q.y*.34)));let cap=1.-smoothstep(.013-e,.013+e,l2);let hot=exp(-l2*l2*5200.);let halo=exp(-l2*l2*700.);let rib=1.-.38*rk*ln(abs(fract(r.x/.0125)-.5)-.5,.12,.10);
     emi=sk2*.80*mix(vec3f(1.,.98,.94),vec3f(.35),cap)*rib*mix(.45,1.,smoothstep(.080,.066,lr))+vec3f(1.,.84,.60)*(5.5*hot+.42*halo+.05)*pow(sat(-D0.y),5.)*E.g*.15;}
    else{let k=(lr-.0865)/.0075;alb=vec3f(.05);f0=vec3f(.62,.61,.59);rg=.13;occ=1.;coat=0.;N=normalize(N+carW(W0,0.,vec3f(q.x*sx,0.,q.y))*k*1.1);}}
   let c2=1.-smoothstep(.0055-e,.0055+e,min(abs(pan+.005),min(abs(gr),abs(ts))));alb=mix(alb,vec3f(.10),c2);f0=mix(f0,vec3f(.60),c2);rg=mix(rg,.2,c2);occ=mix(occ,1.,c2);emi*=1.-c2;}
  if(r.y<-2.17){// the tailgate is pressed: it bulges a little and breaks over a crease, so that sky, brush and road lie on it one above the other
   let W0=vec4f(0.,0.,0.,F.carA[ci].w);if(r.z<.96){N=normalize(N+carW(W0,0.,vec3f(r.x*.10,0.,(r.z-.74)*1.35+.30*exp(-sq((r.z-.862)/.014)))));}
   let hd=bx(vec2f(r.x,r.z),vec2f(0.,.792),vec2f(.115,.017),.012);{let dp=1.-smoothstep(-.006,.002+e,hd);alb*=1.-.85*dp;occ*=1.-.75*dp;coat*=1.-.9*dp;}
   let tl=bx(vec2f(ax,r.z),vec2f(.690,.705),vec2f(.105,.095),.015);let pt=bx(vec2f(ax,r.z),vec2f(0.,.665),vec2f(.155,.055),.01);if(tl<0.){let am=step(.755,r.z);let wh=step(r.z,.655);let D0=-carP(ci,V);let sl=D0.xz/max(D0.y,.2);let q=vec2f(ax-.690,r.z-.705);let q2=q+vec2f(sl.x*sign(r.x),sl.y)*.035;
    // ribbed glass over a hollow with the bulb in it: dark toward the walls, one hot place that moves as one goes by
    let near=1.-smoothstep(.002,.007,e);let g=abs(fract(q/vec2f(.0150,.0125))-.5)*2.;let rb=1.-near*.55*max(sq(g.x*g.x),sq(g.y*g.y));let bowl=mix(.30,1.,smoothstep(.115,.03,length(q2*vec2f(1.,1.15))));let l2=dot(q2,q2);
    alb=mix(mix(vec3f(.25,.007,.005),vec3f(.42,.13,.008),am),vec3f(.42,.41,.39),wh)*bowl*rb;f0=vec3f(.05);rg=.10;coat=1.;N=normalize(N+carW(W0,0.,vec3f(sign(r.x)*q.x*2.2,0.,q.y*2.4)));
    emi=(vec3f(1.,.040,.012)*(.012*bowl+stp*(.055*bowl+.50*exp(-l2/.0013)))+vec3f(1.,.30,.12)*stp*.75*exp(-l2/.00022))*(1.-am)*(1.-wh)*E.g*rb*sat(dot(normalize(o.n),V)*1.3);
    {let w=q-vec2f(-.052,.018)+sl*.02;emi+=env(vec3f(0.,0.,1.),0)*.55*exp(-(w.x*w.x*.35+w.y*w.y)/.00009);} // the sky stands as one bright spot in the curved glass
    let dv=max(ln(r.z-.755,.0028,e),ln(r.z-.655,.0028,e));alb*=1.-.85*dv;emi*=1.-.9*dv;let bz=1.-smoothstep(.0042-e,.0042+e,abs(tl+.0042));alb=mix(alb,vec3f(.05),bz);f0=mix(f0,vec3f(.58,.57,.55),bz);rg=mix(rg,.18,bz);emi*=1.-bz;}
   if(pt<0.){alb=plateC(ci,vec2f(r.x+.128,.696-r.z),e);rg=.45;coat=.25;}
   let k2=max(max(ln(r.z-.955,.004,e),ln(r.z-.585,.004,e)),ln(ax-.572,.0036,e)*step(.585,r.z)*step(r.z,.955))+1.-smoothstep(.005-e,.005+e,min(abs(tl),abs(pt)));alb*=1.-.85*sat(k2);}
 }else if(kd==1){if(wd<.206){let rr=wd/.206;alb=vec3f(.03);f0=vec3f(.42,.41,.39);rg=.34;occ*=mix(.35,1.,smoothstep(.25,.6,abs(sin(rr*9.))));if(rr<.30){f0=vec3f(.58);rg=.18;}
    // eight slots in the steel, which run together into grey as soon as it rolls
    let sl_=smoothstep(.10,.02,distance(F.carA[ci].xyz,F.carB[ci].xyz));let u_=fract(atan2(r.z-.318,r.y-yw)*1.27324)-.5;let hole=1.-smoothstep(-.03,.03,length(vec2f(u_*2.9*rr,(rr-.66)*3.2))-.36);let hv_=mix(.45*exp(-sq((rr-.66)/.09)),hole,sl_);occ*=1.-.92*hv_;f0*=1.-.85*hv_;alb=mix(alb,vec3f(.17,.135,.095),.35*fb2(r.yz*40.)*(1.-hv_));}else{let an=atan2(r.z-.318,r.y-yw);let dq=fb2(vec2f(wd*60.,an*4.));alb=vec3f(.019,.0185,.018)+vec3f(.075,.062,.047)*sq(dq)*.75;rg=.82;
    // rings on the wall of the tyre, and round its tread three grooves cut across by fine ones
    let w1=smoothstep(.309,.302,wd);let ri=exp(-sq((wd-.238)/.003))+exp(-sq((wd-.268)/.0022))+exp(-sq((wd-.276)/.0022))+exp(-sq((wd-.299)/.003));N=normalize(N+carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(0.,normalize(r.yz-vec2f(yw,.318)))*(exp(-sq((wd-.241)/.003))-exp(-sq((wd-.235)/.003))+exp(-sq((wd-.302)/.003))-exp(-sq((wd-.296)/.003)))*.6*w1));alb*=1.+.9*ri*w1;
    let tx=ax-.735;let sp_=distance(F.carA[ci].xyz,F.carB[ci].xyz);let gv=max(max(ln(tx,.0042,e),ln(abs(tx)-.034,.0042,e)),ln(fract(an*28.+tx*22.)-.5,.10,e*30.)*smoothstep(.10,.02,sp_)*.8)*(1.-w1);alb*=1.-.8*gv;occ*=1.-.6*gv;}coat=0.;occ*=.8;}
 else if(kd==2){let st=1.-smoothstep(.022-e,.022+e,abs(r.z-.440));alb=vec3f(.02);f0=mix(vec3f(.55,.54,.52),vec3f(.03),st);rg=mix(.13,.8,st);coat=0.;{let u=vec2f(r.x*2.3+r.y*1.7+f32(ci),r.z*9.);let w=vn2(u);N=normalize(N+carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(vn2(u+vec2f(.2,0.))-w,0.,(vn2(u+vec2f(0.,.2))-w)*1.3))*.28*(1.-st));} // pressed steel, chromed: what it mirrors breaks up along it
 
  if(r.y>2.3&&ax<.155){// seen from in front the plate's left is the car's right
   alb=plateC(ci,vec2f(.128-r.x,.465-r.z),e);alb*=1.-.8*step(.149,ax);f0=vec3f(.04);rg=.45;}}
 else if(kd==3){alb=vec3f(.012);rg=.6;coat=0.;}else if(kd==4){alb=vec3f(.02);f0=vec3f(.40);rg=.35;coat=0.;occ=1.;}else if(kd==6){alb=vec3f(.02);f0=vec3f(.60,.585,.56);rg=.17+.12*vn2(r.yz*60.);coat=0.;occ=select(1.,smoothstep(2.235,2.262,r.y),r.y>2.1);}
 else{let weave=vn2(r.yz*162.+r.x*37.);alb=vec3f(.026,.108,.221)*(.78+.36*weave);rg=.56;occ=.91;}
 // through the windows: a dark cabin with a driver, seats and wheel, and the far windows bright behind them
 if(gl>.01){let D=-carP(ci,V);let lo=vec3f(-.72,-1.96,.70);let hi=vec3f(.72,1.02,1.582);let a=max((lo-r)/D,(hi-r)/D);let t1=min(min(a.x,a.y),a.z);let q=r+D*t1;var in_=vec3f(.030,.026,.022);var lit=.30;
  // what the ray leaves by: glass if it is at window height, trim if not
  let wy=smoothstep(1.00,1.02,q.z)*(1.-smoothstep(1.54,1.57,q.z));let sideW=a.x<=min(a.y,a.z);let pil=select(1.,smoothstep(.05,.065,abs(q.y+.44))*smoothstep(.05,.065,abs(q.y+1.16)),sideW);let endW=a.y<min(a.x,a.z);var op=wy*pil*select(0.,1.,sideW||endW);
  var tn=t1;for(var i=0;i<2;i++){let ys=select(-1.22,-.28,i==0);let tt=(ys-r.y)/D.y;if(tt>0.&&tt<tn){let h=r+D*tt;let sx=abs(abs(h.x)-.36);let seat=select(bx(vec2f(h.x,h.z),vec2f(0.,.76),vec2f(.64,.29),.06),min(bx(vec2f(sx,h.z),vec2f(0.,.80),vec2f(.24,.29),.09),bx(vec2f(sx,h.z),vec2f(0.,1.15),vec2f(.115,.080),.045)),i==0);if(seat<0.){tn=tt;op=0.;in_=vec3f(.052,.050,.041);lit=.45;}}}
  // the driver, on the right, no more than a dark shape behind the mirrored sky (seen clearly, a man of round bars looks like a dummy): a cap with a peak, face in its shade, dark glasses, a canvas jacket down to the wrists, both hands closed round the wheel. light comes in from the front and from above
  if(F.carC[ci].x+1.>0.){let c0=vec3f(.36,-.06,0.);let two=ci==1;let skin=select(vec3f(.340,.205,.125),vec3f(.215,.125,.075),two);let coat_=select(vec3f(.082,.066,.044),vec3f(.044,.056,.074),two);let cap_=select(vec3f(.115,.030,.020),vec3f(.150,.140,.115),two);var m=vec3f(0.);var nq=vec3f(0.,1.,0.);var hitD=false;
   {let c=c0+vec3f(0.,.01,1.205);let ex=vec3f(.072,.094,.115);let t=egg(r,D,c,ex);if(t>0.&&t<tn){tn=t;hitD=true;let h=r+D*t-c;nq=normalize(h/(ex*ex));m=mix(skin,vec3f(.045,.028,.018),step(h.y,-.010)*step(-.060,h.z)); // hair behind the ears
     let gx=abs(abs(h.x)-.030);let gs=(1.-smoothstep(.022,.026,gx))*(1.-smoothstep(.011,.015,abs(h.z-.012+.10*gx)))+step(abs(h.z-.019),.0030);m=mix(m,vec3f(.012),sat(gs)*step(0.,h.y));
     let fc=step(.03,h.y);m*=mix(1.,.42,fc*smoothstep(-.030,.012,h.z));m*=1.-fc*(.45*smoothstep(-.036,-.058,h.z)+.30*exp(-sq((h.z+.040)/.007)-sq(h.x/.020))+.30*exp(-sq((h.z+.060)/.005)-sq(h.x/.022)));m*=1.-.55*smoothstep(.038,.070,abs(h.x));}} // the peak's shade, stubble, under the nose, lips, cheeks that turn away
   {let c=c0+vec3f(0.,.004,1.242);let ex=vec3f(.079,.101,.090);let t=egg(r,D,c,ex);if(t>0.&&t<tn){let h=r+D*t-c;if(h.z>-.006){tn=t;hitD=true;nq=normalize(h/(ex*ex));m=cap_*(.8+.4*vn2(h.xy*90.))*(1.-.4*ln(h.x,.002,.002));}}}
   {let c=c0+vec3f(0.,.110,1.236);let ex=vec3f(.066,.072,.011);let t=egg(r,D,c,ex);if(t>0.&&t<tn){tn=t;hitD=true;let h=r+D*t-c;nq=normalize(h/(ex*ex));m=cap_*.85;}}
   {let k=bar(r,D,c0+vec3f(0.,-.02,1.02),c0+vec3f(0.,.005,1.14),.047);if(k.x>0.&&k.x<tn){tn=k.x;hitD=true;let h=r+D*tn;nq=normalize(vec3f(h.x-c0.x,h.y-c0.y+.01,0.));m=skin*.45;}}
   for(var i=0;i<2;i++){let g=select(-1.,1.,i==0);let k=bar(r,D,c0+vec3f(0.,-.035,1.075),c0+vec3f(g*.175,-.05,1.000),.056);if(k.x>0.&&k.x<tn){tn=k.x;hitD=true;let h=r+D*tn;nq=normalize(h-mix(c0+vec3f(0.,-.035,1.075),c0+vec3f(g*.175,-.05,1.000),k.y));m=coat_*(.8+.4*vn2(h.xz*70.));}} // shoulders that slope away from the collar
   {let e_=vec3f(.172,.108,.255);let t=egg(r,D,c0+vec3f(0.,-.06,.845),e_);if(t>0.&&t<tn){tn=t;hitD=true;let h=r+D*t-c0-vec3f(0.,-.06,.845);nq=normalize(h/(e_*e_));let op_=smoothstep(.012,.016,abs(h.x)-.16*max(h.z-.10,0.));m=mix(vec3f(.085,.078,.066),coat_*(.75+.5*vn2(h.xz*vec2f(34.,16.))),op_)*(1.-.5*ln(abs(h.x)-.16*max(h.z-.10,0.)-.016,.003,.003));}} // open at the neck over a pale shirt
   for(var i=0;i<2;i++){let g=select(-1.,1.,i==0);let a=c0+vec3f(g*.180,-.045,.985);let b=c0+vec3f(g*.225,.200,.865);let h_=c0+vec3f(g*.150,.450,1.015);
    let k=bar(r,D,a,b,.052);if(k.x>0.&&k.x<tn){tn=k.x;hitD=true;let h=r+D*tn;nq=normalize(h-mix(a,b,k.y));m=coat_*(.75+.5*vn2(vec2f(k.y*13.,h.x*30.)));}
    let w_=mix(b,h_,.86);let k2=bar(r,D,b,w_,.041);if(k2.x>0.&&k2.x<tn){tn=k2.x;hitD=true;let h=r+D*tn;nq=normalize(h-mix(b,w_,k2.y));m=coat_*(.7+.6*vn2(vec2f(k2.y*15.,h.x*30.+5.)))*(1.-.4*step(.90,k2.y));}
    let t3=egg(r,D,h_,vec3f(.026,.030,.037));if(t3>0.&&t3<tn){tn=t3;hitD=true;let h=r+D*tn-h_;nq=normalize(h/vec3f(.026,.030,.037));m=skin*.58*(1.-.35*ln(fract((h.z+h.x*g*.5)/.0165)-.5,.10,.08)*step(0.,h.y));}} // knuckles
   if(hitD){op=0.;in_=m*.27;lit=.20+.80*sat(.05+.62*nq.y+.45*nq.z);}}
  {let tw=(.40-r.y)/D.y;if(tw>0.&&tw<tn){let h=r+D*tw;let wr=length(vec2f(h.x-.36,(h.z-.93)*1.1));if(abs(wr-.180)<.013||(wr<.18&&abs(h.z-.925)<.016)){tn=tw;op=0.;in_=vec3f(.012);lit=.4;}}}
  // the dashboard, a slab under the windscreen
  {let td=(.955-r.z)/D.z;if(td>0.&&td<tn){let h=r+D*td;if(h.y>.46&&abs(h.x)<.74){tn=td;op=0.;in_=vec3f(.020,.018,.016);lit=.55;}}}
  let W=normalize(vec3f(-V.xy,-V.z+.03));let ls=carP(ci,L);let sunin=smoothstep(.0,.25,ls.y)*step(r.y+D.y*tn,.9)*smoothstep(.80,1.05,r.z+D.z*tn);let up_=env(vec3f(0.,0.,1.),0);thru=mix(in_*(mix(up_,vec3f(lum3(up_))*vec3f(1.10,1.,.90),.72)*lit*1.9+E*sunin*.085),env(W,1)*select(vec3f(.075,.090,.092),vec3f(.20,.22,.20),rn.y>.18),op);film=.008+.012*fb2(r.xz*vec2f(7.,5.)+r.y)+.025*smoothstep(1.06,.97,r.z);if(rn.y>.18){let wz=(r.z-.975)*1.9;let a1=length(vec2f(r.x+.52,wz));let a2=length(vec2f(r.x-.12,wz));let wp=max((1.-smoothstep(.60,.612,a1))*smoothstep(.13,.14,a1),(1.-smoothstep(.60,.612,a2))*smoothstep(.13,.14,a2))*step(-.02,wz);film=mix(.020+.030*fb2(r.xz*6.),.008+.008*vn2(vec2f(min(a1,a2)*150.,2.)),wp);}else if(rn.y<-.2){film=.022+.035*fb2(r.xz*vec2f(5.,9.))+.06*smoothstep(1.11,1.03,r.z);}
  thru*=(1.-film)*vec3f(.60,.70,.64);alb=mix(alb,vec3f(.34,.29,.22)*film,gl);f0=mix(f0,vec3f(.04),gl);rg=mix(rg,.05,gl);coat=mix(coat,(1.-1.6*film)*select(1.,.34,rn.y>.18),gl);
  if(rn.y>.18){N=normalize(N+carW(vec4f(0.,0.,0.,F.carA[ci].w),0.,vec3f(r.x*.26,0.,0.)));}}
 // the inside of the wheel arches and the floor behind them are bare, dirty metal
 if((!ff&&kd==0)||(kd==3&&r.z<.29)){alb=vec3f(.030,.027,.023);f0=vec3f(.02);rg=.9;coat=0.;occ*=.5;}
 // an end that is turned away from the sun is lit by the whole bright road and sky around whoever looks at it
 let away=1.+.95*smoothstep(.25,.75,abs(rn.y))*smoothstep(.1,-.5,dot(N,L))*(1.-gl);
 let nl=dot(N,L);let nv=clamp(dot(N,V),.02,1.);var sh=shadowW(o.w,N,noiseT(o.p.xy),4,1.);if(kd==1||(kd==3&&r.z<.5)||(!ff&&kd==0)){let l=carP(ci,L);let t=(.86*sign(l.x)-r.x)/(l.x+1e-5*sign(l.x));let h=r+l*t;sh*=max(1.-smoothstep(.340,.366,length(h.yz-vec2f(yw,.318))),1.-smoothstep(.24,.30,h.z));} // what lies inside an arch sees the sun only through its opening or under the sill
 var R=reflect(-V,N);if(flat_.w>0.){R=normalize(R+flat_.xyz*max(.06-dot(R,flat_.xyz),0.)*flat_.w);} // a dent mirrors the metal round it and the sky, never the road below
 let dl_=carP(ci,R);let mR=vec3f(dl_.xy,dl_.z);var c=(alb/PI*sat(nl)+sunSpec(N,V,L,rg,f0))*E*sh+away*alb*soft(u32(ci)+3u,o.w,N)*occ+mix(mirror(ci,r,mR,R,rg),envR(R,rg),smoothstep(.3,.6,rg))*envB(f0,rg,nv)*occ*away+thru*gl;c+=film*gl*vec3f(.34,.29,.22)*E*.35*pow(sat(dot(-V,L)),3.)*sh;
 if(gl>.5&&rn.y>.18){ // the windscreen leans back and mirrors what is overhead: evening sky, and the crowns of the trees he drives under
  let q=F.carA[ci].xy+r.xy+dl_.xy*(5.5/max(dl_.z,.25));let br=smoothstep(.50,.57,fb2(q*.42+3.)+.34*(fb2(q*2.3)-.5));let up=env(vec3f(0.,0.,1.),0);let sk_=envR(R,.05)*(.75+.7*smoothstep(.35,.75,fb2(q*.16+40.)));let f=.13+.87*pow(1.-nv,5.);c=c*(1.-f)+mix(sk_,vec3f(.050,.052,.030)*up,br*.85)*f+sunSpec(N,V,L,.12,vec3f(.04))*E*sh;}
 else if(coat>0.){// haze and clear coat take the colour out of what the paint mirrors, glass keeps it
  let f0_=mix(mix(.23,.105,sat(abs(rn.z)*3.-1.)),.15,gl);let f=(f0_+(1.-f0_)*pow(1.-nv,5.))*coat;let mc=mirror(ci,r,mR,R,.03);c=c*(1.-f)+mix(lum3(mc)*vec3f(1.03,1.,.95),mc,mix(.15,.85,gl))*f*mix(occ,1.,.5)*mix(1.,away,.6)+sunSpec(N,V,L,.12,vec3f(.04))*E*sh*coat;}c+=emi;
 var fo:FO;fo.c=vec4f(fog(c,o.w),1.);let a=o.c.xy/o.c.w;let b=o.q.xy/max(o.q.w,1e-3);fo.v=vec4f((a-b)*vec2f(.5,-.5),mix(.24,.46,smoothstep(3.,14.,distance(F.cam.xyz,o.w))),1.);return fo;} // it closes at forty metres a second: a full share of blur would leave only a smear, least of all right beside the camera
struct SO{@builtin(position) p:vec4f,@location(0) q:vec2f};
@vertex fn vsSky(@builtin(vertex_index) i:u32)->SO{var o:SO;o.q=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);o.p=vec4f(o.q,0.,1.);return o;}
@fragment fn fsSky(o:SO)->FO{let d=normalize(F.cF.xyz+F.cR.xyz*o.q.x+F.cU.xyz*o.q.y);var c=sky(vec3f(d.xy,max(d.z,.0)));let cs=dot(d,F.sun.xyz);let el=max(asin(clamp(d.z,-1.,1.)),0.);
 // the clouds of a real evening sky, kept as what the soft sky lacks
 c*=exp2((textureSampleLevel(tSkyD,sW,vec2f(sph(d).x,clamp(1.-sqrt(el/(PI*.5)),.5/1280.,1.-.5/1280.)),0.).rgb-.5)*3.);let a=acos(clamp(cs,-1.,1.));let disc=1.-smoothstep(.0044,.0052,a);
 // Humid horizon under the photographic cloud layer, preserving the sun disc.
 let belt=exp(-el*8.)*(.10+.09*pow(sat(cs),6.));
 c=mix(c,sky(normalize(vec3f(d.xy,.018)))*vec3f(1.04,1.,.965),belt);
 c+=F.sunE.rgb*disc*900.;var fo:FO;fo.c=vec4f(c,1.);let P=F.cam.xyz+d*1e5;let b=F.vpP*vec4f(P,1.);fo.v=vec4f((o.q-b.xy/b.w)*vec2f(.5,-.5),1.,1.);return fo;}