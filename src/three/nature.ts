import * as THREE from 'three'
import { FINISH, point, road } from '../sim/route.ts'
import { buildFlora, random, Surface, type FloraModel } from './flora.ts'

const START = -40, END = FINISH + 110, CHUNK = 72, EDGE = 4.85
const clamp = (v: number, a = 0, b = 1) => Math.min(b, Math.max(a, v))
const smooth = (v: number) => { const t = clamp(v); return t * t * (3 - 2 * t) }
const mix = (a: number, b: number, t: number) => a + (b - a) * t
const V = (x: number, y: number, z: number) => new THREE.Vector3(x,y,z)

// Compress the terrain on the inside of steep bends to prevent overlapping ribbons.
function offset(s: number, d: number) {
  const k = road(s).curve * Math.sign(d)
  if (k < .0001) return d
  const a = Math.abs(d), start = Math.min(36, .35 / k), room = .88 / k - start
  return a <= start ? d : Math.sign(d) * (start + room * Math.tanh((a-start)/room))
}
function rice(s: number) { return smooth((s-605)/55) * (1-smooth((s-1200)/70)) }
function coast(s: number) { return smooth((s-1210)/140) }
function contour(s: number, d: number) { return 1.4*Math.sin(s*.024+d*.075)+1.9*Math.sin(s*.009-d*.034) }
function terrainHeight(s: number, d: number) {
  const a = Math.abs(d), side = Math.sign(d), x = Math.max(0,a-EDGE)
  const near = smooth(x/10)
  const wave = Math.sin(s*.022+d*.08)*.55 + Math.cos(s*.041-d*.037)*.34
  const broad = Math.sin(s*.012+d*.019)*.16+Math.sin(s*.028-d*.038)*.1
  if (a <= 8) return -.05+.028*x*wave
  const shoulder = a-8
  const mountain = side>0
    ? shoulder*(.44+broad)+11*Math.sin(clamp(shoulder/95)*Math.PI)*(.65+.35*Math.sin(s*.019))
    : -shoulder*(.5+broad*.65)
  const band = Math.max(0,a-11+contour(s,d)*.45)/8.5
  const terrace = Math.floor(band)+smooth((band%1-.76)/.24)
  const paddy = side*terrace*1.55+wave*.24
  const coastal = side>0
    ? shoulder*(.075+broad*.18)+2.8*Math.sin(shoulder*.04+s*.012)*near
    : mix(-7*(1-Math.exp(-shoulder/20)),(-233-road(s).y)*smooth(shoulder/88),smooth((s-1430)/160))
  return -.07+mix(mix(mountain,paddy,rice(s)),coastal,coast(s))*smooth(shoulder/10)+near*wave*(1-rice(s)*.8)
}
function groundPoint(s: number, d: number, extra = 0) {
  const w = offset(s,d), p = point(s,w,terrainHeight(s,w)+extra)
  return V(p.x,p.y,p.z)
}
const C = (color:number) => new THREE.Color(color)
const verge=C(0x6f7434), shaded=C(0x2c4a26), meadow=C(0x607637), soil=C(0x876d42)
const paddyGreen=C(0x738240), paddyGold=C(0x9a8c43), leafDark=C(0x1d3d1a), leafLight=C(0x5e8730)
function terrainColor(s:number,d:number) {
  const a=Math.abs(d), fleck=.5+.23*Math.sin(s*.23+d*.69)+.22*Math.sin(s*.83-d*.46)
  const patch=.5+.35*Math.sin(s*.035+d*.105)+.15*Math.cos(s*.093-d*.081)
  const c=shaded.clone().lerp(meadow,clamp(patch*.76+fleck*.24))
  c.lerp(verge,1-smooth((a-EDGE)/6))
  c.lerp(soil,(1-smooth((a-EDGE)/2))*(.82+fleck*.1))
  const paddy=paddyGreen.clone().lerp(paddyGold,clamp(.4+.4*Math.sin(s*.05+d*.31)))
  const band=Math.max(0,a-11+contour(s,d)*.45)/8.5%1
  paddy.lerp(shaded,smooth((band-.72)/.28)*.74)
  c.lerp(paddy,rice(s)*smooth((a-10)/5)).lerp(meadow,coast(s)*.38)
  return c.multiplyScalar(.83+.25*fleck)
}
function grainTexture(leaves:boolean) {
  const size=128, rng=random(leaves?311:5908), data=new Uint8Array(size*size*4)
  for(let i=0;i<size*size;i++) {
    const n=Math.floor(155+rng()*70)
    data.set([n,n,n-7,255],i*4)
  }
  for(let i=0;i<(leaves?2400:3700);i++) {
    const x=rng()*size,y=rng()*size,lx=.8+rng()*(leaves?2.9:1.2),ly=.7+rng()*1.9
    const alpha=rng()*.66+.18,n=(rng()>.32?221:81)+rng()*29,r=Math.ceil(Math.max(lx,ly))
    for(let j=-r;j<=r;j++) for(let k=-r;k<=r;k++) {
      if(j*j/(ly*ly)+k*k/(lx*lx)>1)continue
      const p=(((Math.round(y)+j+size)%size)*size+(Math.round(x)+k+size)%size)*4
      for(let c=0;c<3;c++)data[p+c]=mix(data[p+c],n-(c===2?5:0),alpha)
    }
  }
  const t=new THREE.DataTexture(data,size,size)
  t.colorSpace=THREE.SRGBColorSpace
  t.wrapS=t.wrapT=THREE.RepeatWrapping
  t.magFilter=THREE.LinearFilter;t.minFilter=THREE.LinearMipmapLinearFilter
  t.generateMipmaps=true;t.anisotropy=4;t.needsUpdate=true
  return t
}
function terrainGeometry(start:number,end:number,side:number) {
  const grid=new Surface()
  // Sub-metre verge detail, reducing density toward the mountain ridge.
  const widths=[EDGE,5.3,6.2,7.4,8.5,10,11.5]
  // A common cross-section on every sector keeps their shared edges watertight.
  for(let d=13;d<85;d+=2)widths.push(d)
  for(let d=89;d<135;d+=8)widths.push(d)
  widths.push(135)
  const n=Math.ceil((end-start)/3)
  for(let i=0;i<=n;i++) {
    const s=mix(start,end,i/n)
    for(let j=0;j<widths.length;j++) {
      const d=widths[j]*side,p=groundPoint(s,d)
      grid.vertex(p,terrainColor(s,offset(s,d)),p.x*.68,p.z*.68)
      if(i&&j) {
        const b=i*widths.length+j,a=b-1,c=b-widths.length,prev=c-1
        if(side>0)grid.quad(prev,c,b,a);else grid.quad(prev,a,b,c)
      }
    }
  }
  return grid.geometry()
}
function teaGeometry(start:number,end:number,side:number) {
  const rows=new Surface()
  if(side<0)start=Math.max(start,218)
  end=Math.min(end,643)
  if(end-start<1)return null
  for(let d=11.5;d<81;d+=d<42?3:4.1) {
    const n=Math.ceil((end-start)/(d<35?1.65:3.2))
    const row=rows.count
    const profile=d<35?[-1,-.87,-.45,0,.55,.9,1]:[-1,-.57,.45,1]
    for(let i=0;i<=n;i++) {
      const s=mix(start,end,i/n),center=side*(d+contour(s,d)*smooth((d-9)/18))
      const variation=Math.sin(s*2.23+d*37)*.13+Math.cos(s*.72+d*3)*.13
      const base=.76+.16*Math.sin(s*.07+d*.27)
      for(const q of profile) {
        const crown=Math.pow(Math.max(0,1-q*q),.38),h=.085+crown*(base+variation)
        const p=groundPoint(s,center+q*(1.02+variation*.52),h)
        const c=leafDark.clone().lerp(leafLight,crown*(.88+variation)+.04)
        c.multiplyScalar(.95+.11*Math.sin(s*3.37+d*2.93+q*12))
        rows.vertex(p,c,s*.82,(d+q)*.84)
      }
      if(i)for(let j=1;j<profile.length;j++) {
        const b=row+i*profile.length+j,c=b-profile.length
        rows.quad(c-1,c,b,b-1)
      }
    }
  }
  return rows.geometry()
}
type Plant={at:THREE.Vector3;size:THREE.Vector3;yaw:number;tint:THREE.Color}
type ChunkNature={center:number;ground:THREE.Group;fields:THREE.Group;near:THREE.Group;low:THREE.Group}
function instance(model:FloraModel,plants:Plant[],group:THREE.Group) {
  if(!plants.length)return
  for(const part of model.parts) {
    const mesh=new THREE.InstancedMesh(part.geometry,part.material,plants.length)
    const obj=new THREE.Object3D()
    plants.forEach((p,i)=>{
      obj.position.copy(p.at);obj.rotation.set(0,p.yaw,0);obj.scale.copy(p.size);obj.updateMatrix()
      mesh.setMatrixAt(i,obj.matrix);mesh.setColorAt(i,p.tint)
    })
    mesh.computeBoundingSphere();group.add(mesh)
  }
}
export function addNature(scene:THREE.Scene):(s:number,low:boolean)=>void {
  const terrainMat=new THREE.MeshLambertMaterial({vertexColors:true,map:grainTexture(false)})
  const teaMat=new THREE.MeshLambertMaterial({vertexColors:true,map:grainTexture(true)})
  const flora=buildFlora(),chunks:ChunkNature[]=[]
  const container=new THREE.Group();container.name='Tea highlands, rice terraces and coconut groves';scene.add(container)
  for(let start=START;start<END;start+=CHUNK) {
    const end=Math.min(start+CHUNK,END),center=(start+end)/2,rng=random(start*97+1023091)
    const ground=new THREE.Group(),fields=new THREE.Group(),near=new THREE.Group(),low=new THREE.Group()
    chunks.push({center,ground,fields,near,low});container.add(ground,fields,near,low)
    for(const side of [-1,1]) {
      ground.add(new THREE.Mesh(terrainGeometry(start,end,side),terrainMat))
      const tea=teaGeometry(start,end,side)
      if(tea)fields.add(new THREE.Mesh(tea,teaMat))
    }
    const grasses:Plant[]=[],ricePlants:Plant[]=[],rocks:Plant[]=[],trees:Plant[]=[],palms:Plant[]=[],houses:Plant[]=[]
    function plant(list:Plant[],s:number,d:number,size:number,width=size,tint=1) {
      const color=new THREE.Color().setRGB(tint,tint*(.97+rng()*.05),tint*(.91+rng()*.09))
      list.push({at:groundPoint(s,d,-.015),size:V(width,size,width),yaw:rng()*Math.PI*2,tint:color})
    }
    for(let s=start+rng();s<end;s+=1.25+rng()*1.9)for(const side of [-1,1]) {
      const d=side*(6+rng()*3.9),scale=.65+rng()*.92
      plant(grasses,s,d,scale,scale*(.8+rng()*.6),.74+rng()*.26)
      if(rng()<.12)plant(rocks,s,d+side*1.6,.16+rng()*.28,.19+rng()*.42,.75+rng()*.2)
    }
    if(rice(center)>.6) {
      for(let s=start+1;s<end;s+=2.4)for(const side of [-1,1]) {
        for(let d=12;d<=24;d+=4.1) {
          const physical=Math.abs(offset(s,d*side))
          const band=Math.max(0,physical-11+contour(s,d*side)*.45)/8.5%1
          if(band>.67)continue
          plant(ricePlants,s+rng(),side*(d+rng()*1.5),.7+rng()*.42,.83+rng()*.4,.8+rng()*.2)
        }
      }
    }
    for(let i=0;i<16;i++) {
      const s=mix(start+2,end-2,rng()),side=rng()<.46?-1:1,d=side*(11.8+rng()**1.4*52)
      const coastal=coast(s)>.56,open=side<0&&s<225
      if(open&&rng()<.88)continue
      if(rice(s)>.5&&Math.abs(d)>18&&rng()<.72)continue
      const palm=coastal?rng()>.13:open||rng()<.14
      const size=palm?.76+rng()*.75:.66+rng()*.86
      plant(palm?palms:trees,s,d,size,size*(.84+rng()*.27),.75+rng()*.23)
    }
    for(const [s,d,h] of [[36,-10.8,1.25],[68,-15,1.05],[122,-13,.96],[181,-12.4,1.15]]) {
      if(s>=start&&s<end)plant(palms,s,d,h,h*.85)
    }
    for(const village of [460,896,1364,1578]) {
      if(village<start||village>=end)continue
      for(let j=0;j<5;j++)plant(houses,village-14+j*7+rng()*2,-22-rng()*7,.78+rng()*.25,.75+rng()*.3,.83+rng()*.17)
    }
    instance(flora.grass,grasses,near);instance(flora.rice,ricePlants,near);instance(flora.rock,rocks,near)
    instance(flora.tree,trees,near);instance(flora.palm,palms,near)
    instance(flora.treeLow,trees,low);instance(flora.palmLow,palms,low)
    instance(flora.house,houses,fields)
  }
  return(s,lowDetail)=>{
    const fieldRange=lowDetail?205:290
    for(const c of chunks) {
      const distance=c.center-s
      c.ground.visible=distance>-125&&distance<430
      c.fields.visible=distance>-95&&distance<fieldRange
      c.near.visible=distance>-50&&distance<(lowDetail?88:132)
      c.low.visible=!c.near.visible&&distance>-105&&distance<fieldRange
    }
  }
}
