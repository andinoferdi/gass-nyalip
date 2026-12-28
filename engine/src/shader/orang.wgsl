// The two who drive (orang.rs). m: where each bone has taken the car's frame, q: where it had in the picture before. go: whose, in a wreck or not, time.
struct OP{m:array<mat4x4f,17>,q:array<mat4x4f,17>,go:vec4f};
@group(1) @binding(0) var<storage,read> O:OP;
// of each of them the colours and how much covers, then slopes and roughness
@group(1) @binding(1) var tO:texture_2d_array<f32>;
struct OV{@location(0) p:vec4f,@location(1) n:vec2f,@location(2) u:vec2f,@location(3) b:vec4u,@location(4) w:vec4f,@location(5) k:vec4u};
struct OO{@invariant @builtin(position) p:vec4f,@location(0) w:vec3f,@location(1) n:vec3f,@location(2) r:vec4f,@location(3) uv:vec2f,@location(4) c:vec4f,@location(5) q:vec4f,@location(6) @interpolate(flat) k:u32,@location(7) @interpolate(flat) fd:f32};
fn oct(e:vec2f)->vec3f{var n=vec3f(e,1.-abs(e.x)-abs(e.y));let t=max(-n.z,0.);n.x-=select(-t,t,n.x>=0.);n.y-=select(-t,t,n.y>=0.);return normalize(n);}
fn tulang(v:OV)->mat4x4f{return O.m[v.b.x]*v.w.x+O.m[v.b.y]*v.w.y+O.m[v.b.z]*v.w.z+O.m[v.b.w]*v.w.w;}
fn dulu(v:OV)->mat4x4f{return O.q[v.b.x]*v.w.x+O.q[v.b.y]*v.w.y+O.q[v.b.z]*v.w.z+O.q[v.b.w]*v.w.w;}
@vertex fn vsOrang(v:OV,@builtin(instance_index) much:u32)->OO{var o:OO;o.fd=1.;if(much>0u){o.fd=f32(much&127u)/127.*select(1.,-1.,much>127u);}
 let r=v.p.xyz*2.5;let l=vec4f(r,1.);let T=tulang(v);let W=T*l;o.w=W.xyz;o.p=F.vp*W;o.c=F.vpN*W;o.q=F.vpP*(dulu(v)*l);o.n=(T*vec4f(oct(v.n),0.)).xyz;o.r=vec4f(r,v.p.w);o.uv=v.u;o.k=v.k.x;return o;}
@vertex fn vsOrangS(v:OV)->@builtin(position) vec4f{return F.sunR*(tulang(v)*vec4f(v.p.xyz*2.5-oct(v.n)*.0015,1.));}
// the relief of the picture on a surface whose picture lies at uv
fn relief(P:vec3f,N:vec3f,uv:vec2f,s:vec2f)->vec3f{let a=dpdx(P);let b=cross(dpdy(P),N);let c=cross(N,a);let u=dpdx(uv);let v=dpdy(uv);let T=b*u.x+c*v.x;let B=b*u.y+c*v.y;
 let m=max(dot(T,T),dot(B,B));if(m<1e-20){return N;}return normalize(N*sqrt(max(1.-dot(s,s),.05))+(T*s.x-B*s.y)*sign(dot(a,b))*inverseSqrt(m));}
const KULIT=0u;const BAJU=1u;const CELANA=2u;const RAMBUT=3u;const MATA=4u;const SEPATU=5u;const SABUK=6u;const BULU=7u;const KUMIS=8u;
@fragment fn fsOrang(o:OO,@builtin(front_facing) ff:bool)->FO{let who=u32(O.go.x+.5);let kd=o.k;
 let t=textureSample(tO,sL,o.uv,min(i32(who),1)*2);let s=textureSample(tO,sL,o.uv,min(i32(who),1)*2+1);
 let V=normalize(F.cam.xyz-o.w);let L=F.sun.xyz;let E=F.sunE.rgb;
 var gn=normalize(o.n);if(!ff){gn=-gn;}let N=relief(o.w,gn,o.uv,(s.xy*2.-1.)*select(1.,1.7,kd==BAJU||kd==CELANA)*select(1.,-1.,!ff));
 if(gone(o.fd,o.p.xy)){discard;}
 // hair is cut out strand by strand, the picture after that evens it out
 let helai=kd==RAMBUT||kd==BULU||kd==KUMIS;if(helai){let a=select(select(t.a,sat(t.a*1.5),kd==BULU),smoothstep(.10,.80,t.a),kd==RAMBUT);if(a<max(noiseT(o.p.xy),.04)){discard;}}
 var alb=pow(max(t.rgb,vec3f(0.)),vec3f(2.2));let kulit=kd==KULIT;let kain=kd==BAJU||kd==CELANA||kd==SABUK;var rg=s.z;var f0=vec3f(.04);var occ=o.r.w;let r=o.r.xyz;
 if(kulit){f0=vec3f(.026);rg=.09+clamp(rg+.10*(vn2(o.uv*900.)-.5),.3,.9);}
 if(helai){f0=vec3f(.046);}
 // earth a crash threw on him
 if(O.go.y>0.){alb=mix(alb,vec3f(.27,.215,.15),smoothstep(.50,.80,fb2(r.xy*7.+r.z*9.))*.30*select(1.,.5,kd==MATA));}
 let nx=dpdx(o.n);let ny=dpdy(o.n);let tajam=min(.5*(dot(nx,nx)+dot(ny,ny)),.18);rg=sqrt(sqrt(sq(rg*rg)+tajam));
 let nl=dot(N,L);let nv=clamp(dot(N,V),.02,1.);let wn=shadowW(o.w,gn,noiseT(o.p.xy),8,1.)*carS(o.w);soft_=select(.0018,.0060,kain);let sr=shadowR(o.w,gn,o.p.xy);let vis=wn*sr.x;
 var dif=vec3f(sat(nl)*vis);
 // light goes a little way round flesh, red farthest, and round the nap of cloth
 if(kulit){let w=vec3f(.090,.036,.020);let x=clamp((vec3f(nl)+w)/(1.+w),vec3f(0.),vec3f(1.));let own=1.-smoothstep(.008,.035,sr.y);let vk=wn*max(sr.x,own*(1.-smoothstep(.05,.36,nl))*.9);dif=x*x*(1.+w)*vec3f(pow(vk,.85),pow(vk,.96),vk);dif*=vec3f(1.)-.34*sat(dif.g);}
 else if(kain||helai){let w=.11;let x=sat((nl+w)/(1.+w));let own=1.-smoothstep(.010,.055,sr.y);dif=vec3f(pow(x,1.35)*1.05*wn*max(sr.x,own*(1.-smoothstep(.05,.42,nl))*.85));dif*=1.-.20*sat(dif.g);}
 // hollows that light fills with their own colour are not as dark as their depth says
 let mo=max(vec3f(occ),((vec3f(occ)*(2.0404*alb-.3324)-(4.7951*alb-.6417))*occ+(2.7552*alb+.6903))*occ);
 var amb=lit(who,o.w,N);amb*=1.+.55*pow(sat(dot(-V,L)*1.15),2.);if(kulit){amb*=vec3f(1.12,1.08,1.02);}
 var c=alb/PI*E*dif+alb*amb*mo*(1.-.55*sq(sat(1.-occ)));
 let R=reflect(-V,N);let so=sat(pow(nv+occ,2.)-1.+occ);let kilap=select(select(1.,.45,kain),.6,kd==MATA);
 c+=(sunSpec(N,V,L,rg,f0)*E*vis+envR(R,rg)*envB(f0,rg,nv)*so*.62)*kilap;
 // a strand shines along its length in a band across the head
 if(kd==RAMBUT){let T=normalize(cross(gn,cross(vec3f(0.,0.,1.),gn))+vec3f(1e-4));let H=normalize(V+L);let th=dot(T,H)+(t.g-.03)*1.5;c+=vec3f(.050,.044,.038)*pow(max(1.-th*th,0.),40.)*sat(nl+.35)*E*vis*.55;}
 // the wet of the eye
 if(kd==MATA){c+=sunSpec(gn,V,L,.08,vec3f(.04))*E*vis*.6;}
 // against the sun the fuzz on cloth and the down on skin light up along the outline, and thin flesh glows
 {let bk=pow(sat(.5-.5*dot(V,L)),2.);if((kulit||kain||helai)&&bk>.002){let k=select(alb*.16+.008,vec3f(.10,.050,.026),kulit);let own=max(sr.x,1.-smoothstep(.02,.07,sr.y));c+=k*E*pow(1.-max(dot(gn,V),.02),2.6)*sat(nl*.75+.34)*bk*wn*own;}}
 if(kulit){let th=sat(dot(-V,L))*sat(1.-nv*1.4)*wn;c+=vec3f(.30,.060,.022)*alb*E*th*.10*max(sr.x,1.-smoothstep(.0,.03,sr.y));}
 var fo:FO;fo.c=vec4f(fog(c,o.w),1.);let a=o.c.xy/o.c.w;let b=o.q.xy/max(o.q.w,1e-3);fo.v=vec4f((a-b)*vec2f(.5,-.5),.985,0.);return fo;}
