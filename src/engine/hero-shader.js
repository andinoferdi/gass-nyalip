// The car one drives, its rival, and the two people at the wheel. Goes behind WORLD (shaders.js) in one module and uses its light, shadows, sky and noise.
// r is always the place on the car as it was built, in metres, so gaps, stitches, lamps and dirt stay where they are however it moves.
export const HERO = /* wgsl */ `
struct HP{m:array<mat4x4f,14>,q:array<mat4x4f,14>,paint:vec4f,go:vec4f,dent:vec4f,shirt:vec4f,shell:vec4f,trim:vec4f,x0:vec4f,x1:vec4f};
@group(1) @binding(0) var<storage,read> H:HP;
struct HV{@location(0) p:vec3f,@location(1) n:vec3f,@location(2) a:vec4f,@location(3) b:vec4u,@location(4) w:vec4f};
struct HO{@invariant @builtin(position) p:vec4f,@location(0) w:vec3f,@location(1) n:vec3f,@location(2) r:vec3f,@location(3) rn:vec3f,@location(4) a:vec4f,@location(5) c:vec4f,@location(6) q:vec4f,@location(7) @interpolate(flat) k:i32};
const SK=vec3f(.33,-.372,1.115);
// sheet metal that was struck: pushed in toward the middle of the car, unevenly
fn crumple(p:vec3f,b:u32)->vec3f{if(H.dent.w<=0.||b!=0u){return p;}let d=p-H.dent.xyz;let k=exp(-dot(d,d)/.16);if(k<.01){return p;}let n=vn2(vec2f(p.y*7.+p.z*3.,p.x*8.+p.z*9.));let m=vn2(p.xy*21.+p.z*17.);return p+normalize(vec3f(0.,0.,.42)-H.dent.xyz)*vec3f(1.,1.,.6)*H.dent.w*k*(.45+.85*n+.25*m);}
fn hm(v:HV)->mat4x4f{return H.m[v.b.x]*v.w.x+H.m[v.b.y]*v.w.y+H.m[v.b.z]*v.w.z+H.m[v.b.w]*v.w.w;}
fn hq(v:HV)->mat4x4f{return H.q[v.b.x]*v.w.x+H.q[v.b.y]*v.w.y+H.q[v.b.z]*v.w.z+H.q[v.b.w]*v.w.w;}
@vertex fn vsHero(v:HV)->HO{var o:HO;let l=vec4f(crumple(v.p,v.b.x),1.);let M=hm(v);let W=M*l;o.w=W.xyz;o.p=F.vp*W;o.c=F.vpN*W;o.q=F.vpP*(hq(v)*l);o.n=(M*vec4f(v.n,0.)).xyz;o.r=v.p;o.rn=v.n;o.a=v.a;o.k=i32(v.a.x+.5);return o;}
@vertex fn vsHeroS(v:HV)->@builtin(position) vec4f{return F.sunR*(hm(v)*vec4f(crumple(v.p,v.b.x)-v.n*.0015,1.));}
fn hl(d:vec3f)->vec3f{let M=H.m[0];return vec3f(dot(M[0].xyz,d),dot(M[1].xyz,d),dot(M[2].xyz,d));}
fn hw(d:vec3f)->vec3f{let M=H.m[0];return M[0].xyz*d.x+M[1].xyz*d.y+M[2].xyz*d.z;}
// what its paint, glass and chrome mirror, as mirror() does for traffic: sky and a ragged row of brush above the horizon, below it the road it stands on with its lines, its own shade and the dry verge
fn mirrorH(p:vec3f,d:vec3f,R:vec3f,r:f32)->vec3f{let up=env(vec3f(0.,0.,1.),0);let hz=R.z;
 let sk=mix(envR(R,r),up*vec3f(.92,1.02,1.12),smoothstep(.95,.35,dot(R.xy,F.sun.xy))*smoothstep(.0,.20+r*.3,hz)*.90);
 let az=atan2(R.x,R.y);let sc=H.m[0][3].xy;let v=az*5.5+dot(sc,vec2f(.021,.017));let tl=.026+.075*sq(vn2(vec2f(v,3.)))+.075*smoothstep(.55,.9,vn2(vec2f(v*.43,9.)))+.02*vn2(vec2f(v*5.3,1.))+smoothstep(.30,.75,abs(d.x))*(.03+.09*vn2(vec2f(v*.8,5.)))*step(d.x*F.who.w,2.);let w=.012+r*.25;
 var c=mix(sk,mix(vec3f(.040,.036,.021),vec3f(.110,.086,.044),vn2(vec2f(v*9.,hz*40.)))*(up*.9+F.sunE.rgb*.05),(1.-smoothstep(tl-w,tl+w,hz))*smoothstep(.02,.35,abs(d.x))*.9);
 if(hz<.03){let t=(p.z+.02)/max(-hz,.004);let h=p.xy+d.xy*t;let b=.02+r*t*.5;let m=h.x+H.trim.w;var g=mix(vec3f(.075,.070,.066),vec3f(.185,.150,.090),smoothstep(3.70-b,4.0+b,abs(m)))*(.80+.4*vn2(vec2f(h.x*3.,h.y*.35+sc.y)));
  g=mix(g,vec3f(.52,.29,.035),(1.-smoothstep(.05,.05+b,abs(abs(m)-.105)))*min(1.,.06/b));g=mix(g,vec3f(.42,.41,.38),(1.-smoothstep(.05,.05+b,abs(abs(m)-3.38)))*min(1.,.06/b));
  let l=hl(F.sun.xyz);let sh=1.-slab(vec3f(h,-.02),l,vec3f(-.78,-2.0,.08),vec3f(.78,2.0,.80));let q=abs(h)-vec2f(.66,1.8);let ao=smoothstep(-.4,.7,length(max(q,vec2f(0.)))+min(max(q.x,q.y),0.));
  let gr=g*(F.sunE.rgb*sat(F.sun.z)/PI*sh+up*ao*.85)+F.sunE.rgb*sh*.014*pow(sat(dot(R*vec3f(1.,1.,-1.),F.sun.xyz)),24.);c=mix(gr,c,smoothstep(-.03,.03,hz));}
 // whoever drives beside it slides along its doors
 let rp=F.mate[0].xyz-H.m[0][3].xyz;if(F.mate[0].w>0.&&dot(rp,rp)<60.){let a=hl(rp);let f=hl(F.mate[1].xyz);let D=normalize(d);let li=up*.9+F.sunE.rgb*.05;c=mix(c,vec3f(.10,.05,.04)*li,.85*near2(p,D,a+vec3f(0.,0.,.42)-f*1.5,a+vec3f(0.,0.,.42)+f*1.5,.42,.10));}
 return c;}
// AG 1426 WK. Five pixels by seven per glyph, one row per five bits.
const HGL=array<vec2u,8>(vec2u(0x631fc62eu,0x4u),vec2u(0xa31e862eu,0x3u),vec2u(0x884210c4u,0x3u),vec2u(0x11f4a988u,0x2u),vec2u(0xc444422eu,0x7u),vec2u(0xa317842eu,0x3u),vec2u(0x775ac631u,0x4u),vec2u(0x52519531u,0x4u));
fn hgl(i:u32,p:vec2f)->f32{if(p.x<0.||p.x>4.||p.y<0.||p.y>6.){return 0.;}let k=u32(p.y)*5u+u32(p.x);let g=HGL[i];return f32((select(g.x,g.y,k>=32u)>>(k%32u))&1u);}
fn hplate(uv:vec2f,e:f32)->vec3f{let q=vec2f((uv.x-.06)/.88*8.,uv.y);let ce=clamp(floor(q.x),0.,7.);let f=vec2f((q.x-ce-.5)*6.4+2.,(q.y-.14)/.72*7.-.5);let i=select(u32(ce),7u-u32(ce),H.paint.w>.5 && ce>=2. && ce<6.);let b=floor(f);let r=f-b;
 let v=mix(mix(hgl(i,b),hgl(i,b+vec2f(1.,0.)),r.x),mix(hgl(i,b+vec2f(0.,1.)),hgl(i,b+vec2f(1.,1.)),r.x),r.y);let ink=mix(v,smoothstep(.36,.52,v),smoothstep(.02,.006,e));let ed=min(min(uv.x,1.-uv.x)*.43,min(uv.y,1.-uv.y)*.122);let fr=1.-smoothstep(.0022,.0030+e,abs(ed-.0050));return mix(vec3f(.82,.81,.75),vec3f(.01,.009,.008),max(ink,fr*.8));}
fn hbump(P:vec3f,N:vec3f,h:f32)->vec3f{let dx=dpdx(P);let dy=dpdy(P);let r1=cross(dy,N);let r2=cross(N,dx);let d=dot(dx,r1);return normalize(abs(d)*N-sign(d)*(dpdx(h)*r1+dpdy(h)*r2)+N*1e-12);}
@fragment fn fsHero(o:HO,@builtin(front_facing) ff:bool)->FO{let r=o.r;let ax=abs(r.x);let rn=normalize(o.rn);let kd=o.k;let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;let who=u32(H.paint.w+.5);
 var N=normalize(o.n);let gn=N;let dist=distance(F.cam.xyz,o.w);let e=dist*F.cR.w+.0003;let fine=1.-smoothstep(.0012,.0045,e);
 var alb=vec3f(.05);var f0=vec3f(.04);var rg=.5;var coat=0.;var occ=o.a.w;var emi=vec3f(0.);var hgt=0.;var skin_=0.;var cloth=0.;var spec=1.;var sheen=vec3f(0.);let wy=select(-1.05,1.05,r.y>0.);let wd=length(vec2f(r.y-wy,r.z-.315));let fn_=normalize(cross(dpdx(o.w),dpdy(o.w)));let grime=fb2(vec2f(r.y*2.2+r.x*1.7,r.z*8.));
 switch(kd){
 case 0:{ // paint: thin gaps where doors, bonnet and boot lid close, a little dust on it, more of it low down and behind the wheels
  alb=H.paint.rgb;let side=smoothstep(.40,.62,abs(rn.x));let top=smoothstep(.45,.70,rn.z);let beh=smoothstep(.62,.30,wd)*step(r.y,wy+.06);
  if(who==1u && r.z>1.33){alb=vec3f(.014,.016,.019);}
  let dn=grime;let dirt=sat(smoothstep(.62,.14,r.z)*(.22+.95*dn)*.95+beh*side*(.35+.6*fb2(r.yz*vec2f(6.,17.)+3.))*.8+.12*fb2(r.yx*5.)*(1.-side)+.07*vn2(r.yz*90.)*side);
  alb=mix(alb,vec3f(.27,.215,.150),dirt*.55);rg=mix(.27,.69,dirt);coat=1.-.78*dirt;
  // The same lacquer as on passing cars. Texture coordinates stay on the panel.
  let fleck=enamel(r,e);
  alb*=1.+.07*fleck;
  rg+=.045*fleck;
  f0+=vec3f(.012,.011,.009)*fleck;
  if(r.y< -1.8 && r.z<.92){
    let crown_=vec3f(r.x*.21,0.,.12*sin((r.z-.48)*12.));
    N=normalize(N+hw(crown_)*smoothstep(.64,.96,-rn.y));
  }
  // where the shut lines run, and how far off the nearest one is
  let frontDoor=bx(r.yz,vec2f(.02,.59),vec2f(.55,.322),.062);
  let backDoor=bx(r.yz,vec2f(-.944,.6),vec2f(.414,.325),.073);
  let hatchGap=bx(r.xz,vec2f(0.,.824),vec2f(.568,.335),.065);
  let fuel=length(vec2f(r.y+1.53,r.z-.714))-.069;
  var g=9.;
  if(side>.5&&r.z<.90){g=min(abs(frontDoor),abs(backDoor));if(r.x<0.){g=min(g,abs(fuel));}}
  else if(r.y< -1.76 && r.z<.93){g=hatchGap;}
  else if(top>.3 && r.y>.93){g=bx(r.xy,vec2f(0.,1.433),vec2f(.56,.465),.118);}
  let ga=ln(g,.0020,e*.7)*min(1.,.0040/e+.18);alb*=1.-.93*ga;coat*=1.-ga;occ*=1.-.75*ga;occ*=1.-.30*exp(-sq(g/.010));let li=exp(-sq((abs(g)-.0050)/.0024))*fine;hgt=-.0011*exp(-sq(g/.0045))*fine;hgt+=.00022*li+.000034*fleck;
  // sheet metal is never quite flat
  let pw=vec2f(r.y*2.1+f32(who)*3.,r.z*4.7);N=normalize(N+hw(vec3f(0.,.009*sin(pw.x*2.7+pw.y*.8),.009*sin(pw.y*1.6-pw.x*1.9)))*side);
  // inside of arches and floor: bare and dirty
  let arch=smoothstep(.345,.325,wd)*step(ax,.79)*step(r.z,.66);let floor_=smoothstep(.20,.165,r.z)*smoothstep(-.3,-.8,rn.z);let bare=max(arch,floor_);alb=mix(alb,vec3f(.040,.035,.029),bare);coat*=1.-bare;rg=mix(rg,.9,bare);
  // the well round the seats is trimmed in dark cloth
  if(r.z<.80&&ax<.60&&r.y<.47&&r.y>-.72&&rn.z<.92&&occ<.75){let q=smoothstep(.80,.775,r.z);let dash=step(.30,r.y)*step(.60,r.z);alb=mix(alb,mix(vec3f(.030,.028,.026)*(.7+.6*vn2(r.xy*240.)),H.paint.rgb*.85,dash*step(rn.y,-.5)),q);coat*=1.-q*(1.-dash);rg=mix(rg,.92,q*(1.-dash));}
 }case 1:{let an=atan2(r.z-.315,r.y-wy);let dq=fb2(vec2f(wd*60.,an*4.));alb=vec3f(.020,.0195,.019)+vec3f(.095,.078,.058)*sq(dq)*.8;rg=.80;let w1=smoothstep(.304,.296,wd);
   let ri=exp(-sq((wd-.232)/.003))+exp(-sq((wd-.262)/.0022))+exp(-sq((wd-.271)/.0022))+exp(-sq((wd-.292)/.003));hgt=.0016*ri*w1*fine;alb*=1.+.9*ri*w1;
   let sp=1.-H.go.y;let tx=ax-.665;let bl=ln(fract(an*26.+abs(tx)*30.)-.5,.12,e*30.)*sp;let gv=max(max(ln(tx,.0040,e),ln(abs(tx)-.040,.0040,e)),bl*.8)*(1.-w1);alb*=1.-.75*gv;occ*=1.-.55*gv;alb+=vec3f(.05,.042,.032)*(1.-w1)*(.5+.5*vn2(vec2f(an*40.,tx*50.)));
 }case 2:{let rr=wd/.206;
  let face=smoothstep(.55,.9,abs(rn.x));
  let cut=sin(wd*3800.)*smoothstep(.0009,.0003,e)*face;
  alb=vec3f(.068,.067,.065)+vec3f(.044*face);
  f0=vec3f(.64,.63,.61)*mix(.59,1.,face);
  rg=.31-.106*face+.026*cut;
  let du=fb2(r.yz*34.)*.48+.27*smoothstep(.5,.95,rr);
  alb=mix(alb,vec3f(.16,.125,.090),du*.38);f0*=1.-.46*du;
 }case 3:{alb=vec3f(.02);f0=vec3f(.62,.605,.58);rg=.07+.045*sq(vn2(r.xz*vec2f(13.,31.)+r.y*17.));let sp=smoothstep(.60,.85,vn2(r.xz*170.+r.y*90.))*fine;alb=mix(alb,vec3f(.16,.13,.10),sp*.05);f0*=1.-.05*sp;
 }case 4:{let grain=vn2(r.xz*185.+r.y*91.)*fine;
  alb=vec3f(.015,.016,.017)*(.9+.21*grain);f0=vec3f(.04);rg=.48+.12*grain;
  if(r.y< -1.8 && r.z<.33){alb*=1.4+.3*grime;rg=.62;hgt=.00015*grain;}
 }case 6:{alb=vec3f(.300,.150,.068);if(H.paint.w>.5){alb=vec3f(.052,.043,.036);}let gr=vn2(r.xz*420.+r.y*300.);let wr=fb2(r.xy*vec2f(9.,13.)+r.z*11.);alb*=.70+.42*wr;f0=vec3f(.040);rg=.44+.16*wr;hgt=.00022*gr*fine;
   if(o.a.y<1.5){let u=fract(o.a.y/.046)-.5;let in_=step(o.a.y,.205)*smoothstep(-.2,.3,rn.y+rn.z);let s=exp(-sq(u/.13))*in_;hgt-=.0045*s;occ*=1.-.45*s;alb*=1.-.3*s;let sti=ln(abs(u)-.20,.05,e*20.)*step(.45,fract((r.y+r.z)*170.))*fine*in_;alb=mix(alb,vec3f(.42,.33,.22),sti*.5);}
   alb=mix(alb,vec3f(.30,.24,.17),.10*smoothstep(.5,.9,rn.z)*wr);
 }case 7:{skin_=1.;let dk=select(vec3f(.346,.151,.072),vec3f(.28,.122,.063),who==1u);alb=dk;rg=.46;f0=vec3f(.028);let q=r-SK;
   let po=vn2(r.xz*1500.)*.5+vn2(r.xz*700.+r.y*500.)*.5;hgt=.00010*po*fine;alb*=.93+.14*vn2(r.xz*90.+r.y*40.);
   if(o.a.y<.5&&o.a.z>.5){let X=abs(q.x);// lips, beard shadow, cheeks and the shade under brow and nose
     let lip=max(1.-smoothstep(.0,.010,length(vec2f(max(X-.012,0.)*.7,(q.z+.0585)*1.15))-.0035),0.)*step(.06,q.y);alb=mix(alb,vec3f(.300,.110,.085)*select(1.,.8,who==1u),lip*.85);occ*=1.-.55*exp(-sq((q.z+.0585)/.0014))*step(X,.024)*step(.06,q.y);
     let bd=smoothstep(-.030,-.060,q.z+.25*max(X-.035,0.))*smoothstep(-.03,.03,q.y)*(1.-lip);let hr=smoothstep(.35,.75,vn2(vec2f(q.x*900.,q.z*620.+q.y*500.)));alb=mix(alb,vec3f(.075,.052,.040),bd*mix(.28,.22+.32*hr,fine)*select(.45,1.,who==1u));
     alb=mix(alb,alb*vec3f(1.16,.88,.84),exp(-sq((X-.045)/.020)-sq((q.z+.018)/.020))*.6);alb=mix(alb,alb*vec3f(1.12,.90,.86),exp(-sq(q.x/.012)-sq((q.z+.015)/.016))*.5*step(.08,q.y));
     occ*=1.-.40*exp(-sq((q.z+.036)/.006)-sq(X/.015));let br=exp(-sq((q.z-.030-.10*X+2.2*sq(X-.02))/.0042))*smoothstep(.046,.036,X)*smoothstep(.006,.012,X)*step(.05,q.y);alb=mix(alb,vec3f(.045,.028,.018),br*.85);
     // short hair at the temples
     let tp=smoothstep(.030,.012,q.y)*smoothstep(-.012,.012,q.z)*step(.055,X)*step(X,.0785);alb=mix(alb,vec3f(.050,.032,.021),tp*.8);}
   else if(o.a.y>.5){let hs=vec2f(r.x*380.,r.y*70.+r.z*60.);alb=mix(alb,vec3f(.13,.075,.045),.22*smoothstep(.62,.80,vn2(hs))*fine);}
 }case 8:{cloth=1.;alb=H.shirt.rgb;rg=.92;f0=vec3f(.03);sheen=alb*.05+.006;let w=sin(r.x*2600.)*sin((r.z+r.y)*2600.);hgt=.00010*w*smoothstep(.0011,.0005,e)+.0022*(fb2(vec2f(r.x*19.+r.y*11.,r.z*17.-r.y*6.))-.5)*smoothstep(.02,.004,e);alb*=.93+.12*fb2(r.xz*60.+r.y*30.);
  // the two shoulder belts over it
  {let q=abs(abs(o.a.y)-.075+.05*(o.a.z-.7))-.0225;let w=max(.0010,e);let b=smoothstep(w,-w,q)*step(.40,o.a.z)*step(abs(o.a.y),.14);let hem=smoothstep(-.0045,-.0028,q);alb*=1.-.45*smoothstep(.012,.0,q)*(1.-b);alb=mix(alb,select(vec3f(.030,.032,.040),vec3f(.15,.030,.020),H.paint.w>.5)*(1.-.35*hem),b);hgt=mix(hgt,.0014+.0003*sin((o.a.z+o.a.y)*1700.)*fine,b);sheen=mix(sheen,vec3f(.004),b);}
   {let q=r-vec3f(.33,-.29,.80);let sl=abs(abs(r.x-.33)-.17);alb*=1.-.16*ln(sl,.0022,e)*fine;} // the seam at the shoulder
 }case 9:{cloth=1.;let tw=sin((r.x*1.2+r.y)*2100.);alb=vec3f(.050,.070,.125)*(.72+.55*fb2(r.xy*vec2f(20.,9.)+r.z*7.))+vec3f(.045,.050,.060)*smoothstep(.55,.95,rn.z)*smoothstep(.2,.7,vn2(r.xy*vec2f(14.,6.)));alb*=1.+.20*tw*smoothstep(.0014,.0006,e);if(H.paint.w>.5){let l=dot(alb,vec3f(.3,.5,.2));alb=vec3f(.31,.235,.150)*(.4+l*7.);}rg=.93;f0=vec3f(.03);hgt=.0030*(fb2(r.xy*vec2f(15.,7.)+3.)-.5)*smoothstep(.02,.004,e);
   alb*=1.-.45*ln(abs(abs(o.a.y)-.098)-.052,.0016,e)*fine;
 }case 10:{let q=r-SK;let locks=vn2(vec2f(q.x*421.+q.y*234.-q.z*164.,q.z*72.+q.y*38.));alb=mix(vec3f(.008,.006,.005),vec3f(.036,.021,.013),locks);rg=.53;sheen=vec3f(.036,.025,.019);hgt=.0007*locks*fine;
 }case 11:{alb=vec3f(.036,.026,.019)*(.7+.6*vn2(r.xz*160.));rg=.8;if(r.z<SK.z-.05){alb=vec3f(.075,.040,.021);rg=.55;}
 }case 12:{alb=vec3f(.006,.0062,.0066);f0=vec3f(.075,.066,.052);rg=.075;coat=.0;spec=1.;
 }case 13:{let q=o.a.yz;let l=length(q);let g=abs(fract(q*vec2f(4.2,4.2))-.5)*2.;let nr=fine;let rb=1.-nr*.5*max(sq(g.x*g.x),sq(g.y*g.y));let bw=mix(.30,1.,smoothstep(1.05,.15,l));alb=vec3f(.30,.0075,.005)*bw*rb;f0=vec3f(.05);rg=.09;coat=1.;occ=1.;hgt=.0009*(g.x*g.x+g.y*g.y)*nr;let st=H.go.x;
   // Moulded internal ribs and the individually lit cells below the lens.
   let row=exp(-sq((q.y-.50)/.14));
   let cells=mix(.74,1.,smoothstep(.04,.19,abs(fract(q.x*6.)-.5)));
   let detail=1.-smoothstep(.007,.016,e);
   alb*=mix(1.,.78+.22*cells,detail);
   emi+=vec3f(1.,.024,.009)*row*mix(.84,cells,detail)*(.18+.52*st)*E.g;
   emi+=(vec3f(1.,.040,.012)*(.016*bw+st*(.10*bw+.75*exp(-l*l*6.)))+vec3f(1.,.32,.12)*st*st*1.05*exp(-l*l*34.))*E.g*rb*(.35+.65*sat(dot(gn,V)));
 }case 14:{let q=o.a.yz;let l=length(q);let D0=-hl(V);let sl=D0.xz/max(-D0.y,.18);let p2=q*.088+sl*.045*(1.-l*l)+vec2f(sin(q.x*38.)*.003*fine,0.);let n2=normalize(vec3f(-p2.x*7.,1.,-p2.y*7.));let R2=reflect(D0,n2);let sk=mirrorH(r,R2,hw(R2),.10);let l2=length(p2);alb=vec3f(.012);f0=vec3f(.05);rg=.05;occ=1.;coat=1.;let cap=1.-smoothstep(.012-e,.012+e,l2);let rib=1.-.34*fine*ln(abs(fract(q.x*7.)-.5)-.5,.12,.10);
   emi=sk*.85*mix(vec3f(1.,.98,.94),vec3f(.35),cap)*rib+vec3f(1.,.86,.62)*(3.2*exp(-l2*l2*5200.)+.25*exp(-l2*l2*700.)+.03)*pow(sat(-D0.y),4.)*E.g*.15;
 }case 15:{alb=hplate(vec2f(1.-o.a.y,o.a.z),e);rg=.42;coat=.35;alb=mix(alb,vec3f(.27,.215,.15),.16+.25*grime*smoothstep(.40,.9,o.a.z));occ=max(occ,.7);
 }case 16:{alb=vec3f(.050,.043,.035)*(.6+.8*grime);f0=vec3f(.06);rg=.75;
 }case 17:{let q=o.a.yz;let g=abs(fract(q*3.6)-.5)*2.;alb=vec3f(.75,.21,.012)*(1.-.45*fine*max(sq(g.x*g.x),sq(g.y*g.y)));f0=vec3f(.05);rg=.10;coat=1.;occ=1.;emi=vec3f(1.,.33,.025)*E.g*.020;
 }case 18:{alb=vec3f(.030,.027,.025)*(.6+.8*vn2(r.xy*500.));rg=.95;f0=vec3f(.02);
 }case 19:{alb=select(vec3f(.155,.078,.036),vec3f(.045,.032,.024),who==1u)*(.72+.5*fb2(r.xz*60.+r.y*40.));rg=.52;f0=vec3f(.04);hgt=.00025*vn2(r.xz*600.+r.y*500.)*fine;
 }case 20:{let gr=fb2(vec2f(o.a.y*150.,o.a.z*9.));alb=mix(vec3f(.165,.064,.025),vec3f(.105,.038,.015),smoothstep(.25,.8,gr));rg=.35;coat=.75;let rv=length(vec2f(fract(o.a.y*24.)-.5,(fract(o.a.z)-.25)*2.2))-.10;let rk=1.-smoothstep(-.05,.05,rv);f0=mix(f0,vec3f(.6),rk);alb=mix(alb,vec3f(.03),rk);
 }case 21:{let rr=o.a.y;alb=vec3f(.010);rg=.25;f0=vec3f(.04);if(rr<.62){f0=vec3f(.60,.58,.55);rg=.10;alb=vec3f(.02);}else{coat=.6;let an=o.a.z*36.;let tk=ln(fract(an)-.5,.09,e*8.)*step(.76,rr)*step(rr,.84);let nd=ln((fract(o.a.z-.18+.22*sat(H.go.y))-.5)*(1.-rr)*3.,.018,e*4.)*step(.72,rr);alb=mix(alb,vec3f(.62,.60,.52),tk*fine);alb=mix(alb,vec3f(.7,.10,.03),nd*fine);}
 }case 22:{let u=o.a.y;alb=vec3f(.034,.036,.044)*(.75+.5*step(.5,fract((r.z+u)*330.))*fine);if(H.paint.w>.5){alb=vec3f(.17,.035,.022);}rg=.75;hgt=.0004*sin((r.z+r.y)*1700.)*fine;
 }case 33:{alb=vec3f(.012);f0=vec3f(.86);rg=.02;occ=1.;
 }default:{}}
 // what a crash leaves on it: bent plates in flat faces, paint scraped to grey
 if(H.dent.w>0.&&kd==0){let d=r-H.dent.xyz;let k=exp(-dot(d,d)/.20);if(k>.03){N=normalize(mix(N,fn_*sign(dot(fn_,V)),sat(k*1.6)));let sc=smoothstep(.52,.70,vn2(vec2f(r.y*16.+r.z*5.,r.z*130.+r.x*40.))*.6+.4*vn2(r.yz*21.))*sat(k*2.4);alb=mix(alb,vec3f(.17,.165,.155),sc);coat*=1.-.8*sc;rg=mix(rg,.55,sc);}}
 if(H.shirt.w>0.){let q=smoothstep(.45,.75,fb2(r.xy*5.+r.z*7.))*.45;alb=mix(alb,vec3f(.27,.215,.15),q*step(f32(kd),2.));}
 N=hbump(o.w,N,hgt);if(!ff&&kd!=0){N=-N;}
 let nl=dot(N,L);let nv=max(dot(N,V),.02);let wn=shadowW(o.w,gn,noiseT(o.p.xy),8,1.)*carS(o.w);soft_=select(.0018,.0060,cloth>0.);let sr=shadowR(o.w,gn,o.p.xy);let vis=wn*sr.x;
 // ends turned away from the sun are lit by the whole bright road and sky round whoever looks at them
 let away=1.+.75*smoothstep(.1,-.5,nl)*smoothstep(.2,.8,abs(dot(gn,H.m[0][1].xyz)));
 var dif=vec3f(sat(nl)*vis);
 if(skin_>0.){let w=vec3f(.090,.036,.020);let x=clamp((vec3f(nl)+w)/(1.+w),vec3f(0.),vec3f(1.));let own=1.-smoothstep(.008,.035,sr.y);let vk=wn*max(sr.x,own*(1.-smoothstep(.05,.36,nl))*.9);dif=x*x*(1.+w)*vec3f(pow(vk,.85),pow(vk,.96),vk);dif*=vec3f(1.)-.34*sat(dif.g);}
 else if(cloth>0.){let w=.11;let x=sat((nl+w)/(1.+w));let own=1.-smoothstep(.010,.055,sr.y);dif=vec3f(pow(x,1.35)*1.05*wn*max(sr.x,own*(1.-smoothstep(.05,.42,nl))*.85));dif*=1.-.20*sat(dif.g);}
 // hollows that light fills with their own colour are not as dark as their depth says
 let mo=max(vec3f(occ),((vec3f(occ)*(2.0404*alb-.3324)-(4.7951*alb-.6417))*occ+(2.7552*alb+.6903))*occ);
 var c=alb/PI*E*dif;var amb=soft(who,o.w,N);if(skin_>0.||cloth>0.||kd==10||kd==6){amb=lit(who,o.w,N);let ag=pow(sat(dot(-V,L)*1.15),2.);amb*=1.+.55*ag;if(skin_>0.){amb*=vec3f(1.40,1.16,1.02);}}
 let cr=1.-.55*sq(sat(1.-occ));c+=alb*amb*mo*away*cr;
 let R=reflect(-V,N);let dR=hl(R);let so=sat(pow(nv+occ,2.)-1.+occ);
 c+=(sunSpec(N,V,L,rg,f0)*E*vis*spec+mix(mirrorH(r,dR,R,rg),envR(R,rg),smoothstep(.35,.7,rg))*envB(f0,rg,nv)*so*mix(1.,away,.7))*select(1.,.45,cloth>0.);
 if(any(sheen>vec3f(0.))){c+=sheen*pow(1.-nv,3.)*(amb*2.+E*vis*.5*sat(nl+.3));}
 // against the sun the fuzz on cloth and the down on skin light up along the outline
 {let bk=pow(sat(.5-.5*dot(V,L)),2.);if((skin_>0.||cloth>0.)&&bk>.002){let k=select(alb*.16+.008,vec3f(.10,.050,.026),skin_>0.);let own=max(sr.x,1.-smoothstep(.02,.07,sr.y));c+=k*E*pow(1.-max(dot(gn,V),.02),2.6)*sat(nl*.75+.34)*bk*wn*own;}}
 if(skin_>0.){let th=sat(dot(-V,L))*sat(1.-nv*1.4)*wn;c+=vec3f(.30,.060,.022)*alb*E*th*.10*max(sr.x,1.-smoothstep(.0,.03,sr.y));}
 if(coat>0.){let f1=mix(.115,.060,sat(abs(rn.z)*3.-1.));let f=(f1+(1.-f1)*pow(1.-nv,5.))*coat;let mc=mirrorH(r,dR,R,.03);c=c*(1.-f)+mix(vec3f(lum3(mc))*vec3f(1.03,1.,.95),mc,.62)*f*mix(so,1.,.35)*mix(1.,away,.6)+sunSpec(N,V,L,.10,vec3f(.04))*E*vis*coat;}
 c+=emi;var fo:FO;fo.c=vec4f(fog(c,o.w),1.);let a=o.c.xy/o.c.w;let b=o.q.xy/max(o.q.w,1e-3);fo.v=vec4f((a-b)*vec2f(.5,-.5),.985,0.);return fo;}
// the windscreen, last of all and see-through: what it mirrors, a film of dust the low sun lights, and the arcs of the wipers
struct GO{@location(0) c:vec4f,@location(1) v:vec4f};
@fragment fn fsGlass(o:HO)->GO{near_(F.brd.x,.5);let V=normalize(F.cam.xyz-o.w);var N=normalize(o.n);if(dot(N,V)<0.){N=-N;}let L=F.sun.xyz;let nv=max(dot(N,V),.02);let f=.05+.95*pow(1.-nv,5.);let R=reflect(-V,N);let vis=shadowW(o.w,N,noiseT(o.p.xy),4,1.)*carS(o.w);let m=mirrorH(o.r,hl(R),R,.03);
 let q=vec2f(o.r.x,(o.r.z-.80)*1.05);var wp=1.;for(var i=0;i<2;i++){let l=length(q-vec2f(select(-.42,.10,i==1),-.02));wp*=1.-(1.-smoothstep(.300,.306,l))*smoothstep(.06,.07,l);}let d=(.012+.030*fb2(o.r.xz*vec2f(7.,9.)))*(.35+.65*wp)+.05*smoothstep(.05,.0,o.a.z)+.03*smoothstep(.45,.5,abs(o.a.y-.5));
 let gl=pow(sat(dot(-V,L)),6.);let ed=smoothstep(.985,1.,abs(o.a.y*2.-1.));var c=m*f+sunSpec(N,V,L,.06,vec3f(.04))*F.sunE.rgb*vis;c+=vec3f(.34,.29,.22)*d*(F.sunE.rgb*vis*(.10+1.3*gl)+env(vec3f(0.,0.,1.),0)*.9);let rear=o.r.y< -1.33 && abs(o.rn.y)>.5;
 let tint=select(.40,.78,o.r.y<-.61);
 var a=sat(f+d*1.4+tint+.24*ed);
 c+=vec3f(.009,.021,.025)*tint;
 // Fritted border and heated rear window. Integrate sub-pixel wires.
 let uv=o.a.yz;
 let border=1.-smoothstep(.028,.037,min(min(uv.x,1.-uv.x),min(uv.y,1.-uv.y)));
 let width=max(fwidth(uv.y)*12.,.009);
 let lines=(1.-smoothstep(.0,width,abs(fract(uv.y*12.)-.5)))*min(1.,.018/width);
 let wire=lines*select(0.,1.,rear && uv.y>.08 && uv.y<.91 && abs(uv.x-.5)<.44);
 c=mix(c,vec3f(.086,.044,.023),wire*.68);
 c=mix(c,c*.34+vec3f(.004),border);
 a=mix(a,1.,max(border,wire));var g:GO;g.c=vec4f(fog(c/max(a,.02),o.w)*a,a);g.v=vec4f(0.);return g;}
`;
