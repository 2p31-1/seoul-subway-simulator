import type {PerspectiveCamera} from 'three'
import {Vector3} from 'three'
import type {Course} from '../course.ts'
import {clamp} from '../lines.ts'
import {Glide} from './glide.ts'

export type FlightMode='drone'|'free'|'glide'
export const flightKeys:Record<string,string>={
  KeyW:'forward',KeyS:'back',KeyA:'left',KeyD:'right',KeyE:'up',KeyQ:'down',
  ShiftLeft:'fast',ShiftRight:'fast'
}
const vertical=new Vector3(0,1,0)
const normalRadius=78

/** Positions use the same east / south metre grid as Course.frame.
 * The free camera keeps its own track coordinate for streaming, even when
 * the train leaves the station. All speeds are per wall-clock second. */
export class Flight {
  readonly position=new Vector3()
  readonly glide:Glide
  private target=new Vector3()
  distance=0
  sky=false
  private yaw=0
  private pitch=0
  private height=54
  private radius=normalRadius
  private course:Course
  private ground:(x:number,z:number)=>number
  constructor(course:Course,ground:(x:number,z:number)=>number,roof?:(x:number,z:number)=>number){
    this.course=course
    this.ground=ground
    this.glide=new Glide(this.position,ground,roof)
  }
  private mall(d:number){
    const st=this.course.nearest(d)
    return st.stop.name==='용산'&&Math.abs(st.d-d)<215
  }
  reset(mode:FlightMode,d:number,from?:PerspectiveCamera){
    this.distance=d
    if(mode==='glide'){
      const p=this.course.frame(d)
      if(from){
        this.position.copy(from.position)
        const look=from.getWorldDirection(this.target)
        this.glide.reset(p.y,Math.atan2(-look.x,-look.z),Math.asin(clamp(look.y,-1,1)))
      }else{
        const y=this.ground(p.x,p.z)
        this.position.set(p.x,Math.max(p.y,Number.isFinite(y)?y:0)+115,p.z)
        this.glide.reset(p.y,p.yaw)
      }
    }else if(mode==='drone'){
      if(this.mall(d)){
        // Start south of the I'Park Mall deck, looking past the apron.
        this.radius=274;this.height=102;this.yaw=this.course.dir===1?2.93:-.21
      }else{
        this.radius=normalRadius;this.height=54;this.yaw=.86
      }
    }else if(from){
      this.position.copy(from.position)
      const v=from.getWorldDirection(this.target)
      this.yaw=Math.atan2(-v.x,-v.z)
      this.pitch=Math.asin(clamp(v.y,-1,1))
    }else if(this.mall(d)){
      this.distance=d+this.course.dir*245
      const p=this.course.frame(this.distance)
      this.position.set(p.x,p.y+31,p.z)
      this.yaw=p.yaw+(this.course.dir===1?Math.PI:0)
      this.pitch=-.26
    }else{
      this.distance=d+this.course.halfTrain+1
      const p=this.course.frame(this.distance)
      const tunnel=this.course.tunnel(this.distance)
      const side=tunnel?0:12
      this.position.set(p.x-p.dz*side,p.y+(tunnel?2.55:13),p.z+p.dx*side)
      this.yaw=tunnel?p.yaw:p.yaw+Math.PI-.62
      this.pitch=tunnel?0:-.44
    }
    this.update(mode,d)
  }
  look(mode:FlightMode,dx:number,dy:number){
    if(mode==='glide')return this.glide.look(dx,dy)
    this.yaw-=dx*.005
    if(mode==='drone')this.height=clamp(this.height+dy*.32,3,320)
    else this.pitch=clamp(this.pitch-dy*.004,-1.56,1.56)
  }
  zoom(delta:number){this.radius=clamp(this.radius*Math.exp(delta*.0016),5,350)}
  move(mode:FlightMode,dt:number,held:(key:string)=>boolean){
    if(mode==='glide')return this.glide.move(dt,held)
    const axis=(a:string,b:string)=>Number(held(a))-Number(held(b))
    const forward=axis('forward','back'),lateral=axis('right','left'),lift=axis('up','down')
    const seconds=clamp(dt,0,.2)*(held('fast')?3:1)
    if(mode==='drone'){
      this.height=clamp(this.height+lift*seconds*26,3,320)
      this.radius=clamp(this.radius-forward*seconds*36,5,350)
      this.yaw-=lateral*seconds*1.1
    }else{
      const step=seconds*14/Math.max(1,Math.hypot(forward,lateral,lift))
      this.position.x+=step*(lateral*Math.cos(this.yaw)-forward*Math.sin(this.yaw))
      this.position.z-=step*(lateral*Math.sin(this.yaw)+forward*Math.cos(this.yaw))
      this.position.y+=step*lift
    }
  }
  update(mode:FlightMode,d:number){
    const c=this.course,v=this.position
    if(mode==='drone'){
      const nose=d+c.halfTrain
      if(c.tunnel(nose)){
        // An underground line may have no surface map at all. Use a
        // forward tether below the contact wire and within the track bore.
        this.distance=nose+clamp(this.radius*.1,3.5,18)
        const eye=c.place(this.distance,Math.sin(this.yaw)*1.12,clamp(this.height*.063,1,3.65))
        const front=c.frame(nose-1)
        this.target.set(front.x,front.y+1.9,front.z)
        v.set(eye.x,eye.y,eye.z)
        this.sky=false
        return
      }
      this.distance=d
      const p=c.frame(d)
      const centre=this.ground(p.x,p.z)
      this.target.set(p.x,Number.isFinite(centre)?Math.max(p.y+2,centre):p.y+2,p.z)
      v.set(p.x+Math.sin(p.yaw+this.yaw)*this.radius,this.target.y+this.height,
            p.z+Math.cos(p.yaw+this.yaw)*this.radius)
      const terrain=this.ground(v.x,v.z)
      if(Number.isFinite(terrain))v.y=Math.max(v.y,terrain+2)
      this.sky=true
    }else{
      // Project onto the local tangent rather than jumping to a later
      // crossing of the same route on the other side of a loop.
      const p=c.frame(this.distance)
      const step=(v.x-p.x)*p.dx+(v.z-p.z)*p.dz
      this.distance=clamp(this.distance+clamp(step,-40,40),-180,c.length+180)
      const track=c.frame(this.distance)
      if(mode==='glide'){
        this.sky=true
        this.glide.update(track.y)
        return
      }
      const sampled=this.ground(v.x,v.z)
      const earth=Number.isFinite(sampled)?sampled:track.y
      this.sky=Number.isFinite(sampled)&&(!c.tunnel(this.distance)||v.y>Math.max(track.y+6,earth-.3))
      const floor=this.sky?earth+.6:track.y+.3
      v.y=clamp(v.y,floor,Number.isFinite(sampled)?Math.max(earth,track.y)+460:track.y+4.2)
    }
  }
  place(camera:PerspectiveCamera,mode:FlightMode){
    camera.position.copy(this.position)
    camera.up.copy(vertical)
    if(mode==='glide')this.glide.place(camera)
    else if(mode==='drone')camera.lookAt(this.target)
    else camera.rotation.set(this.pitch,this.yaw,0,'YXZ')
  }
}
