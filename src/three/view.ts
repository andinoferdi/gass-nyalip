import * as T from 'three'
import {skyWorld,buildRoad,sunDirection} from './landscape'
import {addNature} from './nature'
import {makeCar,type CarKind} from './cars'
import {point,road,FINISH} from '../sim/route.ts'
import {limit,smooth} from '../sim/drive.ts'
import type {Race} from '../sim/race.ts'

const V=T.Vector3
const place=(s:number,x:number,y=0)=>{
  const p=point(s,x,y)
  return new V(p.x,p.y,p.z)
}
function radial(){
  const c=document.createElement('canvas');c.width=c.height=128
  const ctx=c.getContext('2d')!
  const g=ctx.createRadialGradient(64,64,0,64,64,64)
  g.addColorStop(0,'#fff');g.addColorStop(.53,'#ffffffaa');g.addColorStop(1,'#ffffff00')
  ctx.fillStyle=g;ctx.fillRect(0,0,128,128)
  return new T.CanvasTexture(c)
}
function blob(map:T.Texture){
  const plane=new T.Mesh(new T.PlaneGeometry(3.55,5.9),new T.MeshBasicMaterial({map,color:0x160f15,transparent:true,opacity:.94,depthWrite:false}))
  plane.geometry.rotateX(-Math.PI/2)
  return plane
}

function hazard(kind:string){
  const group=new T.Group()
  if(kind==='cone'){
    const cone=new T.Mesh(new T.ConeGeometry(.22,.71,14),new T.MeshStandardMaterial({color:0xff5321}))
    cone.position.y=.38
    const stripe=new T.Mesh(new T.CylinderGeometry(.07,.119,.14,14),new T.MeshBasicMaterial({color:0xfffbe2}))
    stripe.position.y=.43
    group.add(cone,stripe,new T.Mesh(new T.BoxGeometry(.5,.1,.5),new T.MeshLambertMaterial({color:0x242027})))
  }else{
    const rock=new T.Mesh(new T.DodecahedronGeometry(kind==='rock'?.69:.12),new T.MeshStandardMaterial({color:0x756758,flatShading:true}))
    rock.position.y=kind==='rock'?.32:.05;rock.rotation.x=.42;group.add(rock)
  }
  return group
}
export async function createView(canvas:HTMLCanvasElement){
  const renderer=new T.WebGLRenderer({canvas,antialias:true,alpha:false,powerPreference:'high-performance'})
  const camera=new T.PerspectiveCamera(52,1,.09,2200)
  const scene=new T.Scene()
  renderer.shadowMap.type=T.PCFShadowMap
  renderer.shadowMap.enabled=true
  const hemi=new T.HemisphereLight(0xfff1e3,0x928b9c,1.93)
  const sun=new T.DirectionalLight(0xffd094,2.95)
  sun.castShadow=true
  Object.assign(sun.shadow.camera,{left:-32,right:32,bottom:-32,top:32,near:1,far:170})
  sun.shadow.camera.updateProjectionMatrix()
  sun.shadow.mapSize.set(1536,1536);sun.shadow.normalBias=.028;sun.shadow.bias=-.00028
  const fill=new T.DirectionalLight(0xffedd6,1.08)
  fill.position.set(3,6,4)
  scene.add(hemi,sun,sun.target,fill)
  const load=new T.TextureLoader()
  const [sky,tar]=await Promise.all(['sky','asphalt'].map(key=>load.loadAsync('/world/'+key+'.jpg')))
  const environment=skyWorld(scene,sky)
  const asphalt=buildRoad(scene,tar)
  const vegetation=addNature(scene)
  const cars={hatch:makeCar('hatch'),pickup:makeCar('pickup'),angkot:makeCar('angkot')}
  const rival=makeCar('hatch',0xcc3024,true)
  const fade=radial()
  const under=blob(fade),underRival=blob(fade)
  scene.add(...Object.values(cars).map(m=>m.root),rival.root,under,underRival)
  const traffic=Array.from({length:7},(_,i)=>{
    const auto=makeCar((['pickup','angkot','hatch'] as CarKind[])[i%3],[0xd96534,0x288da1,0xe6e0d6,0x3e615b,0x5974a4,0x692733,0xeab562][i],true)
    const shade=blob(fade)
    scene.add(auto.root,shade)
    return {auto,shade}
  })
  const props:T.Group[]=[]
  const arch=new T.Group()
  const fabric=document.createElement('canvas');fabric.width=1024;fabric.height=120
  const ctx=fabric.getContext('2d')!;ctx.fillStyle='#1c2021';ctx.fillRect(0,0,1024,120)
  ctx.fillStyle='#ffcd1f';ctx.font='italic 900 96px Arial';ctx.textAlign='center';ctx.fillText('FINIS',512,94)
  for(let i=0;i<32;i++)if(i<10||i>21)for(let j=0;j<4;j++)if((i+j)%2===0){ctx.fillStyle='white';ctx.fillRect(i*32,j*30,32,30)}
  const banner=new T.Mesh(new T.PlaneGeometry(11.6,1.36),new T.MeshBasicMaterial({map:Object.assign(new T.CanvasTexture(fabric),{colorSpace:T.SRGBColorSpace})}))
  banner.position.y=5.6;arch.add(banner)
  for(const x of [-5.68,5.68]){
    const post=new T.Mesh(new T.BoxGeometry(.21,6.2,.2),new T.MeshLambertMaterial({color:0x25252c}))
    post.position.set(x,3.1,0);arch.add(post)
  }
  arch.position.copy(place(FINISH,0));arch.rotation.y=-road(FINISH).yaw;scene.add(arch)
  const spray=Array.from({length:42},()=>{
    const sprite=new T.Sprite(new T.SpriteMaterial({map:fade,transparent:true,opacity:0,depthWrite:false,color:0xfff0d6}))
    sprite.visible=false;scene.add(sprite)
    return {sprite,age:2,duration:1,v:new V()}
  })
  let width=0,height=0,ratio=0,turn=0,fov=48,since=0,emit=0,burst=false,prev:Race|undefined
  let lean=0
  const marker=new V()
  function draw(game:Race,kind:CarKind,menu:boolean,time:number,dt:number,quality:string){
    const w=canvas.clientWidth,h=canvas.clientHeight,portrait=w/h<.95
    const low=quality==='low'||quality==='auto'&&w<850
    const dpr=Math.min(window.devicePixelRatio,quality==='high'?2:low?1.18:1.5,Math.sqrt((low?960000:2300000)/(w*h)))
    if(width!==w||height!==h||ratio!==dpr){
      width=w;height=h;ratio=dpr;camera.aspect=w/h
      renderer.setPixelRatio(dpr);renderer.setSize(w,h,false)
      sun.castShadow=!low;renderer.shadowMap.enabled=!low
    }
    if(prev!==game){
      since=0;turn=0;lean=0;burst=false;prev=game
      for(const p of spray)p.age=5
    }
    since+=dt
    const driver=game.player, c=game.crash
    const current=cars[kind]
    const s=menu?0:driver.s
    const x=menu?-.72:driver.x
    const p=road(s)
    const base=place(s,x,.026)
    const alpha=1-Math.exp(-dt*7)
    for(const car of Object.values(cars))car.root.visible=car===current
    const car=current.root
    car.position.copy(base)
    if(c){
      car.position.add(new V(...c.pos).applyAxisAngle(new V(0,1,0),-p.yaw))
      car.quaternion.setFromAxisAngle(new V(0,1,0),-p.yaw).multiply(new T.Quaternion(...c.rot))
    }else{
      const slip=Math.atan2(driver.lateral,driver.v)
      car.rotation.set(-Math.atan(p.grade)+(menu?0:driver.pitch+driver.kick*.038),
        -p.yaw-slip-(menu?0:driver.direction*.52*driver.slide),menu?0:driver.roll,'YXZ')
      if(!menu)car.position.y+=.009*Math.sin(s*2)+driver.kick*.085
    }
    current.update(s,-driver.lateral*.14,driver.slide>.05,c?.joints)
    under.position.copy(base);under.rotation.set(-Math.atan(p.grade),-p.yaw,0,'YXZ')
    if(c){under.position.copy(car.position);under.position.y=base.y+c.pos[2]*p.grade+.03}
    const r=game.rival
    const rv=!menu&&r.s>s-13&&r.s<s+205&&!c
    rival.root.visible=underRival.visible=rv
    if(rv){
      const t=road(r.s)
      rival.root.position.copy(place(r.s,r.x,.02));rival.root.rotation.set(-Math.atan(t.grade),-t.yaw-r.slide*r.direction*.34,r.roll,'YXZ')
      rival.update(r.s,0,r.slide>.25);underRival.position.copy(rival.root.position)
      underRival.rotation.set(-Math.atan(t.grade),-t.yaw,0,'YXZ')
    }
    let count=0
    for(const [index,a] of game.actors.entries()){
      const visible=!menu&&a.s-s>-40&&a.s-s<225
      if(a.kind==='traffic'){
        if(!visible||count===traffic.length)continue
        const {auto,shade}=traffic[count++],data=road(a.s)
        auto.root.visible=shade.visible=true
        auto.root.position.copy(place(a.s,a.x,.02))
        auto.root.rotation.set(-Math.atan(data.grade)*(a.v<0?-1:1)-(a.dip||0),-data.yaw+(a.v<0?Math.PI:0),0,'YXZ')
        shade.position.copy(auto.root.position);shade.rotation.set(-Math.atan(data.grade),-data.yaw,0,'YXZ')
        auto.update(a.s,0,!!c)
      }else{
        const o=props[index]??(props[index]=new T.Group())
        if(!o.parent){o.add(hazard(a.kind));scene.add(o)}
        const t=a.hitAt?(game.tick-a.hitAt)/120:0
        o.visible=visible&&t<1.3
        if(o.visible){
          o.position.copy(place(a.s+9*t,a.x+Math.sign(a.x)*3*t,Math.max(0,t*(5-5*t))))
          o.rotation.set(7*t,0,-t*3)
        }
      }
    }
    for(let i=count;i<traffic.length;i++)traffic[i].auto.root.visible=traffic[i].shade.visible=false
    if(menu){
      const distance=portrait?7.4:6.95
      const angle=(portrait?.45:.61)+Math.sin(time*.19)*.035
      camera.position.copy(base).add(new V(Math.sin(angle)*distance,portrait?2.28:1.94,Math.cos(angle)*distance))
      const look=base.clone().add(new V(0,portrait?1.03:1.18,0))
      camera.lookAt(look)
      camera.rotateY(portrait?0:Math.atan(.41*camera.aspect*Math.tan(.345)))
      if(portrait)camera.rotateX(.108)
      fov=portrait?Math.min(88,2*Math.atan(.357/camera.aspect)*57.3):Math.min(56,Math.max(34,65/camera.aspect))
    }else if(c){
      const t=game.after
      const anchor=car.position.clone().add(new V(0,.64,0).applyQuaternion(car.quaternion))
      const offset=new V(Math.sign(x||1)*-2.85,1.66+Math.sin(t)*.68,5.9-1.3*smooth(t/1.7))
      offset.applyAxisAngle(new V(0,1,0),-p.yaw-.52*smooth(t/2.8))
      const target=anchor.clone().add(offset);target.y=Math.max(target.y,base.y+p.grade*c.pos[2]+2)
      camera.position.lerp(target,1-Math.exp(-dt*8))
      camera.lookAt(anchor)
      camera.rotateZ(.08*Math.sin(t*38)*Math.exp(-t*4))
      fov+=((portrait?78:52)-fov)*alpha
    }else{
      const intro=1-smooth(since/1.1)
      const look=road(s+driver.v*.77)
      turn+=((look.yaw-p.yaw)*.52-turn)*alpha
      const back=(portrait?7.0:6.65)+driver.slide*.55-intro*1.18
      const shiver=(driver.warning*.013+driver.kick*.048)*Math.sin(time*62)
      const eye=place(s-back,x*.91+turn*2+shiver,(portrait?3.96:2.95)-1.12*intro+shiver)
      camera.position.copy(eye)
      const target=place(s+12,x*.67+turn*3,.32+intro*.83)
      camera.lookAt(target)
      lean+=((driver.roll*.41+limit(p.curve*2.2,-.06,.06))-lean)*alpha
      camera.rotateZ(lean+shiver*.16)
      const wide=limit((driver.v-14)/20,0,1)
      fov+=((portrait?68:51)+wide*10+driver.slide*2-fov)*alpha
    }
    camera.fov=fov;camera.updateProjectionMatrix();camera.updateMatrixWorld()
    marker.copy(rival.root.position).add(new V(0,2.35,0)).project(camera)
    environment(camera,time);vegetation(s,low);asphalt(s)
    const lightCenter=place(s+12,0)
    sun.position.copy(lightCenter).add(new V(-38,34,-46));sun.target.position.copy(lightCenter)
    const puff=(large:boolean,i:number)=>{
      const pt=spray[emit++%spray.length]
      pt.age=0;pt.duration=large?1.46:.88
      pt.sprite.position.copy(car.position).add(new V(i%2?.78:-.78,.23,1.3).applyQuaternion(car.quaternion))
      pt.v.set(Math.sin(emit*4.7)*(large?5:1.5),large?3.4:.85,Math.cos(emit*6.9)*2)
      pt.sprite.material.color.setHex(large?0xc19564:0xe4dfd9)
    }
    if(!menu&&c&&!burst){for(let i=0;i<28;i++)puff(true,i);burst=true}
    if(!menu&&!c&&driver.slide>.22)for(let i=0;i<2;i++)puff(false,i)
    for(const pt of spray){
      pt.age+=dt
      pt.sprite.visible=pt.age<pt.duration
      if(!pt.sprite.visible)continue
      pt.sprite.position.addScaledVector(pt.v,dt)
      pt.sprite.material.opacity=.32*(1-pt.age/pt.duration)
      pt.sprite.scale.setScalar(.68+pt.age*2.6)
    }
    renderer.render(scene,camera)
    return {marker:rv&&marker.z<1&&marker.z>0?marker:null,stats:renderer.info.render}
  }
  return {draw,dispose(){
    const mats=new Set<T.Material>()
    scene.traverse(o=>{if(o instanceof T.Mesh||o instanceof T.Sprite){
      o.geometry?.dispose()
      for(const m of Array.isArray(o.material)?o.material:[o.material])mats.add(m)
      if(o instanceof T.InstancedMesh)o.dispose()
    }})
    mats.forEach(m=>{for(const t of Object.values(m))if(t instanceof T.Texture)t.dispose();m.dispose()})
    sky.dispose();sun.shadow.dispose();renderer.dispose()
  }}
}
