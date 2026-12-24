import type {Object3D,Scene} from 'three'
import type {Course,Frame} from '../course.ts'
import {jungnangFork} from '../seoul/track-spacing.ts'
import type {Simulation} from '../simulation.ts'
import type {IntercityKind,makeIntercity} from '../train/intercity.ts'
import {hanLayout} from './han.ts'
import {gapAt,sidingAt} from './way.ts'
import {suwonMain} from './wide-yards.ts'
import {gwangmyeongLayout} from './gwangmyeong.ts'
import {yongsanCars,yongsanTraffic,type YongsanPassage} from './yongsan-traffic.ts'
import {yeongdeungpoAxis} from './yeongdeungpo.ts'

type Model=ReturnType<typeof makeIntercity>
type Row={number:string,type:string,line:string,days:string,stops:[string,number][]}
type Call={at:number,time:number,pass?:boolean}
type Path={number:string,kind:IntercityKind,days:string,calls:Call[],forward:number,viaGm:boolean,stopGm:boolean}
type Route=Path|YongsanPassage
type Pose={i:number,p:Frame,q:Frame}
const kinds:Record<string,IntercityKind>={'KTX':'ktx','KTX-산천':'sancheon','KTX-이음':'eum','KTX-청룡':'cheongryong','무궁화호':'mugunghwa','ITX-새마을':'itx'}
const daySeconds=86400
const weekday=(day:number)=>((day-1)%7+7)%7+1

// The subway timetable offers weekday / holiday only. Use Monday and
// Sunday respectively. Free runs use the calendar date of the KST clock.
export function intercityClock(sim:Pick<Simulation,'plan'|'serviceTime'|'environmentStart'|'elapsed'>){
  const service=sim.plan.service
  const time=service?sim.serviceTime:sim.environmentStart/1000+32400+sim.elapsed
  const day=Math.floor(time/daySeconds)
  return {day:weekday(day+(service?service.day===1?7:1:4)),time:time-day*daySeconds}
}

function terminal(c:Course){
  const gm=c.line.code==='K1G'&&c.stations.find(s=>s.stop.name==='광명')
  return gm?gwangmyeongLayout(gm.d,c.dir):undefined
}

// Relative distances in the game, measured on K1S from Yongsan. A shorter
// branch may need an off-route time anchor to locate a train BEFORE the fork.
// Such anchors never grant permission to render on the diverging branch.
const offsets:Record<string,number>={서울역:-3149,용산:0,영등포:5939,안양:20809,수원:38495,오산:53550,평택:71794,천안:93283,광명:18933}
const southern=new Set(['경부선','호남선','전라선','장항선','경전선','동해선'])
const east=new Set(['중앙선','강릉선'])
const supported=(key:string)=>key.startsWith('K1')||key==='Kc'||key==='Kf'||key==='Kh'

export function intercityPaths(c:Course,rows:Row[]){
  const key=c.line.code,one=key.startsWith('K1')
  const positions=new Map(c.stations.map(s=>[s.stop.name,s.d]))
  // The Kf platform lies on a different branch. Retain Kc's timing
  // reference for Sangbong, about 816 m east of Jungnang in both directions.
  // This anchor does not permit rendering beyond the Gyeongchun fork.
  if(key==='Kf')positions.set('상봉',positions.get('중랑')!+815.6*c.dir)
  if(one){
    const origin=positions.get('용산')??positions.get('영등포')!-offsets.영등포*c.dir
    for(const [station,offset] of Object.entries(offsets))if(!positions.has(station))positions.set(station,origin+offset*c.dir)
    const gm=terminal(c)
    if(gm)positions.set('광명',gm.center)
  }
  const corridors=one?southern:key==='Kh'?new Set(['중부내륙선']):east
  const paths:Path[]=[]
  if(!supported(key))return paths
  for(const row of rows){
    const {number,line,days,stops}=row,kind=kinds[row.type]
    if(!kind||!corridors.has(line))continue
    const names=new Set(stops.map(([name])=>name))
    if(one&&(names.has('수서')||names.has('동탄')))continue
    const stopGm=names.has('광명')
    const viaGm=stopGm||one&&row.type.startsWith('KTX')&&!names.has('수원')&&
      ['천안아산','오송','대전','익산','공주','서대전'].some(station=>names.has(station))
    const calls:Call[]=[]
    for(const [name,time] of stops){
      // Seoul–Cheongnyangni and the Gyeongchun fork are outside the
      // mapped Jungang corridor. Gyeonggang trains leave it at Bubal.
      if(!one&&key!=='Kh'&&['용산','행신','서울역'].includes(name))continue
      const at=positions.get(name)
      if(at!==undefined)calls.push({at,time})
    }
    if(viaGm&&!stopGm&&calls.length){
      // A through KTX has no call here. Estimate its pass from the nearest
      // Seoul-area call and the modelled distance at 90 km/h.
      const anchor=calls.reduce((a,b)=>(a.at-b.at)*c.dir>0?a:b)
      const gm=positions.get('광명')!
      const down=stops[0][1]===calls[0].time||stops[0][0]==='행신'
      const pass={at:gm,time:anchor.time+(gm-anchor.at)*c.dir*(down?1:-1)/25,pass:true}
      if(down)calls.push(pass)
      else calls.unshift(pass)
    }
    if(calls.length<2)continue
    const forward=Math.sign(calls[1].at-calls[0].at)
    if(!forward||calls.some((q,i)=>i&&((q.at-calls[i-1].at)*forward<=0||q.time<=calls[i-1].time)))continue
    paths.push({number,kind,days,calls,forward,viaGm,stopGm})
  }
  return paths
}

// The published calls give one timestamp per stop. Approximate a short
// dwell around it and join stops with constant acceleration / cruise / brake.
// Extend just beyond each end so the tail can clear the platform.
export function intercityPosition(path:Pick<Path,'calls'|'forward'>,time:number){
  const {calls,forward}=path
  const first=calls[0],last=calls.at(-1)!
  if(time<first.time-80||time>last.time+80)return
  if(time<=first.time||time>=last.time){
    const end=time<=first.time?first:last
    const dt=time-end.time
    const moving=Math.max(0,Math.abs(dt)-15)
    return end.at+forward*(end.pass?25*dt:Math.sign(dt)*.32*moving*moving)
  }
  const i=calls.findIndex(call=>time<=call.time)
  const a=calls[i-1],b=calls[i]
  const dwell=Math.min(15,(b.time-a.time)/6)
  const start=a.time+(a.pass?0:dwell),end=b.time-(b.pass?0:dwell)
  if(time<=start)return a.at
  if(time>=end)return b.at
  const ramp=Math.min(40,(end-start)*.4)
  const rise=a.pass?0:ramp,fall=b.pass?0:ramp
  const duration=end-start-(rise+fall)/2
  const t=time-start,u=end-time
  const progress=t<rise?t*t/(2*rise):u<fall?duration-u*u/(2*fall):t-rise/2
  return a.at+(b.at-a.at)*progress/duration
}

function positionOnDay(path:Route,day:number,time:number){
  const previousDay=time<path.calls[0].time-80
  if(path.days.includes(String(weekday(day-Number(previousDay)))))
    return intercityPosition(path,time+(previousDay?daySeconds:0))
}

// The Jungang and Gyeongchun routes overlap through Jungnang. Beyond the
// Mangwoo-line crossover (OSM 404546101), a KTX cannot follow the Kf player
// north to the Gyeongchun platforms. Distances increase towards Mangwoo.
type Corridor={west:number,east:number}
const jungangSections=new WeakMap<Course,Corridor>()
function jungang(c:Course){
  if(c.line.code!=='Kc'&&c.line.code!=='Kf')return
  let road=jungangSections.get(c)
  if(!road){
    const at=(code:string)=>c.stations.find(s=>s.stop.code===code)!.d*c.dir
    // Trains share the mains from Cheongnyangni. They come and go halfway,
    // out of sight of both platforms, not beside the one at Hoegi.
    road={west:(at('K117')+at('K118'))/2,east:c.line.code==='Kf'?at('K119')+jungnangFork:at('K121')}
    jungangSections.set(c,road)
  }
  return road
}

export function intercityAxis(c:Course,path:Path,d:number){
  const down=path.forward*c.dir>0
  const han=hanLayout(c,d)
  if(han){
    // A Gyeongbu express player may already be on the main pair.
    if(han.pair===4)return
    const x=han.positions[down?4:5]
    if(Math.min(Math.abs(x),Math.abs(x-han.gap),Math.abs(han.positions[4]-han.positions[5]))<3.6)return
    return x
  }
  const station=c.nearest(d)
  if(station.stop.code==='139'&&c.line.code.startsWith('K1')&&Math.abs(d-station.d)<475){
    const x=yeongdeungpoAxis(c,station,d,down)
    if(Math.min(Math.abs(x),Math.abs(x-gapAt(c,d)))<3.6)return
    return x
  }
  if(station.stop.name==='광명'&&c.line.code==='K1G'){
    if(!path.viaGm)return
    const gm=gwangmyeongLayout(station.d,c.dir)
    if(d<gm.start||d>gm.end)return
    return gm.tracks[path.stopGm?(down?2:5):(down?3:4)]
  }
  if(c.tunnel(d))return
  const road=jungang(c)
  if(road){
    const at=d*c.dir
    if(c.line.code==='Kf'&&at>road.east)return
    if(at>=road.west&&at<=road.east){
      // The two through roads continue across the points. Running out
      // of siding is not the end of the physical route.
      const x=station.siding==='through'||station.siding==='outer'?sidingAt(c,d):0
      return path.forward>0?x:gapAt(c,d)-x
    }
  }
  if(station.stop.code==='P155'&&c.line.code.startsWith('K1'))return suwonMain(c,station,d,down)
  if(!station.siding)return
  const code=station.stop.code
  if(c.line.code.startsWith('K1')){
    // Never continue a southbound train onto the Incheon or Seodongtan spur.
    if(!/^P1(4[2-9]|[56]\d|7\d)$/.test(code)||path.viaGm&&Number(code.slice(1))>144)return
    // The Gunpo outer road and Dangjeong inner road switch sides at the
    // midpoint. No continuous third track is modelled through this throat.
    const next=c.stations[station.index+(d>station.d?1:-1)]
    if(next?.parallel&&(station.siding==='flank'||next.siding==='flank')&&
      Math.abs(d-(station.d+next.d)/2)<220)return
  }
  const x=sidingAt(c,d),gap=gapAt(c,d)
  if(Math.min(Math.abs(x),Math.abs(gap-x),Math.abs(gap-2*x))<3.6)return
  return path.forward>0?x:gap-x
}

// Reserve the whole formation before adding any cars. Through trains can
// pass a local on its platform road but cannot occupy the same track after
// the merge. Test the visible opposing train too, including free-run traffic.
function clearFormation(c:Course,path:Path,at:number,half:number,sim:Simulation,opposing:readonly Object3D[]){
  const count=Math.ceil(2*half/4)
  let previous:number|undefined
  for(let i=0;i<=count;i++){
    const d=at-half+2*half*i/count
    const x=intercityAxis(c,path,d)
    if(x===undefined||previous!==undefined&&Math.abs(x-previous)>1.5)return false
    previous=x
    if(Math.abs(x)<3.6&&Math.abs(d-sim.position)<c.halfTrain+6)return false
    if(opposing.length&&Math.abs(x-gapAt(c,d))<3.6){
      const p=c.place(d,x*c.layoutSign(d))
      if(opposing.some(car=>car.visible&&Math.hypot(p.x-car.position.x,p.z-car.position.z)<c.lengthOfCar/2+6))return false
    }
  }
  return true
}

export class IntercityTraffic {
  private scene:Scene
  private course:Course
  private paths:Path[]=[]
  private train?:typeof import('../train/intercity.ts')
  private crossing?:ReturnType<typeof yongsanTraffic>
  private models=new Map<Route,Model>()
  get activeTrains(){return this.models.values()}
  private closed=false
  constructor(scene:Scene,course:Course){
    this.scene=scene;this.course=course
  }
  async open(){
    if(!supported(this.course.line.code))return
    const [train,{default:rows}]=await Promise.all([
      import('../train/intercity.ts'),
      // Vite serves JSON imports as JS modules. Native Node tests need
      // a JSON import attribute, which Chrome rejects on the JS response.
      typeof window==='undefined'?import('../../native/metal/src/port/data/intercity-data.json',{with:{type:'json'}}):
        import('../../native/metal/src/port/data/intercity-data.json')
    ])
    if(this.closed)return
    this.train=train
    this.paths=intercityPaths(this.course,rows as Row[])
    this.crossing=yongsanTraffic(this.course,rows as Row[])
  }
  private place(path:Route,poses:Pose[]){
    let train=this.models.get(path)
    if(!train){
      train=this.train!.makeIntercity(path.kind)
      this.models.set(path,train)
      for(const car of train.cars)this.scene.add(car)
    }
    for(const car of train.cars)car.visible=false
    for(const {i,p,q} of poses){
      const car=train.cars[i]
      car.visible=true
      car.position.set((p.x+q.x)/2,(p.y+q.y)/2,(p.z+q.z)/2)
      car.rotation.set(Math.atan2(q.y-p.y,Math.hypot(q.x-p.x,q.z-p.z)),
        Math.atan2(p.x-q.x,p.z-q.z),path.forward*(p.roll+q.roll)/2,'YXZ')
    }
  }
  update(sim:Simulation,opposing:readonly Object3D[]=[]){
    if(this.closed||!this.train)return
    const c=this.course,{day,time}=intercityClock(sim)
    const active=new Set<Route>()
    const occupied:{center:number,half:number,forward:number}[]=[]
    for(const path of this.paths){
      const at=positionOnDay(path,day,time)
      if(at===undefined||at<sim.position-440||at>sim.position+850)continue
      const lengths=this.train.intercityLengths(path.kind)
      const half=lengths.reduce((a,b)=>a+b,0)/2
      // Coupled services can appear under two numbers in the published
      // timetable. Also prevent interpolated trains on one road overlapping.
      if(occupied.some(p=>p.forward===path.forward&&Math.abs(p.center-at)<p.half+half+20))continue
      const road=jungang(c)
      const whole=road&&at*c.dir+half>=road.west&&at*c.dir-half<=road.east
      if(whole&&(at<sim.position-c.halfTrain-90||at>sim.position+c.halfTrain+600||
        !clearFormation(c,path,at,half,sim,opposing)))continue
      const poses:Pose[]=[]
      let remaining=half
      for(const [i,length] of lengths.entries()){
        const center=at+path.forward*(remaining-length/2)
        remaining-=length
        if(!whole&&(center<sim.position-c.halfTrain-(c.line.code==='K1G'?300:90)||center>sim.position+c.halfTrain+(c.tunnel(center)?310:600)))continue
        const span=length*.35*path.forward
        const a=intercityAxis(c,path,center-span),b=intercityAxis(c,path,center+span)
        if(a===undefined||b===undefined||Math.abs(a-b)>3.5)continue
        const s=c.nearest(center),pass=c.track.service?.times[s.i]
        if(path.forward>0&&pass?.[3]&&pass[5]&&sim.serviceTime>=pass[3]-26&&sim.serviceTime<=pass[5]+26)continue
        const p=c.place(center-span,a*c.layoutSign(center-span))
        const q=c.place(center+span,b*c.layoutSign(center+span))
        poses.push({i,p,q})
      }
      if(!poses.length||whole&&poses.length!==lengths.length)continue
      this.place(path,poses)
      active.add(path)
      occupied.push({center:at,half,forward:path.forward})
    }
    const bridge=this.crossing
    if(bridge&&sim.position>=bridge.rail.from&&sim.position<=bridge.rail.to){
      for(const path of bridge.paths){
        const at=positionOnDay(path,day,time)
        if(at===undefined||at<bridge.rail.start||at>bridge.rail.end)continue
        const lengths=this.train.intercityLengths(path.kind)
        // The bridge is streamed in the same sections as the player's rails.
        // Do not let an entire train appear beyond the last loaded deck.
        const half=lengths.reduce((a,b)=>a+b,0)/2
        const center=bridge.rail.yongsan+c.dir*at
        const back=Math.max(bridge.rail.from,sim.position-c.halfTrain-105)
        const front=Math.min(bridge.rail.to,sim.position+c.halfTrain+(c.tunnel(sim.position)?330:620))
        if(center-half<back||center+half>front)continue
        const poses=yongsanCars(bridge.rail,path,at,lengths)
        if(!poses)continue
        this.place(path,poses)
        active.add(path)
        break // both directions share the single physical alignment
      }
    }
    for(const [path,train] of this.models)if(!active.has(path)){
      train.dispose()
      this.models.delete(path)
    }
  }
  dispose(){
    this.closed=true
    for(const train of this.models.values())train.dispose()
    this.models.clear()
    this.paths=[]
    this.crossing=undefined
  }
}
