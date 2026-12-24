// Packs a picture four by four pixels at a time into 16 bytes, as phones read them (ASTC 4x4). Without cover: sixteen steps along one line through the colours. With it: eight steps, and the cover lies on the line as well. The ends have 192 levels a channel, which are six bits and a digit of three; five such digits share eight bits.
// Q: the nearest of the levels for every number up to 255. U: the number each level stands for. R: how five digits are written
const Q=array<u32,64>(0x02804000u,0x04824202u,0x06844404u,0x08864606u,0x0a884808u,0x0c8a4a0au,0x0e8c4c0cu,0x108e4e0eu,0x12905010u,0x14925212u,0x16945414u,0x18965616u,0x1a985818u,0x1c9a5a1au,0x1e9c5c1cu,0x209e5e1eu,0x22a06020u,0x24a26222u,0x26a46424u,0x28a66626u,0x2aa86828u,0x2caa6a2au,0x2eac6c2cu,0x30ae6e2eu,0x32b07030u,0x34b27232u,0x36b47434u,0x38b67636u,0x3ab87838u,0x3cba7a3au,0x3ebc7c3cu,0xbebe7e3eu,0x3f7fbfbfu,0x3d7dbd3fu,0x3b7bbb3du,0x3979b93bu,0x3777b739u,0x3575b537u,0x3373b335u,0x3171b133u,0x2f6faf31u,0x2d6dad2fu,0x2b6bab2du,0x2969a92bu,0x2767a729u,0x2565a527u,0x2363a325u,0x2161a123u,0x1f5f9f21u,0x1d5d9d1fu,0x1b5b9b1du,0x1959991bu,0x17579719u,0x15559517u,0x13539315u,0x11519113u,0x0f4f8f11u,0x0d4d8d0fu,0x0b4b8b0du,0x0949890bu,0x07478709u,0x05458507u,0x03438305u,0x01418103u);
const U=array<u32,48>(0xfb04ff00u,0xf30cf708u,0xeb14ef10u,0xe31ce718u,0xdb24df20u,0xd32cd728u,0xcb34cf30u,0xc33cc738u,0xbb44bf40u,0xb34cb748u,0xab54af50u,0xa35ca758u,0x9b649f60u,0x936c9768u,0x8b748f70u,0x837c8778u,0xfa05fe01u,0xf20df609u,0xea15ee11u,0xe21de619u,0xda25de21u,0xd22dd629u,0xca35ce31u,0xc23dc639u,0xba45be41u,0xb24db649u,0xaa55ae51u,0xa25da659u,0x9a659e61u,0x926d9669u,0x8a758e71u,0x827d8679u,0xf906fd02u,0xf10ef50au,0xe916ed12u,0xe11ee51au,0xd926dd22u,0xd12ed52au,0xc936cd32u,0xc13ec53au,0xb946bd42u,0xb14eb54au,0xa956ad52u,0xa15ea55au,0x99669d62u,0x916e956au,0x89768d72u,0x817e857au);
const R=array<u32,61>(0x04020100u,0x09080605u,0x1211100au,0x18161514u,0x07031a19u,0x1b17130bu,0x200e0d0cu,0x25242221u,0x2a292826u,0x34323130u,0x39383635u,0x2b27233au,0x2c3b3733u,0x41402e2du,0x46454442u,0x504a4948u,0x55545251u,0x5a595856u,0x534b4743u,0x4d4c5b57u,0x8281804eu,0x88868584u,0x91908a89u,0x96959492u,0x839a9998u,0x97938b87u,0x8e8d8c9bu,0xa4a2a1a0u,0xa9a8a6a5u,0xb2b1b0aau,0xb8b6b5b4u,0xa7a3bab9u,0xbbb7b3abu,0xc0aeadacu,0xc5c4c2c1u,0xcac9c8c6u,0xd4d2d1d0u,0xd9d8d6d5u,0xcbc7c3dau,0xccdbd7d3u,0x6160cecdu,0x66656462u,0x706a6968u,0x75747271u,0x7a797876u,0x736b6763u,0x6d6c7b77u,0xe2e1e06eu,0xe8e6e5e4u,0xf1f0eae9u,0xf6f5f4f2u,0xe3faf9f8u,0xf7f3ebe7u,0xeeedecfbu,0x3c1e1d1cu,0x5d5c3e3du,0x9e9d9c5eu,0xdcbebdbcu,0x3f1fdeddu,0xdfbf9f5fu,0x007e7d7cu);
@group(0) @binding(0) var gb:texture_2d<f32>;
var<private> lurus:bool; // the card has made the colours linear while reading them, and here they are wanted as they were
var<private> p:array<vec4f,16>;
var<private> at:array<u32,16>;
var<private> n:f32; // the last step
var<private> b:vec4u;
var<private> ke:u32;
fn tingkat(v:f32)->u32{let i=u32(clamp(round(v),0.,255.));return (Q[i>>2u]>>((i&3u)*8u))&255u;}
fn arti(c:u32)->f32{return f32((U[c>>2u]>>((c&3u)*8u))&255u);}
fn ujung(e:vec4f)->vec4u{return vec4u(tingkat(e.x),tingkat(e.y),tingkat(e.z),tingkat(e.w));}
fn warna(c:vec4u)->vec4f{return vec4f(arti(c.x),arti(c.y),arti(c.z),arti(c.w));}
// how far along the line a step lies, of 64
fn jauh(k:u32)->f32{let v=select((k<<3u)|k,(k<<2u)|(k>>2u),n>8.);return f32(v+select(0u,1u,v>32u));}
// finds for every pixel the nearest step between the ends, and says how far off they all are together
fn langkah(e0:vec4u,e1:vec4u)->f32{
 let e=warna(e0);let d=warna(e1)-e;let l=max(dot(d,d),1e-6);var off=0.;
 for(var i=0;i<16;i++){let k=u32(clamp(round(dot(p[i]-e,d)/l*n),0.,n));at[i]=k;let c=p[i]-(e+d*jauh(k)/64.);off+=dot(c,c);}
 return off;
}
fn tulis(v:u32,banyak:u32){let w=ke>>5u;let s=ke&31u;b[w]|=v<<s;if(s+banyak>32u){b[w+1u]|=v>>(32u-s);}ke+=banyak;}
// up to five levels, the digits spread between their bits
fn lima(c:array<u32,5>,banyak:u32){
 var q=c;var k=0u;var m=1u;for(var i=0u;i<banyak;i++){k+=(q[i]>>6u)*m;m*=3u;}
 let T=(R[k>>2u]>>((k&3u)*8u))&255u;
 tulis((q[0]&63u)|((T&3u)<<6u),8u);if(banyak<2u){return;}
 tulis((q[1]&63u)|(((T>>2u)&3u)<<6u),8u);tulis((q[2]&63u)|(((T>>4u)&1u)<<6u),7u);if(banyak<4u){return;}
 tulis((q[3]&63u)|(((T>>5u)&3u)<<6u),8u);tulis((q[4]&63u)|(((T>>7u)&1u)<<6u),7u);
}
// the last bit first. WebGL has no word of its own for it
fn balik(v:u32)->u32{
 var x=((v>>1u)&0x55555555u)|((v&0x55555555u)<<1u);x=((x>>2u)&0x33333333u)|((x&0x33333333u)<<2u);
 x=((x>>4u)&0x0f0f0f0fu)|((x&0x0f0f0f0fu)<<4u);x=((x>>8u)&0x00ff00ffu)|((x&0x00ff00ffu)<<8u);
 return (x>>16u)|(x<<16u);
}
fn titik(at:vec2u)->vec4f{
 let c=textureLoad(gb,at,0);
 if(!lurus){return round(c*255.);}
 return round(vec4f(select(c.xyz*12.92,1.055*pow(max(c.xyz,vec3f(1e-6)),vec3f(1./2.4))-.055,c.xyz>vec3f(.0031308)),c.w)*255.);
}
fn blok(g:vec2u)->vec4u{
 let s=textureDimensions(gb);
 var m=vec4f(0.);var least=255.;
 for(var i=0u;i<16u;i++){p[i]=titik(min(g*4u+vec2u(i&3u,i>>2u),s-1u));m+=p[i]/16.;least=min(least,p[i].w);}
 let penuh=least>254.5;n=select(7.,15.,penuh);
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
  for(var i=0;i<16;i++){let w=jauh(at[i])/64.;aa+=(1.-w)*(1.-w);ab+=(1.-w)*w;bb+=w*w;x+=p[i]*(1.-w);y+=p[i]*w;}
  let d=aa*bb-ab*ab;if(d<1e-4){break;}
  let was=at;let f0=ujung((x*bb-y*ab)/d);let f1=ujung((y*aa-x*ab)/d);let now=langkah(f0,f1);
  if(now>=off){at=was;break;}
  off=now;e0=f0;e1=f1;
 }
 // the darker end comes first, or the card takes the colours for another way of writing them
 if(dot(warna(e1).xyz,vec3f(1.))<dot(warna(e0).xyz,vec3f(1.))){let q=e0;e0=e1;e1=q;for(var i=0;i<16;i++){at[i]=u32(n)-at[i];}}
 b=vec4u(0u);ke=0u;
 // the steps are written from the far end backwards
 var w=vec2u(0u);
 if(penuh){for(var i=0u;i<16u;i++){w[i>>3u]|=at[i]<<((i&7u)*4u);}}
 else{for(var i=0u;i<16u;i++){let k=i*3u;if(k<32u){w.x|=at[i]<<k;if(k>29u){w.y|=at[i]>>(32u-k);}}else{w.y|=at[i]<<(k-32u);}}}
 b.w=balik(w.x);b.z=balik(w.y);
 // how the steps are laid out, one line, and what an end consists of: red, green and blue, or the cover too
 tulis(select(0x53u,0x242u,penuh)|(select(12u,8u,penuh)<<13u),17u);
 lima(array<u32,5>(e0.x,e1.x,e0.y,e1.y,e0.z),5u);
 if(penuh){lima(array<u32,5>(e1.z,0u,0u,0u,0u),1u);}else{lima(array<u32,5>(e1.z,e0.w,e1.w,0u,0u),3u);}
 return b;
}
@group(0) @binding(1) var<storage,read_write> o:array<vec4u>;
@compute @workgroup_size(8,8) fn cs(@builtin(global_invocation_id) g:vec3u){
 let s=(textureDimensions(gb)+3u)/4u;if(any(g.xy>=s)){return;}
 o[g.y*((s.x+15u)&~15u)+g.x]=blok(g.xy);
}
// The same in WebGL, which has no compute shaders: every block is a pixel (src/engine/webgl/kemas.ts)
@vertex fn vsK(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{return vec4f(f32(i&1u)*4.-1.,f32(i>>1u)*4.-1.,0.,1.);}
@fragment fn fsK(@builtin(position) q:vec4f)->@location(0) vec4u{return blok(vec2u(q.xy));}
@fragment fn fsKs(@builtin(position) q:vec4f)->@location(0) vec4u{lurus=true;return blok(vec2u(q.xy));}
