import {blend,limit,smooth} from './drive.ts'
export const FINISH=1680
// Signed radii in metres. Entry and exit easements limit steering jerk.
export const turns=[
  [74,188,185],[229,340,-106],[404,485,76],[531,644,-101],
  [720,799,65],[855,955,-114],[1028,1108,72],[1178,1254,-56],
  [1316,1408,90],[1455,1562,-135],[1596,1660,220]
]
const hills=[[0,.058],[50,.195],[210,.135],[360,.176],[460,.088],[560,.145],[710,.182],[760,.092],[860,.142],[1020,.166],[1170,.122],[1200,.063],[1300,.144],[1440,.12],[1580,.075],[1680,.035]]
const sample=(s:number)=>{
  let grade=hills[0][1],curve=0
  for(let i=1;i<hills.length;i++){
    const [a,from]=hills[i-1], [b,to]=hills[i]
    grade=blend(from,to,smooth((s-a)/(b-a)))
    if(s<=b)break
  }
  for(const [a,b,r] of turns)if(s>a&&s<b){curve=smooth(Math.min(s-a,b-s)/20)/r;break}
  return {grade,curve}
}
let x=0,y=0,z=0,yaw=0
const nodes=Array.from({length:FINISH+161},(_,i)=>{
  const s=i-40,profile=sample(s)
  const node={x,y,z,yaw,...profile}
  const mid=sample(s+.5)
  const a=yaw+mid.curve*.5
  x+=Math.sin(a);z-=Math.cos(a);y-=mid.grade;yaw+=mid.curve
  return node
})
export function road(s:number){
  const d=limit(s+40,0,nodes.length-1.001),i=Math.floor(d),f=d-i
  const a=nodes[i],b=nodes[i+1]
  return {x:blend(a.x,b.x,f),y:blend(a.y,b.y,f),z:blend(a.z,b.z,f),yaw:blend(a.yaw,b.yaw,f),
    grade:blend(a.grade,b.grade,f),curve:blend(a.curve,b.curve,f)}
}
export function point(s:number,offset=0,rise=0){
  const p=road(s)
  p.x+=Math.cos(p.yaw)*offset;p.z+=Math.sin(p.yaw)*offset;p.y+=rise
  return p
}
