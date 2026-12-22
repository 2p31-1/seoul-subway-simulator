import type {Vector3} from 'three'
import {clamp} from '../lines.ts'
import type {Shell,Solids} from './solids.ts'

/** What surrounds a person on foot or in the air. */
export interface Around {
  /** Height of the land or the water. Not finite where there is no map. */
  ground(x:number,z:number):number
  /** The land has a hole there, for the mouth of a tunnel. */
  open(x:number,z:number):boolean
  solids:Solids
  /** False while something nearby is still being built. */
  ready():boolean
  stamp():number
  shells():Iterable<Shell>
}

const radius=.22,height=1.8,eyes=1.62
/** Climbed without a jump: two stairs, a kerb, but no railing. */
const stride=.6
const gravity=25,leap=Math.sqrt(2*gravity*1.25)
const paces={walk:4.3,run:5.6,creep:1.3,fly:10.9,dash:21.6,lift:7.5}
/** Two presses within this many seconds are one double press. */
const twice=.32
const around:[number,number][]=[[0,0],[1,0],[-1,0],[0,1],[0,-1]]
/** How far a foot reaches over a gap in the floor, and a head out. */
const sole=.28,crown=.2

/** A walker who can take off. Metres and seconds; `eye` is the camera. */
export class Person {
  yaw=0
  pitch=0
  flying=false
  /** Held by the switch in the middle of the touch pad. */
  crouched=false
  running=false
  grounded=false
  readonly eye:Vector3
  private readonly world:Around
  feet=0
  private vx=0
  private vy=0
  private vz=0
  /** How far the eye trails behind a step. */
  private lag=0
  /** Where the keys want to go, in metres a second. */
  readonly wish={x:0,z:0}
  /** Seconds spent walking against something. */
  stuck=0
  private clock=0
  private jumped=-1
  private strode=-1
  private was={up:false,forward:false,crouch:false}
  constructor(eye:Vector3,world:Around){this.eye=eye;this.world=world}
  /** Over the ground, in metres a second. */
  get speed(){return Math.hypot(this.vx,this.vz)}
  get height(){
    const y=this.world.ground(this.eye.x,this.eye.z)
    return Number.isFinite(y)?Math.max(0,this.feet-y):0
  }
  /** Stand or hang where `eye` is now. */
  place(yaw:number,pitch:number,flying:boolean){
    this.yaw=yaw
    this.pitch=pitch
    this.flying=flying
    this.crouched=this.running=this.grounded=false
    this.vx=this.vy=this.vz=this.lag=0
    this.wish.x=this.wish.z=this.stuck=0
    this.jumped=this.strode=-1
    this.feet=this.eye.y-eyes
  }
  takeOff(flying:boolean){
    this.flying=flying
    this.crouched=this.grounded=false
    this.vy=0
    // Clear of the floor, which would end the flight at once.
    if(flying)this.feet+=.05
  }
  /** Not out of the world. Falling out of it ends beside `low`. */
  within(low:number,high:number){
    const y=clamp(this.feet,low,high)
    if(y===this.feet)return
    this.eye.y+=y-this.feet
    this.feet=y
    this.vy=0
    this.takeOff(true)
  }
  look(dx:number,dy:number){
    this.yaw-=dx*.005
    this.pitch=clamp(this.pitch-dy*.004,-1.56,1.56)
  }
  private gather(){
    const {eye,world}=this
    world.solids.gather(eye.x,this.feet,eye.z,world.stamp(),()=>world.shells())
  }
  /** The floor where a person fits at a place, at most `drop` below it. */
  footing(x:number,feet:number,z:number,drop:number,room=radius):number|undefined{
    const {solids}=this.world
    solids.gather(x,feet,z,this.world.stamp(),()=>this.world.shells())
    const floor=this.floor(x,z,feet+stride)
    if(floor>=feet-drop&&!solids.touch(x,z,floor+stride,floor+height,room)&&!this.buried(x,z,floor))return floor
  }
  /** Whether a step to a place would be a fall. */
  brink(x:number,feet:number,z:number){return this.floor(x,z,feet+stride)<feet-stride}
  move(seconds:number,held:(key:string)=>boolean){
    if(!(seconds>0))return
    const {was}=this,up=held('up'),forward=held('forward'),crouch=held('crouch')
    this.clock+=seconds
    if(up&&!was.up){
      if(this.clock-this.jumped<twice){this.takeOff(!this.flying);this.jumped=-1}
      else this.jumped=this.clock
    }
    if(forward&&!was.forward){
      if(this.clock-this.strode<twice)this.running=true
      this.strode=this.clock
    }
    if(crouch&&!was.crouch)this.crouched=!this.crouched
    if(!forward)this.running=false
    if(forward&&held('fast'))this.running=true
    this.was={up,forward,crouch}
    if(!this.world.ready())return
    const total=Math.min(seconds,.2),steps=Math.ceil(total*120),dt=total/steps
    for(let i=0;i<steps;i++)this.step(dt,held)
    this.eye.y=this.feet+eyes-this.lag
  }
  private step(dt:number,held:(key:string)=>boolean){
    this.gather()
    const axis=(a:string,b:string)=>Number(held(a))-Number(held(b))
    const forward=axis('forward','back'),lateral=axis('right','left')
    const low=held('down')||this.crouched
    const pace=this.flying?this.running?paces.dash:paces.fly:low?paces.creep:this.running?paces.run:paces.walk
    const share=pace/Math.max(1,Math.hypot(forward,lateral))
    const sin=Math.sin(this.yaw),cos=Math.cos(this.yaw)
    const ease=1-Math.exp(-(this.flying?7:this.grounded?14:3)*dt)
    this.wish.x=share*(lateral*cos-forward*sin)
    this.wish.z=-share*(lateral*sin+forward*cos)
    this.vx+=(this.wish.x-this.vx)*ease
    this.vz+=(this.wish.z-this.vz)*ease
    const before=this.feet
    const {x:fromX,z:fromZ}=this.eye,{wish}=this
    this.slide(this.vx*dt,this.vz*dt,low)
    const {x,z}=this.eye
    const gain=(x-fromX)*wish.x+(z-fromZ)*wish.z
    this.stuck=gain<.2*dt*(wish.x*wish.x+wish.z*wish.z)?this.stuck+dt:0
    if(this.flying){
      const lift=Number(held('up'))-Number(low)
      this.vy+=(lift*paces.lift-this.vy)*(1-Math.exp(-9*dt))
      this.rise(this.vy*dt)
      const floor=this.floor(x,z,before+stride)
      if(this.feet<=floor){
        this.lag+=floor-this.feet
        this.feet=floor
        this.vy=0
        if(lift<0){this.flying=this.crouched=false;this.grounded=true}
      }
    }else{
      if(this.grounded&&held('up')){this.vy=leap;this.grounded=false}
      const step=this.grounded?stride:.1
      const floor=this.floor(x,z,before+step)
      if(this.grounded&&floor>=before-stride){
        this.lag+=floor-before
        this.feet=floor
        this.vy=0
      }else{
        this.grounded=false
        this.vy=Math.max(-55,this.vy-gravity*dt)
        this.rise(this.vy*dt)
        if(this.vy<=0&&this.feet<=floor){this.feet=floor;this.vy=0;this.grounded=true}
      }
    }
    const rest=low&&!this.flying?.25:0
    this.lag=rest+(this.lag-rest)*Math.exp(-13*dt)
  }
  /** Up to the next ceiling, or down. */
  private rise(dy:number){
    const {x,z}=this.eye,top=this.feet+height
    if(dy>0){
      let roof=Infinity
      for(const [u,v] of around)roof=Math.min(roof,this.world.solids.ceiling(x+u*crown,z+v*crown,top-.3))
      const land=this.world.ground(x,z)
      if(top<=land&&!this.world.open(x,z))roof=Math.min(roof,land)
      const room=Math.max(0,roof-top-.02)
      if(dy>room){dy=room;this.vy=0}
    }
    this.feet+=dy
  }
  private floor(x:number,z:number,top:number){
    let best=-Infinity
    for(const [u,v] of around)best=Math.max(best,this.world.solids.floor(x+u*sole,z+v*sole,top))
    const land=this.world.ground(x,z)
    return land<=top&&land>best&&!this.world.open(x,z)?land:best
  }
  /** Inside the earth: below the land, with nothing built overhead or
   * underfoot. */
  private buried(x:number,z:number,feet:number){
    const land=this.world.ground(x,z),{solids}=this.world
    return feet<land-stride&&!this.world.open(x,z)&&
      solids.ceiling(x,z,feet+height-.3)===Infinity&&solids.floor(x,z,feet+stride)<feet-stride
  }
  private slide(dx:number,dz:number,low:boolean){
    if(!dx&&!dz)return
    const {eye}=this,{x,z}=eye
    for(const [u,v] of [[dx,dz],[dx,0],[0,dz]]){
      const to=u||v?this.push(x+u,z+v):undefined
      if(!to)continue
      // On tiptoe nobody steps over an edge.
      if(low&&this.grounded&&this.floor(to[0],to[1],this.feet+stride)<this.feet-stride)continue
      if(this.buried(to[0],to[1],this.feet)&&!this.buried(x,z,this.feet))continue
      eye.x=to[0];eye.z=to[1]
      return
    }
    // Something was built around the feet. Let them walk out of it.
    if(!this.push(x,z)){eye.x=x+dx;eye.z=z+dz}
    else this.vx=this.vz=0
  }
  /** The nearest free place, sliding along walls. */
  private push(x:number,z:number):[number,number]|undefined{
    const {solids}=this.world,lo=this.feet+(this.grounded||this.flying?stride:.1),hi=this.feet+height
    for(let i=0;i<5;i++){
      const hit=solids.touch(x,z,lo,hi,radius-1e-4)
      if(!hit)return [x,z]
      const [d,u,v]=hit
      if(d<.001)return
      x=u+(x-u)*radius/d
      z=v+(z-v)*radius/d
    }
    return solids.touch(x,z,lo,hi,radius-1e-3)?undefined:[x,z]
  }
}
