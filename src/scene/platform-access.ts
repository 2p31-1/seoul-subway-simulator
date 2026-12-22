import type {Course,Platform} from '../course.ts'
import {Batch} from './geometry.ts'

// Lines 3 and 4 with stairs leading down from the platform.
const lineStairs=new Set(['314','316','319','409','410','411','412','431','444','446','447'])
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
  // University also have it below.
  /^K(1(19|2[035789]|3[124])|318|33[134])$/.test(st.stop.code)||
  /^P1(24|25|27|28|3\d)$/.test(st.stop.code)||
  // U Line exit signs point down. Hoeryong and the depot platform have the
  // gates beside the platform, so no stairs are drawn there.
  /^U1(1[02-9]|2[0-5])$/.test(st.stop.code)||
  st.stop.code==='K111'||st.stop.code==='K113'||/^Y1(1[02-9]|2[0-3])$/.test(st.stop.code)||lowConcourse.has(st.stop.name)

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
// platform centred on `mids` repeats.
export function pierce(a:number,z:number,left:number,right:number,wells:readonly {d:number,half:number}[],mids:readonly number[],
  lay:(a:number,z:number,left:number,right:number)=>void){
  let start=a
  for(const {d,half} of wells){
    lay(start,d-7,left,right)
    let x=left
    for(const mid of mids){
      lay(d-7,d+7,x,mid-half)
      x=mid+half
    }
    lay(d-7,d+7,x,right)
    start=d+7
  }
  lay(start,z,left,right)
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
      }else if(st.stop.code==='G101'&&c.line.code==='Km'){
        // The fare gates stand on the island itself, at both ends.
        for(const e of [-1,1])level(st.d+e*(st.half-5.2),gap/2+.72,st.d+e*(st.half-.7),gap/2+.72,.9)
      }else if(st.stop.code==='G100'&&c.line.code==='Km'){
        const wall=side*(st.edge+(st.width??0)),d=st.d-dir*9.6
        level(d,wall-side*.5,d,wall+side*4.6,1.6)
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
