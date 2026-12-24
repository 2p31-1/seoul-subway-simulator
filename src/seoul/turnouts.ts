import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {scissorsAxes} from '../scene/gaehwa.ts'
import {geumjeongThrough} from '../scene/geumjeong.ts'
import {everlineAxes} from '../scene/stations/everline-yard.ts'
import {hanyangOuter,hanyangSide} from '../scene/hanyang-yard.ts'
import {incheonStart} from '../scene/incheon-terminal.ts'
import {oryuAxes} from '../scene/oryu-yard.ts'
import {platformReach,railCentre} from '../scene/turnout.ts'
import {depotLead} from '../scene/way.ts'
import {linkAxes} from '../scene/tunnel-links.ts'
import {roadAxes} from '../scene/wayside.ts'
import {joinOffset,joinsBetween} from '../scene/yard-joins.ts'
import {vergeLand} from '../scene/verge.ts'
import {yongsanNorthRoads} from '../scene/yongsan-north-yard.ts'
import {yardCell} from './seongsu.ts'

// The turnouts the train runs over, read from the roads the scene draws.
// Nothing here is a survey of switch numbers.
export interface Turnout{
  // Distance along the course of the tip of the blades and of the crossing.
  toe:number
  frog:number
  // The other road lies on this side of travel in the layout.
  side:-1|1
  // 1 or -1 when the train takes the curved road to the left or right.
  turn:-1|0|1
  // Cotangent of the angle of the crossing.
  number:number
}

// Offsets of the roads beside the player's. Some are drawn by modules of their
// own: the loops at Hanyang Univ. at Ansan, the yards at Oryu-dong and
// Seongsu, the points outside Gaehwa, the through tracks at Geumjeong, the
// crossovers of the EverLine and the sidings which come from the map. Those are only drawn in part. `whole` asks
// for all of their length.
type Axes=(d:number,whole?:boolean)=>number[]
function around(c:Course,a:number,z:number):Axes{
  const joins=joinsBetween(c,a,z),terminal=incheonStart(c)
  return (d,whole)=>{
    const out=yongsanNorthRoads(c,d)??roadAxes(c,d,false)
    const loop=hanyangSide(c,d,-1)
    if(loop)out.push(hanyangOuter(c,d)-loop)
    out.push(...oryuAxes(c,d),...scissorsAxes(c,d),...depotLead(c,d),...geumjeongThrough(c,d),...everlineAxes(c,d),...seongsuLinks(c,d),...linkAxes(c,d))
    // way.ts lays the mapped sidings in the open, clear of the platforms and
    // of the terminal at Incheon.
    const st=c.nearest(d)
    if(whole||!c.tunnel(d)&&!(terminal!==undefined&&(d-terminal)*c.dir>=0)&&(st.absent||Math.abs(d-st.d)>=platformReach(c,st,d-st.d)))for(const j of joins){
      const from=j.points[0][0],to=j.points.at(-1)![0]
      // Some come from another level and meet the running road beyond.
      if(d>=from&&d<=to&&Math.abs(mix(j.rise[0],j.rise[1],smoothstep(from,to,d)))<.4)out.push(joinOffset(j,d))
    }
    return out
  }
}
// The crossovers east of Seongsu are laid in world coordinates.
function seongsuLinks(c:Course,d:number){
  const yard=yardCell(c,d,d+.01),out:number[]=[]
  if(!yard)return out
  const p=c.frame(d),row=(d-yard.start)*yard.sign/5
  for(const {i,path} of yard.links){
    const n=Math.floor(row-i),t=row-i-n
    if(n<0||n+1>=path.length)continue
    const [x,,z]=path[n],[u,,v]=path[n+1]
    out.push(((mix(z,v,t)-p.z)*p.dx-(mix(x,u,t)-p.x)*p.dz)*c.layoutSign(d))
  }
  return out
}

const step=2
// The visible tip of a blade opens this far (see switchGeometry).
const blade=.069
function find(c:Course,a:number,z:number):Turnout[]{
  const out:Turnout[]=[]
  const gauge=2*railCentre(c.line.train.gauge)
  const axes=around(c,a-130,z+130)
  // Other roads on one side, nearest first. One on the same rails is no other.
  const beside=(d:number,side:number,whole=false)=>axes(d,whole).map(x=>x*side).filter(x=>x>.0005).sort((p,q)=>p-q)
  const within=(list:number[])=>list.findLast(x=>x<gauge)??-Infinity
  const beyond=(list:number[])=>list.find(x=>x>=gauge)??Infinity
  // How many are about to pass the point where the rails cross.
  const count=(list:number[],least:number)=>list.filter(x=>x>least&&x<gauge).length
  const nearest=(list:number[],x:number)=>list.reduce((p,q)=>Math.abs(q-x)<Math.abs(p-x)?q:p,Infinity)
  let last=[beside(a,-1),beside(a,1)]
  for(let d=a+step;d<=z;d+=step){
    const now=[beside(d,-1),beside(d,1)]
    for(const i of [0,1]){
      const side=i?1:-1,p=last[i],q=now[i]
      // One road can come in while another goes on to its blade.
      const least=count(p,.7)===count(q,.7)?.35:.7,n=count(p,least),m=count(q,least)
      const opens=n>m&&beyond(q)-within(p)<1?1:n<m&&beyond(p)-within(q)<1?-1:0
      if(!opens)continue
      let from=opens>0?d-step:d,to=opens>0?d:d-step
      const inside=Math.max(n,m)
      for(let k=0;k<16;k++){
        const at=(from+to)/2
        if(count(beside(at,side),least)>=inside)from=at
        else to=at
      }
      const frog=(from+to)/2
      // Follow the same road back to where its blade meets the stock rail,
      // which can be under a platform. Where it runs into a third road that
      // opens again, their meeting is the nearest it comes.
      let toe=frog,gap=gauge,pace=0
      while(gap>=blade&&(frog-toe)*opens<120){
        const next=nearest(beside(toe-opens,side,true),gap-pace)
        if(Math.abs(next-gap+pace)>.6||gap<=.7&&next>gap)break
        pace=gap-next
        toe-=opens
        gap=next
      }
      if(gap>.7||toe===frog)continue
      const slope=Math.abs(nearest(beside(frog+opens,side),gauge)-nearest(beside(frog-opens,side),gauge))/2
      // The road that turns away from the other one takes the curve.
      const bend=c.frame(Math.max(toe,frog)).yaw-c.frame(Math.min(toe,frog)).yaw
      const away=side*c.layoutSign(frog)*opens
      const turn=bend*away>slope/2?Math.sign(bend) as -1|1:0
      out.push({toe,frog,side,turn,number:Math.min(18,Math.max(8,1/slope))})
    }
    last=now
  }
  return out
}

const length=500
const cache=new WeakMap<Course,{land:boolean;parts:Map<number,Turnout[]>}>()
/** Turnouts on the player's road with a part between a and z, in order. */
export function turnoutsBetween(c:Course,a:number,z:number):Turnout[]{
  const {code,train}=c.line
  // Rubber tyres and the maglev have none that a wheel would hit.
  if(!code?.startsWith('K')||['Kj','Kn','Kp'].includes(train.code))return []
  // The mapped sidings are only known once the land is there.
  const land=!!vergeLand.get(c)?.joins
  let known=cache.get(c)
  if(!known||known.land!==land)cache.set(c,known={land,parts:new Map()})
  const out:Turnout[]=[]
  for(let i=Math.max(0,Math.floor((a-130)/length));i*length<=z+130&&i*length<c.length;i++){
    let part=known.parts.get(i)
    if(!part)known.parts.set(i,part=find(c,i*length,(i+1)*length))
    for(const t of part)if(Math.max(t.toe,t.frog)>=a&&Math.min(t.toe,t.frog)<=z)out.push(t)
  }
  return out
}
