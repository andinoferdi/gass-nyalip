// The cars of the race. m: where each part is, q: where it was in the picture before (mobil.rs, bagian).
// kaca: how broken each pane is, retak: where the windscreen was struck, kisi: the net of the body, how far each of its points was pushed and how crumpled it is there (rusak.rs), lo, jarak: where that net begins and how wide its meshes are.
// cat: paint, whose car. go: brake lamps, speed 0-1, time, steering. ukur: half the wheelbase, wheel, rim, half the track. badan: half as wide, half as long, how high, where it is across the road. debu: how much earth a crash threw on it, and the foot of the windscreen, ahead and up.
struct MP{m:array<mat4x4f,16>,q:array<mat4x4f,16>,cat:vec4f,go:vec4f,ukur:vec4f,badan:vec4f,penyok:vec4f,debu:vec4f,kaca:array<vec4f,2>,retak:vec4f,lo:vec4f,jarak:vec4f,kisi:array<vec4f,455>};
@group(1) @binding(0) var<storage,read> M:MP;
struct MV{@location(0) p:vec4f,@location(1) n:vec2f,@location(2) a:vec4u};
struct MO{@invariant @builtin(position) p:vec4f,@location(0) w:vec3f,@location(1) n:vec3f,@location(2) r:vec4f,@location(3) rn:vec3f,@location(4) uv:vec2f,@location(5) c:vec4f,@location(6) q:vec4f,@location(7) @interpolate(flat) k:vec2u,@location(8) @interpolate(flat) fd:f32,@location(9) st:f32};
fn oct(e:vec2f)->vec3f{var n=vec3f(e,1.-abs(e.x)-abs(e.y));let t=max(-n.z,0.);n.x-=select(-t,t,n.x>=0.);n.y-=select(-t,t,n.y>=0.);return normalize(n);}
struct RM{p:vec3f,n:vec3f,k:f32};
fn kis(a:vec3i)->vec4f{return M.kisi[(a.z*13+a.y)*7+a.x];}
// the body where blows have pushed it, which way it faces there, and how crumpled it is: sheet metal most, what lies inside less
fn remuk(p:vec3f,n:vec3f,b:u32,kd:u32)->RM{if(M.penyok.w<=0.||(b>0u&&b<6u)){return RM(p,n,0.);}
 let g=clamp((p-M.lo.xyz)/M.jarak.xyz,vec3f(0.),vec3f(5.999,11.999,3.999));let a=vec3i(g);let t=g-vec3f(a);
 let c0=kis(a);let c1=kis(a+vec3i(1,0,0));let c2=kis(a+vec3i(0,1,0));let c3=kis(a+vec3i(1,1,0));let c4=kis(a+vec3i(0,0,1));let c5=kis(a+vec3i(1,0,1));let c6=kis(a+vec3i(0,1,1));let c7=kis(a+vec3i(1,1,1));
 let x0=mix(c0,c1,t.x);let x1=mix(c2,c3,t.x);let x2=mix(c4,c5,t.x);let x3=mix(c6,c7,t.x);let y0=mix(x0,x1,t.y);let y1=mix(x2,x3,t.y);let o=mix(y0,y1,t.z);if(o.w<=0.){return RM(p,n,0.);}
 let gx=mix(mix(c1-c0,c3-c2,t.y),mix(c5-c4,c7-c6,t.y),t.z).xyz/M.jarak.x;let gy=mix(x1-x0,x3-x2,t.z).xyz/M.jarak.y;let gz=(y1-y0).xyz/M.jarak.z;
 let lembar=select(.25,1.,kd==0u||kd==3u||kd==4u||kd==23u);let w=(vn2(vec2f(p.y*7.+p.z*3.,p.x*8.+p.z*9.))-.5)*.11+(vn2(p.xy*21.+p.z*17.)-.5)*.035;
 return RM(p+o.xyz+n*w*o.w*lembar,normalize(n-vec3f(dot(gx,n),dot(gy,n),dot(gz,n))),o.w);}
@vertex fn vsMobil(v:MV,@builtin(instance_index) much:u32)->MO{var o:MO;o.fd=1.;if(much>0u){o.fd=f32(much&127u)/127.*select(1.,-1.,much>127u);}let r=v.p.xyz*2.5;let n=oct(v.n);let q=remuk(r,n,v.a.y,v.a.x);let l=vec4f(q.p,1.);o.st=q.k;let T=M.m[v.a.y];let W=T*l;o.w=W.xyz;o.p=F.vp*W;o.c=F.vpN*W;o.q=F.vpP*(M.q[v.a.y]*l);o.n=(T*vec4f(q.n,0.)).xyz;o.r=vec4f(r,v.p.w);o.rn=n;o.uv=vec2f(v.a.zw)/85.;o.k=v.a.xy;return o;}
@vertex fn vsMobilS(v:MV)->@builtin(position) vec4f{return F.sunR*(M.m[v.a.y]*vec4f(remuk(v.p.xyz*2.5,oct(v.n),v.a.y,v.a.x).p-oct(v.n)*.0015,1.));}
fn hl(d:vec3f)->vec3f{let T=M.m[0];return vec3f(dot(T[0].xyz,d),dot(T[1].xyz,d),dot(T[2].xyz,d));}
fn hw(d:vec3f)->vec3f{let T=M.m[0];return T[0].xyz*d.x+T[1].xyz*d.y+T[2].xyz*d.z;}
// what paint, glass and chrome mirror: sky and a ragged row of brush above the horizon, below it the road it stands on with its lines, its own shade and the dry verge. p, d: place and direction as seen from the car, R the same in the world
fn pantul(p:vec3f,d:vec3f,R:vec3f,r:f32)->vec3f{let up=env(vec3f(0.,0.,1.),0);let hz=R.z;let B=M.badan;
 let sk=mix(envR(R,r),up*vec3f(.92,1.02,1.12),smoothstep(.95,.35,dot(R.xy,F.sun.xy))*smoothstep(.0,.20+r*.3,hz)*.90);
 let az=atan2(R.x,R.y);let sc=M.m[0][3].xy;let v=az*5.5+dot(sc,vec2f(.021,.017));let tl=.026+.075*sq(vn2(vec2f(v,3.)))+.075*smoothstep(.55,.9,vn2(vec2f(v*.43,9.)))+.02*vn2(vec2f(v*5.3,1.))+smoothstep(.30,.75,abs(d.x))*(.03+.09*vn2(vec2f(v*.8,5.)));let w=.012+r*.25;
 var c=mix(sk,mix(vec3f(.040,.036,.021),vec3f(.110,.086,.044),vn2(vec2f(v*9.,hz*40.)))*(up*.9+F.sunE.rgb*.05),(1.-smoothstep(tl-w,tl+w,hz))*smoothstep(.02,.35,abs(d.x))*.9);
 if(hz<.03){let t=(p.z+.02)/max(-hz,.004);let h=p.xy+d.xy*t;let b=.02+r*t*.5;let m=h.x+B.w;var g=mix(vec3f(.075,.070,.066),vec3f(.185,.150,.090),smoothstep(3.70-b,4.0+b,abs(m)))*(.80+.4*vn2(vec2f(h.x*3.,h.y*.35+sc.y)));
  g=mix(g,vec3f(.52,.29,.035),(1.-smoothstep(.05,.05+b,abs(abs(m)-.105)))*min(1.,.06/b));g=mix(g,vec3f(.42,.41,.38),(1.-smoothstep(.05,.05+b,abs(abs(m)-3.38)))*min(1.,.06/b));
  let l=hl(F.sun.xyz);let sh=1.-slab(vec3f(h,-.02),l,vec3f(-B.x+.05,-B.y+.05,.08),vec3f(B.x-.05,B.y-.05,B.z*.8));let q=abs(h)-B.xy+vec2f(.18,.22);let ao=smoothstep(-.4,.7,length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.));
  let gr=g*(F.sunE.rgb*sat(F.sun.z)/PI*sh+up*ao*.85)+F.sunE.rgb*sh*.014*pow(sat(dot(R*vec3f(1.,1.,-1.),F.sun.xyz)),24.);c=mix(gr,c,smoothstep(-.03,.03,hz));}
 // whoever drives beside it slides along its doors
 let rp=F.mate[0].xyz-M.m[0][3].xyz;if(F.mate[0].w>0.&&dot(rp,rp)<60.){let a=hl(rp);let f=hl(F.mate[1].xyz);let D=normalize(d);let li=up*.9+F.sunE.rgb*.05;c=mix(c,mix(vec3f(.10,.05,.04),vec3f(.16,.16,.155),step(.5,M.cat.w))*li,.85*near2(p,D,a+vec3f(0.,0.,.55)-f*1.5,a+vec3f(0.,0.,.55)+f*1.5,.55,.10));}
 return c;}
// AG 1426 WK, AG 6241 WK, AG 4261 WK. Five pixels by seven per glyph, one row per five bits.
const HGL=array<vec2u,8>(vec2u(0x631fc62eu,0x4u),vec2u(0xa31e862eu,0x3u),vec2u(0x884210c4u,0x3u),vec2u(0x11f4a988u,0x2u),vec2u(0xc444422eu,0x7u),vec2u(0xa317842eu,0x3u),vec2u(0x775ac631u,0x4u),vec2u(0x52519531u,0x4u));
fn huruf(i:u32,p:vec2f)->f32{if(p.x<0.||p.x>4.||p.y<0.||p.y>6.){return 0.;}let k=u32(p.y)*5u+u32(p.x);let g=HGL[i];return f32((select(g.x,g.y,k>=32u)>>(k%32u))&1u);}
// p: which letter and where in it, seven rows high
fn tinta(i:i32,x:f32,y:f32,e:f32)->f32{if(i<0){return 0.;}let f=vec2f((x-.5)*6.4+2.,y);let b=floor(f);let r=f-b;let k=u32(i);let v=mix(mix(huruf(k,b),huruf(k,b+vec2f(1.,0.)),r.x),mix(huruf(k,b+vec2f(0.,1.)),huruf(k,b+vec2f(1.,1.)),r.x),r.y);return mix(v,smoothstep(.36,.52,v),smoothstep(.02,.006,e));}
// black on white as they have been since 2022: district, number, series, and under them until when it is valid, month and year
fn pelat(uv:vec2f,e:f32)->vec3f{var t=array<i32,10>(0,1,-1,2,3,4,5,-1,6,7);var u=array<i32,5>(2,4,-1,4,5);
 let a=(uv.x-.045)/.91*10.;let b=(uv.x-.40)/.20*5.;var ink=0.;
 if(a>=0.&&a<10.&&uv.y<.72){var i=t[i32(a)];if(i>1&&i<6){if(M.cat.w>1.5){i=select(i+1,2,i==5);}else if(M.cat.w>.5){i=7-i;}}ink=tinta(i,fract(a),(uv.y-.12)/.56*7.-.5,e);}
 if(b>=0.&&b<5.&&uv.y>.72){ink=tinta(u[i32(b)],fract(b),(uv.y-.77)/.145*7.-.5,e*2.5);}
 let ed=min(min(uv.x,1.-uv.x)*.43,min(uv.y,1.-uv.y)*.135);let fr=1.-smoothstep(.0022,.0030+e,abs(ed-.0050));return mix(vec3f(.82,.81,.75),vec3f(.01,.009,.008),max(ink,fr*.8));}
fn benjol(P:vec3f,N:vec3f,h:f32)->vec3f{let dx=dpdx(P);let dy=dpdy(P);let r1=cross(dy,N);let r2=cross(N,dx);let d=dot(dx,r1);return normalize(abs(d)*N-sign(d)*(dpdx(h)*r1+dpdy(h)*r2)+N*1e-12);}
// the dials behind the steering wheel (u below 1) and the screen in the middle (u from 2): light in the dark
fn layar_(uv:vec2f,e:f32)->vec3f{
 if(uv.x<1.5){var c=vec3f(.004,.005,.007);for(var i=0;i<2;i++){let q=(uv-vec2f(select(.25,.75,i==1),.52))*vec2f(2.7,1.);let r=length(q);let a=atan2(q.x,-q.y);let w=.02+e*6.;
   c+=vec3f(.55,.60,.66)*(1.-smoothstep(.008,.008+w,abs(r-.42)))*.5+vec3f(.75,.78,.80)*step(.32,r)*step(r,.40)*(1.-smoothstep(.10,.10+w*8.,abs(fract(a*3.82)-.5)))*step(.5,abs(a));
   let t=mix(-2.35,2.35,select(.12+.50*M.go.y,.70*M.go.y,i==1));let n=vec2f(-sin(t),cos(t));c+=vec3f(.95,.16,.05)*(1.-smoothstep(.012,.012+w,abs(dot(q,vec2f(n.y,-n.x)))))*step(0.,dot(q,n))*step(r,.36);}
  return c+vec3f(.10,.35,.42)*step(abs(uv.x-.5),.075)*step(abs(uv.y-.55),.22)*.35;}
 let q=vec2f(uv.x-2.,uv.y);var c=mix(vec3f(.040,.052,.060),vec3f(.018,.075,.120),smoothstep(-.02,.02,q.x*.5-q.y*.35-.02));let w=.012+e*4.;
 c=mix(c,vec3f(.55,.56,.52),1.-smoothstep(.016,.016+w,abs(q.y-.62+.22*sin(q.x*5.+M.go.z*.02))));c=mix(c,vec3f(.10,.42,.95),1.-smoothstep(.030,.030+w,abs(q.y-.62+.22*sin(q.x*5.+M.go.z*.02))-.0)*step(q.x,.5));c+=vec3f(.9,.9,.95)*(1.-smoothstep(.030,.030+w,length((q-vec2f(.5,.62-.22*sin(2.5+M.go.z*.02)))*vec2f(1.6,1.))));
 return mix(c,vec3f(.02,.022,.028),step(q.y,.12));}
@fragment fn fsMobil(o:MO,@builtin(front_facing) ff:bool)->FO{return bodi(o,ff);}
// while one form gives way to the other
@fragment fn fsPudar(o:MO,@builtin(front_facing) ff:bool)->FO{if(gone(o.fd,o.p.xy)){discard;}return bodi(o,ff);}
fn bodi(o:MO,ff:bool)->FO{let r=o.r.xyz;let ax=abs(r.x);let rn=normalize(o.rn);let kd=o.k.x;let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;let who=u32(M.cat.w+.5);let U=M.ukur;
 var N=normalize(o.n);if(!ff){N=-N;}let gn=N;let dist=distance(F.cam.xyz,o.w);let e=dist*F.cR.w+.0003;let fine=1.-smoothstep(.0012,.0045,e);
 var alb=vec3f(.05);var f0=vec3f(.04);var rg=.5;var coat=0.;var occ=o.r.w;var emi=vec3f(0.);var hgt=0.;var kain=0.;
 let wy=select(-U.x,U.x,r.y>0.);let wd=length(vec2f(r.y-wy,r.z-U.y));let fn_=arah(cross(dpdx(o.w),dpdy(o.w)),V);let grime=fb2(vec2f(r.y*2.2+r.x*1.7,r.z*8.));let part=o.k.y;let wheel=part>0u&&part<5u;
 // earth from the road: low on the sides and behind the wheels
 let side=smoothstep(.40,.62,abs(rn.x));let beh=smoothstep(U.y+.32,U.y,wd)*step(r.y,wy+.06);
 let kotor=select(sat(smoothstep(.66,.16,r.z)*(.20+.95*grime)*.9+beh*side*(.35+.6*fb2(r.yz*vec2f(6.,17.)+3.))*.75+.10*fb2(r.yx*5.)*(1.-side)+.06*vn2(r.yz*90.)*side),0.,wheel);
 switch(kd){
 case 0u,23u:{ // paint, and the black lacquer of grille and lamps
  let hitam=kd==23u;let fleck=select(enamel(r,e),0.,hitam);alb=select(M.cat.rgb*(1.+.07*fleck),vec3f(.010,.0105,.012),hitam);
  alb=mix(alb,vec3f(.27,.215,.150),kotor*.50);rg=mix(.27,.69,kotor)+.045*fleck;f0+=vec3f(.012,.011,.009)*fleck;coat=1.-.78*kotor;hgt=.000034*fleck;
  let pw=vec2f(r.y*2.1+f32(who)*3.,r.z*4.7);N=normalize(N+hw(vec3f(0.,.006*sin(pw.x*2.7+pw.y*.8),.006*sin(pw.y*1.6-pw.x*1.9)))*side*select(1.,0.,hitam)); // sheet metal is never quite flat
 }case 1u:{let R=U.y;let s=(wd-U.z)/(R-U.z);let an=atan2(r.z-R,r.y-wy);let dq=fb2(vec2f(wd*60.,an*4.));let muka=smoothstep(.55,.85,abs(rn.x));alb=vec3f(.018,.0175,.017)+vec3f(.085,.070,.052)*sq(dq)*.7;rg=.82;
   let ri=exp(-sq((s-.16)/.022))+exp(-sq((s-.40)/.016))+exp(-sq((s-.46)/.016))+exp(-sq((s-.84)/.024));hgt=.0014*ri*muka*fine;alb*=1.+.8*ri*muka;
   // raised letters nobody can read, and the blocks at the shoulder
   let hu=step(abs(s-.63),.09)*step(.45,fract(an*1.273+.1))*step(.35,vn2(vec2f(an*38.,floor(s*22.))));hgt+=.0009*hu*muka*fine;alb*=1.+.5*hu*muka*fine;
   let sp=1.-M.go.y;let tx=ax-U.w;let bl=ln(fract(an*24.+abs(tx)*26.)-.5,.13,e*28.)*sp*step(.045,abs(tx));let gv=max(max(ln(abs(tx)-.018,.0045,e),ln(abs(tx)-.054,.0045,e)),bl*.8)*(1.-muka);alb*=1.-.78*gv;occ*=1.-.55*gv;alb+=vec3f(.045,.038,.029)*(1.-muka)*(.5+.5*vn2(vec2f(an*40.,tx*50.)));
 }case 2u:{let muka=smoothstep(.65,.95,o.uv.x);let du=fb2(r.yz*34.)*.45+.22*smoothstep(.70,1.,wd/U.z);let cut=sin(wd*3600.)*smoothstep(.0009,.0003,e)*muka;
   // turned metal in front, dark lacquer in the openings; the small car's rims are plain silver
   let gelap=(1.-muka)*select(1.,.35,who==1u);alb=mix(vec3f(.30,.30,.305),vec3f(.014),gelap);f0=mix(vec3f(.26,.26,.265),vec3f(.045),gelap);rg=mix(.34+.026*cut,.40,gelap);alb=mix(alb,vec3f(.15,.125,.100),du*.22);f0*=1.-.30*du;
 }case 3u:{alb=vec3f(.02);f0=vec3f(.62,.605,.58);rg=.07+.045*sq(vn2(r.xz*vec2f(13.,31.)+r.y*17.));
 }case 4u:{let grain=vn2(r.xz*185.+r.y*91.)*fine;alb=vec3f(.017,.0175,.0185)*(.9+.21*grain);rg=.50+.12*grain;hgt=.00012*grain;alb=mix(alb,vec3f(.27,.215,.150),kotor*.30);rg=mix(rg,.8,kotor);
 }case 6u:{ // seats: woven cloth in the middle, plain at the sides
   kain=1.;let tengah=smoothstep(.02,.0,abs(fract(r.x*2.9+.25)-.5)*.34-.095);let w=sin(r.x*1900.)*sin((r.z+r.y)*1900.);let a=select(vec3f(.052,.048,.045),vec3f(.022,.022,.024),who==1u);alb=a*(.75+.45*fb2(r.xy*vec2f(9.,13.)+r.z*11.));alb=mix(alb*.55,alb*(1.05+.25*step(.5,fract((r.z+r.y)*28.+abs(fract(r.x*20.)-.5)))),tengah);rg=.92;f0=vec3f(.03);hgt=.0001*w*smoothstep(.0011,.0005,e);
 }case 13u:{let st=M.go.x;alb=vec3f(.35,.010,.006);rg=.2;emi=vec3f(1.,.030,.010)*(.10+2.6*st)*E.g;
 }case 14u:{let D0=hl(V);let R2=reflect(-V,N);alb=vec3f(.012);f0=vec3f(.06);rg=.05;coat=1.;occ=1.;emi=pantul(r,hl(R2),R2,.10)*.10+vec3f(1.,.90,.72)*(.10+.9*pow(sat(D0.y),24.))*E.g*.10;
 }case 15u:{alb=pelat(o.uv,e);rg=.42;coat=.35;alb=mix(alb,vec3f(.27,.215,.15),.12+.22*grime*smoothstep(.40,.9,o.uv.y));occ=max(occ,.7);
 }case 16u:{alb=vec3f(.050,.043,.035)*(.45+.7*grime);rg=.9;
 }case 17u:{alb=vec3f(.75,.21,.012);rg=.15;emi=vec3f(1.,.33,.025)*E.g*.03;
 }case 18u:{kain=1.;alb=vec3f(.022,.021,.020)*(.6+.8*vn2(r.xy*500.));rg=.95;f0=vec3f(.02);
 }case 20u:{let g=vn2(r.xz*620.+r.y*480.);alb=vec3f(.020,.0195,.019)*(.8+.4*g);rg=.42+.14*g;hgt=.00012*g*fine;
 }case 21u:{alb=vec3f(.008);rg=.12;emi=layar_(o.uv,e)*E.g*.10;occ=1.;
 }case 26u:{alb=vec3f(.8);emi=vec3f(1.,.97,.92)*E.g*1.1;occ=1.;
 }case 27u:{let g=vn2(r.xz*420.+r.y*330.);let at=o.uv.x;alb=mix(vec3f(.026,.025,.024)*(.85+.3*g),vec3f(.24,.225,.20),at);rg=mix(.62,.93,at);hgt=.00012*g*fine;
 }case 28u:{alb=vec3f(.004);f0=vec3f(.80);rg=.22;occ=1.;
 }case 30u:{ // under the bonnet and behind the bumpers: bare metal, black plastic, the fins of the radiator
  let c=o.uv.x;let du=fb2(r.xz*9.+r.y*7.);alb=vec3f(.012)+vec3f(.235,.232,.225)*c;f0=mix(vec3f(.04),vec3f(.16),step(.5,c)*step(c,1.2));rg=.52+.2*du;if(o.uv.y>.5){let w=smoothstep(.0012,.0004,e);alb*=mix(.55,.25+.75*smoothstep(.2,.5,abs(fract(r.z*210.)-.5))*(.7+.3*smoothstep(.1,.2,abs(fract(r.x*60.)-.5))),w);}alb=mix(alb,vec3f(.16,.125,.085),.22+.35*du);
 }case 29u:{let a=sin(wd*2400.)*smoothstep(.0012,.0004,e);alb=vec3f(.06,.055,.05);f0=vec3f(.42,.40,.38);rg=.36+.05*a;
 }default:{}}
 // what a crash leaves on it: bent plates in flat faces, paint scraped to grey
 if(o.st>.02&&(kd==0u||kd==4u||kd==23u)&&!wheel){let k=o.st;N=normalize(mix(N,fn_*sign(dot(fn_,V)),sat(k*1.3-.05)));let sc=smoothstep(.56,.74,vn2(vec2f(r.y*16.+r.z*5.,r.z*130.+r.x*40.))*.6+.4*vn2(r.yz*21.+r.x*13.))*sat(k*1.6-.1);alb=mix(alb,vec3f(.17,.165,.155),sc);coat*=1.-.8*sc;rg=mix(rg,.55,sc);}
 // a lamp that was pushed in is dark
 if(o.st>.30&&(kd==13u||kd==14u||kd==17u||kd==26u)){emi=vec3f(0.);alb*=.4;}
 if(M.debu.x>0.){alb=mix(alb,vec3f(.27,.215,.15),M.debu.x*smoothstep(.45,.75,fb2(r.xy*5.+r.z*7.))*.45*step(max(occ,.55),occ+.35));}
 N=benjol(o.w,N,hgt);
 // where a panel turns in at its edge there is only shade: a thin dark line instead of a row of sparks
 if(kd==0u||kd==4u||kd==23u){let lip=o.uv.x;coat*=1.-lip;f0*=1.-lip;rg=mix(rg,.8,lip);occ*=1.-.75*lip;}
 // a surface that turns within a pixel shines as widely as a rough one
 let nx=dpdx(o.n);let ny=dpdy(o.n);let tajam=min(.5*(dot(nx,nx)+dot(ny,ny)),.18);rg=sqrt(sqrt(sq(rg*rg)+tajam));
 let nl=dot(N,L);let nv=clamp(dot(N,V),.02,1.);let wn=shadowW(o.w,gn,noiseT(o.p.xy),8,1.)*carS(o.w);soft_=select(.0018,.0060,kain>0.);let sr=shadowR(o.w,gn,o.p.xy);let vis=wn*sr.x;
 // ends turned away from the sun are lit by the whole bright road and sky round whoever looks at them
 let away=1.+.75*smoothstep(.1,-.5,nl)*smoothstep(.2,.8,abs(dot(gn,M.m[0][1].xyz)));
 // hollows that light fills with their own colour are not as dark as their depth says
 let mo=max(vec3f(occ),((vec3f(occ)*(2.0404*alb-.3324)-(4.7951*alb-.6417))*occ+(2.7552*alb+.6903))*occ);
 var c=alb/PI*E*sat(nl)*vis;let amb=soft(who,o.w,N);let cr=1.-.55*sq(sat(1.-occ));c+=alb*amb*mo*away*cr;
 let R=reflect(-V,N);let dR=hl(R);let so=sat(pow(nv+occ,2.)-1.+occ);
 c+=(sunSpec(N,V,L,rg,f0)*E*vis+mix(pantul(r,dR,R,select(rg,max(rg,.55),wheel)),envR(R,rg),smoothstep(.35,.7,rg))*envB(f0,rg,nv)*so*mix(1.,away,.7))*select(1.,.4,kain>0.);
 if(coat>0.){let f1=mix(.115,.060,sat(abs(rn.z)*3.-1.));let f=(f1+(1.-f1)*pow(1.-nv,5.))*coat;let mc=pantul(r,dR,R,.05);c=c*(1.-f)+mix(vec3f(lum3(mc))*vec3f(1.03,1.,.95),mc,.62)*f*mix(so,1.,.35)*mix(1.,away,.6)+sunSpec(N,V,L,sqrt(sqrt(.0001+tajam)),vec3f(.04))*E*vis*coat;}
 c+=emi;var fo:FO;fo.c=vec4f(fog(c,o.w),1.);let a=o.c.xy/o.c.w;let b=o.q.xy/max(o.q.w,1e-3);fo.v=vec4f((a-b)*vec2f(.5,-.5),.985,0.);return fo;}
// windows and lamp glass, last of all and see-through: what they mirror, a film of dust the low sun lights, the arcs of the wipers
struct GO{@location(0) c:vec4f,@location(1) v:vec4f};
@fragment fn fsKaca(o:MO)->GO{near_(F.brd.x,.5);let V=normalize(F.cam.xyz-o.w);var N=normalize(o.n);if(dot(N,V)<0.){N=-N;}let L=F.sun.xyz;let E=F.sunE.rgb;let kd=o.k.x;let r=o.r.xyz;let rn=normalize(o.rn);let nv=clamp(dot(N,V),.02,1.);let f=.05+.95*pow(1.-nv,5.);let R=reflect(-V,N);let vis=shadowW(o.w,N,noiseT(o.p.xy),4,1.)*carS(o.w);let m=pantul(r,hl(R),R,.03);let sky_=env(vec3f(0.,0.,1.),0)*.9;
 var c=m*f+sunSpec(N,V,L,.06,vec3f(.04))*E*vis;var a=f;
 // which pane: a door's, the tailgate's, or one of the body's own. what has burst is gone, but for crumbs along the frame
 let bg=o.k.y;let ki=select(select(select(7u,6u,r.x<0.),0u,r.y>.1),bg-6u,bg>0u);let pc=M.kaca[ki/4u][ki%4u];
 if(kd==5u&&ki>0u&&pc>.99){discard;}
 if(kd!=5u&&o.st>.34){discard;}
 if(kd==5u){let depan=smoothstep(.25,.45,rn.y)*step(.2,rn.z);
  // wiper arcs on the windscreen
  var wp=0.;if(depan>.5){let q=vec2f(r.x,length(vec2f(r.y-M.debu.y,r.z-M.debu.z)));for(var i=0;i<2;i++){let l=length(q-vec2f(select(-.05,.52,i==1),0.));wp=max(wp,(1.-smoothstep(.560,.568,l))*smoothstep(.10,.12,l));}}
  let d=(.010+.026*fb2(r.xz*vec2f(7.,9.)+r.y*5.))*(1.-.70*wp);let gl=pow(sat(dot(-V,L)),6.);c+=vec3f(.34,.29,.22)*d*(E*vis*(.10+1.3*gl)+sky_);
  if(ki==0u&&pc>.03){ // laminated: it cracks like a web round the blow and stays in its frame
   let q=vec2f(r.x-M.retak.x,length(vec2f(r.y-M.debu.y,r.z-M.debu.z))-length(M.retak.yz-M.debu.yz));let l=length(q);let an=atan2(q.y,q.x);let w=distance(F.cam.xyz,o.w)*F.cR.w*1.2+.0008;let far=.18+1.5*pc;
   let ry=an*2.5465+1.1*(vn2(vec2f(an*4.,l*3.))-.5);let rad=(1.-smoothstep(w*.5,w*1.6,abs(fract(ry)-.5)*l*.393))*step(vn2(vec2f(floor(ry)*7.3,1.)),1.6-l/far);
   let rr=l*(15.-5.*pc)+.9*vn2(vec2f(floor(ry)*3.1,l*9.));let cin=(1.-smoothstep(w*8.,w*22.,abs(fract(rr)-.5)))*smoothstep(far*.8,far*.15,l);let pu=smoothstep(.10+.10*pc,.02,l);
   let g=sat(max(rad*smoothstep(far,far*.5,l),cin)*.75+pu*.8*vn2(q*90.));c+=vec3f(.55,.58,.60)*g*(sky_*.7+E*vis*.12);a=max(a,g*.8);}
  // the film on the panes, darker behind the front doors
  let tint=mix(select(.62,.30,r.y>-.14*M.badan.y),.12,depan);c+=vec3f(.007,.012,.013)*tint*lum3(sky_);a=max(a,sat(f+d*1.4+tint));
 }else if(kd==24u){a=sat(f+.05);c+=vec3f(.3,.3,.29)*.02*(E*vis*sat(dot(N,L))+sky_);
 }else{let g=abs(fract(vec2f(r.x+r.y,r.z)*42.)-.5)*2.;let rb=1.-.35*max(sq(g.x*g.x),sq(g.y*g.y))*(1.-smoothstep(.001,.004,distance(F.cam.xyz,o.w)*F.cR.w));let st=M.go.x;c+=vec3f(.30,.0075,.005)*rb*(E*vis*sat(dot(N,L))/PI+soft(u32(M.cat.w+.5),o.w,N))+vec3f(1.,.024,.008)*(.02+.42*st)*E.g*rb;a=sat(f+.62);}
 a*=select(1.,select(o.fd,1.+o.fd,o.fd<0.),abs(o.fd)<1.);var g:GO;g.c=vec4f(fog(c/max(a,.02),o.w)*a,a);g.v=vec4f(0.);return g;}
