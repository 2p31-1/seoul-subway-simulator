import type {Course,Platform} from '../course.ts'
import {origin,span as mastSpan} from './catenary.ts'
import {mix} from '../lines.ts'
import {platformEnd,platformReach,railCentre} from './turnout.ts'
import {gwangmyeongLayout} from './gwangmyeong.ts'
import {changeoverSections,changeoverWarning} from '../seoul/changeover.ts'

// SR 도시철도 시스템 일반 (2022), table 6-3, figures 6-11, 6-33,
// 6-38, 8-17 to 8-19 and 8-22. Seoul's OA-13229 inventory (2026-02) records
// ATS equipment on Lines 1 and 2, including the secondary system on 2.
// These are visual placements on our alignment, not signalling survey data.
export type Control='ats'|'metro-ats'|'mixed'|'atc'|'ato'|'atp'|'cbtc'
export type SignalRole='departure'|'home'|'block'|'circuit'|'route'
export interface Signal {
  d:number
  role:SignalRole
  control:Control
  station:number
  reverse:boolean
  id:number
  // End of this block and end of its next block, in travel coordinates.
  end:number
  following:number
  single?:[number,number]
}
export type Marker={post?:number}&(
  |{kind:'grade';d:number;gradient:number;length:number}
  |{kind:'curve';d:number;radius:number;left:boolean;cant?:number;exit?:boolean}
  |{kind:'metres';d:number;hundreds:number}
  |{kind:'speed';d:number;limit:number}
  |{kind:'power';d:number;action:'warning'|'coast'|'resume';to:'AC'|'DC'}
  |{kind:'transition';d:number;to:Control})
export type Beacon={d:number;kind:'ats'|'balise'|'stop'|'tag';reverse:boolean}
export type WaysideSite=Marker|Beacon|{kind:'signal';d:number;signal:Signal}
export function controlAt(line:string,previous:string,next:string):Control{
  const a=+previous,b=+next
  switch(line.slice(0,2)){
    case 'K1':return Math.min(a,b)>=124&&Math.max(a,b)<=133?'metro-ats':'ats'
    case 'K2':return 'mixed'
    case 'K3':return 'atc'
    case 'K4':return Math.min(a,b)>=443?'ats':'atc'
    // Suin services share the Ansan corridor between Hanyang Univ.
    // and Oido. Use the Suin equipment west of the Suwon interface.
    case 'Kd':return Math.min(+previous.slice(1),+next.slice(1))>=245?'ats':'atc'
    // Seohae Rail, 업무보고 2022.9 p.7. Sosa–Wonsi converted to ATP
    // for through operation over the Daegok extension.
    case 'Kc':case 'Kf':case 'Kh':case 'Ki':return 'atp'
    case 'Kg':case 'Kk':case 'Km':case 'Kn':case 'Kb':return 'cbtc'
    default:return 'ato'
  }
}
const trackside=(control:Control)=>['ats','metro-ats','mixed','atp'].includes(control)

// The elevation function eases in and out of a constant slope. A break
// of grade is the intersection of its two tangents, halfway along the ease.
function gradients(c:Course,out:WaysideSite[]){
  const p=c.track.profile
  for(let i=1;i<p.length;i++){
    const [a,,r]=p[i-1],[b,,s]=p[i]
    const run=b-a-r-s
    if(run<10)continue
    const ease=Math.min(70,run*.145),start=a+r+ease/2
    const gradient=Math.round(c.grade(start+(run-ease)/2)*10000)/10
    if(Math.abs(gradient)>=.5)out.push({kind:'grade',d:start,gradient,length:Math.round(run-ease)})
  }
}

// Smooth short OSM chord errors and find each contiguous turn. The
// central curved run excludes the gentler entry/exit transitions.
function curves(c:Course,out:WaysideSite[]){
  let start=0,end=0,turn=0
  const samples:number[]=[]
  function finish(){
    if(end-start>=48&&samples.length>=6){
      samples.sort((a,b)=>a-b)
      const curvature=samples[Math.floor(samples.length*.75)]
      const radius=Math.round(1/curvature/5)*5
      if(radius>0){
        // Face the radius towards each approach. Use the modelled rise
        // between the two rail heads near the centre of this curve.
        const train=c.line?.train
        const steel=train&&train.gauge>0&&train.code!=='Kj'&&train.code!=='Kn'
        const cant=steel?Math.round(2000*railCentre(train.gauge)*Math.abs(Math.sin(c.frame((start+end)/2).roll))):undefined
        const entry:Marker={kind:'curve',d:start,radius,left:turn>0,cant}
        out.push(entry)
        if(c.stations.length)out.push({...entry,d:end,exit:true})
      }
    }
    samples.length=0;turn=0
  }
  for(let d=16;d<c.length-16;d+=8){
    const k=(c.curvature(d-12)+2*c.curvature(d)+c.curvature(d+12))/4
    if(turn&&(d-end>32||k*turn<0))finish()
    if(Math.abs(k)<1/2200)continue
    if(!turn){start=d;turn=Math.sign(k)}
    end=d;samples.push(Math.abs(k))
  }
  finish()
}
function distances(s:Platform,t:Platform,c:Course,out:WaysideSite[]){
  // Express and reverse courses use the same base chainage as the map.
  const a=s.stop.d/100,b=t.stop.d/100
  for(let i=Math.ceil(Math.min(a,b));i<Math.max(a,b);i++){
    const d=mix(s.d,t.d,(i-a)/(b-a))
    if(i>0&&(i%2===0||c.tunnel(d)))out.push({kind:'metres',d,hundreds:i})
  }
}

// Keep a clear metre around each mounting point, including cabinets on
// the tunnel walkway and the concrete bases of the overhead line masts.
function clearPost(c:Course,d:number,reserved?:Set<number>){
  for(const offset of [0,1.4,-1.4,2.8,-2.8,4.2,-4.2]){
    const at=d+offset
    const grid=c.tunnel(at)?at/24:(at-origin)/mastSpan
    if(Math.abs(grid-Math.round(grid))*(c.tunnel(at)?24:mastSpan)<1.2)continue
    const key=Math.round(at)
    if(reserved&&(reserved.has(key)||reserved.has(key-1)||reserved.has(key+1)))continue
    reserved?.add(key)
    return at
  }
  return d
}
function signalBoundary(c:Course,s:Platform,side:number){
  if(c.line.code==='K1G'&&s.stop.name==='광명'){
    const hall=gwangmyeongLayout(s.d,c.dir)
    return side<0?hall.start:hall.end
  }
  return platformEnd(c,s,side)
}
function stationPair(c:Course,s:Platform,t:Platform,reverse:boolean,control:Control,
  out:WaysideSite[],heads:Signal[]){
  const dir=reverse?-1:1
  const single=c.track.sections?.[Math.min(s.index,t.index)]?.single
  const start=signalBoundary(c,s,dir)+dir*26,end=signalBoundary(c,t,-dir)-dir*58
  // The single roads of Lines 6 and 7 run through to the buffer stop, the
  // one between Munsan and Imjingang through Uncheon.
  const approach=single&&!/^K[67]$/.test(c.line.code)&&(single[reverse?0:1]-end)*dir<0?single[reverse?0:1]-dir*54:end
  const span=(approach-start)*dir
  if(span<32)return
  const colour=trackside(control)
  const distance=control==='metro-ats'||control==='mixed'?177:
    control==='ats'?480:control==='atp'?660:control==='cbtc'?320:235
  const count=Math.max(1,Math.round(span/distance))
  const split=single||s.siding||t.siding
  for(let i=0;i<=count;i++){
    const d=clearPost(c,mix(start,approach,i/count))
    const role:SignalRole=colour?(i===0?'departure':i===count?'home':'block'):
      (i===0||i===count)&&split?'route':'circuit'
    const id=i===0?Number(s.platform)||1:i===count?Number(t.platform)||1:count-i
    heads.push({d,role,control,reverse,id,station:i===count?t.index:s.index,
      single:i===0?single:undefined,end:d,following:d})
    if(control==='ats'||control==='metro-ats'||control==='mixed'){
      out.push({kind:'ats',d:d-dir*20,reverse})
    }else if(control==='atp'){
      // Two beacons per group in the rail centreline.
      for(const delta of [6,9])out.push({kind:'balise',d:d-dir*delta,reverse})
    }else if(control==='cbtc'&&i!==count)out.push({kind:'tag',d:d-dir*7,reverse})
  }
  if(['ato','mixed','cbtc'].includes(control)){
    const front=t.d+dir*c.halfTrain
    for(const delta of [112,56,22,5])out.push({kind:'stop',d:front-dir*delta,reverse})
  }
}
const plans=new WeakMap<Course,WaysideSite[]>()
export function waysidePlan(c:Course):readonly WaysideSite[]{
  const cached=plans.get(c)
  if(cached)return cached
  const out:WaysideSite[]=[]
  const forward:Signal[]=[],back:Signal[]=[]
  // The cab passes each board when the formation centre reaches the event.
  for(const section of changeoverSections(c)){
    const entry=section.start+c.halfTrain,warning=entry-changeoverWarning
    if(section.signal)out.push({kind:'transition',d:warning,to:section.signal==='ATS'?'ats':'atc'})
    if(section.power){
      out.push({kind:'power',d:warning,action:'warning',to:section.power},
        {kind:'power',d:entry,action:'coast',to:section.power},
        {kind:'power',d:section.end+c.halfTrain,action:'resume',to:section.power})
    }
  }
  for(let i=0;i<c.stations.length-1;i++){
    const s=c.stations[i],t=c.stations[i+1]
    const control=controlAt(c.line.code,s.stop.code,t.stop.code)
    stationPair(c,s,t,false,control,out,forward)
    stationPair(c,t,s,true,control,out,back)
    distances(s,t,c,out)
  }
  // A terminal must still show a stop signal beyond its buffer end.
  for(const heads of [forward,back]){
    const first=heads[0]
    if(!first)continue
    const reverse=first.reverse,terminal=c.stations[reverse?0:c.stations.length-1]
    const finalControl=reverse?first.control:heads.at(-1)!.control
    const side=reverse?-1:1
    const d=clearPost(c,signalBoundary(c,terminal,side)+side*24)
    if(trackside(finalControl))heads.push({d,role:'departure',control:finalControl,reverse,id:1,
      station:terminal.index,end:d,following:d})
    heads.sort((a,b)=>a.reverse?b.d-a.d:a.d-b.d)
    for(let i=0;i<heads.length;i++){
      const h=heads[i]
      h.end=heads[i+1]?.d??(h.reverse?-180:c.length+180)
      h.following=heads[i+2]?.d??(h.reverse?-180:c.length+180)
      out.push({kind:'signal',d:h.d,signal:h})
    }
  }
  for(const [d] of c.track.zones){
    if(d>0&&d<c.length&&c.limit(d-3)!==c.limit(d+3))out.push({kind:'speed',d,limit:c.limit(d+3)})
  }
  gradients(c,out)
  curves(c,out)
  out.sort((a,b)=>a.d-b.d)
  if(c.stations.length){
    // The two-track template does not represent the eight roads inside
    // Gwangmyeong. Its dedicated hall supplies the internal equipment.
    if(c.line.code==='K1G'){
      const st=c.stations.find(s=>s.stop.name==='광명')
      if(st){
        const hall=gwangmyeongLayout(st.d,c.dir)
        for(let i=out.length-1;i>=0;i--){
          if(out[i].d>=hall.start-5&&out[i].d<=hall.end+5)out.splice(i,1)
        }
      }
    }
    const reserved=new Set([...forward,...back].map(h=>Math.round(h.d)))
    for(const m of out){
      if(m.kind==='signal'||'reverse' in m)continue
      // The plate still reports the alignment at d. Only the physical
      // support shifts a few metres to avoid the nearby obstruction.
      let post=m.d
      if(c.line.code==='Kh'){
        const st=c.nearest(post),side=post<st.d?-1:1
        if(st.outside&&Math.abs(post-st.d)<platformReach(c,st,side)+6)
          post=platformEnd(c,st,side)+side*6
      }
      m.post=clearPost(c,post,reserved)
    }
  }
  plans.set(c,out)
  return out
}
export function sitesIn(c:Course,a:number,z:number,emit:(site:WaysideSite)=>void){
  const plan=waysidePlan(c)
  let l=0,h=plan.length
  while(l<h){
    const mid=(l+h)>>>1
    if(plan[mid].d<a)l=mid+1
    else h=mid
  }
  for(let i=l;i<plan.length&&plan[i].d<z;i++)emit(plan[i])
}
