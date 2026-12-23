import type {Course,Platform} from '../course.ts'
import type {SeoulLand} from './seoul-land.ts'
import {platformExits,type PlatformExit} from './platform-access.ts'
import {buried,hallCourse,trackD,mouthRun,mouthWidth,stationHall,type Hall} from './concourse.ts'
import {entranceLevels,entrances,entrancesNear,type Entry} from './subway-entrances.ts'

type Point={x:number,y:number,z:number}
/** Where someone comes out: feet, facing, and the distance along the track.
 * `way` leads there from the platform. Come out as far along as it is open. */
export type Arrival=Point&{yaw:number,d:number,way?:readonly Point[]}
type Walker={eye:Point,feet:number,wish:{x:number,z:number},stuck:number,
  /** The floor of a place with enough room. */
  footing(x:number,feet:number,z:number,drop:number):number|undefined
  /** Whether the floor ends there. */
  brink(x:number,feet:number,z:number):boolean}

/** Longest hall behind the end of the stairs. */
const hall=24
/** Farthest exit of a station. Two pairs of stations share a name. */
const reach=500

/** The way between the street and the platforms. The model has the mouths of
 * the exits and the stairs from the platforms, but not the halls and corridors
 * between them, so one leads straight to the other. */
export class Passages {
  private readonly course:Course
  private readonly land:()=>SeoulLand|undefined
  private last?:Entry
  constructor(course:Course,land:()=>SeoulLand|undefined){this.course=course;this.land=land}
  private near(st:Platform,e:Entry){
    const p=this.course.frame(st.d)
    return (p.x-e.x)*(p.x-e.x)+(p.z-e.z)*(p.z-e.z)<reach*reach
  }
  private stairs(st:Platform){return platformExits(this.course,st)}
  /** Only stations that are built can be entered. */
  through(who:Walker,built:(station:number)=>boolean):Arrival|undefined{
    const land=this.land()
    if(land)return this.down(who,built,land)??this.up(who,built,land)
  }
  private down({eye:{x,z},feet,wish,stuck}:Walker,built:(station:number)=>boolean,land:SeoulLand){
    for(const e of entrancesNear(x,z)){
      const dx=x-e.x,dz=z-e.z,s=Math.sin(e.yaw),c=Math.cos(e.yaw)
      const u=c*dx-s*dz,v=s*dx+c*dz
      // A high step or a post in the mouth: press on.
      const from=stuck>=.25&&wish.x*s+wish.z*c>.5?-1:Math.min(1.9,e.length/2)
      if(Math.abs(u)>e.width/2||v<from-e.length/2||v>e.length/2)continue
      const levels=entranceLevels(land,e)
      if(!levels||feet<levels[0]-.5||feet>levels[1]+1.8)continue
      const st=this.course.stations.find(st=>st.stop.name===e.station&&built(st.index)&&this.near(st,e))
      if(!st)continue
      this.last=e
      return this.inside(st,e)
    }
  }
  private hall(st:Platform){
    const hall=stationHall(st),land=this.land()
    return hall&&land&&buried(this.course,hall,(x,z)=>land.ground(x,z))?hall:undefined
  }
  /** The bottom and the top of the stairs at one end of a ticket hall. */
  private mouth(hall:Hall,i:number):[Point,Point]{
    const c=hallCourse(this.course,hall),x=hall.mouths[i],top=hall.z+mouthRun(hall)-.5
    return [c.place(hall.z+.3,x*c.layoutSign(hall.z+.3),hall.y),
      c.place(top,x*c.layoutSign(top),hall.y+(hall.climb??0)*.157)]
  }
  private nearestMouth(hall:Hall,e:Point|Entry){
    const far=hall.mouths.map((_,i)=>{const [,p]=this.mouth(hall,i);return (p.x-e.x)*(p.x-e.x)+(p.z-e.z)*(p.z-e.z)})
    return far[1]<far[0]?1:0
  }
  /** On the stairs of a station that an exit is nearest to. */
  inside(st:Platform,e?:Entry):Arrival{
    const c=this.course,hall=this.hall(st)
    if(hall){
      const [foot,end]=this.mouth(hall,e?this.nearestMouth(hall,e):0)
      return {x:end.x,y:end.y,z:end.z,yaw:Math.atan2(end.x-foot.x,end.z-foot.z),d:trackD(hall,hall.z),way:[foot,end]}
    }
    let best:PlatformExit|undefined,range=Infinity
    for(const r of this.stairs(st)){
      const p=c.place(r.endD,r.endX,0),far=e?Math.sqrt((p.x-e.x)*(p.x-e.x)+(p.z-e.z)*(p.z-e.z)):0
      if(far<range){range=far;best=r}
    }
    if(!best){
      const x=st.side*(st.edge+1.3)*c.layoutSign(st.d),p=c.place(st.d,x,c.line.train.floor)
      return {x:p.x,y:p.y,z:p.z,yaw:c.frame(st.d).yaw,d:st.d}
    }
    const {d,x,y,endD,endX,endY}=best,foot=c.place(d,x,y),end=c.place(endD,endX,endY)
    const dx=end.x-foot.x,dz=end.z-foot.z,k=1.5/Math.sqrt(dx*dx+dz*dz)
    return {x:end.x,y:end.y,z:end.z,yaw:Math.atan2(dx,dz),d:endD,way:[foot,end,{x:end.x+dx*k,y:end.y,z:end.z+dz*k}]}
  }
  private up(who:Walker,built:(station:number)=>boolean,land:SeoulLand){
    const c=this.course,{eye:{x,z},feet,wish,stuck}=who
    for(const st of c.stations){
      if(!built(st.index))continue
      const upper=this.hall(st)
      if(upper){
        for(const i of upper.mouths.keys()){
          const [foot,p]=this.mouth(upper,i),dx=p.x-foot.x,dz=p.z-foot.z,run=Math.sqrt(dx*dx+dz*dz)
          const u=dx/run,v=dz/run,on=(x-foot.x)*u+(z-foot.z)*v,off=(x-foot.x)*v-(z-foot.z)*u
          if(on<run*.6||on>run+1||Math.abs(off)>mouthWidth/2||wish.x*u+wish.z*v<.5)continue
          if(feet<foot.y-.5||feet>p.y+1.5)continue
          const {last}=this
          const e=last?.station===st.stop.name&&this.near(st,last)&&this.nearestMouth(upper,last)===i?last:this.outside(st,p,land)
          if(!e)continue
          this.last=e
          return this.street(e,trackD(upper,upper.z),land)
        }
      }
      for(const r of this.stairs(st)){
        // These stairs of the platform lead into the hall.
        if(upper?.flights.some(f=>Math.abs(trackD(upper,f.d)-r.d)<1))continue
        const p=c.place(r.endD,r.endX,r.endY)
        if(Math.abs(p.x-x)>40||Math.abs(p.z-z)>40)continue
        const foot=c.place(r.d,r.x,r.y),dx=p.x-foot.x,dz=p.z-foot.z,run=Math.sqrt(dx*dx+dz*dz)
        const u=dx/run,v=dz/run,on=(x-foot.x)*u+(z-foot.z)*v,off=(x-foot.x)*v-(z-foot.z)*u
        // Any wall ahead in the hall will do.
        const side=on>run?8:r.width/2+.3
        if(on<.6||on>run+hall||Math.abs(off)>side||wish.x*u+wish.z*v<.5)continue
        const level=(on:number)=>foot.y+(p.y-foot.y)*Math.min(1,on/run)
        // Go on to where the model ends. Many stairs run into a deck, or lie
        // under a lid. Others end in a hall: press against its wall.
        const above=feet-level(on),ahead=(m:number):[number,number,number]=>[x+u*m,level(on+m)+.1,z+v*m]
        // Some stairs go on for a few steps. The street may lie as high.
        const high=on>run&&Math.abs(feet-land.ground(x,z))>1?3.6:1.6
        if(above<-.9||above>high)continue
        const shut=on+.7<run?who.footing(...ahead(.7),.7)===undefined:
          // A slit behind the last step is no end.
          on<=run+.5&&who.brink(...ahead(.4))&&who.brink(...ahead(.7))
        // Time to look around the hall before its wall lets one out.
        if(!shut&&stuck<(on>run-1?.8:.25))continue
        const e=this.last?.station===st.stop.name?this.last:this.outside(st,p,land)
        if(!e)continue
        this.last=e
        return this.street(e,r.endD,land)
      }
    }
  }
  /** In front of an exit, looking away from it. */
  private street(e:Entry,d:number,land:SeoulLand):Arrival{
    const s=Math.sin(e.yaw),c=Math.cos(e.yaw),v=-e.length/2-1.3
    const x=e.x+s*v,z=e.z+c*v
    return {x,y:land.ground(x,z)+.2,z,yaw:e.yaw,d}
  }
  private outside(st:Platform,p:Point,land:SeoulLand){
    let best:Entry|undefined,range=Infinity
    for(const e of entrances){
      if(e.station!==st.stop.name||!this.near(st,e))continue
      const far=(e.x-p.x)*(e.x-p.x)+(e.z-p.z)*(e.z-p.z)
      if(far<range&&entranceLevels(land,e)){range=far;best=e}
    }
    return best
  }
}
