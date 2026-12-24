import {groundGate,groundWay,terminalGate,terminalRun} from './stations/ground-houses.ts'
import type {Course,Platform} from '../course.ts'
import {Batch} from './geometry.ts'
import {sidingAt} from './way.ts'

// Lines 3 and 4 with stairs leading down from the platform, and Yongdap,
// whose hall is at street level under the tracks (19105, 27099, 34472).
const lineStairs=new Set(['211-1','314','316','319','409','410','411','412','431','444','446','447'])
const lowConcourse=new Set(['장기주차장','합동청사','파라다이스시티','워터파크','용유','소요산','청산','부평','동암','주안','동인천','세류','세마','덕정','덕계','녹양','가능','동두천중앙','지행','양주','아산','탕정','온양온천','망월사','도봉','방학','보산','갈매','남영','성수','당산','구의','강변','뚝섬','신대방','대림','구로디지털단지','잠실나루',
  '삼동','경기광주','곤지암','이천','부발','세종대왕릉','여주',
  '검단오류','왕길','검바위','인천대공원','고잔','상록수','중앙','초지','정왕','신길온천','원인재','호구포','월곶','인천논현','소래포구','남동인더스파크','달월','어천',
  '소사','쌍용','배방','신창','도봉산','광운대','석계','대방','신길'])
export const belowConcourse=(st:Platform)=>lineStairs.has(st.stop.code)||st.stop.code==='212'||st.stop.code==='K233'||st.stop.code==='710'||st.stop.code==='335'||
  // AREX evacuation diagrams show both platforms above the concourse.
  st.stop.code==='A06'||st.stop.code==='A07'||st.stop.code==='A08'||st.stop.code==='I207'||st.stop.code==='I110'||
  // Stairs lead down from these Gyeongchun and Jungang platforms. Sareung,
  // Cheonmasan, Chuncheon, Yangsu, Asin and Yangpyeong to Jipyeong have the
  // concourse overhead. So do Munsan and Geumneung to Goksan, but not Geumchon,
  // Wollong and Paju. Jungnang, Sangbong, Guri, Yangjeong and Korea Aerospace
  // University also have it below, and Dorasan has glazed stairwells down
  // from the platforms and nothing over the tracks.
  /^K(1(19|2[035789]|3[124])|318|33[1348])$/.test(st.stop.code)||
  /^P1(24|25|27|28|3\d)$/.test(st.stop.code)||
  // U Line exit signs point down. Hoeryong and the depot platform have the
  // gates beside the platform, so no stairs are drawn there.
  /^U1(1[02-9]|2[0-5])$/.test(st.stop.code)||
  st.stop.code==='K111'||st.stop.code==='K113'||/^Y1(1[02-9]|2[0-3])$/.test(st.stop.code)||lowConcourse.has(st.stop.name)

/** Uncheon and Imjingang stand level with their platforms: the photographs
    show gates and doors at the back of the platform and no stairs. */
export const levelGates=(c:Course,st:Platform)=>/^Kc[ND]$/.test(c.line.code)&&['K336','K337'].includes(st.stop.code)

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
export function underpassSteps(b:Batch,d:number,x:number,f:number,dir=1,half=1.08){
  b.box('rubber',d,x,f-6.17,2*half,.039,14.02,0x202423)
  for(let i=0;i<stepCount;i++){
    const landing=i===18?1.14:0
    const at=d+dir*(-7+(i+.5)*.32+(i>18?1.14:0)+landing/2)
    const top=f-(i+1)*riser
    b.box('granite',at,x,top-.115,2*half-.04,.23,.322+landing,0xb7b7b2)
    b.box('steel',at-dir*(.137+landing/2),x,top+.002,2*half-.06,.008,.04,0xd6d4d0)
  }
  b.box('rubber',d+dir*6.65,x,f-underpassDrop-.066,2*half-.02,.132,.7,0x313339)
  for(const side of [-1,1])b.box('cement',d,x+side*half,f-3,.052,6,14,0xa9adab)
}

// Lay a slab in pieces around the stair openings, 14 m long, that every
// platform centred on `mids` repeats. An opening with its own `x` is single,
// and `run` is half its length.
export function pierce(a:number,z:number,left:number,right:number,wells:readonly {d:number,half:number,run?:number,x?:number}[],mids:readonly number[],
  lay:(a:number,z:number,left:number,right:number)=>void){
  let start=a
  for(const {d,half,run=7,x:own} of wells){
    lay(start,d-run,left,right)
    let x=left
    for(const mid of own===undefined?mids:[own]){
      // A platform beside the slab leaves it whole.
      if(mid+half<=left||mid-half>=right)continue
      if(mid-half>x+.01)lay(d-run,d+run,x,mid-half)
      x=mid+half
    }
    if(right>x+.01)lay(d-run,d+run,x,right)
    start=d+run
  }
  lay(start,z,left,right)
}

// The cut face of the platform and deck above the foot of the steps. Without
// a ticket hall below, a short tiled passage turns away out of sight.
const passageRun=2.65
export function underpassEnd(b:Batch,d:number,x:number,f:number,hall:boolean){
  const foot=f-underpassDrop,head=foot+2.5,end=d+7
  b.box('cement',end+.05,x,(f-.15+head)/2,2.21,f-.15-head,.1,0xa9adab)
  if(hall)return
  const run=passageRun-.05,mid=end+run/2
  b.box('granite',mid,x,foot-.066,2.2,.132,run,0xb7b7b2)
  b.box('base',mid,x,head+.06,2.2,.12,run,0xd8d8d2)
  b.box('lamp',mid,x,head-.02,.16,.04,1.8,0xf6f3e8)
  b.box('base',end+run,x,(foot+head)/2,2.2,head-foot,.1,0xd5d3ca)
  for(const side of [-1,1])b.box('base',mid,x+side*1.1,(foot+head)/2,.06,head-foot,run,0xd5d3ca)
}

// Lateral spans of the openings for the steps down to a ticket hall or a
// street passage, from the middle of the outermost tracks. `gap` is the
// distance between those tracks.
export function stairHoles(c:Course,st:Platform,gap:number):[number,number][]{
  if(!belowConcourse(st))return []
  // Each of a pair of islands lies halfway between its own two tracks.
  const mid=st.siding==='outer'||st.siding==='inner'?(gap-Math.abs(sidingAt(c,st.d)))/2:
    gap/2+st.edge+Math.max(4.1,Math.min(st.width||5.3,7.7))/2
  const {inner,outer}=stairwell(c,st)
  return [[-mid-outer,-mid+inner],[mid-inner,mid+outer]]
}

// The same openings from the platforms themselves, in station coordinates.
export const apronHoles=(aprons:readonly {left:number,right:number}[]):[number,number][]=>
  aprons.map(({left,right}):[number,number]=>[(left+right)/2-1.08,(left+right)/2+1.08]).sort((p,q)=>p[0]-q[0])

// A solid ticket hall under the platforms, with a shaft left for each flight
// and for the passage at its foot. Wells are sorted across the line. A hall
// that can be walked in leaves its own room open.
export type Room={from:number,to:number,left:number,right:number,low:number,high:number}
export function aroundWells(b:Batch,wells:readonly (readonly [number,number])[],access:number,key:string,d:number,x:number,y:number,w:number,h:number,l:number,color:number,room?:Room){
  const solid=(u:number,v:number,p:number,q:number,low=y-h/2,high=y+h/2)=>{
    if(v-u>.01&&q-p>.01&&high-low>.01)b.box(key,(u+v)/2,(p+q)/2,(low+high)/2,q-p,high-low,v-u,color)
  }
  const a=d-l/2,z=d+l/2,left=x-w/2,right=x+w/2
  const lo=Math.max(a,access-7),hi=Math.min(z,access+7+passageRun)
  const cut=wells.filter(([p,q])=>q>left&&p<right)
  const part=(u:number,v:number,p:number,q:number)=>{
    const low=y-h/2,high=y+h/2
    if(!room||u>=room.to||v<=room.from||p>=room.right||q<=room.left||low>=room.high||high<=room.low)return solid(u,v,p,q)
    const s=Math.max(u,room.from),e=Math.min(v,room.to),m=Math.max(p,room.left),n=Math.min(q,room.right)
    solid(u,s,p,q);solid(e,v,p,q);solid(s,e,p,m);solid(s,e,n,q)
    solid(s,e,m,n,low,Math.min(high,room.low));solid(s,e,m,n,Math.max(low,room.high),high)
  }
  if(hi<=lo||!cut.length)return part(a,z,left,right)
  part(a,lo,left,right);part(hi,z,left,right)
  let from=left
  for(const [p,q] of cut){part(lo,hi,from,p);from=Math.max(from,q)}
  part(lo,hi,from,right)
}

// Half widths of the stairwell, towards the track and towards the wall.
// Gyeyang has an escalator beside the stairs, so its opening reaches the
// wall-side columns. Every other surface station keeps the common opening.
export const stairwell=(c:Course,st:Platform)=>c.line.code==='Ka'&&st.stop.code==='I110'?{inner:1.08,outer:1.6}:{inner:1.08,outer:1.08}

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
    if(key==='granite'||key==='cement'||key==='base'||key==='steel'||key==='paint'||key==='tile'||key==='rubber'||key==='light')
      this.treads.push({d,x,y:y+h/2,w,l})
  }
  registerExits(st:Platform,gap:number,aprons:readonly {left:number,right:number}[]){
    const c=this.course,f=c.line.train.floor-.026,side=st.side
    const routes:PlatformExit[]=[]
    const ground=groundGate(c,st),beside=!!ground&&side===ground.town
    const treads=beside?[]:this.treads.filter(t=>side*t.x>=st.edge+t.w/2-.14&&Math.abs(t.d-st.d)<st.half+30)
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
      const terminal=terminalGate(c,st)
      if(ground&&beside){
        const wall=side*(st.edge+(st.width??0))
        level(ground.d,wall-side*.6,ground.d,wall+side*groundWay,2.6)
      }else if(terminal){
        const {d,out}=terminal,middle=(aprons[0].left+aprons[0].right)/2
        level(d-out*2,middle,d+out*(terminalRun-1.4),middle,2.6)
      }else if(st.stop.code==='161'&&c.line.code==='K1'){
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
      }else if(st.stop.code==='G101'&&c.line.code==='Km'){
        // The fare gates stand on the island itself, at both ends.
        for(const e of [-1,1])level(st.d+e*(st.half-5.2),gap/2+.72,st.d+e*(st.half-.7),gap/2+.72,.9)
      }else if(st.stop.code==='G100'&&c.line.code==='Km'){
        const wall=side*(st.edge+(st.width??0)),d=st.d-dir*9.6
        level(d,wall-side*.5,d,wall+side*4.6,1.6)
      }else if(levelGates(c,st)){
        const back=side*(st.edge+(st.width??5.8))
        if(st.stop.code==='K336'){
          // Through the middle gate of the building behind the platform.
          const d=st.d+dir*12.35
          level(d,back-side*.7,d,back+side*2.6,.7)
        }else for(const e of [-1,1]){
          // Which end the way out lies at is not known.
          const x=(back+side*st.edge)/2
          level(st.d+e*(st.half-6),x,st.d+e*(st.half-1),x)
        }
      }else if(st.stop.code==='648'&&c.line.code==='K6'){
        // Through the wide end of the hall, between its two piers.
        const back=side*(st.edge+(st.width??4.4))
        level(st.d+dir*73.5,back-side*.7,st.d+dir*73.5,back+side*4.4)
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
