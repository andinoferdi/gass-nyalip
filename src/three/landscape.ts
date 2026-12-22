import * as T from 'three'
import { FINISH, point, road, turns } from '../sim/route.ts'

export const sunDirection=new T.Vector3(-.675,.102,-.731).normalize()
const vertex=`
varying vec3 dir;
void main(){
  dir=position;
  gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);
}`
const fragment=`
uniform sampler2D photo;
uniform vec3 sun;
varying vec3 dir;
void main(){
  vec3 ray=normalize(dir);
  float h=ray.y;
  float phi=atan(ray.x,-ray.z);
  float sep=length(ray-sun);
  vec2 uv=vec2(fract(.72+phi*.159155),clamp(.532+asin(clamp(h,-1.,1.))*.72,.53,.995));
  vec3 raw=texture2D(photo,uv).rgb;
  float cloud=smoothstep(.22,.62,raw.r);
  vec3 top=vec3(.042,.19,.38);
  vec3 gold=vec3(1.,.36,.09);
  float day=exp(-sep*1.8);
  vec3 horizon=mix(vec3(.79,.53,.4),gold,day);
  vec3 sky=mix(horizon,top,smoothstep(.00,.33,h));
  vec3 lit=mix(vec3(1.,.52,.26),vec3(1.,.84,.72),smoothstep(.12,.55,h));
  sky=mix(sky,lit,cloud*.72);
  sky*=.58+.85*raw.g;
  sky+=vec3(1.,.45,.11)*(.5*exp(-sep*6.)+.16*exp(-sep*1.7));
  sky+=vec3(1.6,.9,.36)*exp(-sep*18.);
  sky=mix(sky,vec3(1.2,1.1,.83),1.-smoothstep(.024,.026,sep));
  sky=mix(sky,vec3(.91,.58,.35),1.-smoothstep(-.19,.015,h));
  gl_FragColor=vec4(sky,1.);
  #include <colorspace_fragment>
}`

function mountainRing(radius:number,index:number){
  const vertices=[],indices=[],colors=[]
  const far=new T.Color(['#dc9470','#b4776a','#795e66','#404b59'][index])
  const haze=new T.Color('#ffb475')
  for(let i=0;i<=2100;i++){
    const a=i/2100*Math.PI*2
    const j=a+index*4.57
    let h=.026*Math.cos(j*5)+.012*Math.cos(j*9)+.008*Math.sin(21*j)
    for(let k=0;k<6;k++)h+=.014*Math.cos((33<<k)*j+17*k)/Math.pow(1.82,k)
    const peak=.092*Math.pow(Math.max(0,Math.cos(j*3-.8)),9)
    const opening=Math.pow(Math.max(0,Math.cos(a+.74)),9)
    h=(h+peak)*.86+.043-index*.053-opening*(.055+index*.019)
    const x=radius*Math.sin(a),z=-radius*Math.cos(a)
    for(let w=0;w<=3;w++){
      const f=w/3
      vertices.push(x,(h*(1-f)-f*.5)*radius,z)
      const fog=(1-Math.exp(-f*5))*.57
      const color=far.clone().lerp(haze,fog+opening*.22)
      colors.push(color.r,color.g,color.b)
      if(i<2100&&w<3){const l=i*4+w;indices.push(l,l+1,l+4,l+4,l+1,l+5)}
    }
  }
  const geometry=new T.BufferGeometry()
  geometry.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  geometry.setAttribute('color',new T.Float32BufferAttribute(colors,3))
  geometry.setIndex(indices)
  const material=new T.MeshBasicMaterial({side:T.DoubleSide,vertexColors:true,fog:false})
  material.onBeforeCompile=(s)=>{
    s.vertexShader='varying vec3 loc;\n'+s.vertexShader.replace('#include <begin_vertex>','#include <begin_vertex>\nloc=position;')
    s.fragmentShader=`
      varying vec3 loc;
      float hash21(vec2 p){return fract(sin(dot(p,vec2(22.1,82.91)))*31544.39);}
      float noise2(vec2 p){
        vec2 a=floor(p),b=fract(p); b=b*b*(3.-2.*b);
        return mix(mix(hash21(a),hash21(a+vec2(1,0)),b.x),mix(hash21(a+vec2(0,1)),hash21(a+vec2(1,1)),b.x),b.y);
      }
    `+s.fragmentShader.replace('#include <color_fragment>',`#include <color_fragment>
        vec2 p=vec2(atan(loc.x,-loc.z)*115.,loc.y*.05);
        p.x+=p.y*.75+noise2(p*.64)*1.8;
        float n=noise2(p)*.52+noise2(p*3.)*.26+noise2(p*7.)*.14+noise2(p*19.)*.08;
        diffuseColor.rgb*=1.+(n-.5)*.34;
    `)
  }
  return new T.Mesh(geometry,material)
}
export function skyWorld(scene:T.Scene,photo:T.Texture){
  photo.colorSpace=T.SRGBColorSpace
  photo.mapping=T.EquirectangularReflectionMapping
  scene.environment=photo
  scene.environmentIntensity=.68
  scene.fog=new T.FogExp2(0xf5c497,.0051)
  const sky=new T.Group()
  const dome=new T.Mesh(new T.SphereGeometry(1900,48,24),new T.ShaderMaterial({
    uniforms:{photo:{value:photo},sun:{value:sunDirection}},
    side:T.BackSide,depthWrite:false,vertexShader:vertex,fragmentShader:fragment
  }))
  dome.renderOrder=-20;dome.frustumCulled=false
  sky.add(dome)
  const ridges=[1450,1200,930,700].map(mountainRing)
  sky.add(...ridges)
  scene.add(sky)
  const water=new T.Mesh(new T.PlaneGeometry(3000,3200),new T.ShaderMaterial({
    uniforms:{sun:{value:sunDirection},time:{value:0}},
    vertexShader:`varying vec3 wp;
      void main(){wp=(modelMatrix*vec4(position,1.)).xyz;gl_Position=projectionMatrix*viewMatrix*vec4(wp,1.);}`,
    fragmentShader:`varying vec3 wp;uniform vec3 sun;uniform float time;
    void main(){
      vec3 ray=normalize(wp-cameraPosition);
      float d=distance(wp,cameraPosition);
      float lines=sin(dot(wp.xz,vec2(.3,.8))*6.5+time*1.6+sin(wp.x*2.1));
      float glint=dot(normalize(ray.xz),normalize(sun.xz));
      vec3 col=mix(vec3(.034,.24,.26),vec3(.95,.43,.18),.45*smoothstep(0.,1.,glint));
      col+=vec3(1.,.58,.24)*pow(max(0.,glint),80.)*(.5+.43*lines);
      col=mix(col,vec3(.85,.56,.38),smoothstep(60.,850.,d)*.87);
      gl_FragColor=vec4(col,1.);
      #include <colorspace_fragment>
    }`
  }))
  water.rotation.x=-Math.PI/2;water.position.set(-100,-230,-1170);scene.add(water)
  return (camera:T.Camera,time:number)=>{
    sky.position.copy(camera.position)
    water.material.uniforms.time.value=time
    ridges.forEach((m,i)=>m.position.y=(i+1)*Math.max(-15,-camera.position.y*.08-5))
  }
}

type Vec=ReturnType<typeof point>
export function ribbon(start:number,end:number,lo:number,hi:number,rise:number,step:number,repeat=1){
  const positions=[],uv=[],faces=[]
  for(let i=0;i<=Math.ceil((end-start)/step);i++){
    const s=Math.min(start+i*step,end)
    for(const offset of [lo,hi]){
      const p=point(s,offset,rise)
      positions.push(p.x,p.y,p.z);uv.push((offset-lo)/repeat,s/repeat)
    }
    const j=i*2
    if(i>0)faces.push(j-2,j-1,j,j,j-1,j+1)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(positions,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  g.setIndex(faces);g.computeVertexNormals()
  return g
}

export function buildRoad(scene:T.Scene,texture:T.Texture){
  texture.colorSpace=T.SRGBColorSpace
  texture.wrapS=texture.wrapT=T.RepeatWrapping;texture.anisotropy=8
  const asphalt=new T.MeshStandardMaterial({color:0x86828a,map:texture,roughness:.79})
  asphalt.onBeforeCompile=(shader)=>{
    shader.fragmentShader=shader.fragmentShader.replace('#include <map_fragment>',`
      #include <map_fragment>
      float off=(vMapUv.x*4.7-4.95);
      float worn=pow(max(0.,cos((abs(off)-1.42)*3.41)),4.);
      float speckle=texture2D(map,vMapUv*3.7).r;
      diffuseColor.rgb*=.92+.55*speckle-.11*worn+.14*smoothstep(3.8,4.95,abs(off));
      float light=pow(max(0.,dot(normalize(vViewPosition),normalize(mat3(viewMatrix)*vec3(.53,.06,.84)))),16.);
      diffuseColor.rgb+=vec3(.16,.079,.03)*light*(.3+speckle);
    `)
  }
  const pale=new T.MeshStandardMaterial({color:0xfff4cf,roughness:.84})
  const center=new T.MeshStandardMaterial({color:0xffb322,roughness:.86})
  const mesh=(geo:T.BufferGeometry,mat:T.Material)=>{
    const m=new T.Mesh(geo,mat);m.receiveShadow=true;scene.add(m)
  }
  mesh(ribbon(-40,FINISH+110,-4.95,4.95,0,1,4.7),asphalt)
  for(const side of [-1,1]){
    const x=side*4.54
    mesh(ribbon(-40,FINISH+110,x-.079,x+.079,.012,1),pale)
  }
  mesh(ribbon(-40,FINISH+110,-.075,.075,.011,1),center)
  // Paint, posts and guardrails share materials and one draw per colour per sector.
  const unit=new T.BoxGeometry(1,1,1),temp=new T.Object3D()
  const fills=new Map<string,T.MeshStandardMaterial>()
  const mat=(key:string)=>{if(!fills.has(key))fills.set(key,new T.MeshStandardMaterial({color:key}));return fills.get(key)!}
  const sectors:T.Group[]=[]
  for(let start=-40;start<FINISH+100;start+=100){
    const bin:Record<string,T.Matrix4[]>={}
    const box=(p:Vec,w:number,h:number,l:number,color:string,yaw=0,pitch=0,roll=0)=>{
      temp.position.set(p.x,p.y,p.z)
      temp.rotation.set(pitch,-p.yaw+yaw,roll,'YXZ')
      temp.scale.set(w,h,l);temp.updateMatrix()
      ;(bin[color]??=[]).push(temp.matrix.clone())
    }
    const rail=(s:number,x:number,y:number,h:number,w:number,col:string,len:number)=>{
      const p=point(s,x,y)
      box(p,w,h,len*(1-p.curve*x)*Math.hypot(1,p.grade)+.05,col,0,-Math.atan(p.grade/(1-p.curve*x)))
    }
    for(let s=start;s<start+100;s+=2){
      const curve=road(s).curve
      for(const side of [-1,1]){
        const barrier=side===-1?(s<235||s>1280||curve>.004):curve<-.004
        if(s%10===0){
          const x=side*5.05
          box(point(s,x,.49),.19,.98,.2,'#ebdfbb')
          box(point(s,x,.69),.2,.22,.21,'#202328')
          box(point(s,x,.83),.16,.105,.22,side<0?'#ff5424':'#e9d946')
        }
        if(barrier){
          const x=side*5.38
          rail(s+1,x,.56,.23,.13,'#9a9fa1',2)
          rail(s+1,x,.69,.057,.19,'#d7cfbe',2)
          if(s%4===0)box(point(s,x,.35),.13,.7,.16,'#565960')
        }
        if(s%12===0&&-curve*side>.008){
          const x=side*5.55
          box(point(s,x,1),.07,2,.08,'#696765')
          box(point(s,x,1.88),1,1,.08,'#292421')
          box(point(s,x,1.88),.94,.94,.09,'#ffb811')
          for(const sign of [-1,1])box(point(s,x,1.88+sign*.18),.21,.54,.12,'#17191a',0,0,-sign*side*.85)
        }
      }
      if(s%40===0&&s>0){
        const x=7.65
        box(point(s,x,4.6),.17,9.2,.17,'#4b4138')
        box(point(s,x,8.6),2,.13,.15,'#383338')
        for(const dx of [-.86,.86]){
          const p=point(s,x+dx,8.7),q=point(s+40,x+dx,8.7)
          for(let i=0;i<8;i++){
            const at=(a:number)=>new T.Vector3(p.x+(q.x-p.x)*a,p.y+(q.y-p.y)*a-3*a*(1-a),p.z+(q.z-p.z)*a)
            const a=at(i/8),b=at((i+1)/8)
            temp.position.lerpVectors(a,b,.5);temp.lookAt(b);temp.scale.set(.029,.029,a.distanceTo(b));temp.updateMatrix()
            ;(bin['#383338']??=[]).push(temp.matrix.clone())
          }
        }
      }
    }
    const group=new T.Group()
    for(const [color,transforms] of Object.entries(bin)){
      const m=new T.InstancedMesh(unit,mat(color),transforms.length)
      transforms.forEach((t,i)=>m.setMatrixAt(i,t))
      m.castShadow=color==='#9a9fa1'||color==='#4b4138'
      group.add(m)
    }
    sectors.push(group);scene.add(group)
  }
  for(let i=0;i<16;i++)for(let row=0;row<3;row++){
    const x=(i-8)*.57,s=FINISH+row*.57
    mesh(ribbon(s,s+.57,x,x+.57,.023,.57),(i+row)%2?pale:mat('#1a1916'))
  }
  return (s:number)=>sectors.forEach((g,i)=>g.visible=Math.abs(i*100+10-s)<260)
}
