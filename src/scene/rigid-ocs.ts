import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'

// MOLIT/KORAIL 01:26–01:44. The short open cutting at Sari keeps the rigid
// conductor from portal to portal. Outer steel masts give way to centre tees.
// https://www.youtube.com/watch?v=9Ea7jFvnkZQ&t=86s
// Songdo–Yeonsu tunnel (ordinary overhead on the open approaches) and the
// extension from Songdo towards Incheon, LS Cable report p.30.
// https://www.youtube.com/watch?v=pJRXAFrvnYg&t=80s
// https://www.lscns.co.kr/upload/download/LS_2015_reports_korean.pdf#page=30
// AREX R-bar reference, table 3. The two terminal halls use their roof beams.
// https://koreascience.kr/article/JAKO201505042695668.pdf#page=3
// Portal positions follow the simulated alignment. Pitch and sizes are estimates.
type Section={start:number,end:number,station:Platform}
const ranges=new WeakMap<Course,Section[]>()
function sections(c:Course){
  const cached=ranges.get(c)
  if(cached)return cached
  const result:Section[]=[]
  const portals=c.track.zones.filter((zone,i,zones)=>i&&zone[1]!==zones[i-1][1])
  for(const station of c.stations){
    const {d,half,stop}=station
    if(c.line.code==='Ke'){
      if(stop.code==='A10'||stop.code==='A11')result.push({start:d-half,end:d+half,station})
    }else if(stop.code==='K250'){
      // Include only the two adjoining tunnels and the daylight section
      // between them, regardless of the train's direction or stopping pattern.
      const before=portals.filter(([p])=>p<d),after=portals.filter(([p])=>p>d)
      const start=before.at(-2),end=after[1]
      if(start?.[1]===1&&end?.[1]===0)result.push({start:start[0],end:end[0],station})
    }else if(stop.code==='K267'){
      // Incheon is the terminal. In reverse, the very first zone is
      // underground, so it has no preceding aboveground portal.
      const before=portals.filter(([p])=>p<d),after=portals.filter(([p])=>p>d)
      const left=before.at(-1),right=after[0]
      if(left?.[1]===0)result.push({start:before.at(-2)?.[0]??-Infinity,end:left[0],station})
      if(right?.[1]===1)result.push({start:right[0],end:after[1]?.[0]??Infinity,station})
    }
  }
  ranges.set(c,result)
  return result
}

function sectionAt(c:Course,d:number){
  if(c.line.code!=='Kd'&&c.line.code!=='Ke')return
  return sections(c).find(r=>d>=r.start&&d<r.end)
}
export function rigidSection(c:Course,d:number){return !!sectionAt(c,d)}

const zinc=0xb5bcbf,shadow=0x656e73,aluminium=0xc3c5c2
function mast(b:Batch,d:number,x:number,top:number){
  b.pole('cement',d,x,-.21,.29,.82,0xa9a69e)
  b.pole('base',d,x,.242,.234,.093,shadow)
  b.pole('base',d,x,(top+.52)/2,.122,top-.04,zinc)
  for(const y of [top-.08,top+.08])b.pole('base',d,x,y,.147,.054,shadow)
  b.pole('base',d,x,top+.25,.132,.04,shadow)
}
function bracket(b:Batch,d:number,post:number,x:number,h:number){
  const sign=Math.sign(post-x)
  const arm=x+sign*.81,top=h+.68
  b.box('base',d,(arm+post)/2,top,Math.abs(arm-post)+.13,.112,.103,zinc)
  b.box('base',d,arm,h+.482,.083,.41,.094,zinc)
  b.box('base',d,arm+sign*.155,top-.079,.405,.079,.128,shadow)
  b.box('base',d,x+sign*.38,h+.283,.927,.057,.073,aluminium)
  for(let i=0;i<5;i++)b.box('base',d,x+sign*(.3+.071*i),h+.283,.044,.141,.137,0x373b40)
  b.box('base',d,x,h+.217,.079,.174,.1,shadow)
}

export function rigidOcs(b:Batch,a:number,z:number,axis:(d:number)=>number,roof:number){
  const c=b.course,mid=(a+z)/2
  const section=sectionAt(c,mid)
  if(!section)return false
  const {station}=section,h=c.line.train.wire
  const airport=c.line.code==='Ke',outside=!airport&&!c.tunnel(mid)
  // Contact shoe at the pantograph height, clamped in the split foot of the bar.
  b.sweep('steel',a,z,[[-.013,h+.023],[0,h],[.013,h+.023]],0x966344,1,2,axis,undefined,true)
  b.sweep('steel',a,z,[[-.036,h+.018],[-.048,h+.109],[-.059,h+.109],[-.059,h+.139],
    [.059,h+.139],[.059,h+.109],[.048,h+.109],[.036,h+.018],[-.036,h+.018]],aluminium,1,2,axis,undefined,true)

  // A fixed grid around the station keeps clips unique across streamed cells.
  const pitch=10
  for(let i=Math.ceil((a-station.d)/pitch);station.d+i*pitch<z;i++){
    const d=station.d+i*pitch,x=axis(d)
    const roll=b.frame(d).roll*c.layoutSign(d)
    const q=x-h*Math.sin(roll),y=h*Math.cos(roll)
    b.box('base',d,q,y+.141,.188,.069,.21,shadow)
    if(outside){
      if(Math.abs(d-station.d)<=station.half){
        // One centre post shared by both tracks, emitted on the outer pass.
        if(x===0)continue
        mast(b,d,x/2,y+.68)
        bracket(b,d,x/2,q,y)
        bracket(b,d,x/2,q-x,y)
      }else{
        const post=x+(x===0?-2.69:2.69)
        mast(b,d,post,y+.68)
        bracket(b,d,post,q,y)
      }
    }else{
      const top=airport?6.4:roof
      b.box('base',d,q,top-.053,airport?.64:1.48,.117,.205,zinc)
      b.box('base',d,q,(top+y+.1)/2,.087,top-y-.27,.091,shadow)
      b.pole('base',d,q,y+.324,.066,.349,0x6c6254)
      for(let j=0;j<4;j++)b.pole('base',d,q,y+.218+j*.075,.112,.032,0xb8aea0)
    }
  }
  return true
}
