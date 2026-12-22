import type {PerspectiveCamera} from 'three'
import {Vector3} from 'three'
import type {Course} from '../course.ts'
import {clamp} from '../lines.ts'
import type {Arrival} from './passages.ts'
import {Person,type Around} from './person.ts'

/** On foot in `free`, in the air in `glide`. A double jump changes between them. */
export type FlightMode='drone'|'free'|'glide'
const moves:Record<string,string>={KeyW:'forward',KeyS:'back',KeyA:'left',KeyD:'right',KeyE:'up',KeyQ:'down'}
const flightKeys:Record<string,string>={...moves,ShiftLeft:'fast',ShiftRight:'fast'}
const personKeys:Record<string,string>={...moves,Space:'up',ShiftLeft:'down',ShiftRight:'down',
  ControlLeft:'fast',ControlRight:'fast'}
export function flightKey(mode:string,code:string):string|undefined{
  const keys=mode==='drone'?flightKeys:personKeys
  return Object.hasOwn(keys,code)?keys[code]:undefined
}
const vertical=new Vector3(0,1,0)
const normalRadius=78

/** Positions use the same east / south metre grid as Course.frame.
 * The free camera keeps its own track coordinate for streaming, even when
 * the train leaves the station. All speeds are per wall-clock second. */
export class Flight {
  readonly position=new Vector3()
  readonly person:Person
  private target=new Vector3()
  distance=0
  sky=false
  private yaw=0
  /** Look for a free place to stand as soon as the surroundings are there. */
  private unsettled=false
  private way?:Arrival['way']
  private height=54
  private radius=normalRadius
  private course:Course
  private world:Around
  constructor(course:Course,world:Around){
    this.course=course
    this.world=world
    this.person=new Person(this.position,world)
  }
  private ground(x:number,z:number){return this.world.ground(x,z)}
  private mall(d:number){
    const st=this.course.nearest(d)
    return st.stop.name==='용산'&&Math.abs(st.d-d)<215
  }
  reset(mode:FlightMode,d:number,from?:PerspectiveCamera){
    this.distance=d
    this.unsettled=false
    this.way=undefined
    if(mode==='drone'){
      if(this.mall(d)){
        // Start south of the I'Park Mall deck, looking past the apron.
        this.radius=274;this.height=102;this.yaw=this.course.dir===1?2.93:-.21
      }else{
        this.radius=normalRadius;this.height=54;this.yaw=.86
      }
    }else if(from){
      this.position.copy(from.position)
      const v=from.getWorldDirection(this.target)
      this.person.place(Math.atan2(-v.x,-v.z),Math.asin(clamp(v.y,-1,1)),mode==='glide')
    }else if(mode==='glide'){
      const p=this.course.frame(d),y=this.ground(p.x,p.z)
      this.position.set(p.x,Math.max(p.y,Number.isFinite(y)?y:0)+115,p.z)
      this.person.place(p.yaw,-.11,true)
    }else this.alight(d)
    this.update(mode,d)
  }
  /** On the platform beside the first car, or by the track ahead of the train. */
  private alight(d:number){
    const c=this.course,front=d+c.halfTrain,st=c.nearest(front-14)
    if(Math.abs(st.d-front+14)<st.half-2){
      this.distance=front-14
      const x=st.side*(st.edge+1.3)*c.layoutSign(this.distance)
      const p=c.place(this.distance,x,c.line.train.floor+1.62)
      this.position.set(p.x,p.y,p.z)
      this.person.place(c.frame(this.distance).yaw+Math.sign(x)*.5,-.06,false)
      this.unsettled=true
      return
    }
    this.distance=front+1
    const p=c.frame(this.distance),tunnel=c.tunnel(this.distance),side=tunnel?0:12
    this.position.set(p.x-p.dz*side,p.y+(tunnel?2.55:13),p.z+p.dx*side)
    this.person.place(tunnel?p.yaw:p.yaw+Math.PI-.62,tunnel?0:-.44,false)
  }
  /** Come out at another place, facing along the track or into the street. */
  arrive({x,y,z,yaw,d,way}:Arrival){
    this.position.set(x,y+1.62,z)
    this.distance=d
    this.person.place(yaw,-.1,false)
    this.unsettled=true
    this.way=way
  }
  /** Columns and benches differ from station to station. Take the nearest gap. */
  private settle(){
    const {position:v,person,way}=this,{x,y,z}=v,feet=y-1.62
    // The wide room keeps out of hollow columns, too.
    const to=(x:number,y:number,z:number,room?:number)=>{
      const floor=person.footing(x,y,z,1.6,room)
      if(floor===undefined)return false
      v.set(x,floor+1.62,z)
      person.feet=floor
      return true
    }
    this.way=undefined
    if(way){
      let last=false
      walk:for(let k=1;k<way.length;k++){
        const a=way[k-1],b=way[k]
        const n=Math.ceil(Math.sqrt((b.x-a.x)*(b.x-a.x)+(b.z-a.z)*(b.z-a.z))/.4)
        for(let i=k>1?1:0;i<=n;i++){
          if(!to(a.x+(b.x-a.x)*i/n,a.y+(b.y-a.y)*i/n+.1,a.z+(b.z-a.z)*i/n)){
            // Something may stand at the foot of the stairs.
            if(last||k>1)break walk
          }else last=true
        }
      }
      if(last)return
    }
    const p=this.course.frame(this.distance)
    if(to(x,feet,z,.45))return
    for(let r=.8;r<8;r+=.8)for(const [a,b] of [[1,0],[-1,0],[0,1],[0,-1],[.7,.7],[-.7,.7],[.7,-.7],[-.7,-.7]])
      if(to(x+(p.dx*a-p.dz*b)*r,feet,z+(p.dz*a+p.dx*b)*r,.45))return
  }
  look(mode:FlightMode,dx:number,dy:number){
    if(mode!=='drone')return this.person.look(dx,dy)
    this.yaw-=dx*.005
    this.height=clamp(this.height+dy*.32,3,320)
  }
  zoom(delta:number){this.radius=clamp(this.radius*Math.exp(delta*.0016),5,350)}
  /** Returns the mode afterwards: people take off and land. */
  move(mode:FlightMode,dt:number,held:(key:string)=>boolean):FlightMode{
    if(mode!=='drone'){
      if(this.unsettled&&this.world.ready()){this.unsettled=false;this.settle()}
      this.person.move(dt,held)
      return this.person.flying?'glide':'free'
    }
    const axis=(a:string,b:string)=>Number(held(a))-Number(held(b))
    const forward=axis('forward','back'),lateral=axis('right','left'),lift=axis('up','down')
    const seconds=clamp(dt,0,.2)*(held('fast')?3:1)
    this.height=clamp(this.height+lift*seconds*26,3,320)
    this.radius=clamp(this.radius-forward*seconds*36,5,350)
    this.yaw-=lateral*seconds*1.1
    return mode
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
      const sampled=this.ground(v.x,v.z)
      const earth=Number.isFinite(sampled)?sampled:track.y
      this.sky=Number.isFinite(sampled)&&(!c.tunnel(this.distance)||v.y>Math.max(track.y+6,earth-.3))
      this.person.within(Math.min(track.y,earth)-40,Math.max(earth,track.y)+460)
    }
  }
  place(camera:PerspectiveCamera,mode:FlightMode){
    camera.position.copy(this.position)
    camera.up.copy(vertical)
    if(mode==='drone')camera.lookAt(this.target)
    else camera.rotation.set(this.person.pitch,this.person.yaw,0,'YXZ')
  }
}
