import * as THREE from 'three'

const V = (x:number,y:number,z:number) => new THREE.Vector3(x,y,z)
const C = (hex:number) => new THREE.Color(hex)
export function random(seed:number) {
  let n=seed|0
  return()=>{n=(Math.imul(n,1664525)+1013904223)|0;return(n>>>0)/4294967296}
}
export class Surface {
  positions:number[]=[];colors:number[]=[];uvs:number[]=[];indices:number[]=[]
  get count(){return this.positions.length/3}
  vertex(p:THREE.Vector3,c:THREE.Color,u=p.x*.4,v=p.z*.4){
    this.positions.push(p.x,p.y,p.z);this.colors.push(c.r,c.g,c.b);this.uvs.push(u,v)
    return this.count-1
  }
  triangle(a:number,b:number,c:number){this.indices.push(a,b,c)}
  quad(a:number,b:number,c:number,d:number){this.indices.push(a,b,c,a,c,d)}
  geometry(){
    const g=new THREE.BufferGeometry()
    g.setAttribute('position',new THREE.Float32BufferAttribute(this.positions,3))
    g.setAttribute('color',new THREE.Float32BufferAttribute(this.colors,3))
    g.setAttribute('uv',new THREE.Float32BufferAttribute(this.uvs,2))
    g.setIndex(this.indices);g.computeVertexNormals();g.computeBoundingSphere()
    return g
  }
}
export type FloraModel={parts:{geometry:THREE.BufferGeometry;material:THREE.Material}[]}
const one=(geometry:THREE.BufferGeometry,material:THREE.Material):FloraModel=>({parts:[{geometry,material}]})
const solid=new THREE.MeshLambertMaterial({vertexColors:true,side:THREE.DoubleSide})
const bark=C(0x665344),barkShade=C(0x3d3225),leaf=C(0x4f7530),leafShade=C(0x274824),leafTip=C(0x88a047)
function tube(g:Surface, points:THREE.Vector3[], radii:number[], sides:number, color:THREE.Color) {
  const start=g.count
  for(let i=0;i<points.length;i++) {
    const axis=points[Math.min(i+1,points.length-1)].clone().sub(points[Math.max(0,i-1)]).normalize()
    const x=V(0,1,0).cross(axis)
    if(x.lengthSq()<.02)x.set(1,0,0)
    x.normalize()
    const z=axis.clone().cross(x)
    for(let j=0;j<sides;j++) {
      const t=j/sides*Math.PI*2,r=radii[i]
      const q=points[i].clone().addScaledVector(x,r*Math.cos(t)).addScaledVector(z,r*Math.sin(t))
      const c=color.clone().multiplyScalar(.8+.2*Math.sin(j*2+i*1.7)+.13*Math.cos(i*2.2))
      g.vertex(q,c)
    }
    if(i)for(let j=0;j<sides;j++) {
      const a=start+(i-1)*sides+j,b=start+(i-1)*sides+(j+1)%sides
      g.quad(a,b,b+sides,a+sides)
    }
  }
}
function blade(g:Surface,a:THREE.Vector3,tip:THREE.Vector3,width:number,axis:THREE.Vector3,color:THREE.Color,fold=.06) {
  const middle=a.clone().lerp(tip,.43)
  const side=axis.clone().normalize().multiplyScalar(width)
  const ridge=middle.clone().add(V(0,fold,0))
  const i=g.vertex(a,color.clone().multiplyScalar(.58))
  const l=g.vertex(middle.clone().add(side),color)
  const c=g.vertex(ridge,color.clone().multiplyScalar(1.12))
  const r=g.vertex(middle.clone().sub(side),color.clone().multiplyScalar(.82))
  const b=g.vertex(tip,color.clone().lerp(leafTip,.28))
  g.quad(i,l,b,c);g.quad(i,c,b,r)
}
function flatBlade(g:Surface,a:THREE.Vector3,tip:THREE.Vector3,width:number,axis:THREE.Vector3,color:THREE.Color) {
  const middle=a.clone().lerp(tip,.38),side=axis.clone().normalize().multiplyScalar(width)
  const i=g.vertex(a,color.clone().multiplyScalar(.73))
  const l=g.vertex(middle.clone().add(side),color)
  const b=g.vertex(tip,color.clone().lerp(leafTip,.18))
  const r=g.vertex(middle.clone().sub(side),color.clone().multiplyScalar(.88))
  g.quad(i,l,b,r)
}
function palmGeometry(low:boolean) {
  const g=new Surface(),rng=random(1899),path:THREE.Vector3[]=[],radii:number[]=[]
  for(let k=0;k<=12;k++) {
    const t=k/12
    path.push(V(.98*t*t,9.4*t,.18*Math.sin(t*2.1)));radii.push(.18-.07*t+.11*Math.exp(-t*10))
  }
  tube(g,path,radii,6,bark)
  const crown=path[path.length-1]
  const n=low?7:9
  for(let f=0;f<n;f++) {
    const a=f/n*Math.PI*2+rng()*.32
    const along=V(Math.cos(a),0,Math.sin(a)),cross=V(-Math.sin(a),0,Math.cos(a))
    const length=3.0+rng()*1.28,arch=1.05+rng()*.86,droop=.72+rng()*.83
    const position=(t:number)=>crown.clone().addScaledVector(along,t*length).add(V(0,.09+Math.sin(t*Math.PI)*arch-droop*t*t,0))
    const stalk=Array.from({length:7},(_,i)=>position(i/6))
    tube(g,stalk,stalk.map((_,i)=>.04*(1-i/8)),3,C(0x777143))
    const segments=low?5:11
    for(let j=1;j<=segments;j++) {
      const t=(j-.4)/(segments+.7),root=position(t)
      const extent=(.21+.84*Math.sin(t*Math.PI)**.7)*(1.23+rng()*.37)
      const c=leafShade.clone().lerp(leaf,.4+rng()*.52)
      for(const side of [-1,1]){
        const tip=root.clone().addScaledVector(cross,extent*side).addScaledVector(along,.18+extent*.27)
        tip.y-=.22+extent*.34
        if(low)flatBlade(g,root,tip,.23,along,c);else blade(g,root,tip,.145,along,c,.035)
      }
    }
  }
  // New leaves rising from the center of the crown.
  for(let i=0;i<3;i++){
    const a=i*2.09
    blade(g,crown.clone(),crown.clone().add(V(Math.cos(a),1.85,Math.sin(a))),.15,V(-Math.sin(a),0,Math.cos(a)),leafTip,.09)
  }
  return g.geometry()
}
function foliageTexture() {
  const size=128,rng=random(3729),data=new Uint8Array(size*size*4)
  for(let i=0;i<size*size;i++)data.set([149,169,95,0],i*4)
  // Dense center and ragged upper edge with overlapping oval tropical leaves.
  for(let i=0;i<650;i++){
    const angle=rng()*Math.PI*2,r=Math.sqrt(rng()),x=64+Math.cos(angle)*r*59,y=64+Math.sin(angle)*r*55
    if(r>.65&&rng()<.23)continue
    const theta=rng()*Math.PI,cs=Math.cos(theta),sn=Math.sin(theta),rx=2+rng()*4.5,ry=1+rng()*2.1
    const tone=rng(),red=85+tone*90,green=113+tone*76,blue=51+tone*40
    for(let dy=-7;dy<=7;dy++)for(let dx=-7;dx<=7;dx++){
      const u=Math.round(x+dx),v=Math.round(y+dy)
      if(u<0||v<0||u>=size||v>=size)continue
      const a=dx*cs+dy*sn,b=-dx*sn+dy*cs
      if(a*a/(rx*rx)+b*b/(ry*ry)>1)continue
      data.set([red,green,blue,255],(v*size+u)*4)
    }
  }
  const tex=new THREE.DataTexture(data,size,size)
  tex.colorSpace=THREE.SRGBColorSpace;tex.magFilter=THREE.LinearFilter
  tex.minFilter=THREE.LinearMipmapLinearFilter;tex.generateMipmaps=true;tex.needsUpdate=true
  return tex
}
const canopyMaterial=new THREE.MeshLambertMaterial({side:THREE.DoubleSide,vertexColors:true,map:foliageTexture(),alphaTest:.34})
function foliageCard(g:Surface,center:THREE.Vector3,angle:number,width:number,height:number,tilt:number) {
  const right=V(Math.cos(angle),0,Math.sin(angle)).multiplyScalar(width/2)
  const up=V(-Math.sin(angle)*Math.sin(tilt),Math.cos(tilt),Math.cos(angle)*Math.sin(tilt)).multiplyScalar(height/2)
  const white=C(0xb7bda8)
  const i=g.vertex(center.clone().sub(right).sub(up),white,0,0)
  g.vertex(center.clone().add(right).sub(up),white,1,0)
  g.vertex(center.clone().add(right).add(up),white,1,1)
  g.vertex(center.clone().sub(right).add(up),white,0,1)
  g.quad(i,i+1,i+2,i+3)
}
function treeGeometry(low:boolean):FloraModel {
  const g=new Surface(),canopy=new Surface(),rng=random(62376)
  const trunk=[V(0,0,0),V(.02,2.2,.04),V(.24,4.5,.09),V(.12,6.8,.3),V(.35,8.5,.34)]
  tube(g,trunk,[.28,.22,.17,.11,.025],6,barkShade)
  const branches=low?7:9
  for(let j=0;j<branches;j++){
    const a=j*2.4+rng()*.38,level=3.9+j/branches*3
    const radius=(2.4+rng()*.9)*(1-.53*j/branches)
    const root=V(.13,level,.12),elbow=V(Math.cos(a)*radius*.45,level+.7,Math.sin(a)*radius*.45)
    const end=V(Math.cos(a)*radius,level+1.6+rng()*.8,Math.sin(a)*radius)
    tube(g,[root,elbow,end],[.095,.062,.014],4,bark)
    for(let twig=0;twig<(low?2:3);twig++){
      const angle=a+(rng()-.5)*2.8,position=elbow.clone().lerp(end,.45+twig*.18)
      const terminal=position.clone().add(V(Math.cos(angle)*(.5+rng()*.4),.28+rng()*.55,Math.sin(angle)*(.5+rng()*.4)))
      if(!low)tube(g,[position,terminal],[.026,.009],3,bark)
      // Intersecting sprays of fine leaves fill the crown behind modelled leaves.
      foliageCard(canopy,terminal.clone().add(V(0,.15,0)),angle,1.85,1.25,.72)
      foliageCard(canopy,terminal.clone().add(V(0,.26,0)),angle+1.5,1.7,1.3,.4)
      if(!low)foliageCard(canopy,terminal.clone().add(V(.1,.45,0)),angle+.65,1.45,1.2,1.06)
      const n=low?10:15
      for(let k=0;k<n;k++){
        const az=rng()*Math.PI*2,rad=.35+rng()*.67
        const base=terminal.clone().add(V(Math.cos(az)*rad,(rng()-.5)*.88,Math.sin(az)*rad))
        const tip=base.clone().add(V(Math.cos(az)*(.3+rng()*.48),.05+(rng()-.5)*.35,Math.sin(az)*(.35+rng()*.45)))
        const color=leafShade.clone().lerp(leafTip,rng()*.66)
        flatBlade(g,base,tip,(low?.29:.19)+rng()*.15,V(-Math.sin(az),rng()*.42-.2,Math.cos(az)),color)
      }
    }
  }
  return {parts:[{geometry:g.geometry(),material:solid},{geometry:canopy.geometry(),material:canopyMaterial}]}
}
function grassGeometry(rice=false) {
  const g=new Surface(),rng=random(435)
  for(let i=0;i<(rice?7:11);i++) {
    const a=rng()*Math.PI*2,r=rng()*.19,h=.27+rng()*.53
    const root=V(Math.cos(a)*r,0,Math.sin(a)*r),tip=root.clone().add(V(Math.cos(a)*(.15+rng()*.2),h,Math.sin(a)*(.15+rng()*.2)))
    const c=C(rice?0x697739:0x536a2e).lerp(C(rice?0xc4ae69:0xaaad56),rng()*.78)
    blade(g,root,tip,.015+rng()*.025,V(-Math.sin(a),0,Math.cos(a)),c,.018)
    if(i%3===0) {
      const e=tip.clone().add(V(.045,.11,.02))
      blade(g,tip,e,.018,V(-Math.sin(a),0,Math.cos(a)),C(0xb69d65),.01)
    }
  }
  return g.geometry()
}
function rockGeometry(){
  const g=new THREE.IcosahedronGeometry(1,1),p=g.getAttribute('position'),colors=[]
  for(let i=0;i<p.count;i++) {
    const x=p.getX(i),y=p.getY(i),z=p.getZ(i),noise=Math.sin(x*12+y*18+z*16)*.12
    p.setXYZ(i,x*(1+noise),Math.max(-.25,y*.65)*(1+noise)+.23,z*(1+noise))
    const c=C(0x716a57).lerp(C(0x938a69),.3+noise*2)
    colors.push(c.r,c.g,c.b)
  }
  g.setAttribute('color',new THREE.Float32BufferAttribute(colors,3));g.computeVertexNormals()
  return g
}
function panel(g:Surface,ps:THREE.Vector3[],c:THREE.Color) {
  const i=g.count
  for(const p of ps)g.vertex(p,c)
  if(ps.length===3)g.triangle(i,i+1,i+2);else g.quad(i,i+1,i+2,i+3)
}
function houseGeometry(){
  const g=new Surface(),w=2.5,l=3.3,h=2.5,peak=4.3
  const plaster=C(0xc6b28f),dark=C(0x49372c),roof=C(0x934c32)
  panel(g,[V(-w,-.65,-l),V(w,-.65,-l),V(w,h,-l),V(-w,h,-l)],plaster)
  panel(g,[V(-w,-.65,l),V(-w,h,l),V(w,h,l),V(w,-.65,l)],plaster)
  panel(g,[V(w,-.65,-l),V(w,-.65,l),V(w,h,l),V(w,h,-l)],plaster)
  panel(g,[V(-w,-.65,-l),V(-w,h,-l),V(-w,h,l),V(-w,-.65,l)],plaster)
  panel(g,[V(-w,h,-l),V(0,peak,-l),V(w,h,-l)],plaster)
  panel(g,[V(-w,h,l),V(w,h,l),V(0,peak,l)],plaster)
  for(const side of [-1,1]) {
    for(let j=0;j<25;j++) {
      const z=-l-.33+j*(2*l+.66)/25,z2=z+(2*l+.66)/25
      const c=roof.clone().multiplyScalar(.78+.21*Math.sin(j*3.9+side)+.12*(j%2))
      panel(g,[V(0,peak+.1,z),V(side*(w+.4),h-.13,z),V(side*(w+.4),h-.13,z2),V(0,peak+.1,z2)],c)
    }
  }
  for(const side of [-1,1]){
    const z=side*(l+.012)
    panel(g,[V(-.45,0,z),V(.45,0,z),V(.45,1.75,z),V(-.45,1.75,z)],dark)
    for(const x of [-1.57,1.57])panel(g,[V(x-.4,1.1,z),V(x+.4,1.1,z),V(x+.4,1.88,z),V(x-.4,1.88,z)],C(0x51605a))
  }
  return g.geometry()
}
export function buildFlora(){
  return {
    grass:one(grassGeometry(),solid),rice:one(grassGeometry(true),solid),
    rock:one(rockGeometry(),solid),
    tree:treeGeometry(false),treeLow:treeGeometry(true),
    palm:one(palmGeometry(false),solid),palmLow:one(palmGeometry(true),solid),
    house:one(houseGeometry(),solid)
  }
}
