import * as T from 'three'
import {type Course} from '../course.ts'
import {clamp,position,segment,mix,type Vehicle} from '../lines.ts'
import {makeTrain,type Train} from '../train/index.ts'
import {counterpart} from '../seoul/service.ts'
import {sharedRoute} from '../seoul/track-spacing.ts'
import {sidingAt,gapAt,isTube} from './way.ts'
import {guilAxis,guilLimits} from './guil.ts'
import {guroTraffic} from './guro-junction.ts'
import {guroLayout} from './guro-yard.ts'

// Snapshot the opposite-direction service spacing once at boarding. Traffic
// proceeds on the same local simulation clock as the player, including pause
// and fast-forward. Only the nearest visible consist gets a 3D model.
type PathRun={at:number;v:number;target:number;dwell:number;calls:number[];id:string;elapsed:number}
export class Traffic {
  private c:Course
  private guil:ReturnType<typeof guilLimits>
  private inner=new WeakSet<object>()
  private other:Train
  private trains:PathRun[]=[]
  private beam=new T.SpotLight(0xfff3d8,0,96,.42,.8,1.42)
  private passing?:Train
  private previous=0
  private scene:T.Scene
  private trajectory?:PathRun
  private disposed=false
  get cars(){return this.other.cars}
  get passingCars(){return this.passing?.cars}
  get light(){return this.beam}
  distance=Infinity
  constructor(scene:T.Scene,c:Course,start:number,vehicles:Vehicle[]=[],now=0){
    this.scene=scene;this.c=c
    this.guil=guilLimits(c)
    if(this.guil){
      const guro=this.guil.entry-c.dir*1100
      for(const {calls,reverse,express} of c.track.service?.signalTrains??[]){
        if(!reverse)continue
        // Guro short workings call at Guil on the express pair.
        if(express||(c.dir>0?calls.at(-1):calls[0])?.[0]===guro)this.inner.add(calls)
      }
    }
    const line=c.line
    const tt=vehicles.filter(v=>v.line===line.code&&v.dir!==c.dir&&v.from!==v.destinationIndex)
    for(const v of tt){
      const from=c.travelIndex(v.from),to=v.to===null?from:c.travelIndex(v.to)
      if(to>from||from===0||!c.stations[from]||!c.stations[to])continue
      const chainage=position(v,line,Math.min(16,Math.max(0,(Date.now()-now)*.001)))
      const stop=c.stations[from]
      const progress=v.to===null?0:(chainage-stop.stop.d)/(c.stations[to].stop.d-stop.stop.d)
      const s=mix(stop.d,c.stations[to].d,progress)
      const calls=v.stopIndices?.map(index=>c.travelIndex(index)).filter(i=>i<from).sort((a,b)=>b-a)??[]
      const target=calls[0]??from-1
      const speed=v.to===null?0:Math.min(c.line.max*.245,Math.sqrt(1.35*Math.max(0,s-c.stations[target].d)))
      this.trains.push({at:s,v:speed,target,dwell:v.to===null?11:0,calls,id:v.id,elapsed:0})
    }
    // A self-contained free run has its own counter service, including at
    // night when there are no trains on the real-world map.
    if(!this.trains.length&&!c.track.service){
      for(let s=Math.min(c.length,start+775);s<=c.length;s+=2550){
        if(sharedRoute(c,s,c.halfTrain+122))continue
        const target=segment(c.stations,s,z=>z.d)
        this.trains.push({at:s,v:s===c.length?0:12,target,dwell:s===c.length?8:0,calls:[],id:'local'+s,elapsed:0})
      }
    }
    this.other=this.buildTrain()
    scene.add(this.beam,this.beam.target)
  }
  private buildTrain(){
    const line=this.c.line, reverse=this.c.stations.slice().reverse().map(s=>s.stop)
    const run={calls:reverse,type:line.code.startsWith('K')?'일반':'各駅停車',lowDetail:true}
    const train=makeTrain(line.code,reverse.at(-1)!.name,'34',line.stops,run)
    for(const car of train.cars){car.visible=false;this.scene.add(car)}
    return train
  }
  refreshIdentity(){
    this.other.dispose()
    this.other=this.buildTrain()
  }
  private step(dt:number){
    const c=this.c
    for(const run of this.trains){
      if(run.target<0||run.dwell>0){
        run.dwell-=dt
        continue
      }
      const dist=run.at-c.stations[run.target].d
      const desired=Math.min(Math.sqrt(Math.max(0,dist)*1.47),c.suggested(run.at)/3.6)
      const a=clamp((desired-run.v)*2,-1.04,.82)
      run.v=Math.max(0,run.v+a*dt)
      run.at-=run.v*dt
      if(dist<.5){
        run.at=c.stations[run.target].d
        run.v=0;run.dwell=22
        run.target=run.calls.find(i=>i<run.target)??run.target-1
      }
    }
    this.trains=this.trains.filter(t=>t.target>=0||t.dwell>0)
  }
  private overtake(d:number,elapsed:number){
    const c=this.c,service=c.track.service!
    const station=c.nearest(d)
    const call=service.times[station.i]
    const t=service.start+elapsed
    const arrival=call?.[3],departure=call?.[5]
    if(!station.siding||!arrival||!departure||t<arrival-26||t>departure+26||Math.abs(station.d-d)>240){
      this.passing?.cars.forEach(car=>car.visible=false)
      return
    }
    if(!this.passing){
      const stops=c.stations.map(s=>s.stop)
      this.passing=makeTrain(c.line.code,stops.at(-1)!.name,call[4]!,c.line.stops,{lowDetail:true,calls:stops,type:'급행'})
      for(const car of this.passing.cars)this.scene.add(car)
    }
    const dt=t<arrival?t-arrival:Math.max(0,t-departure)
    const stop=departure>arrival
    const speed=stop?Math.min(16,Math.abs(dt)*.88):18
    const distance=stop?Math.sign(dt)*(speed*speed/1.76+16*Math.max(0,Math.abs(dt)-16/.88)):dt*speed
    const center=station.d+distance
    const point=(p:number)=>{
      const g=this.guil
      if(g&&p>=g.a&&p<=g.b){
        const q=guilAxis(c,g,p,c.dir>0?1:2)
        return c.place(p,q.x*c.layoutSign(p),q.y)
      }
      return c.place(p,sidingAt(c,p)*c.layoutSign(p))
    }
    this.passing.cars.forEach((car,i)=>{
      const at=center+c.halfTrain-(i+.5)*c.lengthOfCar
      car.visible=Math.abs(at-station.d)<station.half+150
      if(!car.visible)return
      const pos=point(at),a=point(at-4),b=point(at+4)
      car.position.set(pos.x,pos.y,pos.z)
      car.rotation.set(pos.pitch,Math.atan2(a.x-b.x,a.z-b.z),c.frame(at).roll,'YXZ')
    })
    const door=station.side>0?clamp(Math.min(t-arrival,departure-t)/2,0,1):0
    this.passing.update(speed*3.6,0,c.doorSide(station)>0?door:0,c.doorSide(station)<0?door:0,
      elapsed,station.stop.name,!dt,c.limit(center))
  }
  update(d:number,elapsed:number){
    if(this.disposed)return
    const c=this.c
    let dt=Math.max(0,elapsed-this.previous)
    this.previous=elapsed
    while(dt>.0001){const chunk=Math.min(.2,dt);this.step(chunk);dt-=chunk}
    const cars=this.other.cars
    if(this.trajectory&&this.trajectory.at<d-c.halfTrain*2-45)this.trajectory=undefined
    if(!this.trajectory||!this.trains.includes(this.trajectory)){
      this.trajectory=this.trains.filter(t=>t.at>d-c.halfTrain*2-45).sort((a,b)=>Math.abs(a.at-d)-Math.abs(b.at-d))[0]
    }
    let run:Pick<PathRun,'at'|'v'|'dwell'>|undefined=this.trajectory
    let inner=false
    const service=c.track.service
    if(service){
      this.overtake(d,elapsed)
      for(const calls of service.opposing){
        const other=counterpart(calls,service.start+elapsed)
        if(other&&(!run||Math.abs(other.at-d)<Math.abs(run.at-d))){
          run=other
          inner=this.inner.has(calls)
        }
      }
    }
    this.beam.intensity=0;this.distance=Infinity
    // The same single-track block cannot contain the player and a phantom
    // opposing train. Only show a crossing on separated station roads.
    if(!run||Math.abs(run.at-d)>480||sharedRoute(c,run.at,c.halfTrain+96)){
      for(const car of cars)car.visible=false
      return
    }
    const ortho=(p:number)=>{
      const g=this.guil
      if(g){
        if(p>=g.a&&p<=g.b){
          const q=guilAxis(c,g,p,c.dir>0?(inner?2:3):(inner?1:0))
          return c.place(p,q.x*c.layoutSign(p),q.y)
        }
        const junction=guroTraffic(c,p,inner)
        if(junction)return junction
        const yard=guroLayout(c,p)
        if(yard)return c.place(p,yard.positions[c.dir>0?(inner?5:1):(inner?7:3)]*c.layoutSign(p))
        const s=c.nearest(p)
        if((s.d-g.st.d)*c.dir>0&&s.parallel&&s.siding){
          const express=s.siding==='inner'||s.siding==='bypass'
          if(inner!==express)return c.place(p,(gapAt(c,p)-sidingAt(c,p))*c.layoutSign(p))
        }
      }
      return c.place(p,gapAt(c,p)*c.layoutSign(p))
    }
    let seen=false
    for(let i=0;i<cars.length;i++){
      const car=cars[i],center=run.at-c.halfTrain+this.other.length*(i+.5)
      const station=c.nearest(center)
      const separate=c.tunnel(center)&&isTube(c,center)&&(station.layout==='stacked'||Math.abs(station.d-center)>station.half+3)
      car.visible=!separate&&center<d+355+c.halfTrain&&center>d-180
      if(!car.visible)continue
      seen=true
      const p=ortho(center),a=ortho(center-6),b=ortho(center+6)
      car.position.set(p.x,p.y,p.z)
      const pitch=this.guil?Math.atan2(b.y-a.y,Math.hypot(b.x-a.x,b.z-a.z)):c.frame(center).pitch
      car.rotation.set(-pitch,Math.atan2(b.x-a.x,b.z-a.z),-c.frame(center).roll,'YXZ')
    }
    if(!seen)return
    this.distance=Math.abs(run.at-d)
    const nearest=c.nearest(run.at)
    const side=c.doorSide(nearest),door=clamp(Math.min(run.dwell-1,21-run.dwell)/1.9,0,1)
    this.other.update(run.v*3.6,0,side<0?door:0,side>0?door:0,elapsed,nearest.stop.name,run.dwell>0,c.limit(run.at))
    if(cars[0].visible){
      const head=run.at-c.halfTrain
      const p=ortho(head-.4),q=ortho(head-35)
      this.beam.position.set(p.x,p.y+2.34,p.z)
      this.beam.target.position.set(q.x,q.y+.7,q.z)
      this.beam.intensity=c.tunnel(head)?96:5
    }
  }
  dispose(){
    this.disposed=true
    this.passing?.dispose()
    this.other.dispose();this.beam.removeFromParent();this.beam.target.removeFromParent()
  }
}
