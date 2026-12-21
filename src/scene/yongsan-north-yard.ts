import type {Course} from '../course.ts'
import {mix,smoothstep} from '../lines.ts'
import type {Batch} from './geometry.ts'
import {gapAt} from './way.ts'
import {hanLayout,hanSiding} from './han.ts'
import {yongsanTracks} from './yongsan-tracks.ts'
import {railFoot} from './rail-ground.ts'

// Sections normal to OSM 308993740, in metres before Yongsan station.
// From east to west: Gyeongbu I down (27694985), relief (380059565),
// three sorting tracks (380059562/550/551), Gyeongbu I up (770798673).
// Small offsets under the skew bridges leave clearance for the wall piers.
// https://www.youtube.com/watch?v=vVKWyFbRGKY&t=4077s
const sections=[
  [-1210,14,17.9,17.9,17.9,17.9,22.5],
  [-1100,10.6,15.1,15.1,15.1,15.1,19.4],
  [-1000,9.5,13.8,13.8,13.8,13.8,19.2],
  [-950,9.5,13.5,13.5,15.1,15.1,19.5],
  [-900,9.6,13.6,13.6,17.6,17.6,21.7],
  [-850,10.2,14.8,17.3,20.6,20.6,25.4],
  [-800,10.6,15.1,20.5,23.5,25.7,29.7],
  [-750,11,15.2,20.3,24.8,29.1,33.1],
  [-700,10.9,15.1,23.1,27.7,32.3,36.6],
  [-650,11,15.4,27.4,31.9,37.1,41.5],
  [-625,11,15.9,28.8,33.4,39.9,44.3],
  [-600,11.1,16.5,29.6,34.5,42.5,46.8],
  [-575,11.5,16.6,29.9,34.8,44.6,48.8],
  [-550,12.4,16.5,29.7,34.6,46.2,50.6],
  [-500,14.2,18.4,28.8,34.1,42.6,53],
  [-450,15.6,19.8,27.6,33.1,41.4,54.7],
  [-400,17.3,21.8,28,36.4,43.6,57],
  [-350,17.9,22.5,33.1,42.4,46.4,59.8],
  [-260,17.4,22.4,40.7,45,51,58.6]
]
const start=-1100,end=-260

// Replace the coarse OSM scenery only inside the surveyed fan, including
// the short east sidings. The western maintenance depot stays independent.
export function yongsanNorthMapped(c:Course,x:number,z:number){
  if(!c.track.han||x< -1100||x> -557||z<3020||z>3960)return false
  const road=yongsanTracks(c)?.oneDown
  if(!road)return false
  let s=z-4247
  for(let j=0;j<4;j++){
    const p=road.point(s)
    s=p.s+(x-p.x)*p.dx+(z-p.z)*p.dz
  }
  if(s<start+12||s> -174)return false
  const p=road.point(s),q=(z-p.z)*p.dx-(x-p.x)*p.dz
  return q>(s< -505?-3:-22)&&q<sample(s,6)+6
}

function sample(s:number,column:number){
  let i=1
  while(i<sections.length-1&&sections[i][0]<s)i++
  const a=sections[i-1],b=sections[i],v=sections[Math.max(0,i-2)],w=sections[Math.min(sections.length-1,i+1)]
  const span=b[0]-a[0],t=Math.max(0,Math.min(1,(s-a[0])/span))
  const u=(b[column]-v[column])/(b[0]-v[0]),r=(w[column]-a[column])/(w[0]-a[0])
  return mix(a[column],b[column],t*t*(3-2*t))+span*t*(1-t)*((1-t)*u-t*r)
}

type Road={from:number,to:number,x:(s:number)=>number}
const cache=new WeakMap<Course,Road[]>()
function roads(c:Course){
  const stored=cache.get(c)
  if(stored)return stored
  const hub=yongsanTracks(c)!,d=hub.yongsan+end*c.dir,h=hanLayout(c,d)!
  // Use the very same platform slots as parallelTracks. The two eastern
  // commuter faces are taken by the flyover. Skip the playable pair too.
  const slots=[...h.positions,...hanSiding(c,d).slice(0,-2)].map((x,i)=>({x:x*c.dir,i}))
    .sort((a,b)=>a.x-b.x).slice(2).filter(o=>o.i!==h.pair&&o.i!==h.pair+1)
  const main=h.pair===4,reverse=main&&c.dir<0
  const origin=(s:number)=>{
    if(!main&&c.dir>0)return 0
    const p=c.frame(hub.yongsan+c.dir*s),q=hub.oneDown.point(s)
    return (q.z-p.z)*p.dx*c.dir-(q.x-p.x)*p.dz*c.dir
  }
  const lines:Road[]=[]
  const add=(from:number,column:number,slot:number,split:number)=>{
    const target=slots[slot].x
    const x=(s:number)=>{
      let q=origin(s)+(column?sample(s,column):0)
      // The generic Namyeong scenery omits the innermost road beside
      // the Line 1 formation. Tie into its surviving neighbour at the seam.
      if(!main&&column===1&&s< -1030)
        q=mix(origin(s)+sample(s,2),q,smoothstep(start,-1030,s))
      if(main&&(column===3||column===5)&&from< -800)q=mix(3.86,q,smoothstep(from,from+40,s))
      return mix(q,target,smoothstep(split,end,s))
    }
    lines.push({from,to:end,x})
  }
  if(main){
    // The express follows a main-line road. Draw the displaced Line 1
    // pair to its east and ease it into the local pair at the throat.
    add(start,0,0,-483)
    lines.push({from:start,to:end,x:s=>mix(origin(s)+4.54,slots[1].x,smoothstep(-483,end,s))})
  }else{
    // OSM 405672579 and 507937912 terminate south of the flyover.
    const east=c.dir>0?0:-3.86
    for(const i of [0,1]){
      const from=-474+i*27
      const lateral=i?-12.4:-17.6
      lines.push({from,to:end,x:s=>mix(mix(east,lateral+east,smoothstep(from,-368+i*15,s)),
        slots[i].x,smoothstep(-361,end,s))})
    }
  }
  if(reverse){
    // The northbound express is on the far western side of the fan.
    // Bring the intervening sidings back into the local pair in stages.
    for(const [column,from,slot,to] of [[1,start,0,-360],[2,start,1,-365],[3,-900,1,-325],[4,-850,1,-290]]){
      const parent=lines[slot]
      lines.push({from,to,x:s=>{
        let q=origin(s)+sample(s,column)
        if(column===4)q=mix(-3.86,q,smoothstep(from,from+45,s))
        return mix(q,parent.x(s),smoothstep(-498,to,s))
      }})
    }
    for(let i=0;i<8;i++){
      const from=-415-i*18
      lines.push({from,to:end,x:s=>slots[2+i].x*smoothstep(from,end,s)})
    }
  }else{
    // Expand into platform roads only after clearing both sets of piers.
    if(!main){
      add(start,1,2,-472)
      add(start,2,3,-465)
      add(-465,2,4,-465)
    }
    add(-900,3,main?2:5,-465)
    add(-850,4,main?4:6,-456)
    add(-1000,5,main?6:7,-450)
    add(start,6,9,-436)
    if(main){
      add(-465,3,3,-465)
      add(-456,4,5,-456)
      add(-450,5,7,-450)
    }
    add(-436,6,8,-436)
  }
  cache.set(c,lines)
  return lines
}

/** Every road of the yard at d with the playable pair, blades included. */
export function yongsanNorthRoads(c:Course,d:number){
  const h=c.track.han
  if(!h)return
  const s=(d-h.yongsan)*c.dir
  if(s<start||s>=end)return
  return [0,gapAt(c,d),...roads(c).filter(r=>s>=r.from&&s<r.to).map(r=>r.x(s)*c.dir)]
}
// Feed the same axes to both of way.ts's overhead-support passes. Using
// only the playable pair here puts poles in the diverging switch tracks.
export function yongsanNorthAxes(c:Course,d:number){
  const axes:number[]=[]
  const all=yongsanNorthRoads(c,d)
  if(!all)return
  for(const [i,x] of all.entries())if(i<2||axes.every(other=>Math.abs(other-x)>.5))axes.push(x)
  return axes.sort((a,b)=>a-b)
}

export function yongsanNorthYard(b:Batch,a:number,z:number){
  const c=b.course,h=c.track.han
  if(!h)return
  const lo=((c.dir>0?a:z)-h.yongsan)*c.dir,hi=lo+z-a
  if(lo>=end||hi<=start)return
  const at=(s:number)=>h.yongsan+s*c.dir
  const tracks=roads(c)
  // Upstream of the station fan the normal formation is just two tracks
  // wide. Keep a single bed underneath the whole yard across this seam.
  const u=at(Math.max(start,lo)),v=at(Math.min(end,hi))
  const bounds=(d:number)=>{
    let left=0,right=gapAt(c,d)
    const s=(d-h.yongsan)*c.dir
    for(const road of tracks){
      if(s<road.from||s>road.to)continue
      const x=road.x(s)*c.dir
      left=Math.min(left,x)
      right=Math.max(right,x)
    }
    return {mid:(left+right)/2,width:right-left+5.4}
  }
  // Preserve metre-scale ballast UVs as the formation changes width.
  const width=bounds((u+v)/2).width,w=width/2
  b.sweep('stone',Math.min(u,v),Math.max(u,v),[[-w,-2.35],[-w,-.585],[w,-.585],[w,-2.35]],
    0x867c72,2,3,d=>bounds(d).mid,undefined,false,d=>bounds(d).width/width,0,(d,x,y)=>{
      if(y> -2)return y
      const q=bounds(d)
      return Math.min(y,railFoot(c,d,q.mid+x*q.width/width,y))
    })
  for(const r of tracks){
    const u=Math.max(lo,r.from),v=Math.min(hi,r.to)
    if(v-u<.001)continue
    const left=at(c.dir>0?u:v),right=at(c.dir>0?v:u)
    const axis=(d:number)=>r.x((d-h.yongsan)*c.dir)*c.dir
    b.sweep('stone',left,right,[[-2.1,-1.98],[-1.99,-.53],[-1.36,-.274],[1.36,-.274],[1.99,-.53],[2.1,-1.98]],0x988f83,1.7,3,axis)
    for(const q of [-.751,.751]){
      b.sweep('steel',left,right,[[q-.07,-.15],[q-.035,-.03],[q+.035,-.03],[q+.07,-.15]],0x855239,1,2.5,axis)
      b.sweep('chrome',left,right,[[q-.034,-.03],[q-.034,0],[q+.034,0],[q+.034,-.03]],0xb7b2a4,1,2.5,axis)
    }
    for(const y of [c.line.train.wire,c.line.train.wire+.93])
      b.sweep('steel',left,right,[[-.017,y-.018],[-.017,y+.018],[.017,y+.018],[.017,y-.018]],0x554b3e,1,4,axis)
    for(let i=Math.ceil(u/.69);i*.69<v;i++){
      const s=i*.69,d=at(s),x=axis(d)
      if(i%7===0)b.box('base',d,x,c.line.train.wire+.46,.027,.93,.027,0x51463e)
      if(r.from!==start&&s<r.from+15||r.to!==end&&s>r.to-18)continue
      b.box('base',d,x,-.212,2.4,.124,.243,0x968b79)
    }
  }
}
