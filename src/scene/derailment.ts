import {Euler,Quaternion,Vector3} from 'three'
import type {Course,Frame} from '../course.ts'
import type {Derailment} from '../simulation.ts'
import {clamp,mix,smoothstep} from '../lines.ts'
import {random} from './geometry.ts'
import {spans} from './bridges.ts'
import {fenceOffset,gapAt,outerAxis,type Gap} from './way.ts'
import {railDecks} from './rail-ground.ts'

// The course of a derailment, worked out once when it begins. The couplers of
// the train are points joined by links of the length of a car. Points on the
// rails only brake. Points in the ballast lose speed much faster, so the cars
// behind push on, and a chain under pressure folds into a zigzag. This is a
// simple model of that, not a reconstruction of a real accident. Nothing
// depends on the frame rate, so any moment can be shown again.

/** Heights of the land and of the roofs on it, not finite where unknown. */
export interface Surroundings {
  ground:(x:number,z:number)=>number
  roof:(x:number,z:number)=>number
  /** Whether trees cover the land there. */
  woods?:(x:number,z:number)=>boolean
  /** Whether the raised bed of other tracks lies there. */
  yard?:(x:number,z:number)=>boolean
  /** How far a coupler may leave the track towards another train, by side. */
  beside?:(d:number,side:-1|1)=>number
  /** Whether a side track lies there. */
  siding?:(x:number,z:number)=>boolean
}
export type Impact={at:number;force:number;car:number;kind:'derail'|'crash'|'break'|'fall'}
export type Pose={position:Vector3;rotation:Quaternion}
/** Damage of a car: how far each end is crushed, in metres and from 0 to 1. */
export type Damage={front:number;rear:number;short:number;side:number;force:number}
type Limits={left:number;right:number;deck:boolean;closed:boolean
  /** Where the level ground beside the tracks ends. */
  verge:[left:number,right:number]}

const tick=1/120,every=2,cell=10
const columns=6
const fold=1.48
const unit=(x:number)=>Math.min(1,Math.max(0,x))

/** On a viaduct or a bridge. */
export const elevated=(c:Course,d:number)=>railDecks(c).some(s=>d>s.a&&d<s.z)||spans(c).some(s=>d>s.a&&d<s.b)
// Both shoulders of rail-ground.ts, whichever is higher: metres beyond the
// outermost track and the height above its rails.
const shoulder=[[2.5,-.48],[8.1,-4.58],[9.1,-4.63],[14.5,-10.4],[15.5,-10.48],[22.5,-17],[28.9,-25],[30.9,-36]]
/** Top of what carries the tracks at `d`, for something at the height `y`.
 * The ground of the land lies below it. There is room under a high viaduct. */
export function embankment(c:Course,d:number){
  const deck=elevated(c,d),p=c.frame(d),sign=c.layoutSign(d),a=outerAxis(c,d,-1)*sign,b=outerAxis(c,d,1)*sign
  const low=Math.min(a,b),high=Math.max(a,b)
  return (x:number,y:number,z:number)=>{
    const lateral=(z-p.z)*p.dx-(x-p.x)*p.dz,off=Math.max(low-lateral,lateral-high)
    if(deck)return off<=3.4&&p.y-y<6.5?p.y:-Infinity
    if(off<=shoulder[0][0])return p.y+shoulder[0][1]
    for(let i=1;i<shoulder.length;i++){
      const [u,h]=shoulder[i-1],[v,k]=shoulder[i]
      if(off<=v)return p.y+h+(k-h)*(off-u)/(v-u)
    }
    return -Infinity
  }
}

/** How far the couplers may stray at a point of the track. Structures and
 * buildings hold the train back. */
function limits(c:Course,d:number,around:Surroundings):Limits{
  const station=c.nearest(d)
  if(c.tunnel(d)||Math.abs(station.d-d)<station.half+8)return {left:.34,right:.34,deck:false,closed:true,verge:[3.2,3.2]}
  const p=c.frame(d),gap=gapAt(c,d)*c.layoutSign(d)
  const out:Limits={left:10.5,right:10.5,deck:false,closed:false,verge:[3.2+Math.max(0,-gap),3.2+Math.max(0,gap)]}
  for(const side of [-1,1] as const){
    let room=10.5
    const at=(offset:number)=>[p.x-p.dz*side*offset,p.z+p.dx*side*offset] as const
    const near=around.ground(...at(6))
    if(Number.isFinite(near)){
      // The parapets of a viaduct hold the cars. A bank only slows them down.
      if(p.y-near>8||p.y-near>1.6&&elevated(c,d)){room=1.6;out.deck=true}
      else if(near-p.y>1.1)room=2.9
    }
    for(let offset=4;offset<=12&&room>offset-2.4;offset+=2){
      const roof=around.roof(...at(offset))
      if(roof>p.y)room=Math.max(.9,offset-2.4)
    }
    room=Math.min(room,Math.max(.4,around.beside?.(d,side)??room))
    if(side<0)out.left=room
    else out.right=room
    for(const offset of [5,8,11])if(around.siding?.(...at(offset))){
      const i=side<0?0:1
      out.verge[i]=Math.max(out.verge[i],offset+3)
    }
  }
  return out
}

/** One run of the chain. `split` is a car that breaks in the middle at `when`. */
function run(c:Course,incident:Derailment,area:(d:number)=>Limits,around:Surroundings,split:number,when:number){
  const count=c.line.train.count,length=c.lengthOfCar
  const v0=incident.speed/3.6,strength=unit(v0/31),blocked=incident.cause!=='overspeed'
  const rng=random(7919+Math.round(incident.position*10)+incident.car*37)
  const front=incident.position+c.halfTrain
  // The middle of the broken car is one more point.
  const n=count+1+(split<0?0:1)
  const middle=split<0?-1:split+1
  const span=(j:number)=>middle>=0&&(j===middle-1||j===middle)?length/2:length
  const carOf=(j:number)=>middle<0||j<middle?j:j-1
  const d:number[]=[],x:number[]=[],y:number[]=[],z:number[]=[],vx:number[]=[],vy:number[]=[],vz:number[]=[]
  const off:boolean[]=[],lat:number[]=[],rest:number[]=[],crushed:number[]=[],noise:number[]=[]
  for(let j=0,at=front;j<n;j++){
    const p=c.frame(at)
    d.push(at);x.push(p.x);y.push(p.y);z.push(p.z)
    vx.push(p.dx*v0);vy.push(0);vz.push(p.dz*v0)
    off.push(false);lat.push(0);noise.push(.6+.4*rng())
    if(j<n-1){rest.push(span(j));crushed.push(0);at-=span(j)}
  }
  const roll=Array.from({length:count},()=>0),spin=roll.slice(),toppled=roll.slice(),landed=roll.map(()=>false)
  for(let i=0;i<count;i++)roll[i]=c.coach(front-length*(i+.5)).roll
  const impacts:Impact[]=[],bent=Array.from({length:count},()=>0)
  const crash=(at:number,force:number,j:number,kind:Impact['kind'])=>{
    const car=Math.min(count-1,carOf(j))
    // One blow is heard and seen once.
    if(force>.12&&!impacts.some(k=>k.car===car&&k.kind===kind&&at-k.at<.5))impacts.push({at,force:unit(force),car,kind})
  }
  const leave=(j:number,t:number)=>{
    if(off[j])return
    off[j]=true
    const p=c.frame(d[j]),sign=incident.side*(carOf(j)%2?-1:1)
    const kick=sign*noise[j]*(.35+v0*(blocked?.13:.085))
    vx[j]-=p.dz*kick;vz[j]+=p.dx*kick
    crash(t,.25+.5*strength,j,'derail')
  }
  // Which points start off the rails: both ends of the first affected car.
  const hit=Math.min(incident.car,count-1)
  const first=middle>=0&&hit>=middle?hit+1:hit
  const origin=d[first]
  leave(first,0)
  leave(Math.min(n-1,first+1),0)
  const wall=origin+(blocked?.25+.03*v0:Infinity)
  const px=x.slice(),pz=z.slice(),frames:Frame[]=d.map(at=>c.frame(at)),room:Limits[]=d.map(at=>area(at))
  const poses:number[]=[],ys=y.slice()
  const lift=d.map(()=>0)
  /** Where the bogies come to lie beside the rails. */
  const bed=(q:Frame,r:Limits,x:number,z:number,side:number)=>{
    const low=q.y-.33,earth=r.closed||r.deck?NaN:around.ground(x,z),reach=Math.abs(side)
    return Number.isFinite(earth)?mix(low,clamp(earth+.02,q.y-.4-Math.max(0,reach-r.verge[side<0?0:1])*.62,q.y+.7),smoothstep(2.1,5.4,reach)):low
  }
  let broken=split<0?Infinity:when,time=0
  const headings:number[]=[]
  const record=()=>{
    const body=(a:number,b:number,car:number,share:number)=>{
      const dx=x[a]-x[b],dy=y[a]-y[b],dz=z[a]-z[b],flat=Math.sqrt(dx*dx+dz*dz)||1
      let yaw=Math.atan2(-dx,-dz)
      const slot=poses.length/columns%(count+1),old=headings[slot]
      if(old!==undefined)while(yaw-old>Math.PI)yaw-=2*Math.PI
      if(old!==undefined)while(yaw-old<-Math.PI)yaw+=2*Math.PI
      headings[slot]=yaw
      // The origin of the whole car, whichever part this is.
      const u=.5+share
      poses.push(x[a]-dx*u,y[a]-dy*u,z[a]-dz*u,yaw,Math.atan2(dy,flat),roll[car])
    }
    for(let i=0;i<count;i++){
      const a=middle>=0&&i>split?i+1:i
      if(i===split){
        body(a,a+1,i,.5)
      }else body(a,a+1,i,0)
    }
    if(split>=0)body(middle,middle+1,split,-.5)
    else poses.push(0,0,0,0,0,0)
  }
  record()
  const kink=(j:number)=>{
    if(j<=0||j>=n-1)return 0
    const ax=x[j-1]-x[j],az=z[j-1]-z[j],bx=x[j]-x[j+1],bz=z[j]-z[j+1]
    return Math.abs(Math.atan2(ax*bz-az*bx,ax*bx+az*bz))
  }
  const steps=Math.round(10/tick)
  for(let step=1;step<=steps;step++){
    time=step*tick
    const late=1+Math.max(0,time-5.5)*.7
    for(let j=0;j<n;j++){
      const v=Math.sqrt(vx[j]*vx[j]+vz[j]*vz[j]),p=frames[j]
      const across=v?Math.abs(vz[j]*p.dx-vx[j]*p.dz)/v:0
      const drag=(off[j]?(j===first?8.4:3.6)+2.2*across:.9)*late
      const k=v>0?Math.max(0,1-drag*tick/v):0
      px[j]=x[j];pz[j]=z[j]
      x[j]+=vx[j]*k*tick;z[j]+=vz[j]*k*tick
    }
    for(let j=0;j<n-1;j++){
      const dx=x[j]-x[j+1],dz=z[j]-z[j+1],short=rest[j]-Math.sqrt(dx*dx+dz*dz)
      const most=(.12+1.05*strength)*(span(j)<length?.5:1)
      if(short>.012&&crushed[j]<most){
        // The ends of the cars give way before the chain does.
        const give=Math.min(short*.55,most-crushed[j])
        crushed[j]+=give;rest[j]-=give
      }
    }
    for(let k=0;k<18;k++){
      for(let j=0;j<n-1;j++){
        const dx=x[j]-x[j+1],dz=z[j]-z[j+1],now=Math.sqrt(dx*dx+dz*dz)||1
        const move=.5*(now-rest[j])/now
        x[j]-=dx*move;z[j]-=dz*move;x[j+1]+=dx*move;z[j+1]+=dz*move
      }
      for(let j=1;j<n-1;j++){
        // Two cars never fold shut, and a whole car does not bend at all.
        const stiff=j===middle&&time<broken
        const dx=x[j-1]-x[j+1],dz=z[j-1]-z[j+1],now=Math.sqrt(dx*dx+dz*dz)||1
        const full=rest[j-1]+rest[j],least=stiff?full:full*fold*.5
        if(now>=least)continue
        const move=.5*(least-now)/now
        x[j-1]+=dx*move;z[j-1]+=dz*move;x[j+1]-=dx*move;z[j+1]-=dz*move
        if(stiff){x[j]=(x[j-1]+x[j+1])/2;z[j]=(z[j-1]+z[j+1])/2}
      }
      for(let j=0;j<n;j++){
        const p=frames[j],ex=x[j]-p.x,ez=z[j]-p.z
        let along=ex*p.dx+ez*p.dz,side=ez*p.dx-ex*p.dz
        if(j===first&&d[j]+along>wall)along=wall-d[j]
        side=off[j]?clamp(side,-room[j].left,room[j].right):0
        x[j]=p.x+p.dx*along-p.dz*side
        z[j]=p.z+p.dz*along+p.dx*side
      }
    }
    let fastest=0
    for(let j=0;j<n;j++){
      const p=frames[j]
      d[j]+=(x[j]-p.x)*p.dx+(z[j]-p.z)*p.dz
      const q=frames[j]=c.frame(d[j])
      if(!off[j]){x[j]=q.x;z[j]=q.z}
      const side=lat[j]=(z[j]-q.z)*q.dx-(x[j]-q.x)*q.dz
      room[j]=area(d[j])
      let u=(x[j]-px[j])/tick,w=(z[j]-pz[j])/tick
      const v=Math.sqrt(u*u+w*w)
      if(v>v0){u*=v0/v;w*=v0/v}
      const change=Math.abs(u-vx[j])+Math.abs(w-vz[j])
      if(off[j]&&change>1.6)crash(time,(change-1.1)/9*(.45+.55*strength),j,'crash')
      // A chain that is still straight would stop dead behind the first car.
      // Its cars give a little, so the rear keeps pushing until it folds.
      const push=vx[j]*q.dx+vz[j]*q.dz-(blocked?15:7)*tick,now=u*q.dx+w*q.dz
      if(j>first&&push>now&&push>0){u+=q.dx*(push-now)*.985;w+=q.dz*(push-now)*.985}
      vx[j]=u;vz[j]=w
      fastest=Math.max(fastest,Math.sqrt(u*u+w*w))
      // The rest follow over the torn track, or are pulled off by a neighbour.
      if(!off[j]&&v>3.5&&(!blocked&&j>first&&Math.abs(d[j]-origin)<1.5||j>0&&Math.abs(lat[j-1])>.95||j<n-1&&Math.abs(lat[j+1])>.95))leave(j,time)
      if(!off[j]){y[j]=q.y;continue}
      if(step%6===j%6)ys[j]=bed(q,room[j],x[j],z[j],side)
      const under=ys[j]+lift[j]
      vy[j]-=9.8*tick
      // Sleepers and rails under the wheels.
      if(v>2&&y[j]-under<.03)vy[j]+=noise[j]*.42*Math.min(1,v/12)*(rng()>.93?1:0)
      y[j]+=vy[j]*tick
      if(y[j]<under){
        if(vy[j]<-1.9)crash(time,-vy[j]/9,j,'fall')
        y[j]=under;vy[j]*=-.2
      }
    }
    // A car is stiff. Over the edge of a bank its middle lies on the edge and
    // holds the end up, or the ballast would come through the floor.
    if(step%6===0){
      lift.fill(0)
      for(let j=0;j<n-1;j++){
        if(!off[j]&&!off[j+1])continue
        for(const u of [.25,.5,.75]){
          const at=mix(d[j],d[j+1],u),q=c.frame(at),px=mix(x[j],x[j+1],u),pz=mix(z[j],z[j+1],u)
          const crest=bed(q,area(at),px,pz,(pz-q.z)*q.dx-(px-q.x)*q.dz)
          const need=crest-mix(off[j]?ys[j]+lift[j]:y[j],off[j+1]?ys[j+1]+lift[j+1]:y[j+1],u)
          if(need<=0)continue
          const a=off[j]?1-u:0,b=off[j+1]?u:0,k=need/(a*a+b*b)
          lift[j]+=k*a;lift[j+1]+=k*b
        }
      }
    }
    for(let i=0;i<count;i++){
      const a=middle>=0&&i>split?i+1:i,b=i===split?a+2:a+1
      const p=frames[a],centre=(lat[a]+lat[b])/2,r=room[a]
      const slide=((vz[a]+vz[b])*p.dx-(vx[a]+vx[b])*p.dz)/2
      const loose=off[a]||off[b]
      if(!toppled[i]&&loose&&!r.closed&&!r.deck&&strength>(i?.6:.82)&&Math.abs(centre)>2.4&&Math.abs(slide)>2.7&&
        toppled.filter(Boolean).length<3)toppled[i]=Math.sign(slide)
      const rest=loose?-Math.sign(centre)*Math.min(r.closed?.05:.17,Math.abs(centre)*(r.closed?.12:.055)):p.roll
      const target=toppled[i]?-toppled[i]*1.36:rest,w=toppled[i]?2.7:6.2
      const before=roll[i]
      spin[i]+=((target-roll[i])*w*w-(toppled[i]?1.15:.75)*w*spin[i])*tick
      roll[i]+=spin[i]*tick
      if(toppled[i]&&Math.abs(roll[i])>1.36){
        if(Math.abs(before)<1.36&&!landed[i]){landed[i]=true;crash(time,.45+.5*strength,a,'fall')}
        roll[i]=-toppled[i]*1.36;spin[i]*=-.15
      }
    }
    if(split<0)for(let i=1;i<count-1;i++)if(!bent[i]&&kink(i)+kink(i+1)>.62)bent[i]=time
    if(split>=0&&time>=broken&&time-tick<broken)crash(time,.6+.4*strength,middle,'break')
    if(step%every===0)record()
    if(time>2.4&&fastest<.12&&step%every===0)break
  }
  return {time,poses,impacts,bent,crushed,kink,off,lat,strength,index:(i:number)=>middle>=0&&i>split?i+1:i}
}

const euler=new Euler()

/** A derailment from its first moment until everything has come to rest. */
export class Wreck {
  readonly duration:number
  readonly impacts:readonly Impact[]
  readonly damage:readonly Damage[]
  /** The car that breaks in two, or -1, and when. */
  readonly broken:number
  readonly breaks:number
  readonly strength:number
  /** In a tunnel or a station the train stays between the walls. */
  readonly closed:boolean
  /** Which cars have left the rails. */
  readonly loose:readonly boolean[]
  private readonly poses:number[]
  private readonly count:number
  private readonly start:number[]=[]
  constructor(c:Course,incident:Derailment,around:Surroundings){
    const count=this.count=c.line.train.count,length=c.lengthOfCar
    const cells=new Map<number,Limits>()
    const area=(d:number)=>{
      const k=Math.floor(d/cell)
      let out=cells.get(k)
      if(!out)cells.set(k,out=limits(c,(k+.5)*cell,around))
      return out
    }
    let best=run(c,incident,area,around,-1,0),broken=-1,breaks=0
    // The car bent most between its neighbours is the one that gives way.
    if(best.strength>.58&&count>3){
      let most=.62
      for(let i=1;i<count-1;i++){
        const bend=best.kink(i)+best.kink(i+1)+best.crushed[i]*.2
        if(bend>most){most=bend;broken=i}
      }
      if(broken>=0){
        breaks=clamp(best.bent[broken]||1.4,.7,best.time*.7)
        best=run(c,incident,area,around,broken,breaks)
      }
    }
    this.broken=broken;this.breaks=breaks
    this.strength=best.strength
    this.poses=best.poses
    this.impacts=best.impacts.sort((a,b)=>a.at-b.at)
    this.closed=area(incident.position+c.halfTrain).closed
    this.duration=Math.max(3.6,Math.round((best.time+1.4)*10)/10)
    const hit=Math.min(incident.car,count-1)
    this.loose=Array.from({length:count},(_,i)=>best.off[best.index(i)]||best.off[best.index(i)+(i===broken?2:1)])
    this.damage=Array.from({length:count},(_,i)=>{
      const a=best.index(i),b=a+(i===broken?2:1),s=best.strength
      const short=best.crushed[a]+(i===broken?best.crushed[a+1]:0)
      const nose=i!==hit?0:incident.cause==='overspeed'?.12+.42*s:.3+.7*s
      const front=unit(nose+best.kink(a)*.62*s+short*.42),rear=unit(best.kink(b)*.62*s+short*.42)
      return {front,rear,short,side:Math.sign(best.lat[a]+best.lat[b])||incident.side,force:Math.max(front,rear)}
    })
    // The couplers lie on the track, the bogies too. Close the small gap
    // between the two ways of placing a car while the slide begins.
    for(let i=0;i<=count;i++){
      const car=i===count?broken:i
      if(car<0){this.start.push(0,0,0,0,0);continue}
      const p=c.coach(incident.position+c.halfTrain-length*(car+.5)),o=i*columns
      const turn=p.yaw-this.poses[o+3]
      this.start.push(p.x-this.poses[o],p.y-this.poses[o+1],p.z-this.poses[o+2],
        turn-2*Math.PI*Math.round(turn/(2*Math.PI)),p.pitch-this.poses[o+4])
    }
  }
  /** Car `i`, or the rear part of the broken one at `i` = the number of cars.
   * `width` lifts a car lying on its side out of the ground. */
  pose(i:number,elapsed:number,width:number,out:Pose){
    const last=this.poses.length/(columns*(this.count+1))-1
    const f=clamp(elapsed/(tick*every),0,last),k=Math.min(last-1,Math.floor(f)),t=f-k
    const o=(k*(this.count+1)+i)*columns,q=o+(this.count+1)*columns,p=this.poses
    const at=(n:number)=>mix(p[o+n],p[q+n],t),ease=1-smoothstep(0,.45,elapsed)
    const s=i*5,roll=at(5)
    out.position.set(at(0)+this.start[s]*ease,at(1)+this.start[s+1]*ease+width*.5*Math.abs(Math.sin(roll))*unit((Math.abs(roll)-.2)*2),at(2)+this.start[s+2]*ease)
    out.rotation.setFromEuler(euler.set(at(4)+this.start[s+4]*ease,at(3)+this.start[s+3]*ease,roll,'YXZ'))
    return out
  }
}

/** The fences beside the track which the cars have run down in the end. */
export function trampled(c:Course,wreck:Wreck,start:number,width:number):Gap[]{
  if(wreck.closed)return []
  const pose={position:new Vector3(),rotation:new Quaternion()},corner=new Vector3(),out:Gap[]=[]
  for(let i=0;i<c.line.train.count+(wreck.broken<0?0:1);i++){
    wreck.pose(i,99,width,pose)
    let at=start+c.halfTrain-c.lengthOfCar*(i+.5)
    for(let k=0;k<6;k++){const q=c.frame(at);at+=(pose.position.x-q.x)*q.dx+(pose.position.z-q.z)*q.dz}
    const q=c.frame(at),sign=c.layoutSign(at)
    let low=0,high=0
    const reach=[-Infinity,-Infinity]
    for(const [u,v] of [[1,1],[-1,1],[1,-1],[-1,-1]]){
      corner.set(u*width/2,0,v*c.lengthOfCar/2).applyQuaternion(pose.rotation)
      const x=pose.position.x+corner.x-q.x,z=pose.position.z+corner.z-q.z
      const along=x*q.dx+z*q.dz,lateral=(z*q.dx-x*q.dz)*sign
      low=Math.min(low,along);high=Math.max(high,along)
      for(const s of [0,1])reach[s]=Math.max(reach[s],(s*2-1)*lateral)
    }
    for(const s of [0,1]){
      const side=s*2-1
      if(reach[s]>side*outerAxis(c,at,side)+fenceOffset-.3)out.push({side,a:at+low-1,z:at+high+1})
    }
  }
  return out
}

/** Share of the mains that still lights the train: it flickers and fails. */
export function mains(elapsed:number){
  if(elapsed<.16)return 1
  if(elapsed>1.5)return 0
  const beat=[.12,1,.05,.85,.3,0,.7,.08,.55,0,.34,.02,.2,0]
  return beat[Math.min(beat.length-1,Math.floor((elapsed-.16)/.1))]
}
/** The few battery lamps that come on after that. */
export const battery=(elapsed:number)=>smoothstep(1.55,2.1,elapsed)
/** The blows that are heard: the hardest, in the order they fall. */
export function heard(list:readonly Impact[],most=32){
  const order=list.map((_,i)=>i).sort((a,b)=>list[b].force-list[a].force).slice(0,most).sort((a,b)=>a-b)
  return order.map(i=>list[i])
}
