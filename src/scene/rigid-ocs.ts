import {LatheGeometry,Vector2} from 'three'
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
export function rigidSection(c:Course,d:number){
  // Use the exact zone boundary used by the track mesh at Gwanggyo.
  if(c.line.code==='Kg')return (c.track.zones.findLast(([start])=>start<=d)??c.track.zones[0])[1]===1
  return !!sectionAt(c,d)
}

const zinc=0xb5bcbf,shadow=0x656e73,aluminium=0xc3c5c2
// SR 도시철도 시스템 일반, figs. 7-12 and 7-24: 12 m bars and independent
// 10 m bracket spacing. The transverse insulator and steel drop are based
// on the cab view at 01:25. Cross-section and mounting dimensions estimated.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=192
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=205
// https://www.youtube.com/watch?v=K0zVF_Sr4Hk&t=85s
const longRod=new LatheGeometry(Array.from({length:13},(_,i)=>{
  const y=(i-6.5)/13
  return [new Vector2(.043,y),new Vector2(.088,y+.025)]
}).flat().concat(new Vector2(.043,.5)),7)

function rBar(b:Batch,a:number,z:number,axis:(d:number)=>number,roof:number,ceiling?:(d:number,x:number)=>number){
  const c=b.course,h=c.line.train.wire
  // Copper in the two jaws of the extruded lower flange. Sweep about the
  // same banked axis as the pantograph, separately for each running road.
  b.sweep('steel',a,z,[[-.011,h+.021],[0,h],[.011,h+.021]],0xbe8256,1,2,axis,undefined,true)
  b.sweep('steel',a,z,[[-.009,h+.014],[-.028,h+.034,.6],[-.048,h+.031],[-.048,h+.045],
    [-.026,h+.045,.55],[-.026,h+.127,.66],[-.051,h+.127],[-.051,h+.137],
    [.051,h+.137],[.051,h+.127],[.026,h+.127,.66],[.026,h+.045,.55],
    [.048,h+.045],[.048,h+.031],[.028,h+.034,.6],[.009,h+.014]],aluminium,1,2,axis,undefined,true)
  // Offset the joint grid by one metre so a clamp never shares a joint.
  for(let d=1+12*Math.ceil((a-1)/12);d<z;d+=12){
    const roll=b.frame(d).roll*c.layoutSign(d)
    const x=axis(d)-(h+.083)*Math.sin(roll),y=(h+.083)*Math.cos(roll)
    b.box('base',d,x,y,.091,.076,.51,shadow,0,0,roll)
    for(const offset of [-.16,.16])b.box('base',d+offset,x,y,.116,.043,.037,zinc,0,0,roll)
  }
  for(let d=10*Math.ceil(a/10);d<z;d+=10){
    const track=axis(d),side=track>0?1:-1
    const roll=b.frame(d).roll*c.layoutSign(d)
    const x=track-(h+.142)*Math.sin(roll),y=(h+.142)*Math.cos(roll)
    const post=x+side*1.34,arm=y+.109
    const station=c.nearest(d)
    const top=ceiling?ceiling(d,post):roof+(Math.abs(station.d-d)<=station.half?.39:-.015)
    // Roof plate, flanges and web of the H-shaped drop support.
    b.box('base',d,post,top-.041,.43,.119,.34,zinc)
    for(const f of [-1,1])b.box('base',d,post+f*.077,(top+arm-.13)/2,.025,top-arm+.13,.15,zinc)
    b.box('base',d,post,(top+arm-.13)/2,.149,top-arm+.13,.033,shadow)
    b.box('base',d,x+side*1.194,arm,.195,.192,.185,shadow)
    b.place(longRod,'base',d,x+side*.851,arm,1,.57,1,0x443e36,0,0,Math.PI/2)
    b.box('base',d,x+side*.54,arm,.121,.185,.178,zinc)
    b.box('base',d,x+side*.142,arm,.723,.072,.12,zinc)
    b.box('base',d,x,y+.043,.104,.1,.131,shadow)
    b.box('base',d,x,y,.168,.049,.202,aluminium,0,0,roll)
  }
}

/** Shared tunnel model. The T-bar's web locks the copper into the top
 * flange, which in turn is fastened to the tunnel through an insulator.
 * SR figs. 7-11–12 and §7.2.3.2.2 give a 5 m support spacing for T-bars.
 * https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=191
 * Retain the schematic 7.5 m pitch for unverified external corridors. */
export function tunnelOcs(b:Batch,a:number,z:number,axis:(d:number)=>number,
                          roof:number,ceiling:(d:number,x:number)=>number){
  const c=b.course,h=c.line.train.wire,code=c.line.code
  const station=c.nearest((a+z)/2),id=Number(station.stop.code)
  if(code==='Kd'||code==='K4'&&id>=435&&id<=442){
    rBar(b,a,z,axis,roof,ceiling)
    return
  }
  const metro=/^K[2356789a]/.test(code)||code.startsWith('K1')&&id>=124&&id<=133||code==='K4'&&id<435
  const pitch=metro?5:7.5
  b.sweep('steel',a,z,[[-.014,h+.023],[0,h],[.014,h+.023]],0x99684e,1,2,axis,undefined,true)
  b.sweep('steel',a,z,[[-.025,h+.017],[-.025,h+.041],[-.011,h+.041],[-.011,h+.105],
    [-.061,h+.105],[-.061,h+.128],[.061,h+.128],[.061,h+.105],[.011,h+.105],
    [.011,h+.041],[.025,h+.041],[.025,h+.017],[-.025,h+.017]],0x939898,1,2,axis,undefined,true)
  for(let i=Math.ceil((a-.23)/pitch);i*pitch+.23<z;i++){
    const d=i*pitch+.23,roll=b.frame(d).roll*c.layoutSign(d)
    const x=axis(d)-(h+.141)*Math.sin(roll),y=(h+.141)*Math.cos(roll)
    const top=ceiling(d,x)
    b.box('steel',d,x,y,.23,.055,.126,zinc,0,0,roll)
    b.pole('base',d,x,y+.116,.07,.201,0x968c6e)
    b.pole('base',d,x,y+.075,.131,.041,0xc5bdaa)
    b.box('steel',d,x,(top+y+.1)/2,.061,top-y-.21,.079,shadow)
    b.box('steel',d,x,top-.05,1.24,.132,.13,0x89908f)
  }
}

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
  if(c.line.code==='Kg'){
    if(!rigidSection(c,mid))return false
    rBar(b,a,z,axis,roof)
    return true
  }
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
    b.box('base',d,q-.141*Math.sin(roll),y+.141*Math.cos(roll),.188,.069,.21,shadow,0,0,roll)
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
