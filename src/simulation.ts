import {dynamics} from './seoul/dynamics.ts'
import {clamp, destIndex, mix, progressAt, type Journey, type Vehicle} from './lines.ts'
import type {Course,Platform} from './course.ts'
import {changeoverSections,ChangeoverState} from './seoul/changeover.ts'
import {BrakeBlend} from './seoul/brake-blend.ts'
import {terminalSystem} from './seoul/terminal.ts'
import {bufferStop} from './scene/buffer-stop.ts'

export type Phase='open'|'closing'|'closed'|'driving'|'stopped'|'opening'|'missed'|'derailed'|'end'
export type Mode='ride'|'drive'
export type EventName='close'|'buzzer'|'lock'|'unlock'|'opened'|'depart'|'arrival'|'brake'|'miss'|'approach'|'change'|'derail'
export type Derailment={
  cause:'overspeed'|'collision'|'buffer'
  speed:number;limit:number;position:number;side:-1|1;elapsed:number;duration:number;car:number
  /** `Simulation.elapsed` when it began. */
  began?:number
  /** Blows to the train in the order they fall, from the scene. */
  impacts?:{at:number;force:number;car:number;kind:'derail'|'crash'|'break'|'fall'}[]
}
export type Result={name:string;error:number;corrected:boolean;time:number;maxSpeed:number;score:number;automatic:boolean}
export const notchLabel=(n:number)=>n===-9?'非常':n<0?'B'+(-n):n>0?'P'+n:'N'
export const smooth=(t:number)=>.5-.5*Math.cos(clamp(t,0,1)*Math.PI)
export const arrivalWindow=1.25
// Urban rail rules require a reduced speed when backing up (도시철도운전규칙
// 제49조) without a number. Operators' rules give 25 km/h on ATS lines.
export const reverseSpeed=25/3.6

/** All integration is in SI units. Longitudinal position is the middle of the formation. */
export class Simulation {
  course:Course
  plan:Journey
  mode:Mode
  phase:Phase='open'
  position=0
  speed=0
  accel=0
  notch=0
  reverser:1|0|-1=1
  headlight=true
  foglight=false
  autoDoors=false
  buzzer=0
  doors=1
  dwell=5
  environmentStart=Date.now()
  elapsed=0
  stage=0
  current:Platform
  target:Platform
  calls:Platform[]
  final:Platform
  results:Result[]=[]
  events:(name:EventName)=>void=()=>{}
  // ATO is a single-station command in the driving cab. Ride mode
  // continues to handle the entire journey, including dispatch and dwell.
  ato=false
  readonly changeover?:ChangeoverState
  readonly brakes?:BrakeBlend
  toggleRegen(){
    if(this.derailment)return
    if(!this.brakes||this.mode!=='drive')return
    this.brakes.cutOut=!this.brakes.cutOut
    this.updateBrakes(0)
  }
  private updateBrakes(dt:number){
    if(!this.brakes)return
    const emergency=this.notch===-9
    const manual=clamp(-this.notch/8,0,1)
    const assist=this.autoBraking?clamp(-this.accel*3.6/this.course.line.brake,0,1):0
    const demand=emergency?1:this.stopped?Math.max(.28,manual):Math.max(assist,manual)
    this.brakes.update(dt,demand,this.velocity,emergency,!this.changeover?.tractionBlocked)
  }
  switchPower(){
    if(this.derailment)return
    const state=this.changeover
    if(!state?.canSwitchPower)return
    state.power=state.requiredPower
    state.update(this.position,false)
    this.updateBrakes(0)
  }
  switchSignal(){
    if(this.derailment)return
    const state=this.changeover
    if(!state?.canSwitchSignal)return
    state.signal=state.requiredSignal
    state.update(this.position,false)
    this.updateBrakes(0)
  }
  get atoAvailable(){
    return /^K[256789abegjklmnp]/.test(this.plan.line.code)
  }
  get tractionReady(){
    if(this.phase==='closed'&&this.notch>0)return false
    return !this.doors&&!this.buzzer&&(this.phase==='closed'||this.phase==='driving'||this.phase==='missed')
  }
  get canDispatch(){
    return this.mode==='drive'&&this.reverser===1&&this.atoAvailable&&this.phase==='closed'&&
      this.tractionReady&&!this.notch&&!this.speed&&this.current.index<this.final.index
  }
  get atReverseBoundary(){return this.reverser===-1&&this.position<=this.reverseBoundary}
  moveReverser(direction:1|-1):boolean{
    const next=this.reverser+direction
    return (next===1||next===0||next===-1)&&this.selectReverser(next)
  }
  selectReverser(next:1|0|-1):boolean{
    // A held brake keeps a stopped train in place while the direction
    // changes. Only a power notch locks the reverser.
    if(!this.brakes||this.mode!=='drive'||this.ato||this.derailment||this.phase==='end'||
       this.speed!==0||this.notch>0||this.towing)return false
    if(next!==1&&next!==0&&next!==-1)return false
    this.reverser=next
    if(next===-1){
      // The previous departure and completed changeovers bound this leg.
      // Passing the target in reverse must not stop the train on the marker.
      if(this.phase==='closed')this.reverseBoundary=this.position
      if(this.changeover)for(const section of changeoverSections(this.course)){
        if(section.end<=this.position)this.reverseBoundary=Math.max(this.reverseBoundary,section.end)
      }
    }
    return true
  }
  operateATO(){
    if(this.ato){this.setNotch(0);return}
    if(this.canDispatch)this.ato=true
  }
  derailment?:Derailment
  derailRisk=0
  private buffer?:number
  driverAssist=false
  autoBraking=false
  overLimit=false
  distanceTravelled=0
  lastError=0
  private scheduleLoss?:Float64Array
  private announcer=false
  private legTime=0
  private maximum=0
  private sped=0
  private corrected=false
  private manual=true
  private followError=0
  private referenceHold=false
  private towing=false
  private reverseBoundary=0
  following=false
  followEnabled=true
  referenceAge=0
  constructor(course:Course,plan:Journey,mode:Mode){
    this.course=course;this.plan=plan;this.mode=mode
    // Integrate the time lost to curves and lower line speeds, plus
    // re-acceleration. This keeps long non-stop runs from coasting early
    // and arriving late after a series of slow approaches.
    if(plan.service){
      const times=this.scheduleLoss=new Float64Array(Math.ceil(course.length/10)+1)
      const cruise=plan.line.max/3.6
      let speed=cruise
      for(let i=1;i<times.length;i++){
        speed=Math.min(course.suggested(i*10)/3.6,Math.sqrt(speed*speed+12*Math.min(1,11/speed)))
        times[i]=times[i-1]+10/speed-10/cruise
      }
    }
    const stations=course.stations
    const train=plan.train
    const start=course.travelIndex(plan.start)
    const last=course.travelIndex(destIndex(plan))
    this.final=stations[last>start?last:stations.length-1]
    if(start>=this.final.index) throw new RangeError('Choose the other direction at the terminal')
    const indices=train?.stopIndices??plan.stopIndices??[]
    this.calls=stations.filter(st=>st.index>=start&&st.index<=this.final.index&&
      (st.index===start||st.index===this.final.index||!indices.length||indices.includes(st.i)))
    this.current=this.calls[0];this.target=this.calls[1]
    this.reverseBoundary=this.position=this.current.d
    if(plan.service)this.dwell=Math.max(5,(this.departureTime||0)-this.serviceTime-4.5)
    this.notch=mode==='ride'?-4:0
    this.manual=mode==='drive'
    if(train&&train.to!==null){
      const next=stations[course.travelIndex(train.to)]
      if(next&&next.d>this.position){
        this.position=mix(this.position,next.d,clamp(train.progress,0,.985))
        this.speed=Math.min(16,this.lineSpeed/3.6*.85,Math.sqrt(1.1*this.remaining),Math.sqrt(1.3*(this.position-this.current.d)))
        this.doors=0;this.phase='driving';this.notch=0
      }
    }
    if(/^K(1[SD]?|4)$/.test(plan.line.code)){
      this.changeover=new ChangeoverState(course,this.position,this.final.d,mode==='ride')
    }
    if(plan.line.code.startsWith('K')){
      this.brakes=new BrakeBlend(plan.line.train)
      if(this.final===stations.at(-1))this.buffer=bufferStop(course)
      this.updateBrakes(0)
    }
  }
  get serviceTime(){return (this.plan.service?.start??0)+this.elapsed}
  get departureTime(){return this.plan.service?.times[this.current.i]?.[2]}
  get arrivalTime(){return this.plan.service?.times[this.target.i]?.[1]}
  get velocity(){return this.speed*3.6}
  get lineSpeed(){return this.course.limit(this.position)}
  private terminalBrake=false
  get terminalSignal(){
    if(this.target!==this.final||this.final!==this.course.stations.at(-1)||this.remaining>1100)return
    const system=terminalSystem(this.course)
    if(!system)return
    const limit=this.remaining<=arrivalWindow?0:Math.min(this.derailLimit,Math.ceil(Math.sqrt(1.6*this.remaining)*3.6))
    return {system,limit,braking:this.terminalBrake}
  }
  get derailLimit(){return this.derailLimitAt(this.position)}
  derailLimitAt(position:number){
    // Match Course's local curve advisory, rounded up to the next 5 km/h.
    // Do not use the approach guide, which falls to zero before a stop.
    const curve=Math.abs(this.course.curvature(position))
    const advisory=Math.max(28,Math.sqrt(1.02/Math.max(.0001,curve))*3.6)
    return Math.min(this.course.limit(position),Math.ceil(advisory/5)*5)
  }
  get remaining(){return this.target.d-this.position}
  get stopped(){return this.phase!=='driving'&&this.phase!=='missed'&&this.phase!=='derailed'}
  get score(){return this.results.length?Math.round(this.results.reduce((a,b)=>a+b.score,0)/this.results.length):0}
  get destination(){return this.final.stop.name}
  get progress(){return clamp((this.position-this.current.d)/(this.target.d-this.current.d||1),0,1)}
  get brakingDistance(){return this.speed*this.speed/(2*this.course.line.brake/3.6)+this.speed*.45}
  get reference(){return Math.min(this.course.suggested(this.position),Math.sqrt(1.32*Math.max(0,this.remaining))*3.6)}
  get left(){return this.course.doorSide(this.current)===-1?this.doors:0}
  get right(){return this.course.doorSide(this.current)===1?this.doors:0}
  /** Adapt cruise and dwell only. No received observation may move the train
   * by itself, override a player's controls or advance to a different stop. */
  observe(vehicle:Vehicle|undefined,sourceTime:number,now:number,rate:number){
    this.following=false;this.referenceHold=false;this.followError=0
    if(!this.followEnabled||this.mode!=='ride'||rate!==1||!vehicle||vehicle.basis!=='live'||
       this.plan.train?.id!==vehicle.id||vehicle.dir!==this.course.dir||vehicle.line!==this.course.line.code||
       now-vehicle.updatedAt>120000||now-sourceTime>40000)return
    const c=this.course,a=c.stations[c.travelIndex(vehicle.from)]
    const b=vehicle.to===null?a:c.stations[c.travelIndex(vehicle.to)]
    if(!a||!b||b.index<a.index)return
    const pos=mix(a.d,b.d,progressAt(vehicle,(now-sourceTime)*.001))
    const error=pos-this.position
    if(Math.abs(error)>380)return
    this.following=true
    this.referenceAge=Math.max(0,Math.round((now-vehicle.updatedAt)/1000))
    this.followError=error
    this.referenceHold=(vehicle.to===null&&a.index===this.current.index)||pos<this.position-40
    if(this.phase==='open'&&b.index>this.current.index&&this.stage>3)this.dwell=Math.min(this.dwell,1.1)
  }
  private setStage(phase:Phase){this.phase=phase;this.stage=0}
  private nextStop(){
    return this.calls.find(s=>s.index>this.current.index)??this.final
  }
  private depart(){
    if(this.current.index>=this.final.index)return
    this.target=this.nextStop()
    this.setStage('driving');this.events('depart')
    this.corrected=false;this.sped=0;this.maximum=0
    this.announcer=false;this.legTime=this.elapsed;this.manual=this.mode==='drive'&&!this.ato
  }
  switchMode(){
    if(this.derailment||(this.reverser===-1&&this.speed>0)||(this.brakes&&this.mode==='drive'&&this.phase==='missed'))return
    this.reverser=1
    this.ato=false;this.autoBraking=false;this.derailRisk=0;this.terminalBrake=false
    this.mode=this.mode==='ride'?'drive':'ride'
    this.changeover?.update(this.position,this.mode==='ride')
    this.notch=0
    if(this.mode==='ride'){
      this.manual=false
      if(this.phase==='open')this.dwell=Math.max(2.7,(this.departureTime||0)-this.serviceTime-4.5)
    }
    this.updateBrakes(0)
    this.events('change')
  }
  setNotch(n:number){
    const missed=this.phase==='missed'&&!!this.brakes
    if(this.mode==='ride'||this.derailment||this.phase==='end')return
    if(!this.brakes&&this.phase!=='closed'&&this.phase!=='driving')return
    if(this.brakes&&n>0&&!this.tractionReady){
      // A protected stop may leave the handle in power. Reducing it toward
      // coast must never dispatch the train or queue a restart.
      if(n<this.notch)this.notch=Math.round(n)
      return
    }
    if(this.ato){this.ato=false;this.autoBraking=false}
    if(n<=0)this.towing=false
    if(n>0&&(this.reverser===0||(missed&&this.reverser!==-1)||this.atReverseBoundary))return
    if(n>0&&this.changeover?.tractionBlocked){
      if(this.reverser===1&&this.changeover.neutral&&!this.changeover.canSwitchPower&&this.speed<.04){
        this.towing=true
        this.notch=0
      }
      return
    }
    this.notch=clamp(Math.round(n),-9,5)
    if(this.phase==='closed'&&this.notch>0)this.depart()
    if(missed&&this.notch>0)this.setStage('driving')
    this.updateBrakes(0)
    if(this.notch===-9)this.events('brake')
  }
  continueAtStation(previous:Simulation){
    if(!this.brakes)return
    this.reverseBoundary=this.position=this.current.d+(previous.position-previous.current.d)
    this.autoDoors=previous.autoDoors
    if(this.mode==='drive'){
      this.notch=previous.notch
      this.reverser=previous.reverser
      this.updateBrakes(0)
    }
  }
  toggleAutoDoors(){
    if(!this.brakes||this.mode!=='drive'||this.derailment||this.phase==='end')return
    this.autoDoors=!this.autoDoors
    if(this.autoDoors&&this.phase==='open')this.dwell=Math.max(3,this.dwell)
  }
  useDoor(automatic=false){
    if(this.derailment)return
    if(this.speed>.01)return
    if(this.phase==='open'){
      if(!this.brakes||this.mode==='ride')this.notch=0
      this.setStage('closing');this.events('close')
    }else if(this.phase==='closed'||this.phase==='stopped'){
      this.ato=false
      if(!automatic)this.autoDoors=false
      this.buzzer=0
      this.setStage('opening');this.events('unlock')
    }
  }
  recover(){
    if(this.brakes)return
    if(this.phase==='missed'||(this.phase==='driving'&&this.speed<.025&&Math.abs(this.remaining)<20)){
      this.corrected=true
      this.arrive()
    }
  }
  private arrive(){
    if(!this.brakes||this.mode==='ride'||this.ato)this.notch=0
    this.derailRisk=0;this.ato=false;this.terminalBrake=false
    this.lastError=this.position-this.target.d
    this.results.push({name:this.target.stop.name,error:this.lastError,corrected:this.corrected,
      time:this.elapsed-this.legTime,maxSpeed:this.maximum,automatic:!this.manual,
      score:this.corrected?0:Math.max(0,Math.round(100-35*Math.abs(this.lastError)-Math.min(40,this.sped*2)))})
    this.speed=0;this.accel=0
    if(!this.brakes)this.position=this.target.d
    this.changeover?.update(this.position,this.mode==='ride')
    this.current=this.target;this.target=this.nextStop()
    this.reverseBoundary=this.position
    this.autoBraking=false;this.overLimit=false
    this.setStage('stopped');this.events('arrival')
  }
  // Gameplay thresholds only. Brief excesses are scored as before. A
  // sustained large excess builds risk, with quicker onset in tight curves.
  private checkSpeed(dt:number){
    const limit=this.derailLimit
    const excess=this.velocity-limit
    const threshold=Math.max(14,limit*.2)
    if(excess<threshold||this.speed<2){
      this.derailRisk=Math.max(0,this.derailRisk-dt*.75)
      return
    }
    const bend=this.course.curvature(this.position)
    const severity=clamp((excess-threshold)/32,0,1)
    const rate=(.12+.22*severity)*(1+Math.min(.45,Math.abs(bend)*100))
    // Give the player time to respond to a speed drop. Holding a brake
    // key alone does not help until the train actually slows down.
    const slowing=clamp((-this.accel-.25)/.9,0,1)
    this.derailRisk+=dt*rate*(1-.83*slowing)
    if(this.derailRisk>=1)this.derail('overspeed',0,bend<0?-1:1)
  }
  /** A copy of the whole state, to come back to with `restore`. */
  snapshot():Simulation{
    const copy=Object.assign(Object.create(Simulation.prototype),this) as Simulation
    copy.results=this.results.slice()
    // Both hold plain values, some of them in lists.
    for(const key of ['brakes','changeover'] as const){
      const part=this[key]
      if(part)Object.assign(copy,{[key]:Object.assign(Object.create(Object.getPrototypeOf(part)),structuredClone({...part}))})
    }
    return copy
  }
  restore(from:Simulation){Object.assign(this,from.snapshot())}
  derail(cause:Derailment['cause'],car:number,side:-1|1){
    if(this.derailment||this.phase!=='driving'||this.mode!=='drive'||this.ato||!this.brakes)return
    this.derailment={cause,speed:this.velocity,limit:cause==='overspeed'?this.derailLimit:this.lineSpeed,position:this.position,side,
      elapsed:0,duration:3.6,car,began:this.elapsed}
    this.setStage('derailed')
    this.derailRisk=0;this.overLimit=false;this.autoBraking=false
    this.notch=-9;this.towing=false
    this.events('derail')
  }
  private slide(dt:number,incident:Derailment){
    // Integrate the ease-out analytically. Impact stops the front at the
    // contact point. The remaining movement is a local deformation of cars.
    const elapsed=Math.min(incident.duration,incident.elapsed+dt)
    const start=incident.speed/3.6
    const rest=1-elapsed/incident.duration
    const travel=incident.cause==='overspeed'?start*incident.duration*(1-rest**4)/4:0
    const next=Math.min(incident.position+travel,this.buffer??Infinity)
    const sliding=incident.cause==='overspeed'&&next!==this.buffer
    this.distanceTravelled+=next-this.position
    this.position=next
    this.speed=sliding?start*rest**3:0
    this.accel=sliding?-3*start*rest**2/incident.duration:0
    incident.elapsed=elapsed
    if(elapsed>=incident.duration)this.setStage('end')
  }
  // Keep speed, brake blending and odometry unsigned. Only the direction
  // of motion and the gradient change when backing up on the same track.
  private reverseStep(dt:number,a:number){
    const v=this.speed,room=Math.max(0,this.position-this.reverseBoundary)
    const jerk=this.notch===-9?6:2.9
    this.accel=dynamics.slew(this.accel,a,dt,jerk)
    const limit=Math.min(reverseSpeed,Math.sqrt(1.6*room))
    this.speed=dynamics.velocity(v,this.accel,dt,limit)
    if(v<.005&&this.notch<=0)this.speed=0
    this.accel=(this.speed-v)/dt
    this.autoBraking=this.speed===limit&&this.accel<0
    this.overLimit=false
    this.terminalBrake=false
    this.derailRisk=Math.max(0,this.derailRisk-dt*.75)
    const dx=Math.min(room,dynamics.travel(v,this.speed,dt))
    this.position-=dx;this.distanceTravelled+=dx
    this.changeover?.update(this.position,false)
    this.maximum=Math.max(this.maximum,this.velocity)
    if(this.atReverseBoundary){
      this.speed=0;this.accel=0;this.autoBraking=false
    }
    if(!this.speed&&this.notch<=0){
      if(Math.abs(this.remaining)<=arrivalWindow)this.arrive()
      else if(this.remaining< -arrivalWindow)this.setStage('missed')
    }
  }
  /** Pass fixed or variable dt in seconds. Substeps avoid frame-rate dependent braking. */
  step(dt:number){
    if(!Number.isFinite(dt)||dt<=0)return
    for(let i=0,n=Math.ceil(dt*60);i<n;i++){
      if(this.phase==='end')break
      const running=!this.derailment
      this.integrate(dt/n)
      if(this.brakes)this.updateBrakes(dt/n)
      // Do not consume a fast-forward frame as part of the incident.
      if(running&&this.derailment)break
    }
  }
  private integrate(dt:number){
    if(this.phase==='end')return
    if(this.derailment){
      const delta=Math.min(dt,this.derailment.duration-this.derailment.elapsed)
      this.elapsed+=delta;this.stage+=delta
      this.slide(delta,this.derailment)
      return
    }
    this.elapsed+=dt;this.stage+=dt
    const auto=this.mode==='ride'||this.ato,t=this.stage
    switch(this.phase){
      case 'open':
        if((auto||this.autoDoors)&&(this.dwell-=dt)<=0&&(!this.referenceHold||this.stage>=41))this.useDoor(true)
        return
      case 'closing':
        this.doors=1-smooth((t-1.48)/1.9)
        if(t>=3.6){
          this.setStage('closed')
          if(this.brakes)this.buzzer=.8
          this.events('lock')
          if(this.buzzer)this.events('buzzer')
        }
        return
      case 'closed':
        this.buzzer=this.buzzer<=dt+1e-9?0:this.buzzer-dt
        if(auto&&!this.buzzer&&t>.9&&this.serviceTime>=(this.departureTime??0))this.depart()
        return
      case 'opening':
        this.doors=smooth((t-.15)/1.82)
        if(t>=2.1){
          this.dwell=this.departureTime?Math.max(3,this.departureTime-this.serviceTime-4.5):8.5
          this.setStage(this.current.index===this.final.index?'end':'open')
          this.events('opened')
        }
        return
      case 'stopped':
        if((auto||this.autoDoors)&&t>.65)this.useDoor(true)
        return
      case 'missed':
        if(!this.brakes&&auto&&t>1.2)this.recover()
        return
    }
    const v=this.speed, line=this.course.line, grade=this.course.grade(this.position)
    const signedGrade=this.reverser===-1?-grade:grade
    const power=dynamics.traction(v,line.accel)
    const service=line.brake/3.6
    const drag=dynamics.resistance(v)
    const rolling=dynamics.rolling(v,signedGrade)
    let a=dynamics.acceleration(v,signedGrade,line.accel,line.brake,this.notch)
    if(this.reverser===-1)return this.reverseStep(dt,a)
    const maximum=this.reference/3.6, dist=this.remaining
    // Reserve time for the final service brake, without exceeding the
    // curve or speed limit when the train is late.
    const times=this.scheduleLoss
    const loss=times?times[Math.floor(this.target.d/10)]-times[Math.floor(this.position/10)]:0
    const seconds=(this.arrivalTime||0)-this.serviceTime-v/1.33-loss
    const target=auto&&seconds>0?Math.min(maximum,Math.max(3.5,dist/seconds)):
      this.following&&auto&&dist>v*v/1.24+30?
      clamp(maximum+this.followError/17,Math.min(4.4,maximum),maximum):maximum
    const approach=dist<Math.max(1.3,(v*v)/(2*.665)+v*.14)
    this.autoBraking=false
    this.overLimit=v*3.6>this.lineSpeed+1
    if(auto||this.driverAssist){
      // Keep braking down to the common stop threshold, even in the final centimetres.
      const demand=(v*v)/(2*Math.max(.001,dist))
      const brake=approach&&v>0.07||dist<.6
      // At walking speed the distance curve tends to zero asymptotically.
      // Finish braking with a small finite demand, without moving the marker.
      const finish=this.brakes&&!auto&&dist<=.1&&v<.1
      let command=brake?-Math.max(demand,finish?.15:0):clamp((target-v)*1.28,-service,power-drag)
      if(!brake&&v<target-.35)command=Math.max(.09,command)
      if(auto || (a>command && (brake||v>=target-.12))){
        a=clamp(command,-1.29,power)
        this.autoBraking=a<-.05
        if(auto)this.notch=a<-.04?-clamp(Math.round(-a/service*8),1,8):a>.028?clamp(Math.round(a/power*5),1,5):0
      }
    }
    // Game protection for the three inbound terminal platforms. Use a
    // separate stop envelope, independent of optional driver assistance.
    // Continue to respect a stronger brake command and never add power.
    const terminal=!auto&&this.terminalSignal
    const stopping=v*v>=1.6*dist||dist<=arrivalWindow
    if(terminal&&v>0&&(stopping||v*3.6>terminal.limit||(this.terminalBrake&&v*3.6>=terminal.limit-2))){
      if(!this.terminalBrake)this.events('brake')
      this.terminalBrake=true
      const required=v*v/(2*Math.max(.01,dist))
      a=Math.min(a,stopping?-clamp(required,.5,1.36):-1.05)
      this.autoBraking=true
    }else this.terminalBrake=false
    // Emergency braking for a missed stop, followed by an explicit re-spot.
    if(dist< -arrivalWindow){
      a=-1.36
      if(this.brakes&&!auto)this.autoBraking=true
      else this.notch=-9
    }
    if(this.overLimit)this.sped+=dt
    // Leave time for the interchange motif, both languages and door side.
    const interchange=this.target.stop.transfers?.length||['강동','성수'].includes(this.target.stop.name)
    const lead=this.course.line.code.startsWith('K')?(interchange?30:21):14
    if(v>.5&&dist<Math.max(95,v*lead)&&!this.announcer){
      this.announcer=true;this.events('approach')
    }
    const jerk=auto?2.3:this.notch===-9?6:2.9
    const change=this.changeover
    if(change?.tractionBlocked){
      // Keep rolling resistance, gradient and manual braking during the gap.
      a=Math.min(a,rolling)
      if(this.notch>0)this.notch=0
      // Simulated outside assistance for a train stranded inside the gap.
      if(auto&&change.neutral&&v<.04)this.towing=true
      if(this.towing)a=clamp(1.5-v,-.3,.3)
      else this.accel=Math.min(this.accel,rolling)
    }
    if(this.terminalBrake||((auto||this.driverAssist)&&approach&&dist<12)) this.accel=a
    else this.accel=dynamics.slew(this.accel,a,dt,jerk)
    if(v<.005&&this.notch<=0&&!auto&&this.accel<0)this.accel=0
    this.speed=dynamics.velocity(v,this.accel,dt,(line.max+5)/3.6)
    if(!auto&&!this.towing&&this.notch<=0&&v<.005)this.speed=0
    const dx=dynamics.travel(v,this.speed,dt)
    this.position+=dx;this.distanceTravelled+=dx
    change?.update(this.position,auto)
    if(!change?.neutral)this.towing=false
    else if(this.towing)change.notice='절연구간 · 구원 이동'
    else if(this.speed<.04&&!change.canSwitchPower)change.notice='절연구간 정지 · W 구원'
    if(change?.tractionBlocked&&this.notch>0)this.notch=0
    this.maximum=Math.max(this.maximum,this.velocity)
    if(this.brakes&&!auto){
      if(this.buffer!==undefined&&this.position>=this.buffer){
        this.distanceTravelled-=this.position-this.buffer
        this.position=this.buffer
        this.derail('buffer',0,1)
        return
      }
      this.checkSpeed(dt)
      if(this.derailment)return
    }
    if(this.remaining<-arrivalWindow){
      const legacyStop=!this.brakes&&(this.speed<=.02||this.remaining<-Math.min(120,this.course.halfTrain+20))
      if(!this.speed||legacyStop){
        this.speed=0;this.accel=0;this.ato=false;this.autoBraking=false;this.derailRisk=0;this.setStage('missed');this.events('miss')
      }
    }else if((this.brakes&&!auto?this.speed===0:this.speed<.04)&&this.remaining<=arrivalWindow){
      this.arrive()
    }
  }
}
