import type {Course,Platform} from '../course.ts'
import {Batch} from './geometry.ts'

// Absolute chainage, c.place lateral coordinates, rail-relative floor heights.
// A level connection (steps === 0) leads into a concourse or an exit passage.
export type PlatformExit={d:number,x:number,y:number,endD:number,endX:number,endY:number,width:number,steps:number}
const paths=new WeakMap<Platform,PlatformExit[]>()
export function platformExits(_c:Course,st:Platform):PlatformExit[]{
  return paths.get(st)??[]
}

type Tread={d:number,x:number,y:number,w:number,l:number}

// The existing 14 m opening has guard rails and tactile paving at d-7*dir.
// Use two flights with a level landing, down to the underpass.
const stepCount=38,riser=.156
export const underpassDrop=stepCount*riser
export function underpassSteps(b:Batch,d:number,x:number,f:number,dir=1){
  b.box('rubber',d,x,f-6.17,2.16,.039,14.02,0x202423)
  for(let i=0;i<stepCount;i++){
    const landing=i===18?1.14:0
    const at=d+dir*(-7+(i+.5)*.32+(i>18?1.14:0)+landing/2)
    const top=f-(i+1)*riser
    b.box('granite',at,x,top-.115,2.12,.23,.322+landing,0xb7b7b2)
    b.box('steel',at-dir*(.137+landing/2),x,top+.002,2.1,.008,.04,0xd6d4d0)
  }
  b.box('rubber',d+dir*6.65,x,f-underpassDrop-.066,2.14,.132,.7,0x313339)
  for(const side of [-1,1])b.box('cement',d,x+side*1.08,f-3,.052,6,14,0xa9adab)
}

// Half widths of the stairwell, towards the track and towards the wall.
// Gyeyang has an escalator beside the stairs, so its opening reaches the
// wall-side columns. Every other surface station keeps the common opening.
export const stairwell=(c:Course,st:Platform)=>c.line.code==='Ka'&&st.stop.code==='I110'?{inner:1.08,outer:1.6}:{inner:1.08,outer:1.08}

// Elevated stations of Incheon with their own steps down to the ticket hall.
// Lateral spans of the two openings, from the middle of the track pair.
export function stairHoles(c:Course,st:Platform,gap:number):[number,number][]{
  const own=c.line.code==='Ka'&&st.stop.code==='I110'||c.line.code==='Kb'&&['I201','I202','I207','I208','I226'].includes(st.stop.code)
  if(!own)return []
  const mid=gap/2+st.edge+(st.width??0)/2,{inner,outer}=stairwell(c,st)
  return [[-mid-outer,-mid+inner],[mid-inner,mid+outer]]
}

// Structural deck under both platforms and the tracks. The holes keep the 14 m
// opening of the steps free through its full depth.
export function underDeck(b:Batch,d:number,a:number,z:number,lo:number,hi:number,holes:readonly (readonly [number,number])[],color:number){
  const strip=(u:number,v:number,l:number,r:number)=>b.sweep('cement',u,v,[[l,-1.36],[l,-.42],[r,-.42],[r,-1.36]],color,2.2)
  strip(a,d-7,lo,hi);strip(d+7,z,lo,hi)
  let edge=lo
  for(const [l,r] of [...holes,[hi,hi] as const]){if(l>edge+.01)strip(d-7,d+7,edge,l);edge=r}
}

// Capture the same treads used by the station meshes, before Batch converts
// them to world matrices. This covers custom stair locations and handedness
// without maintaining a second station-by-station set of coordinates.
export class PlatformBatch extends Batch{
  private readonly treads:Tread[]=[]
  override box(...args:Parameters<Batch['box']>){
    super.box(...args)
    const [key,d,x,y,w,h,l,,yaw,rx,rz]=args
    if(yaw||rx||rz||w<.97||w>5.6||h<.065||l<.21||l>1.55)return
    if(key==='granite'||key==='cement'||key==='base'||key==='steel'||key==='paint'||key==='tile'||key==='rubber')
      this.treads.push({d,x,y:y+h/2,w,l})
  }
  registerExits(st:Platform,gap:number,aprons:readonly {left:number,right:number}[]){
    const c=this.course,f=c.line.train.floor-.026,side=st.side
    const routes:PlatformExit[]=[]
    const treads=this.treads.filter(t=>side*t.x>=st.edge+t.w/2-.14&&Math.abs(t.d-st.d)<st.half+30)
    const add=(start:Tread,last:Tread,steps:number)=>{
      const dir=Math.sign(last.d-start.d)
      const d=start.d-dir*start.l*.5,endD=last.d+dir*last.l*.5
      if(routes.some(r=>Math.abs(r.d-d)<1&&Math.abs(r.x-start.x*c.layoutSign(d))<.6))return
      routes.push({d,x:start.x*c.layoutSign(d),y:f,endD,endX:last.x*c.layoutSign(endD),endY:last.y,width:start.w,steps})
    }
    for(const start of treads){
      if(Math.abs(start.y-f)>.24||start.l>.6)continue
      for(const dir of [-1,1]){
        let last=start,steps=1,slope=0
        while(steps<80){
          const prev=last
          const next=treads.find(t=>{
            const delta=t.y-prev.y
            return Math.abs((t.d-prev.d)*dir-(prev.l+t.l)/2)<.047&&Math.abs(t.x-prev.x)<.065&&
              Math.abs(t.w-prev.w)<.045&&Math.abs(delta)>.07&&Math.abs(delta)<.23&&(!slope||Math.abs(delta-slope)<.018)
          })
          if(!next)break
          slope=next.y-last.y;last=next;steps++
        }
        if(steps>=6&&Math.abs(last.y-f)>.8)add(start,last,steps)
      }
    }
    this.treads.length=0
    if(!routes.length&&st.siding!=='bypass'){
      // Terminal hall behind Incheon's staggered buffer stops, the west
      // elevator lobby at Guil, and the flat Namwirye ticket hall.
      const dir=c.dir,sign=c.layoutSign(st.d)
      const level=(d:number,x:number,endD:number,endX=x,width=1.8)=>{
        routes.push({d,x:x*sign,y:f,endD,endX:endX*sign,endY:f,width,steps:0})
      }
      if(st.stop.code==='161'&&c.line.code==='K1'){
        const base=st.d+(dir<0?64.3:0)
        const x=dir>0?4.06:gap-4.06
        level(base+dir*121,x,base+dir*130.6,dir>0?1.42:gap-1.42)
      }else if(st.stop.code==='142'&&c.line.code==='K1'){
        level(st.d+dir*89,side*(st.edge+2.56),st.d+dir*92.6)
      }else if(st.stop.code==='821'&&c.line.code==='K8'){
        const outer=aprons[1].right-gap/2
        const hall=gap/2+dir*outer
        level(st.d+.55,hall-dir*1.38,st.d+.55,hall+dir*2.45,.77)
      }else if(st.stop.code==='709'&&c.line.code==='K7'){
        const hall=st.d-dir*23.6,back=dir>0?aprons[0].right:aprons[0].left
        level(hall,back-dir*.7,hall,dir*28.95,3.2)
      }else if(st.stop.code==='901'&&c.line.code==='K9'){
        for(const lane of [-.485,.485])level(st.d-dir*39,gap/2+lane,st.d-dir*52,gap/2+lane,.65)
      }
    }
    // Keep the face next to the running track, excluding the opposite
    // platform and parallel islands in the same station batch.
    const nearest=Math.min(...routes.map(r=>Math.abs(r.x)))
    paths.set(st,routes.filter(r=>Math.abs(r.x)<nearest+2.6))
  }
}
