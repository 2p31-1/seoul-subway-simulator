import type {PerspectiveCamera,Vector3} from 'three'
import {clamp} from '../lines.ts'

const gravity=9.81
const clearance=9
const cruise=26
const trim=-.11

/** Point-mass glider in metres and seconds. The eye can turn ahead of the
 * velocity vector. Pitch control asks for lift, limited by airspeed. */
export class Glide {
  speed=cruise
  height=0
  boost=1
  boosting=false
  private depleted=false
  private cooldown=0
  private heading=0
  private path=trim
  private bank=0
  private yaw=0
  private pitch=trim
  private fallback=0
  private position:Vector3
  private ground:(x:number,z:number)=>number
  private roof?:(x:number,z:number)=>number
  constructor(position:Vector3,ground:(x:number,z:number)=>number,roof?:(x:number,z:number)=>number){
    this.position=position
    this.ground=ground
    this.roof=roof
  }
  private terrain(x:number,z:number){
    const y=this.ground(x,z)
    return Number.isFinite(y)?y:this.fallback
  }
  reset(trackY:number,yaw:number,pitch=trim){
    this.heading=this.yaw=yaw
    this.pitch=clamp(pitch,-1.18,.86)
    this.path=this.pitch
    this.bank=this.cooldown=0
    this.speed=cruise
    this.boost=1
    this.depleted=this.boosting=false
    this.update(trackY)
  }
  look(dx:number,dy:number){
    this.yaw-=dx*.005
    this.pitch=clamp(this.pitch-dy*.004,-1.18,.86)
  }
  update(trackY:number){
    this.fallback=Math.max(0,trackY)
    const p=this.position
    const roof=this.roof?.(p.x,p.z)
    this.checkTerrain(roof!==undefined&&Number.isFinite(roof)?roof+4:-Infinity)
  }
  private checkTerrain(roofFloor=-Infinity){
    const p=this.position,y=this.terrain(p.x,p.z)
    const floor=Math.max(y+clearance,roofFloor)
    // A missing tile or an abrupt seam must never put the eye underground.
    if(p.y<=floor){
      p.y=floor
      this.path=Math.max(0,this.path)
    }
    this.height=p.y-y
  }
  // Probe roofs outside the physics loop. Two lookaheads plus the final eye
  // check in update() keep building lookups independent of substep count.
  private climbOverRoofs(){
    if(!this.roof)return -Infinity
    const p=this.position,v=this.speed*Math.cos(this.path)
    const dx=-Math.sin(this.heading)*v,dz=-Math.cos(this.heading)*v
    let climb=-Infinity
    for(const t of [.55,1.5]){
      const roof=this.roof(p.x+dx*t,p.z+dz*t)
      if(Number.isFinite(roof))climb=Math.max(climb,(roof+6-p.y)/t)
    }
    return climb
  }
  private thrust(dt:number,held:boolean){
    this.boosting=held&&!this.depleted
    if(this.boosting){
      this.boost=Math.max(0,this.boost-dt/1.2)
      this.depleted=this.boost<=0
      this.cooldown=.65
    }else{
      this.cooldown-=dt
      if(this.cooldown<=0)this.boost=Math.min(1,this.boost+dt/3)
      if(this.boost>=1)this.depleted=false
    }
    return this.boosting?30:0
  }
  move(seconds:number,held:(key:string)=>boolean){
    if(!(seconds>0))return
    const axis=(a:string,b:string)=>Number(held(a))-Number(held(b))
    const throttle=axis('forward','back'),turn=axis('left','right'),lift=axis('up','down')
    const boost=held('fast'),p=this.position
    const avoid=this.climbOverRoofs()
    const duration=Math.min(seconds,.25),steps=Math.ceil(duration*120),dt=duration/steps
    for(let i=0;i<steps;i++){
      const v=this.speed
      const error=this.yaw-this.heading
      const delta=Math.atan2(Math.sin(error),Math.cos(error))
      const roll=clamp(turn+delta*1.6,-1.04,1.04)
      this.bank+=(roll-this.bank)*(1-Math.exp(-5*dt))
      const rudder=turn*.92*dt
      this.yaw+=rudder
      this.heading+=clamp(delta*2.8+Math.tan(this.bank)*gravity/v,-1.75,1.75)*dt

      const dx=-Math.sin(this.heading),dz=-Math.cos(this.heading)
      // Draw out of a dive early, looking up to a second ahead on rising ground.
      const ahead=v*Math.cos(this.path)
      const ridge=this.terrain(p.x+ahead*dx,p.z+ahead*dz)
      const floorAngle=Math.atan2(ridge+clearance+3-p.y,Math.max(1,ahead))
      const request=clamp(Math.max(this.pitch+lift*.72,floorAngle,Math.atan2(avoid,v)),-1.2,.92)
      // Lift is in multiples of g. Banking tilts lift away from vertical.
      const pressure=(v/cruise)**2
      const wanted=Math.cos(this.path)+(request-this.path)*v*1.85/gravity
      const load=clamp(wanted,-.65*pressure,2.6*pressure)
      const normal=gravity*(load*Math.cos(this.bank)-Math.cos(this.path))
      this.path=clamp(this.path+normal*dt/v,-1.28,1.05)
      const drag=.14+.73*pressure+.21*load*load/pressure
      const drive=throttle*(throttle>0?5:9)+this.thrust(dt,boost)
      this.speed=clamp(v+(drive-drag-gravity*Math.sin(this.path))*dt,8,84)
      const travel=(v+this.speed)*dt*.5,horizontal=travel*Math.cos(this.path)
      p.x+=dx*horizontal;p.z+=dz*horizontal
      p.y+=Math.max(travel*Math.sin(this.path),avoid*dt)
      this.checkTerrain()
    }
  }
  place(camera:PerspectiveCamera){
    camera.rotation.set(this.pitch+.32*(this.path-this.pitch),this.yaw,this.bank*.62,'YXZ')
  }
}
