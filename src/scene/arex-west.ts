import type {Batch} from './geometry.ts'
import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import {spacing} from '../seoul/track-spacing.ts'
import {aerial,support,supports} from './catenary.ts'
import {railCentre} from './turnout.ts'
import {railAbutment,railCrosshead,railFoot,railPierSite} from './rail-ground.ts'
import {joinOpenings} from './yard-joins.ts'

// Distances and offsets projected onto the airport-bound OSM alignment from
// A04. Map the same observations onto the two slightly different running lengths.
function section(c:Course){
  if(c.line.code!=='Ke')return
  const dmc=c.stations[c.travelIndex(3)],magok=c.stations[c.travelIndex(4)]
  if(dmc?.stop.code!=='A04'||!magok)return
  const scale=(magok.d-dmc.d)/8546
  return {at:(t:number)=>dmc.d+t*scale,metres:(d:number)=>(d-dmc.d)/scale}
}

// Susaek connector. The two bores surface separately, flanking the running
// tracks. OSM ways 786503037/8/41–44, 330317137/180. Offsets are relative
// to the nearest through rail centre, measured outwards.
const south=[[2896,10.3],[2932,12],[2967,12.8],[3037,12.1],[3077,11.3],
  [3119,10],[3163,8.5],[3176,8.5],[3210,7.1],[3247,5.5],[3295,4],[3345,1],[3372,0]]
const north=[[2849,14],[2876,11.5],[2910,10.3],[2991,10.4],[3035,10.6],
  [3078,10.1],[3119,9.2],[3176,7.9],[3210,6.9],[3247,4.6],[3295,1.4],[3345,.5],[3371,0]]
function offset(row:number[][],t:number){
  if(t<=row[0][0])return row[0][1]
  for(let i=1;i<row.length;i++){
    const [a,x]=row[i-1],[z,y]=row[i]
    if(t<=z)return mix(x,y,(t-a)/(z-a))
  }
  return 0
}
function axis(c:Course,d:number,t:number,row:number[][]){
  const side=row===south?-c.dir:c.dir
  return (side>0?spacing(c,d):0)+side*offset(row,t)
}
export function susaekRails(c:Course,d:number){
  const t=section(c)?.metres(d)
  if(t===undefined||t<2849||t>3372)return []
  const out:number[]=[]
  for(const row of [south,north]){
    if(t>=row[0][0]&&t<=row.at(-1)![0])out.push(axis(c,d,t,row))
  }
  return out
}

type Section=NonNullable<ReturnType<typeof section>>

function connection(b:Batch,a:number,z:number,s:Section,row:number[][]){
  const c=b.course,from=s.at(row[0][0]),to=s.at(row.at(-1)![0])
  const start=Math.max(a,Math.min(from,to)),end=Math.min(z,Math.max(from,to))
  if(start>=end)return
  const x=(d:number)=>axis(c,d,s.metres(d),row)
  // Short, recessed mouths beside the main line. The dark lining lies
  // behind the portal, clear of the parallel main line in either direction.
  if(from>=a&&from<z){
    const q=x(from),back=from-c.dir*3
    b.box('rubber',back,q,2.75,5.38,7,.16,0x111518)
    for(const sign of [-1,1]){
      b.box('cement',from-c.dir*1.5,q+sign*2.81,2.54,.54,7.6,3.4,0xb1b2ad)
      b.box('paint',from+c.dir*.24,q+sign*2.8,2.2,.37,.47,.1,0xe4c444)
    }
    b.box('cement',from-c.dir*1.5,q,6.45,6.16,.74,3.4,0xbebeb4)
    b.box('base',from-c.dir*1.5,q,-.29,5.36,.48,3.4,0x4c4844)
  }
  // Sink the shoulder under the adjoining ballast at the switch. Existing
  // sleepers and clips serve both alignments in the last part of the merge.
  b.sweep('stone',start,end,[[-1.83,-.46],[-1.32,-.28],[1.32,-.28],[1.83,-.46]],0x9d9588,1.7,2,x)
  const g=railCentre(c.line.train.gauge)
  for(const q of [-g,g]){
    b.sweep('steel',start,end,[[q-.058,-.15],[q-.032,-.02],[q+.032,-.02],[q+.058,-.15]],
      0x795542,1,1.8,x,undefined,true)
    b.sweep('chrome',start,end,[[q-.0335,-.013],[q-.032,0],[q+.032,0],[q+.0335,-.013]],
      0xc9cdce,1,1.8,x,undefined,true)
  }
  for(let d=Math.ceil(start/.625)*.625;d<end;d+=.625){
    const dist=offset(row,s.metres(d))
    if(dist<.14)continue
    const width=Math.min(2.47,dist),side=row===south?-c.dir:c.dir
    b.box('sleeper',d,x(d)+side*(2.47-width)*.5,-.214,width,.12,.241,0x908e86,0,0,b.frame(d).roll*c.layoutSign(d))
  }
  aerial(b,start,end,x)
}

// Open track and the short underpass are separated by OSM 484938579/566.
// OSM bridge ways 1078962699/703, 484938587/561/538/518/499, 484898234.
// The two Susaek spans end on opposite sides of the short formation
// shared with the connectors (1011917964, 1011917965).
const decks=[[2051,2093],[2202,2226],[2268,2575],[2732,3110],[3137,3390],
  [3487,3678],[3879,4060],[4210,4397]]
const deckAt=(t:number)=>decks.find(([u,v])=>t>=u&&t<v)

export function arexWestCuts(c:Course){
  const s=section(c)
  return s?decks.flatMap(([u,v])=>[s.at(u),s.at(v)]):[]
}

// This stretch lies open on low decks, without the retaining walls of way.ts.
export function arexWestAt(c:Course,d:number){
  const t=section(c)?.metres(d)
  return t!==undefined&&t>=1600&&t<=7600
}

// The change from open fencing to grey noise panels beside the connector
// is estimated from https://www.youtube.com/watch?v=JE5gdh1exTA&t=35s
export function arexWest(b:Batch,a:number,z:number){
  const c=b.course,s=section(c),mid=(a+z)/2
  if(!s||c.tunnel(mid)||!arexWestAt(c,mid))return false
  if(c.track.water?.some(([u,v])=>mid>=u&&mid<v))return false
  for(const row of [north,south])connection(b,a,z,s,row)
  const gap=spacing(c,mid)
  const edge=(d:number,side:number)=>{
    const row=side===c.dir?north:south,t=s.metres(d)
    // The wing wall opens before the mouth of each connecting tunnel.
    const extra=offset(row,t)*smoothstep(row[0][0]-82,row[0][0]-8,t)
    return (side<0?0:spacing(c,d))+side*(extra+3.18)
  }
  // Gravel in the widening space between the two pairs of tracks, with a
  // covered cable trough beside each running rail. Taper before the points.
  for(const side of [-1,1]){
    const row=side===c.dir?north:south,origin=side<0?0:gap
    const from=s.at(row[0][0]),to=s.at(row===south?3295:3250)
    const start=Math.max(a,Math.min(from,to)),end=Math.min(z,Math.max(from,to))
    if(start>=end)continue
    const width=(d:number)=>Math.max(0,offset(row,s.metres(d))*.5-1.54)
    b.sweep('stone',start,end,[[-1,-.352],[-.84,-.315],[.84,-.315],[1,-.352]],0x958c7e,1.8,2,
      d=>origin+side*offset(row,s.metres(d))*.5,undefined,false,width)
    const line=()=>origin+side*2.22
    b.sweep('cement',start,end,[[-.22,-.37],[-.22,-.2],[.22,-.2],[.22,-.37]],0xa8a6a0,1.2,2,line)
    for(let d=Math.ceil(start/2)*2;d<end;d+=2)b.box('steel',d,line(),-.19,.43,.018,.046,0x605f58)
  }
  // Leave the edge open where a siding runs in.
  const openings=[-1,1].map(side=>joinOpenings(c,a,z,side))
  const n=Math.ceil((z-a)/3)
  for(let i=0;i<n;i++){
    const d=a+(z-a)*(i+.5)/n,step=(z-a)/n,t=s.metres(d)
    const lo=edge(d,-1),hi=edge(d,1),x=(lo+hi)/2
    // Slab and deep web under the tracks. The earth approach is retained at
    // the two ends, leaving an open view across the Susaek yard in between.
    const mouth=Math.max(1-smoothstep(1695,1940,t),smoothstep(7280,7530,t))
    const height=Math.max(.76,6.06*mouth)
    b.box('cement',d,x,-.91,hi-lo+.78,1.09,step+.39,0xa4a399)
    for(const side of [-1,1]){
      if(openings[side<0?0:1].some(([p,q])=>d>p&&d<q))continue
      const at=side<0?lo:hi
      const delta=edge(d+step/2,side)-edge(d-step/2,side)
      const yaw=-Math.atan2(delta,step),len=Math.hypot(delta,step)+.05
      b.box('cement',d,at,(height-1.34)/2,.28,height+1.34,len,0xb8b9b1,yaw)
      if(!deckAt(t)){
        const foot=Math.min(-1.52,railFoot(c,d,at,-10,.42+Math.abs(delta),len+.12))
        b.box('cement',d,at,(foot-1.26)/2,.42,-1.26-foot,len+.12,0xa4a399,yaw)
      }
      b.box('steel',d,at,height,.34,.095,len,0x828b87,yaw)
      if(t>=2770&&t<3490){
        b.box('base',d,at,1.68,.138,1.84,len,0x98a09c,yaw)
        for(const y of [1.2,1.65,2.1,2.56])b.box('steel',d,at,y,.179,.043,len,0x767e7d,yaw)
        b.box('steel',d,at,1.7,.21,2.05,.124,0xc0c5c0,yaw)
      }else{
        b.box('steel',d,at,height+.23,.074,.5,.075,0x989d9a)
        b.box('steel',d,at,height+.46,.068,.063,len,0x848d8c,yaw)
      }
    }
  }
  supports(a,z,d=>{
    const rails=[0,gap,...susaekRails(c,d)]
    support(b,d,rails,Math.min(...rails)-2.54,Math.max(...rails)+2.54)
  })
  const centre=(d:number)=>(edge(d,-1)+edge(d,1))*.5
  const run=deckAt(s.metres(mid))
  if(run)for(const d of [a,z]){
    if(run.some(t=>s.at(t)===d))railAbutment(b,d,centre(d),edge(d,1)-edge(d,-1)+.42)
  }
  supports(a-12,z+12,at=>{
    const deck=deckAt(s.metres(at))
    if(!deck||deck[1]-deck[0]<30)return
    const site=railPierSite(c,at,centre)
    if(!site||site.d<a||site.d>=z||deckAt(s.metres(site.d))!==deck)return
    const {d,posts}=site,x=centre(d)
    const left=Math.min(edge(d,-1),x+posts[0]-1.48),right=Math.max(edge(d,1),x+posts[posts.length-1]+1.48)
    const top=railCrosshead(b,d,(left+right)/2,-1.435,right-left,.99,1.61,0xa2a29c)+.09
    for(const offset of posts){
      const foot=Math.min(top-.52,railFoot(c,d,x+offset,-11.865,2.14,1.6))
      b.box('column',d,x+offset,(foot+top)/2,2.14,top-foot,1.6,0x95958c)
    }
  })
  return true
}
