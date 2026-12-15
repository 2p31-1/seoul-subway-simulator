import type {TrafficLane} from './road-traffic.ts'
import type {RoadVehicle} from './road-models.ts'
import {getBusRoute} from './bus-routes.ts'

// Shared all-walk interval as at the Guro public health centre junction.
// These are simulation timings, not city signal-controller data.
// https://go.seoul.co.kr/news/newsView.php?id=20251128500175
export const cycle=90
export function phase(time:number){return (time%cycle+cycle)%cycle}
export function aspect(time:number,axis:number){
  const t=phase(time)-axis*31
  return t>=0&&t<25?'green':t>=25&&t<28?'amber':'red'
}
export const walkStart=63,walkEnd=88
export interface Crossing {
  x:number;y:number;z:number;dx:number;dz:number;width:number
  axis:number;forward:number;back:number;divided:boolean;grade:number;visible:{visible:boolean}
}
export function vehicleKind(lane:TrafficLane,id:number){
  let seed=Math.imul(lane.salt+lane.lane*2131+Math.imul(id,34123)+lane.sign*163,0x45d9f3b)
  seed=Math.imul(seed^(seed>>>16),0x45d9f3b)>>>0
  const r=seed%100
  // Illustrative mix, with delivery vehicles concentrated in the right lane.
  const kind:RoadVehicle=lane.bus&&r<9?(r<6?'blue':'green'):
    r>=94?'taxi':r>=64?'suv':r>=58?'van':r>=(lane.lane===0?50:56)?'truck':r>=35?'kia':'sedan'
  return {kind,seed}
}
// Bumper clearance from the model centre, shared by queue and collision tests.
export const vehicleHalf:Record<RoadVehicle,number>={
  sedan:2.46,suv:2.46,taxi:2.46,kia:2.47,truck:2.60,van:2.65,blue:5.54,green:5.54
}
type Driver={s:number;v:number;half:number;kind:RoadVehicle;seed:number;route?:string}
type Gate={stop:number;axis:number;clear:number}
type Link={lane:TrafficLane;start:number;end:number}
type Path={links:Link[];gates:Gate[];source?:Gate;drivers:Driver[];start:number;end:number;interval:number;spawn:number;speed:number}
const start=(lane:TrafficLane)=>lane.sign>0?lane.offset:-lane.offset-lane.length
function car(path:Path,id:number,s:number):Driver{
  const {kind,seed}=vehicleKind(path.links[0].lane,id)
  const vehicle:Driver={s,v:path.speed,half:vehicleHalf[kind],kind,seed}
  // Choose from stops near the actual spawn position only once. A change
  // of OSM edge, a stream update or a LOD switch must not repaint the bus.
  if(kind==='blue'||kind==='green'){
    const link=path.links.find(link=>s<link.end)??path.links.at(-1)!
    const {x,z,dx,dz,q,sign}=link.lane
    const d=sign>0?s-link.start:link.end-s
    const px=x+dx*d-dz*q,pz=z+dz*d+dx*q
    vehicle.route=getBusRoute(px,pz,kind,seed)
    if(!vehicle.route){
      const alternate=kind==='blue'?'green':'blue'
      vehicle.route=getBusRoute(px,pz,alternate,seed)
      if(vehicle.route)vehicle.kind=alternate
    }
  }
  return vehicle
}

// Signed chainage increases in the direction of travel. Reconnect the
// short OSM edges before placing a stop bar or queue on the upstream link.
function routes(tiles:Iterable<TrafficLane[]>){
  const groups=new Map<number,TrafficLane[]>()
  const crossings=new Set<Crossing>()
  for(const rows of tiles)for(const lane of rows){
    if(lane.crossing)crossings.add(lane.crossing)
    const key=lane.salt*32+lane.lane*2+Number(lane.sign<0)
    let group=groups.get(key)
    if(!group)groups.set(key,group=[])
    group.push(lane)
  }
  const paths:Path[]=[]
  for(const lanes of groups.values()){
    lanes.sort((a,b)=>start(a)-start(b))
    let path:Path|undefined
    for(const lane of lanes){
      const s=start(lane),end=s+lane.length
      const prev=path?.links.at(-1)?.lane
      if(!path||!prev||Math.abs(path.end-s)>.23||
         Math.hypot(prev.x+(lane.sign>0?prev.dx*prev.length:0)-lane.x-(lane.sign<0?lane.dx*lane.length:0),
           prev.z+(lane.sign>0?prev.dz*prev.length:0)-lane.z-(lane.sign<0?lane.dz*lane.length:0))>1){
        path={links:[],drivers:[],gates:[],start:s,end,speed:lane.speed,interval:0,spawn:0}
        paths.push(path)
      }
      path.links.push({lane,start:s,end})
      path.end=end
      if(lane.stop!==undefined){
        const stop=lane.stop*lane.sign
        const last=path.gates.at(-1)
        if(last&&stop-last.stop<38)last.clear=stop+8
        else path.gates.push({stop,axis:lane.crossing?.axis??Number(Math.abs(lane.dx)<Math.abs(lane.dz)),clear:stop+8})
      }
    }
  }
  // A route may begin inside a junction if the upstream map has a
  // different lane count. Keep its source idle while the gate is shut.
  for(const path of paths){
    path.source=path.gates.find(g=>g.stop<path.start+6&&g.clear>path.start-6)
    const {lane}=path.links[0]
    if(path.source||lane.freeway)continue
    // A change of lane count can break an OSM way in the middle of a
    // zebra (Saechang-ro, Yongsan). Project just the new source onto
    // nearby parallel crossings. Do not stop traffic on a flyover.
    const {q,dx,dz,sign}=lane
    const edge=sign>0?0:lane.length
    const t=edge+q*(sign>0?Math.tan(lane.entry*.5):-Math.tan(lane.exit*.5))
    const x=lane.x+t*dx-q*dz,z=lane.z+t*dz+q*dx
    const y=sign>0?lane.a:lane.b
    for(const c of crossings){
      if(Math.abs(c.x-x)>26||Math.abs(c.z-z)>26||Math.abs(c.y-y)>2.6)continue
      if(Math.abs(c.dx*dx+c.dz*dz)<.88)continue
      const along=(x-c.x)*c.dx+(z-c.z)*c.dz
      const across=(z-c.z)*c.dx-(x-c.x)*c.dz
      if(Math.abs(along)>8||Math.abs(across)>c.width*.5+1.35)continue
      path.source={axis:c.axis,stop:path.start,clear:path.start+8}
      break
    }
  }
  return paths
}

function advance(path:Path,time:number,dt:number){
  const {drivers,gates,speed}=path
  // Do not admit traffic onto a link that is already full.
  const tail=drivers.at(-1)
  if(time>=path.spawn&&(!tail||tail.s-path.start>tail.half+11)
    &&(!path.source||aspect(time,path.source.axis)==='green')){
    drivers.push(car(path,Math.floor(time/path.interval),path.start))
    path.spawn=time+path.interval
  }
  let ahead:Driver|undefined,gate=gates.length-1
  for(const driver of drivers){
    const front=driver.s+driver.half
    while(gate>=0&&gates[gate].stop>=front-.01)gate--
    const next=gates[gate+1]
    const gap=ahead?ahead.s-ahead.half-front-1.86:Infinity
    let limit=Infinity
    if(next){
      const d=next.stop-front
      // Clear the whole crosswalk before entering a blocked junction.
      const blocked=ahead&&ahead.s-ahead.half<next.clear+2*driver.half+2&&ahead.v<3
      const light=aspect(time,next.axis)
      if(blocked||light==='red'||light==='amber'&&d>=driver.v*driver.v/7.6)limit=Math.max(0,d)
    }
    const follow=ahead?Math.min(Math.max(0,gap)*.79,Math.sqrt(Math.max(0,ahead.v**2+6.6*gap))):Infinity
    const target=Math.min(speed,follow,Math.sqrt(6.5*limit))
    driver.v=Math.min(target,driver.v+dt*(driver.half>4?1.48:2.28))
    driver.s+=Math.max(0,Math.min(driver.v*dt,limit,gap))
    ahead=driver
  }
  while(drivers.length&&drivers[0].s>=path.end)drivers.shift()
}

export class RoadFlow{
  private paths:Path[]=[]
  private time=NaN
  update(tiles:Iterable<TrafficLane[]>,time:number,rebuild=false){
    if(!Number.isFinite(time))return
    const reset=!(time>=this.time)||time-this.time>15
    if(rebuild||reset){
      const old=new Map<TrafficLane,Path>()
      if(!reset)for(const path of this.paths)for(const {lane} of path.links)old.set(lane,path)
      this.paths=routes(tiles)
      for(const path of this.paths){
        const lane=path.links[0].lane
        path.interval=path.gates.length?8.1+lane.lane*.27:lane.spacing/path.speed
        if(old.size){
          // A tile stream may merge two chains. Keep the vehicles from
          // both halves, not just the first link in the new chain.
          const previous=new Set<Path>()
          for(const {lane} of path.links){
            const match=old.get(lane)
            if(match)previous.add(match)
          }
          if(previous.size){
            for(const section of previous){
              for(const driver of section.drivers)if(driver.s>=path.start&&driver.s<path.end)path.drivers.push(driver)
              path.spawn=Math.max(path.spawn,section.spawn)
            }
            if(previous.size>1)path.drivers.sort((a,b)=>b.s-a.s)
            continue
          }
        }
        const warm=path.gates.length||path.source?41:0
        const spacing=path.interval*path.speed
        const offset=((lane.phase+(time-warm)*path.speed)%spacing+spacing)%spacing
        for(let s=path.start+offset;s<path.end;s+=spacing){
          path.drivers.unshift(car(path,Math.round((s-time*path.speed)/spacing),s))
        }
        path.spawn=time-warm+path.interval-offset/path.speed
        for(let step=0;step<warm*4;step++)advance(path,time-warm+step*.25,.25)
      }
    }
    if(!reset&&time>this.time){
      const steps=Math.ceil((time-this.time)*10),dt=(time-this.time)/steps
      for(let i=1;i<=steps;i++)for(const path of this.paths)advance(path,this.time+dt*i,dt)
    }
    this.time=time
  }
  each(visit:(lane:TrafficLane,t:number,kind:RoadVehicle,seed:number,braking:boolean,route?:string)=>void){
    for(const {drivers,links,speed} of this.paths){
      let i=links.length-1
      for(const car of drivers){
        while(i&&links[i].start>car.s)i--
        const {lane,start}=links[i]
        const t=Math.max(0,Math.min(1,(car.s-start)/lane.length))
        visit(lane,lane.sign>0?t:1-t,car.kind,car.seed,car.v<speed*.64,car.route)
      }
    }
  }
}
