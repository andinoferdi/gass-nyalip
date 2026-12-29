
// how much longer than the shutter things streak: more so toward the edges, and the more the faster the ride. at the height of the road most, there the speed is felt. above it hardly, or trees and rocks beside the road smear until neither trunk nor mass is left
fn wide_(u:vec2f)->f32{let k=smoothstep(.48,.74,u.y);return 1.+F.rush.w*mix(.12,1.,k)+F.rush.x*mix(.12,.62,k)*smoothstep(F.rush.y,F.rush.z,length((u-vec2f(.5,.46))*vec2f(1.,.72)));}

@group(1) @binding(0) var dep:texture_depth_2d;@group(1) @binding(1) var vol:texture_2d<f32>;@group(1) @binding(2) var vlT:texture_2d<f32>;@group(1) @binding(3) var aoT:texture_2d<f32>;
// Volumetric scattering. Sample the sky around the sun once per fullscreen
// vertex. A distant ridge can screen the sun beyond the local shadow map.
struct SO{@builtin(position) p:vec4f,@location(0) q:vec2f,@location(1) @interpolate(flat) openSky:f32};
fn triangle(i:u32)->SO{
 var o:SO;
 o.q=vec2f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.);
 o.p=vec4f(o.q,0.,1.);
 o.openSky=1.;
 return o;
}
@vertex fn vsV(@builtin(vertex_index) i:u32)->SO{return triangle(i);}
@vertex fn vsHaze(@builtin(vertex_index) i:u32)->SO{
 var o=triangle(i);
 let sun=F.vp*vec4f(F.sun.xyz,0.);
 if(sun.w<=0.){return o;}
 let uv=sun.xy/sun.w*vec2f(.5,-.5)+.5;
 let edge=max(abs(uv.x-.5),abs(uv.y-.5));
 if(edge>=.54){return o;}
 let radius=.009/vec2f(length(F.cR.xyz),length(F.cU.xyz));
 var sky=0.;
 var count=0.;
 for(var j=0;j<48;j++){
   let a=f32(j)*2.399963;
   let p=uv+radius*vec2f(cos(a),sin(a))*sqrt((f32(j)+.5)/48.);
   if(all(p>=vec2f(0.))&&all(p<vec2f(1.))){
     sky+=select(0.,1.,textureLoad(dep,vec2i(p*F.res.xy),0)<=1e-7);
     count+=1.;
   }
 }
 o.openSky=mix(smoothstep(0.,.65,sky/max(count,1.)),1.,smoothstep(.475,.54,edge));
 return o;
}
fn lz(p:vec2i)->f32{return .05/max(textureLoad(dep,clamp(p,vec2i(0),vec2i(F.res.xy)-1),0),1e-6);}
@fragment fn fsV(o:SO)->@location(0) vec4f{
 let uv=o.q*vec2f(.5,-.5)+.5;
 let z=lz(vec2i(uv*F.res.xy));
 let ray=F.cF.xyz+F.cR.xyz*o.q.x+F.cU.xyz*o.q.y;
 let dir=normalize(ray);
 let reach=min(z*length(ray),125.);
 let c=dot(dir,F.sun.xyz);
 let g=.74;
 let ph=(1.-g*g)/pow(1.+g*g-2.*g*c,1.5)/(4.*PI)+.02;
 let origin=F.sunW*vec4f(F.cam.xyz,1.);
 let delta=F.sunW*vec4f(dir,0.);
 // A small stratified offset breaks bands without a full step of temporal noise.
 let jitter=.5+.32*(noiseT(o.p.xy)-.5);
 const n=32;
 var sum=0.;
 for(var i=0;i<n;i++){
   let t=(f32(i)+jitter)/f32(n);
   let d=reach*t*t;
   let q=origin+delta*d;
   let border=max(abs(q.x),abs(q.y));
   if(border>=1.||q.z<=0.||q.z>=1.){continue;}
   let lit=textureSampleCompareLevel(shW,sC,q.xy*vec2f(.5,-.5)+.5,q.z-.00025);
   let density=exp(-d*.004-max(dir.z*d-6.,0.)*.03);
   sum+=lit*(1.-smoothstep(.82,.995,border))*2.*t*density;
 }
 let gl=mix(.53,.94,smoothstep(.93,.996,c))*mix(.08,1.,o.openSky);
 let tint=mix(F.sunE.rgb,dot(F.sunE.rgb,vec3f(.2126,.7152,.0722))*vec3f(1.05,1.,.90),.25);
 return vec4f(tint*ph*gl*F.siz.w*sum*reach/f32(n),z);
}
// Reconstruct the low-resolution light with a quadratic filter. Reject
// neighbours across a depth edge so bright sky never bleeds over the ridge.
@fragment fn fsU(o:SO)->@location(0) vec4f{
 let z=lz(vec2i(o.p.xy));
 let size=vec2i(textureDimensions(vol));
 let q=o.p.xy*F.res.zw*vec2f(size);
 let b=vec2i(floor(q));
 let f=fract(q)-.5;
 let wx=vec3f(.5*(.5-f.x)*(.5-f.x),.75-f.x*f.x,.5*(.5+f.x)*(.5+f.x));
 let wy=vec3f(.5*(.5-f.y)*(.5-f.y),.75-f.y*f.y,.5*(.5+f.y)*(.5+f.y));
 var c=vec3f(0.);
 var w=0.;
 for(var y=0;y<3;y++){
   for(var x=0;x<3;x++){
     let p=clamp(b+vec2i(x-1,y-1),vec2i(0),size-1);
     let a=textureLoad(vol,p,0);
     let dz=abs(a.a-z)/max(.1,min(a.a,z));
     let weight=wx[x]*wy[y]*(1.-smoothstep(.035,.24,dz));
     c+=a.rgb*weight;
     w+=weight;
   }
 }
 return vec4f(c/max(w,.04),0.);
}
// shade in corners and under things, found from the depth picture: how much each point's surroundings stand above its own surface. drawn at half size
fn vp(p:vec2f,z:f32,tv:vec2f)->vec3f{let n=(p*F.res.zw*2.-1.)*vec2f(1.,-1.);return vec3f(n*tv*z,z);}
@fragment fn fsA(o:SO)->@location(0) vec4f{let p=vec2i(o.p.xy)*2;let z=lz(p);if(z>1500.){return vec4f(1.,z,0.,1.);}let tv=vec2f(length(F.cR.xyz),length(F.cU.xyz));let f=vec2f(p)+.5;let P=vp(f,z,tv);
 let l=vp(f+vec2f(-2.,0.),lz(p+vec2i(-2,0)),tv);let r=vp(f+vec2f(2.,0.),lz(p+vec2i(2,0)),tv);let u=vp(f+vec2f(0.,-2.),lz(p+vec2i(0,-2)),tv);let d=vp(f+vec2f(0.,2.),lz(p+vec2i(0,2)),tv);
 let dx=select(P-l,r-P,abs(r.z-z)<abs(l.z-z));let dy=select(P-u,d-P,abs(d.z-z)<abs(u.z-z));var N=normalize(cross(dy,dx));if(N.z>0.){N=-N;}
 let R=clamp(.38+.045*z,.4,6.);let rp=min(R/(z*tv.x)*F.res.x*.5,190.);if(rp<2.){return vec4f(1.,z,0.,1.);}let Rw=rp*2.*z*tv.x*F.res.z;let j=noiseT(o.p.xy)*6.2831853;let j2=fract(noiseT(o.p.xy+31.)*1.618);var s=0.;const n=14;
 for(var i=0;i<n;i++){let k=(f32(i)+j2)/f32(n);let a=j+f32(i)*2.3999632;let q=f+vec2f(cos(a),sin(a))*rp*pow(k,1.35);if(any(q<vec2f(0.))||any(q>=F.res.xy)){continue;}let v=vp(q,lz(vec2i(q)),tv)-P;let vv=dot(v,v);let h=dot(v,N)-.0025*z-.006;let w=max(1.-vv/(Rw*Rw),0.);s+=w*w*max(h,0.)/sqrt(vv+1e-6);}
 return vec4f(pow(sat(1.-s*2.6/f32(n)),1.25),z,0.,1.);}
@fragment fn fsB(o:SO)->@location(0) vec4f{let sh=textureLoad(vlT,vec2i(o.p.xy),0).w;if(sh<=.01){return vec4f(1.);}let z=lz(vec2i(o.p.xy));let q=o.p.xy*.5-.5;let b=vec2i(floor(q+.5));let mx=vec2i(textureDimensions(aoT))-1;var c=0.;var w=1e-5;
 for(var y=-1;y<=1;y++){for(var x=-1;x<=1;x++){let t=textureLoad(aoT,clamp(b+vec2i(x,y),vec2i(0),mx),0);let e=1./(.02+abs(t.y-z)/z);c+=t.x*e;w+=e;}}let a=c/w;if(F.dbg.x==5.){return vec4f(vec3f(a),1.);}return vec4f(vec3f(1.-sh*(1.-a))*mix(vec3f(1.),vec3f(1.03,1.,.96),sh*(1.-a)),1.);}
struct PO{@builtin(position) p:vec4f,@location(0) q:vec2f,@location(1) @interpolate(flat) k:vec4f,@location(2) @interpolate(flat) l:vec4f,@location(3) w:vec3f,@location(4) @interpolate(flat) r:f32,@location(5) @interpolate(flat) s:vec2f,@location(6) h:vec3f};
@vertex fn vsP(@builtin(vertex_index) i:u32,@location(0) p:vec4f,@location(1) v:vec4f,@location(2) k:vec4f)->PO{let q=vec2f(f32((0x32u>>i)&1u),f32((0x2cu>>i)&1u))*2.-1.;let V=normalize(F.cam.xyz-p.xyz);let a=v.xyz-V*dot(v.xyz,V);let la=length(a);let X=select(normalize(F.cR.xyz),a/max(la,1e-6),la>1e-4);let Y=cross(V,X);let dust_=k.w>.2&&k.w<1.5;let hl=select(p.w+la*.5,p.w*1.12+min(la*.5,p.w*.45),dust_);var o:PO;let W=p.xyz+X*q.x*hl+Y*q.y*p.w;o.p=F.vp*vec4f(W,1.);o.h=o.p.xyw;o.q=q;o.k=k;o.r=hl/p.w;o.w=W;o.s=vec2f(dot(F.sun.xyz,X),dot(F.sun.xyz,Y));
 let dn=distance(F.cam.xyz,p.xyz);let c=dot(-V,F.sun.xyz);let g=.62;let ph=(1.-g*g)/pow(1.+g*g-2.*g*c,1.5)/(4.*PI)+.05;near_(F.brd.x,.5);let vis=shadowW(p.xyz,vec3f(0.,0.,1.),fract(k.y*7.),4,1.)*mix(.22,1.,shadowR(p.xyz,vec3f(0.,0.,1.),vec2f(k.y*64.,k.x*640.)).x)*carS(p.xyz);let mt=k.x>1.5&&k.x<2.5;o.l=vec4f(vec3f(.80,.77,.73)*(F.sunE.rgb*select(ph,(ph-.05)*.7*smoothstep(.86,.985,c),mt)*vis+env(vec3f(0.,0.,1.),0)*select(.55,0.,mt)),v.w*smoothstep(select(.35,1.8,mt),select(1.4,5.5,mt),dn)*min(1.,2.2*p.w/hl+.18)*select(1.,smoothstep(3.,9.,la/p.w),k.x>.5));
 if(F.bod[0].w>0.&&k.x<.5&&k.w<1.5){let b=(F.bod[0].xyz+F.bod[1].xyz)*.5-F.cam.xyz;let L=length(b);let u=b/L;let c_=p.xyz-F.cam.xyz;let al=dot(c_,u);o.l.w*=1.-.72*smoothstep(1.3,.5,length(c_-u*al))*smoothstep(L+.5,L-.1,al);} // dust never hides whoever fell
 // A few hot filings on metal contact. They cool to orange before they disappear.
 if(k.x>2.5){
  let heat=1.-k.z;
  o.l=vec4f(vec3f(3.6,.52+.95*heat,.18*heat)*heat*heat,o.l.w);
  return o;
 }
 // Water picks up the sky. A drop glints briefly when backlit, then fades as it falls.
 if(k.w < -0.5){
  o.l=vec4f((F.sunE.rgb*ph*vis+env(vec3f(0.,0.,1.),0)*.64)*vec3f(.84,.92,1.),o.l.w);
  return o;
 }
 if(k.w>4.5){
  let catchLight=smoothstep(.45,.98,c)*vis*(.24+.76*k.y);
  let tint=env(vec3f(0.,0.,1.),0)*.8+F.sunE.rgb*(.08*vis+catchLight);
  o.l=vec4f(tint,o.l.w*(1.-smoothstep(.55,1.,k.z)));
  return o;
 }
 if(k.w>.5){o.l=vec4f(o.l.rgb*vec3f(.88,.76,.63),o.l.w*mix(.25,1.,smoothstep(1.2,3.6,dn)));}if(k.w>1.5){let h=fract(k.y*37.);let al=select(mix(vec3f(.16,.115,.078),vec3f(.34,.29,.235),h*h),mix(vec3f(.37,.285,.135),vec3f(.17,.165,.070),h),k.w>2.5);o.l=vec4f(al*(F.sunE.rgb*vis*select(.115,.19,k.w>2.5)+env(vec3f(0.,0.,1.),0)*.7),smoothstep(.25,.6,dn)*min(1.,2.2*p.w/hl+.18)*smoothstep(1.,.85,k.z));if(k.w>3.5){let tw=pow(abs(sin(k.y*50.+k.z*(9.+k.y*30.))),14.);o.l=vec4f(F.sunE.rgb*vis*(.05+1.1*tw)+env(vec3f(0.,0.,1.),0)*.55,o.l.w);}}
 return o;}
@fragment fn fsP(o:PO)->@location(0) vec4f{let fw_=length(fwidth(o.q))*.7;if(o.k.x>.5){let a=(1.-smoothstep(.5,1.,abs(o.q.y)))*(1.-abs(o.q.x))*o.l.w;return vec4f(o.l.rgb*1.6*a,0.);}
 if(o.k.w>4.5){
  let a=(1.-smoothstep(.24,1.,dot(o.q,o.q)))*o.l.w;
  return vec4f(o.l.rgb*a,a*.55);
 }
 // a clod is an uneven lump, a blade of grass a thin strip that turns over as it falls
 if(o.k.w>1.5){let an=o.k.y*40.+o.k.z*(o.k.y-.5)*26.;let e=vec2f(o.q.x,o.q.y);let q=vec2f(e.x*cos(an)-e.y*sin(an),e.x*sin(an)+e.y*cos(an));
  if(o.k.w>3.5){let a=(1.-smoothstep(.55,.8,max(abs(q.x),abs(q.y)*1.4)))*o.l.w*.8;return vec4f(o.l.rgb*a,a);}
  if(o.k.w>2.5){let e_=max(fw_,.012);let w=(.018+.040*abs(sin(an*1.7)))*(1.-.80*sat(q.x*.5+.5));let bow=(o.k.y-.5)*1.1;let a=smoothstep(1.,.93,abs(q.x))*(1.-smoothstep(max(w-e_*.5,0.),w+e_,abs(q.y+bow*q.x*q.x-bow*.4)))*min(1.,(w+.4*e_)/e_)*o.l.w;return vec4f(o.l.rgb*(.62+.65*fract(o.k.y*13.))*(.8+.3*q.x)*a,a);}
  let r=length(q)*(1.+.45*(fb2(q*1.7+o.k.y*91.)-.5));let a=smoothstep(.92,.74,r)*o.l.w;return vec4f(o.l.rgb*(.75+.5*fb2(q*3.+o.k.y*17.))*a,a);}
 // a puff: soft all round, a little uneven inside, and it melts into whatever it touches
 let x=max(abs(o.q.x)*o.r-(o.r-1.),0.);let r=length(vec2f(x,o.q.y));let uv=vec2f(o.q.x*o.r*.55,o.q.y);let n=fb2(uv*1.15+o.k.y*61.);var a=pow(sat(1.-r*r),1.5)*mix(.45,1.25,n)*o.l.w;var lit=1.;
 // dry earth hangs in torn shreds: wisps eat into the edge, more and more as it thins out
 if(o.k.w>.2){let R_=rot2(o.k.y*47.+o.k.z*(o.k.y-.5)*1.6);let v=R_*(o.q*vec2f(min(o.r,1.6),1.)*.8);let w=vec2f(fb2(v*1.2+o.k.y*61.),fb2(v*1.4+o.k.y*17.+9.))-.5;let m=fb2(v*2.2+w*2.6+o.k.y*37.);let rr=length(o.q)*(1.+1.1*w.x+.5*w.y);let e=sat(1.-rr*rr)*1.25*smoothstep(1.,.72,length(o.q))-(1.-m)*mix(.72,1.12,o.k.z);a=smoothstep(.0,.72,e)*mix(.55,1.35,fb2(v*5.3+w*3.+o.k.y*7.))*o.l.w; // a round cloud, turned by chance and eaten into from its edge: as a capsule along the slide it had straight sides
  // the side toward the sun is bright, what lies behind thick dust stays darker
  let ms=fb2((v+R_*o.s*.30)*2.2+w*2.6+o.k.y*37.);lit=clamp(1.+2.1*(m-ms)+.35*dot(o.q,o.s),.42,1.7);}
 // it thins out toward the road by its height above it: by depth alone the road cut it off in a straight line
 let z=.05/max(textureLoad(dep,vec2i((o.h.xy/o.h.z*vec2f(.5,-.5)+.5)*F.res.xy),0),1e-6);let m=.05/max(o.p.z,1e-6);let up=abs(normalize(F.cam.xyz-o.w).z);a*=select(sat((z-m)/.20+.10),smoothstep(0.,1.,(z-m)*(up+.10)/.15+.04),o.k.w>.2);return vec4f(o.l.rgb*lit*a,a);}
struct WO{@builtin(position) p:vec4f,@location(0) s:f32,@location(1) k:vec3f};
// a wire is a strip a little wider than itself: how much of each pixel it covers is worked out from its true width, and from how far it moved while the shutter was open
@vertex fn vsW(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) a:vec4f)->WO{var o:WO;let e=F.cam.xyz-p;let A=F.vpN*vec4f(p,1.);let B=F.vpP*vec4f(p,1.);let C=F.vpN*vec4f(p+n*.3,1.);let u=max(A.w,.05)*F.cR.w;var m=0.;
 if(A.w>.3&&B.w>.3&&C.w>.3){let d=(A.xy/A.w-B.xy/B.w)*F.res.xy*.5*F.t.z;let t=(C.xy/C.w-A.xy/A.w)*F.res.xy;m=min(abs(d.x*t.y-d.y*t.x)/max(length(t),1e-4),60.);}
 let h=abs(a.w)/u;let H=max(max(h,m*.5),.42);let W=H+1.5;o.p=F.vpN*vec4f(p+normalize(cross(n,e))*sign(a.w)*W*u,1.);o.s=sign(a.w)*W;o.k=vec3f(H,min(h/H,1.)*exp(-length(e)*.0025),0.);return o;}
// for how much of the moment a wire was in sight. what stands before it hides it, and what streaks past before it only while it was there: asked dot by dot, every gap between two leaves would leave a black dot on the streaks.
// first the longest streak of anything in front round about, then along that how often something was in front
fn clear_(p:vec2f,z:f32)->f32{let mx=vec2i(F.res.xy)-1;let sp=F.t.z*wide_(p*F.res.zw);let hid=textureLoad(dep,clamp(vec2i(p),vec2i(0),mx),0)>=z;var m=vec2f(0.);var l=9.;
 for(var i=0;i<13;i++){let a=f32(i)*2.4;let q=clamp(vec2i(p+vec2f(cos(a),sin(a))*3.8*sqrt(f32(i))),vec2i(0),mx);if(textureLoad(dep,q,0)>=z){let v=textureLoad(vlT,q,0);let d=v.xy*v.z*F.res.xy*sp;if(dot(d,d)>l){l=dot(d,d);m=d;}}}
 if(l<=9.){return select(1.,0.,hid);}
 m*=min(1.,420./sqrt(l));let j=ign(p);var c=0.;for(var i=0;i<12;i++){if(textureLoad(dep,clamp(vec2i(p+m*((f32(i)+j)/12.-.5)),vec2i(0),mx),0)<z){c+=1.;}}return c/12.;}
@fragment fn fsW(o:WO)->@location(0) vec4f{let see=clear_(o.p.xy*F.cF.w,o.p.z);if(see<.02){discard;}let s=abs(o.s);
 // soft over a dot and a half to each side, and even in the brightness the eye sees: cut off hard, or shared out in light, a thin line before a bright sky turns into a row of beads that crawls
 let c=smoothstep(-1.5,1.5,o.k.x-s)-smoothstep(-1.5,1.5,-o.k.x-s);let d=1.-.68*see*min(c*o.k.y*min(1.4/min(2.*o.k.x,1.4),1.6),1.);return vec4f(vec3f(pow(d,2.2)),1.);}
struct MO{@builtin(position) p:vec4f,@location(0) q:vec2f,@location(1) a:f32,@location(2) w:vec3f,@location(3) @interpolate(flat) b:vec3f};
@vertex fn vsM(@builtin(vertex_index) i:u32,@location(0) a:vec4f,@location(1) b:vec4f)->MO{let q=vec2f(f32((0x32u>>i)&1u),f32((0x2cu>>i)&1u)*2.-1.);let d=normalize(b.xyz-a.xyz);let s=normalize(vec3f(d.y,-d.x,0.));let bo=max(a.w,b.w)>1.5;let P=mix(a.xyz,b.xyz,q.x)+s*q.y*select(.031,.088,bo)+vec3f(0.,0.,.004);var o:MO;o.p=F.vp*vec4f(P,1.);o.p.z*=1.0006;o.q=q;o.a=mix(a.w-select(0.,2.,a.w>1.5),b.w-select(0.,2.,b.w>1.5),q.x);o.w=P;o.b=vec3f(select(0.,1.,bo),d.xy);return o;}
@fragment fn fsM(o:MO)->@location(0) vec4f{
 // a body that slides rubs the road pale in threads: cloth, dust and skin
 if(o.b.x>.5){let al=dot(o.w.xy,o.b.yz);let ac=dot(o.w.xy,vec2f(o.b.z,-o.b.y));let th=smoothstep(.40,.74,vn2(vec2f(ac*95.,al*1.1)))*.75+smoothstep(.45,.70,vn2(vec2f(ac*38.+9.,al*.6)))*.6;let k=sat(o.a*smoothstep(1.,.45,abs(o.q.y))*(.16+th)*(.55+.75*vn2(o.w.xy*9.)))*smoothstep(60.,14.,distance(F.cam.xyz,o.w));return vec4f(mix(vec3f(1.),vec3f(2.10,2.02,1.88),k),1.);}
 let e=smoothstep(1.,.55,abs(o.q.y));let g=(.50+.55*vn2(vec2f(o.q.y*4.3+7.,3.)))*(.70+.45*vn2(o.w.xy*2.3));let k=sat(o.a*e*g)*smoothstep(60.,14.,distance(F.cam.xyz,o.w));return vec4f(mix(vec3f(1.),vec3f(1.62,1.58,1.50),k),1.);}