import type {Course} from '../course.ts'
import type {Batch,ProfilePoint} from './geometry.ts'
import {suspension} from './catenary.ts'
import {gapAt} from './way.ts'

// Line 7 climbs out of its tunnel north of Jayang under a noise hood which
// runs to the platforms. Cab footage GjxTana-niU, 36 to 63 s: plain panelled
// walls to the height of the driver's eyes, square panes in a steel grid from
// there round the bend of the roof, and an opaque crown. No photograph from
// outside was found. The section is an estimate from the height of the train
// and has to pass below the road deck of Cheongdam Bridge.
const wall=2.76,sill=2.5,spring=5.2,bend=1.9,pitch=2.6
const crown=spring+bend
const panel=0x97928a,steel=0x565b5a,pane=0xe2ebec
type Hood={a:number,z:number}
const hoods=new WeakMap<Course,Hood|null>()
export function jayangHood(c:Course):Hood|undefined{
  if(c.line.code!=='K7')return
  let hood=hoods.get(c)
  if(hood===undefined){
    const st=c.stations.find(s=>s.stop.code==='728')
    hood=null
    if(st){
      const end=st.d-c.dir*(st.half+.4)
      const mouth=c.track.zones.map(([d])=>d).filter(d=>(end-d)*c.dir>0&&(end-d)*c.dir<1200)
        .sort((p,q)=>(q-p)*c.dir)[0]??Math.max(0,Math.min(c.length,end-c.dir*750))
      if(Math.abs(end-mouth)>20)hood={a:Math.min(end,mouth),z:Math.max(end,mouth)}
    }
    hoods.set(c,hood)
  }
  return hood??undefined
}

/** The wires hang from a cross channel under the roof. No masts stand inside. */
export function hoodSupport(b:Batch,d:number){
  const hood=jayangHood(b.course)
  if(!hood||d<=hood.a||d>=hood.z)return false
  const gap=gapAt(b.course,d),level=6.36
  b.box('steel',d,gap/2,level+.06,gap+2*(wall-.45),.13,.16,steel)
  suspension(b,d,0,-1,level)
  suspension(b,d,gap,1,level)
  return true
}

export function drawJayangHood(b:Batch,a:number,z:number){
  const c=b.course,hood=jayangHood(c)
  if(!hood||z<=hood.a||a>=hood.z)return
  const from=Math.max(a,hood.a),to=Math.min(z,hood.z)
  if(to-from<.01)return
  const w=gapAt(c,(from+to)/2)/2+wall,mid=(d:number)=>gapAt(c,d)/2
  const arc=(s:number,i:number,inset=0):[number,number]=>{
    const t=i*Math.PI/10
    return [s*(w-inset-bend*(1-Math.cos(t))),spring-inset+bend*Math.sin(t)]
  }
  const strip=(key:string,points:ProfilePoint[],color:number,tile=2.6)=>b.sweep(key,from,to,points,color,tile,4,mid)
  for(const s of [-1,1]){
    strip('cement',[[s*w,-.4,.6],[s*w,.8,.85],[s*w,sill]],panel)
    strip('glass',[[s*w,sill],[s*w,spring],arc(s,1),arc(s,2),arc(s,3)],pane)
    for(const y of [sill,3.18,3.85,4.53,spring])strip('steel',[[s*(w-.03),y-.035],[s*(w-.03),y+.035]],steel,1)
    for(const i of [1.5,3]){
      const [x,y]=arc(s,i,.03)
      strip('steel',[[x-.05,y],[x+.05,y]],steel,1)
    }
  }
  strip('cement',[arc(-1,3),arc(-1,4),[-w+bend,crown],[w-bend,crown],arc(1,4),arc(1,3)],0x7d7b76)
  // Flat bars seen edge on: a face towards the track and a web behind it.
  const bar=(d:number,x:number,p:[number,number],q:[number,number],wide:number,deep:number)=>{
    const at=(e:number,[u,y]:[number,number],out=1)=>b.coord(d+e,x+u*out,y)
    b.quad('steel',at(-wide,p),at(wide,p),at(wide,q),at(-wide,q),steel)
    if(!deep)return
    const l=Math.hypot(q[0]-p[0],q[1]-p[1]),nx=(q[1]-p[1])/l*deep,ny=-(q[0]-p[0])/l*deep
    const turn=p[0]*nx<0||p[0]*nx===0&&ny<0?-1:1
    const out=([u,y]:[number,number]):[number,number]=>[u+nx*turn,y+ny*turn]
    b.quad('steel',at(0,p),at(0,q),at(0,out(q)),at(0,out(p)),steel)
  }
  for(let i=Math.ceil((from-hood.a)/pitch*2);hood.a+i*pitch/2<to;i++){
    const d=hood.a+i*pitch/2,x=mid(d),rib=i%2===0
    for(const s of [-1,1]){
      const u=s*(w-(rib?.13:.03)),n=rib?.13:.03
      const line:[number,number][]=[[u,rib?-.35:sill],[u,spring],arc(s,1.5,n),arc(s,3,n)]
      if(rib)line.push([s*(w-bend),crown-n],[0,crown-n])
      for(let j=1;j<line.length;j++)bar(d,x,line[j-1],line[j],rib?.06:.025,rib?.12:0)
    }
  }
}
