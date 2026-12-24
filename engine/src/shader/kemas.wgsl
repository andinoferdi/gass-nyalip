// Packs a picture four by four pixels at a time into 16 bytes (BC7, its mode 6: one line through the sixteen colours, alpha included, and how far along it each pixel lies). A quarter of the memory, and the card reads it as it is.
@group(0) @binding(0) var t:texture_2d<f32>;
@group(0) @binding(1) var<storage,read_write> o:array<vec4u>;
var<private> p:array<vec4f,16>;
var<private> at:array<u32,16>;
const W=array<f32,16>(0.,4.,9.,13.,17.,21.,26.,30.,34.,38.,43.,47.,51.,55.,60.,64.);
// an end of the line in seven bits a channel, and one bit that all four share
fn ujung(e:vec4f)->vec4u{
 var best=vec4u(0u);var least=1e9;
 for(var b=0u;b<2u;b++){let q=vec4u(clamp(round((e-f32(b))*.5),vec4f(0.),vec4f(127.)));let v=q*2u+b;let d=vec4f(v)-e;let w=dot(d,d);if(w<least){least=w;best=v;}}
 return best;
}
// finds for every pixel the nearest step between the ends, and says how far off they all are together
fn langkah(a:vec4u,b:vec4u)->f32{
 let e=vec4f(a);let d=vec4f(b)-e;let l=max(dot(d,d),1e-6);var off=0.;
 for(var i=0;i<16;i++){let k=u32(clamp(round(dot(p[i]-e,d)/l*15.),0.,15.));at[i]=k;let c=p[i]-(e+d*W[k]/64.);off+=dot(c,c);}
 return off;
}
@compute @workgroup_size(8,8) fn cs(@builtin(global_invocation_id) g:vec3u){
 let s=textureDimensions(t);let n=(s+3u)/4u;if(any(g.xy>=n)){return;}
 var m=vec4f(0.);
 for(var i=0u;i<16u;i++){p[i]=round(textureLoad(t,min(g.xy*4u+vec2u(i&3u,i>>2u),s-1u),0)*255.);m+=p[i]/16.;}
 // the direction in which the colours differ most
 var c=mat4x4f();
 for(var i=0;i<16;i++){let e=p[i]-m;c+=mat4x4f(e*e.x,e*e.y,e*e.z,e*e.w);}
 var a=c[0];if(c[1].y>a.x){a=c[1];}if(c[2].z>max(c[0].x,c[1].y)){a=c[2];}if(c[3].w>max(max(c[0].x,c[1].y),c[2].z)){a=c[3];}
 for(var i=0;i<6;i++){let q=c*a;let l=length(q);if(l<1e-4){break;}a=q/l;}
 a=a/max(length(a),1e-6);
 var lo=0.;var hi=0.;for(var i=0;i<16;i++){let k=dot(p[i]-m,a);lo=min(lo,k);hi=max(hi,k);}
 var e0=ujung(m+a*lo);var e1=ujung(m+a*hi);var off=langkah(e0,e1);
 // the ends that fit the chosen steps best, twice
 for(var r=0;r<2;r++){
  var aa=0.;var ab=0.;var bb=0.;var x=vec4f(0.);var y=vec4f(0.);
  for(var i=0;i<16;i++){let w=W[at[i]]/64.;aa+=(1.-w)*(1.-w);ab+=(1.-w)*w;bb+=w*w;x+=p[i]*(1.-w);y+=p[i]*w;}
  let d=aa*bb-ab*ab;if(d<1e-4){break;}
  let was=at;let f0=ujung((x*bb-y*ab)/d);let f1=ujung((y*aa-x*ab)/d);let now=langkah(f0,f1);
  if(now>=off){at=was;break;}
  off=now;e0=f0;e1=f1;
 }
 // the first pixel's step has one bit less, so it has to be a small one
 if(at[0]>7u){let q=e0;e0=e1;e1=q;for(var i=0;i<16;i++){at[i]=15u-at[i];}}
 let u=e0>>vec4u(1u);let v=e1>>vec4u(1u);
 var b=vec4u(0u);
 b.x=64u|(u.x<<7u)|(v.x<<14u)|(u.y<<21u)|(v.y<<28u);
 b.y=(v.y>>4u)|(u.z<<3u)|(v.z<<10u)|(u.w<<17u)|(v.w<<24u)|((e0.x&1u)<<31u);
 b.z=(e1.x&1u)|(at[0]<<1u);
 for(var i=1u;i<16u;i++){let k=i*4u;if(k<32u){b.z|=at[i]<<k;}else{b.w|=at[i]<<(k-32u);}}
 o[g.y*((n.x+15u)&~15u)+g.x]=b;
}
