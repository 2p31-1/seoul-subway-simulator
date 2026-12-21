import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import {gapAt,sidingAt} from './way.ts'
import {junction,railCentre} from './turnout.ts'
import {support,supports} from './catenary.ts'
import {ballast} from './ballast.ts'
import {gaebongAt} from './gyeongin-station.ts'

const stations=new WeakMap<Course,Platform|null>()
function oryu(c:Course){
  if(!stations.has(c))stations.set(c,c.stations?.find(s=>s.stop.code==='144'&&s.stop.name==='오류동')??null)
  return stations.get(c)
}

const from=-560,to=366
export function oryuLimits(c:Course){
  const st=oryu(c)
  return st?[st.d+c.dir*from,st.d+c.dir*to]:[]
}
export function oryuSection(c:Course,d:number){
  const st=oryu(c)
  if(!st)return false
  const u=(d-st.d)*c.dir
  return u>=from&&u<=to
}

// Exclude the low-detail OSM fragments only inside the hand-connected
// yard. Use the same survey origin as the sections below.
export function oryuMappedYard(c:Course,x:number,z:number){
  const dx=x+11792,dz=z-7951
  const u=-.963*dx+.269*dz,v=-.269*dx-.963*dz
  return u>=from&&u<=to&&v>=-38&&v<=47&&!!oryu(c)
}

type Axis=(d:number)=>number
type Point=[number,number|Axis]
type Road={start:number;end:number;axis:Axis;stop:boolean;ties:boolean}
type Switch={toe:number;heel:number;main:Axis;branch:Axis}

function through(c:Course,d:number){
  // The Guro local changes roads on the Gaebong crossover. Keep the
  // yard tied to the outer pair while the player's frame moves across it.
  const plan=gaebongAt(c,d)
  if(plan)return plan.roads.map(axis=>axis(d))
  const gap=gapAt(c,d),sid=sidingAt(c,d)
  return [0,gap,sid,gap-sid]
}
function centre(c:Course,d:number){
  const plan=gaebongAt(c,d)
  return (plan?plan.gap(d):gapAt(c,d))*.5
}

// OSM metre sections about (-11792,7951), positive towards Onsu and
// northwards across the tracks. Ends that share a node follow the
// *rendered* parent road, including when a train is on the express pair.
// Cross-check: https://www.ii.re.kr/storage/report/BB0000007691.pdf#page=56
// and the survey and photograph in figs 3.18–19:
// https://www.codil.or.kr/filebank/original/RK/OTKCRK185143/OTKCRK185143.pdf#page=57
// Short curves and spacings are adjusted for the simulated island widths.
function layout(c:Course,st:Platform){
  const d=(u:number)=>st.d+u*c.dir
  const u=(q:number)=>(q-st.d)*c.dir
  const roads:Road[]=[],points:Switch[]=[]
  const north:Axis=q=>c.dir>0?Math.max(...through(c,q)):Math.min(...through(c,q))
  const south:Axis=q=>2*centre(c,q)-north(q)
  const offset=(q:number,x:number)=>c.dir*(x-centre(c,q))
  const add=(path:Point[],stop=false,ties=true)=>{
    const values=path.map(([v,x])=>typeof x==='number'?x:offset(d(v),x(d(v))))
    const axis:Axis=q=>{
      const v=u(q)
      let k=1
      while(k<path.length-1&&path[k][0]<v)k++
      const t=Math.min(1,Math.max(0,(v-path[k-1][0])/(path[k][0]-path[k-1][0])))
      return centre(c,q)+c.dir*(values[k-1]+(values[k]-values[k-1])*t)
    }
    const start=d(path[0][0]),end=d(path.at(-1)![0])
    roads.push({start:Math.min(start,end),end:Math.max(start,end),axis,stop,ties})
    for(const sign of [1,-1]){
      const [v,parent]=sign>0?path[0]:path.at(-1)!
      if(typeof parent==='number')continue
      const toe=d(v)
      // Stop searching at this turnout, before the next ladder crossing.
      for(let r=5;r<=56&&r<=Math.abs(end-start);r++){
        const heel=d(v+sign*r)
        if(Math.abs(axis(heel)-parent(heel))<1.8)continue
        points.push({toe,heel,main:parent,branch:axis})
        break
      }
    }
    return axis
  }
  // North arrival roads. Ways 311725634/704/682, 311725638, 311725635
  // and 311725684 share a ladder at the Gaebong end.
  const lead=add([[-560,14.8],[-518,10.9],[-495,10.3],[-434,10.2],[-326,10.7],
    [-266,18.8],[73,19.1],[185,18.6],[216,17.3],[258,north]])
  const fan=add([[-495,lead],[-434,16],[-393,21.4],[-354,26.1],[-305,31.8],
    [62,33.1],[113,28.4],[181,28.1],[236,34],[257,34.8],[275,33.1]],true)
  const second=add([[-393,fan],[-305,23.1],[91,23.8],[151,24],[184,23.6],[269,21.1],[348,16.2]],true)
  add([[-354,fan],[-305,27.4],[59,28.3],[91,second]])
  // Equipment sidings and stub roads 311725685/690/691/636.
  add([[62,fan],[94,32.6],[135,33],[218,36.6]],true)
  const storage=add([[181,fan],[230,28],[269,26.4],[348,20]],true)
  const equipment=add([[-542,lead],[-512,18.7],[-383,30.8],[-335,35.3],[-183,36.5]],true)
  add([[-560,30.8],[-528,34.1],[-475,39.6],[-421,40.5]],true)
  // 311725649, 315014317, 311725662/682/651. Both ends are connections.
  add([[-518,lead],[-481,north]],false,false)
  add([[-366,north],[-326,lead]],false,false)
  add([[73,lead],[123,second]],false,false)
  add([[151,second],[216,lead]],false,false)
  add([[184,second],[230,storage]],false,false)

  // South freight and equipment roads 152975065, 311725707 and
  // 311725694. The west tail meets the Gyeonggi Chemical lead (311725672).
  const freight=add([[-560,-14.1],[-458,-13.8],[-286,-13.4],[-259,-14.2],[-217,-19.3],
    [-122,-20],[185,-19.5],[238,-19.7],[273,-18.9],[305,-16],[366,-11.6]])
  const loop=add([[-217,freight],[-195,-22.2],[-171,-26.1],[-123,-29],[185,-29.5],
    [223,-28.7],[278,-20.6],[305,freight]])
  add([[-195,loop],[-171,-23.9],[-122,-24.5],[185,-24.3],[236,-24.1],[278,loop]])
  add([[-308,south],[-259,freight]],false,false)
  add([[185,freight],[252,south]],false,false)
  add([[316,south],[365,freight]],false,false)
  // Staging strip in the wide gap before the north ladder forks.
  const staging:Axis=q=>(fan(q)+equipment(q))*.5
  return {roads,points,staging}
}

const plans=new WeakMap<Course,ReturnType<typeof layout>>()
function planOf(c:Course,st:Platform){
  if(!plans.has(c))plans.set(c,layout(c,st))
  return plans.get(c)!
}
/** The yard's own roads at d, as far as the blades of their points. */
export function oryuAxes(c:Course,d:number){
  const st=oryu(c)
  if(!st||!oryuSection(c,d))return []
  return planOf(c,st).roads.filter(r=>r.start<=d&&d<=r.end).map(r=>r.axis(d))
}
export function oryuYard(b:Batch,a:number,z:number){
  const c=b.course,st=oryu(c)
  if(!st)return
  const left=st.d+from*c.dir,right=st.d+to*c.dir
  a=Math.max(a,Math.min(left,right))
  z=Math.min(z,Math.max(left,right))
  if(a>=z)return
  const {roads,points,staging}=planOf(c,st)
  const stone=ballast(b.kit),g=railCentre(c.line.train.gauge)
  const shoulder=(d:number,sign:number)=>{
    const live=through(c,d)
    let outer=Math.max(...live.map(x=>x*sign))
    // Leave a short apron behind the buffer stop, then taper the bank
    // back to its neighbour instead of dropping its full width in one step.
    for(const r of roads){
      const q=Math.max(r.start,Math.min(r.end,d)),past=(d-q)*c.dir
      if(q===d||r.stop&&past>0&&past<35)
        outer=Math.max(outer,r.axis(q)*sign-Math.max(0,past-2)*.8)
    }
    return outer+3.2
  }
  // One formation under both ladders. Outside tracks have a weathered
  // shoulder, and a thin ballast layer avoids steps through the turnouts.
  const width=(d:number)=>shoulder(d,-1)+shoulder(d,1)
  const span=width((a+z)/2)
  b.sweep(stone,a,z,[[-3,-12],[0,-.5],[span,-.5],[span+3,-12]],0xa69d8b,1.7,2,
    d=>-shoulder(d,-1),undefined,false,d=>width(d)/span)
  // Short freight containers on concrete pads. Own each by its centre
  // so streaming boundaries never split a box or repeat its fittings.
  for(const [u,color] of [[-466,0x904d39],[-459,0x416368],[-445,0x526c86],[-438,0xb4a991],[-431,0x904d39]]){
    const d=st.d+u*c.dir
    if(d<a||d>=z)continue
    const x=staging(d),yaw=-Math.atan((staging(d+3)-staging(d-3))/6)
    b.box('base',d,x,-.44,3.1,.18,6.65,0x88847b,yaw)
    b.box('paint',d,x,.94,2.44,2.58,6.06,color,yaw)
    b.box('steel',d,x,2.25,2.48,.08,6.1,0xb5b2a6,yaw)
    for(const offset of [-2.96,-1.48,0,1.48,2.96]){
      b.box('steel',d+offset*Math.cos(yaw),x-offset*Math.sin(yaw),.94,2.51,2.56,.1,color,yaw)
    }
  }
  for(const [index,{start,end,axis,stop,ties}] of roads.entries()){
    const lo=Math.max(a,start),hi=Math.min(z,end)
    if(lo>=hi)continue
    const bed=ties?-.28:-.294
    b.sweep(stone,lo,hi,[[-1.94,-.5,.57],[-1.29,bed],[1.29,bed],[1.94,-.5,.57]],
      0xb4a692,1.6,2,axis)
    for(const s of [-1,1]){
      const q=g*s
      b.sweep('steel',lo,hi,[[q-.071,-.156],[q-.014,-.117],[q-.014,-.041],[q-.034,-.03],
        [q+.034,-.03],[q+.014,-.041],[q+.014,-.117],[q+.071,-.156]],0x78523d,1,1.7,axis)
      b.sweep('steel',lo,hi,[[q-.034,-.031],[q-.033,0],[q+.033,0],[q+.034,-.031]],0xb59c84,1,1.7,axis)
    }
    for(let j=Math.ceil(lo/.69);j*.69<hi;j++){
      const d=j*.69,x=axis(d)
      // At a turnout the parent track already has a tie. Extend its
      // exposed end under the diverging rail until two full ties fit.
      let delta=Infinity
      for(const p of through(c,d))if(Math.abs(x-p)<Math.abs(delta))delta=x-p
      for(let k=0;k<index;k++){
        const r=roads[k]
        if(r.start>d||r.end<d)continue
        const diff=x-r.axis(d)
        if(Math.abs(diff)<Math.abs(delta))delta=diff
      }
      if(Math.abs(delta)<2.41){
        if(Math.abs(delta)>.18)b.box('sleeper',d,x+Math.sign(delta)*1.205-delta*.5,-.227,
          Math.abs(delta),.14,.23,0x8c7f70)
        continue
      }
      const yaw=-Math.atan((axis(d+.3)-axis(d-.3))/.6)
      b.box('sleeper',d,x,-.224,2.41,.134,.234,j%9===0?0x807164:0x9d8e80,yaw)
    }
    const tip=c.dir===1?end:start
    if(stop&&a<=tip&&tip<z){
      const x=axis(tip)
      for(const side of [-1,1]){
        b.box('steel',tip,x+side*g,.4,.16,.94,.18,0x634939)
        b.box('steel',tip-c.dir*.54,x+side*g,.36,.145,.14,1.32,0x77523e,0,c.dir*.57)
      }
      b.box('base',tip,x,.81,2.33,.24,.24,0x45433f)
      for(const k of [-2,0,2])b.box('paint',tip,x+.45*k,.81,.4,.247,.253,0xeaad36)
    }
  }
  for(const p of points)if(p.toe>=a&&p.toe<z)junction(b,p.toe,p.heel,p.main,p.branch)
  supports(a,z,d=>{
    if(Math.abs(d-st.d)<=st.half)return
    const live=through(c,d)
    const tracks=roads.filter(r=>r.start<=d&&d<r.end).map(r=>r.axis(d))
    support(b,d,live,Math.min(...live,...tracks)-2.56,Math.max(...live,...tracks)+2.56)
  })
}
