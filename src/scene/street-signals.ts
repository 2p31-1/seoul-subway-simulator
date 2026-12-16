import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {Control} from './road-features.ts'
import type {Crossing} from './road-flow.ts'

export type SignalSite=Crossing&{control?:Control,turns?:number}
export const countdown=(c:SignalSite)=>c.control==='signal'&&c.forward+c.back>=6
export const curb=(c:Crossing,sign:number)=>sign*(c.width*.5+(sign<0&&c.divided?.12:.62))
export const lensPitch=.439,headHeight=5.69,armOffset=2.54
const casing=0x202527,steel=0x7c8688,galvanized=0x9ba3a0
// Flare the lens seat into the housing without adding a separate bezel mesh.
const face=new T.CylinderGeometry(.172,.192,.048,18).rotateX(Math.PI/2)
const shade=new T.CylinderGeometry(.182,.196,.247,16,1,true,-Math.PI/2,Math.PI).rotateX(-Math.PI/2)
const column=new T.CylinderGeometry(.078,.117,1,10)
const layouts=new WeakMap<SignalSite,Approach[]>()
type Approach={sign:number,s:number,q:number,heads:number[],arrow:boolean}

// One layout supplies the fixed lenses and the animated aspects. The
// Yeongdeungpo station reference has two heads on a single braced arm.
// https://map.kakao.com/?panoid=1212737322&pan=148&map_attribute=ROADVIEW
// OSM turn bits describe the forward lanes only. A wider approach without
// left-turn markings still uses three lenses, repeated across the lanes.
export function signalLayout(c:SignalSite){
  const cached=layouts.get(c)
  if(cached)return cached
  const sides:Approach[]=[]
  if(c.control!=='uncontrolled')for(const sign of [1,-1]){
    const n=sign>0?c.forward:c.back
    const pitch=(c.width-.62)/(c.forward+c.back)
    const centre=sign*(c.width-.62-pitch*n)*.5
    let arrow=false
    if(sign>0)for(let i=0;i<n;i++)if((c.turns??0)&(1<<(3*i)))arrow=true
    const pair=n>=4||n>=3&&(arrow||c.control==='signal')
    const delta=sign*pitch*n*.23
    const heads=!n?[]:pair?[centre+delta,centre-delta]:[centre]
    if(n||c.control!=='junction')sides.push({sign,s:sign*armOffset,q:curb(c,sign),heads,arrow})
  }
  layouts.set(c,sides)
  return sides
}
export function signalKey(c:SignalSite){
  return [c.x,c.y,c.z,c.dx,c.dz].map(v=>Math.round(v*100)).join(',')
}
const placed=new WeakMap<Batch,Set<string>>()
export function fixtures(b:Batch,c:SignalSite){
  if(c.control==='uncontrolled')return
  const key=signalKey(c)
  let sites=placed.get(b)
  if(!sites){sites=new Set();placed.set(b,sites)}
  if(sites.has(key))return
  sites.add(key)
  const {x,y,z,dx,dz}=c,yaw=Math.atan2(dx,dz)
  const mat=new T.Matrix4()
  for(const {sign,s,q,heads,arrow} of signalLayout(c)){
    const point=(r:number,h:number,d=0)=>{
      const t=s-sign*d
      return new T.Vector3(x+dx*t-dz*r,y+h+s*c.grade,z+dz*t+dx*r)
    }
    const block=(r:number,h:number,w:number,height:number,l:number,color:number,d=0)=>{
      const p=point(r,h,d)
      b.block('base',p.x,p.y,p.z,w,height,l,color,yaw)
    }
    const tall=heads.length>0,height=tall?7.13:3.04
    b.add(column,'base',mat.makeScale(1,height,1).setPosition(point(q,height*.5)),steel)
    block(q,.43,.29,.88,.29,0x484e4f)
    block(q,.91,.313,.084,.313,galvanized)
    block(q,.18,.388,.17,.388,0x535859)
    block(q,.083,.435,.05,.435,0x373e40)
    block(q,.56,.304,.062,.304,0xd4b354)
    if(tall){
      const tip=heads[heads.length-1]-sign*(arrow?1.04:.82)
      const boom=(r:number,h:number,a:number,k:number,w:number,col=steel)=>
        b.rod('base',point(r,h),point(a,k),w*.5,col,w)
      boom(q,6.1,tip,6.1,.134)
      boom(q,7.02,tip+sign*.3,6.17,.034,0x43494a)
      boom(q,5.29,q+(tip-q)*.26,6.1,.083)
      block(q,6.11,.263,.38,.271,0x525a5a)
      block(q,7.07,.195,.08,.195,0xb7bcba)
      for(const r of heads){
        const n=arrow?4:3,width=n*lensPitch+.075
        for(const side of [-1,1]){
          const hanger=r+side*width*.3
          block(hanger,5.996,.072,.28,.082,casing)
          block(hanger,6.1,.109,.168,.169,galvanized)
        }
        block(r,headHeight,width,.49,.232,casing)
        block(r,headHeight,width-.04,.423,.022,0x353c3e,.12)
        block(r,headHeight+.25,width+.04,.036,.265,0x4a5050)
        block(r,headHeight-.25,width+.04,.034,.25,0x34393a)
        for(let i=0;i<n;i++){
          const q=r+sign*(i-(n-1)*.5)*lensPitch
          mat.makeRotationY(yaw+(sign<0?Math.PI:0))
          b.add(face,'rubber',mat.setPosition(point(q,headHeight,.138)),0x0a1013)
          b.add(shade,'rubber',mat.setPosition(point(q,headHeight,.262)),0x171d20)
        }
      }
    }
    if(c.control==='junction')continue
    // Seoul's stacked pedestrian aspects and optional time display.
    // https://mediahub.seoul.go.kr/archives/2013423
    for(const h of [2.73,2.07])block(q,h,.23,.061,.224,galvanized)
    for(const h of countdown(c)?[2.6,2.2,1.78]:[2.6,2.2]){
      block(q-sign*.21,h,.25,.393,.395,casing)
      block(q-sign*.342,h,.026,.354,.353,0x10141a)
      block(q-sign*.4,h+.183,.19,.027,.395,0x191b20)
    }
    block(q-sign*.135,1.06,.16,.33,.17,0xe4bc38)
    block(q-sign*.225,1.08,.032,.108,.111,casing)
  }
}
