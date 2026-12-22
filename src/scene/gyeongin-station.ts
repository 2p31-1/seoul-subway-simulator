import type {Course,Platform} from '../course.ts'
import {smoothstep} from '../lines.ts'
import {spacing} from '../seoul/track-spacing.ts'
import {ballast} from './ballast.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {junction,railCentre} from './turnout.ts'

// The two running lines on each side bracket one island. From the local
// road the express is inside, from the express the local is outside.
// Use the same measured island width on either route. The transition
// length outside the platform is a visual estimate.
export function gyeonginSiding(st:Platform,d:number,base:number){
  const reach=1-smoothstep(st.half,st.half+135,Math.abs(d-st.d))
  const spread=base+((st.width??9)+2*st.edge-4.15)*reach
  return st.siding==='inner'?-spread:spread
}

// K1 weekday and weekend timetables. There is a rail fence on the
// non-boarding express face (Jungdong, Yonhap AKR20260213146100065).
// A train skipping a regular express stop still passes its screen doors.
const expressStops=new Set(['143','146','148','150','152','154','156','158','160'])

// Sosa (#274, #4413): both faces have screen doors, although expresses pass.
export function gyeonginAprons(st:Platform,gap:number,siding:number):Apron[]{
  const fence=expressStops.has(st.stop.code)||st.stop.code==='147'?0:1
  const left=Math.min(0,siding),right=Math.max(0,siding)
  return [
    {left:left+st.edge,right:right-st.edge,fence},
    {left:gap-right+st.edge,right:gap-left-st.edge,fence:fence?-1:0}
  ]
}

// Jungdong platform photo, https://www.fnnews.com/news/202602140727297882
// The through-track rail stands on the slab behind the lip. Leave the
// tactile strip exposed and put the warning wraps on the upper posts.
export function expressFence(b:Batch,a:number,z:number,edge:number,out:number,f:number){
  const x=edge-out*.24,steel=0xa9aaa5
  const n=Math.ceil((z-a)/2.15),pitch=(z-a)/n
  for(const h of [.28,.69,1.14]){
    b.sweep('steel',a,z,[[x-.024,f+h-.019],[x-.024,f+h+.014],[x,f+h+.025],
      [x+.024,f+h+.014],[x+.024,f+h-.019]],steel,1,1.8)
  }
  for(let i=0;i<n;i++){
    const d=a+i*pitch
    for(let j=1;j<12;j++)b.box('steel',d+j*pitch/12,x,f+.485,.017,.406,.017,steel)
    if(!i)continue
    b.box('steel',d,x,f+.034,.15,.035,.15,0x858781)
    b.pole('steel',d,x,f+.58,.029,1.15,steel)
    b.pole('rubber',d,x,f+.909,.043,.392,0x212126)
    for(const h of [.81,.97])b.box('paint',d,x,f+h,.092,.074,.093,0xf3c332,0,.47)
  }
}

type Axis=(d:number)=>number
type Gaebong={
  a:number;z:number;start:number;end:number
  roads:Axis[];left:Axis;right:Axis;gap:Axis;siding:Axis;links:Axis[]
}
const junctions=new WeakMap<Course,Gaebong|null>()

// OSM 311725653/643. Keep the two pairs of through roads in place even
// when the camera follows a Guro local diagonally across the sleepers.
// The reference frame switch begins before the nearest-station boundary.
export function getGaebong(c:Course){
  if(c.line.code!=='K1')return
  if(junctions.has(c))return junctions.get(c)
  const st=c.stations?.find(p=>p.stop.code==='143')
  const next=st&&c.stations[st.index+c.dir]
  if(!st||st.layout!=='twin'||next?.stop.code!=='144'){
    junctions.set(c,null)
    return
  }
  const inner=st.siding==='inner',cross=inner&&next.siding==='outer'
  const from=(m:number)=>st.d+c.dir*m
  const start=from(c.dir>0?(cross?878.86:877.07):(cross?880.84:882.96))
  const end=from(c.dir>0?(cross?931.09:929.08):(cross?934.49:936.47))
  const turn:Axis=d=>smoothstep(0,1,(d-start)/(end-start))
  const offset:Axis=d=>inner?(cross?4.15*(1-turn(d)):4.15):0
  const left:Axis=d=>-offset(d)
  const right:Axis=d=>spacing(c,d)+8.3-offset(d)
  const roads:Axis[]=[left,d=>left(d)+4.15,d=>right(d)-4.15,right]
  const links:Axis[]=[d=>left(d)+4.15*(1-turn(d)),d=>right(d)-4.15*(1-turn(d))]
  const gap:Axis=d=>right(d)+left(d)
  const siding:Axis=d=>4.15-2*offset(d)
  const a=Math.min(from(540),from(990)),z=Math.max(from(540),from(990))
  const plan={a,z,start,end,roads,left,right,gap,siding,links}
  junctions.set(c,plan)
  return plan
}

export function gaebongAt(c:Course,d:number){
  const plan=getGaebong(c)
  if(plan&&d>=plan.a&&d<=plan.z)return plan
}

type RunningRail=(b:Batch,a:number,z:number,x:number,axis:Axis,korean:boolean,banked:boolean)=>void

export function gaebongJunction(b:Batch,a:number,z:number,plan:Gaebong,rail:RunningRail){
  const {start,end,roads,links}=plan
  const lo=Math.max(a,Math.min(start,end)),hi=Math.min(z,Math.max(start,end))
  if(hi<=lo)return
  const g=railCentre(b.course.line.train.gauge)
  for(const [i,link] of links.entries()){
    const outer=roads[i?3:0],inner=roads[i?2:1]
    if(start>=lo&&start<=hi)junction(b,start,end,inner,link)
    if(end>=lo&&end<=hi)junction(b,end,start,outer,link)
    // Trim the rail head where the blade meets the parent stock rail.
    const p=Math.max(lo,Math.min(start,end)+2.1),q=Math.min(hi,Math.max(start,end)-2.1)
    if(q>p)for(const x of [-g,g])rail(b,p,q,x,link,true,true)
    for(let j=Math.ceil(lo/.625);j*.625<hi;j++){
      const d=j*.625
      const centre=link(d),out=outer(d),inside=inner(d)
      const near=Math.abs(centre-out)<Math.abs(centre-inside)?out:inside
      const width=Math.min(1.68,Math.abs(centre-near))
      if(width<.12)continue
      // Fill only the space between standard sleepers. The main roads
      // already own the pads, crushed stone and both outer tie ends.
      const mid=near+Math.sign(centre-near)*(1.235+width*.5)
      b.box('sleeper',d,mid,-.251,width,.18,.26,0x887f73)
      for(const x of [centre-g,centre+g]){
        if(Math.abs(x-mid)<width/2-.085)b.box('rubber',d,x,-.155,.169,.012,.193,0x382e26)
      }
    }
    for(const h of [4.6,5.58])b.sweep('steel',lo,hi,[[-.007,h-.007],[0,h+.007],[.007,h-.007]],0x574b42,1,1,link)
  }
}

// Under the four track beds use a single foundation which follows both
// outer rails through the flares. Leave room below the canted ballast
// shoulders (-0.414 m before cant) and the individual sleeper beds.
export function gyeonginBed(b:Batch,a:number,z:number,lo:(d:number)=>number,hi:(d:number)=>number){
  const start=(d:number)=>lo(d)-2.62
  const width=(d:number)=>hi(d)-lo(d)+5.24
  const span=width((a+z)/2)
  b.sweep(ballast(b.kit),a,z,[[0,-1.52,.46],[0,-.57,.78],[span,-.57,.78],[span,-1.52,.46]],
    0xe1dad0,1.45,1.65,start,undefined,false,d=>width(d)/span)
}
