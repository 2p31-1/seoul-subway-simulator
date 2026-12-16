import {Course,type Track,type Tracks} from '../course.ts'
import {mix,smoothstep,type Dir} from '../lines.ts'
import type {Database,departure} from './network.ts'

// West from the station centre. The two branch stop_position nodes are
// at opposite ends of the station, NOT opposite one another.
const marker=99
export const islandPitch=8.4
const base=3.86
export function west(c:Course,station:number,d:number){
  if(c.line.code==='K2S')return (d-station+marker)*c.dir
  // On a rotated loop the endpoints, unlike intermediate stops, still
  // denote the leading cab. Do not move the stop to correct the chainage.
  return (station-d-(c.line.stops[0].code==='211'?marker:0))*c.dir
}

// https://m.blog.naver.com/ianhan/120116566741 (west-facing platform)
// https://www.redaily.co.kr/news/articleView.html?idxno=2599
// Estimated, not surveyed: the central pair crests above the south
// branch road. Keep the north road beside it, not crossing the mains.
export function seongsuProfile(profile:Track['profile'],stops:{d:number}[],labels:{code:string}[],dir:Dir,branch:boolean){
  for(let i=0;i<labels.length;i++){
    if(labels[i].code!=='211')continue
    const d=stops[i].d
    if(branch){
      const centre=d-marker
      profile.find(p=>p[0]===d)![2]=149-dir*marker
      profile.push([centre+dir*454,21.4,24])
    }else if(labels[i-dir]?.code==='210'){
      profile.push([d-(labels[0].code==='211'?marker:0)-dir*448,30.7,24])
    }
  }
  profile.sort((a,b)=>a[0]-b[0])
}

// Resolve adjacent lines lazily. Only a scenery cell containing the
// junction needs the other routes, and the four courses share a database.
const sources=new WeakMap<Track,()=>Course[]>()
const cache=new WeakMap<Database,Course[]>()
export function registerSeongsu(db:Database,pair:Tracks[string],build:typeof departure){
  const load=()=>{
    let roads=cache.get(db)
    if(!roads){
      roads=['K2','K2S'].flatMap(key=>{
        const {plan,tracks}=build(db,key,0,1)
        return ([1,-1] as const).map(dir=>new Course(plan.line,dir,tracks))
      })
      cache.set(db,roads)
    }
    return roads
  }
  for(const t of pair)sources.set(t,load)
}

// A row runs south to north at the station: south branch, eastbound
// main, westbound main, north branch. Distances along each path diverge
// on the turn. Each independently sampled road carries its own cant.
export type RoadPoint=[x:number,y:number,z:number,roll:number]
export function seongsuBounds(c:Course){
  if(!sources.has(c.track))return
  const branch=c.line.code==='K2S'
  const s=c.stations.find(s=>s.stop.code==='211'&&(branch||c.stations[s.index-c.dir]?.stop.code==='210'))!
  const sign=branch?c.dir:-c.dir
  const centre=s.d-west(c,s.d,s.d)*sign
  const start=5*Math.round((centre+sign*145)/5)
  const end=start+sign*530
  return {start,end,sign,centre,branch}
}
export function seongsuRows(c:Course){
  const bounds=seongsuBounds(c)
  if(!bounds)return
  const {start,sign,branch,centre}=bounds
  const [east,westbound,north,south]=sources.get(c.track)!()
  const roads=[south,east,westbound,north]
  const own=branch?(c.dir===1?3:0):(c.dir===1?1:2)
  const axes=[-islandPitch,0,base,base+islandPitch]
  const origins=roads.map(r=>r.stations.find(s=>s.stop.code==='211')!.d-(r.line.code==='K2S'?marker:0))
  const rows=Array.from({length:107},(_,i)=>{
    const d=start+sign*i*5,w=(d-centre)*sign
    return roads.map((r,k):RoadPoint=>{
      const main=k===1||k===2
      const forward=(main?-1:1)*r.dir
      const local=c.place(d,(axes[own]-axes[k])*(own<2?1:-1))
      if(k===own)return [local.x,local.y,local.z,local.roll*sign]
      // Continue the non-player line past the junction and out of the
      // local scene, rather than cutting it off just beyond the bridge.
      const passive=main===branch
      const run=w+(passive?Math.max(0,i-85)*(main?1:9):0)
      const p=r.frame(origins[k]+forward*run)
      const t=smoothstep(0,12,i)
      const u=passive?0:smoothstep(88,106,i)
      const far=c.place(d,-base)
      return [mix(mix(local.x,p.x,t),far.x,u),mix(mix(local.y,p.y,t),far.y,u),
        mix(mix(local.z,p.z,t),far.z,u),mix(mix(local.roll*sign,p.roll*forward,t),far.roll*sign,u)]
    })
  })
  return {...bounds,rows}
}

export type Junction=NonNullable<ReturnType<typeof seongsuRows>>
const cells=new WeakMap<Course,Junction>()
export function seongsuCell(c:Course,a:number,z:number){
  const bounds=seongsuBounds(c)
  if(!bounds||z<=Math.min(bounds.start,bounds.end)||a>=Math.max(bounds.start,bounds.end))return
  if(!cells.has(c))cells.set(c,seongsuRows(c)!)
  return cells.get(c)!
}

// East of 211 the four roads share a deck. Projected OSM nodes in metres
// along the station tangent; see docs/seongsu-track-layout.md. Track order
// is the same as on the west side. The middle pair is not a depot lead.
const scissors=[
  [119,147,174,1,2], // 625534092/093
  [200,228,257,0,1], // 625534088/089
  [200,228,257,2,3], // 625534090/091
]
export function eastYard(c:Course){
  if(!sources.has(c.track))return
  const branch=c.line.code==='K2S',sign=branch?-c.dir:c.dir
  const s=c.stations.find(s=>s.stop.code==='211'&&(branch||c.stations[s.index+c.dir]?.stop.code==='212'))!
  const centre=s.d+sign*west(c,s.d,s.d)
  // On the outbound shuttle the measured road ends at the west platform
  // marker. Replace its extrapolated tail from the back of the train.
  const start=5*Math.round((branch&&c.dir===1?s.d-45:centre+sign*110)/5)
  const first=(start-centre)*sign
  // Ways 909585304/305 stop at nodes 5906079882/3 (498 m east).
  // Leave another 2 m of slab for the frame behind each buffer.
  const count=Math.round((500-first)/5)
  const [east,westbound]=sources.get(c.track)!()
  const origin=(r:Course)=>r.stations.find(st=>st.stop.code==='211')!.d
  const a=origin(east),b=origin(westbound)
  const own=branch?(c.dir===1?3:0):(c.dir===1?1:2)
  const offsets=[islandPitch,0,-base,-base-islandPitch]
  const rows=Array.from({length:count+1},(_,i)=>{
    const d=start+sign*i*5,u=first+i*5
    const south=east.frame(a+u),north=westbound.frame(b-u)
    // The yard narrows beyond the islands. Ease the map's two sharp
    // vertices before the lateral crossovers, leaving room for both cars.
    // A loop starting at 211 still places the platform around its
    // directional cab marker. Keep the entire boarding envelope clear.
    const shifted=!branch&&c.line.stops[0].code==='211'&&c.dir===1
    const factor=shifted?smoothstep(205,247,u):smoothstep(145,200,u)
    const pitch=mix(islandPitch,4.05,factor)
    const blend=shifted?factor:branch&&c.dir===-1?smoothstep(145,195,u):smoothstep(first,branch?90:158,u)
    return offsets.map((offset,k):RoadPoint=>{
      const local=c.place(d,sign*(offset-offsets[own]))
      const main=k<2?south:north
      const r=k===0||k===3?pitch:0
      const x=main.x-main.dz*r,z=main.z+main.dx*r
      const join=!branch&&k!==own&&r===0?smoothstep(425,490,u):0
      if(!branch&&k===own)return [local.x,local.y,local.z,local.roll*sign]
      return [mix(local.x,x,blend*(1-join)),mix(local.y,main.y,blend*(1-join)),
        mix(local.z,z,blend*(1-join)),0]
    })
  })
  const links=scissors.flatMap(([begin,mid,finish,left,right])=>{
    const index=(v:number)=>Math.round((v-first)/5)
    const i=index(begin),j=index(finish)
    return [[left,right],[right,left]].map(([from,to])=>{
      const path=rows.slice(i,j+1).map((row,n):RoadPoint=>{
        if(n===0)return row[from]
        if(n===j-i)return row[to]
        const u=first+(i+n)*5
        const t=u<=mid?.5*(u-begin)/(mid-begin):.5+.5*(u-mid)/(finish-mid)
        const p=row[from],q=row[to]
        return [mix(p[0],q[0],t),mix(p[1],q[1],t),mix(p[2],q[2],t),mix(p[3],q[3],t)]
      })
      return {i,path}
    })
  })
  // The K2 scene resumes its normal pair here. On K2S there is no
  // following track section, so carry both mains beyond the buffers
  // using K2 geometry. The outside slots become the deck edges only.
  if(branch)for(let i=1;i<=130;i++){
    const u=first+(count+i)*5
    // Match the ordinary K2 scene outside the yard: equal chainages
    // on independently digitised lines drift apart on the next curve.
    const p=east.frame(a+u),q=east.place(a+u,-base)
    const main:RoadPoint=[p.x,p.y,p.z,p.roll],opposite:RoadPoint=[q.x,q.y,q.z,p.roll]
    rows.push([main,main,opposite,opposite])
  }
  return {start,end:start+sign*(rows.length-1)*5,sign,branch,rows,links,buffers:count}
}
export type Yard=NonNullable<ReturnType<typeof eastYard>>
const yards=new WeakMap<Course,Yard>()
export function yardCell(c:Course,a:number,z:number){
  if(!sources.has(c.track))return
  if(!yards.has(c))yards.set(c,eastYard(c)!)
  const yard=yards.get(c)!
  if(yard.branch?z>yard.start&&yard.sign===1||a<=yard.start&&yard.sign===-1:
    z>Math.min(yard.start,yard.end)&&a<Math.max(yard.start,yard.end))return yard
}
