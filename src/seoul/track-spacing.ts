import type {Course,Track} from '../course.ts'
import {clamp,mix,smoothstep} from '../lines.ts'

type Point=[number,number]
// First junction of the Mangwoo crossover (OSM 404546101), measured
// eastwards along both tracks from Jungnang's projected station centre.
export const jungnangFork=465
/** Yeokchon to Gusan on Line 6, one track served in one direction. */
export const loopStation=(code:string)=>/^61[1-5]$/.test(code)
export interface RunningSection {
  metres:number
  // Distances along this direction's track where the loop rails meet.
  single?:[number,number]
}

// Median distance to the return alignment away from station throats. Ignore
// long bridges, passing loops and fan-outs when inferring a typical track pair.
// Both route directions get the same median even if node density differs.
function sample(path:Point[],opposite:Point[]){
  let length=0
  const ds=path.map(([x,z],i)=>{
    if(i)length+=Math.hypot(x-path[i-1][0],z-path[i-1][1])
    return length
  })
  const separations:number[]=[]
  let index=1
  for(let j=0;j<15;j++){
    const d=length*(.22+.04*j)
    while(index<ds.length-1&&ds[index]<d)index++
    const t=(d-ds[index-1])/(ds[index]-ds[index-1]||1)
    const x=mix(path[index-1][0],path[index][0],t),z=mix(path[index-1][1],path[index][1],t)
    let best=Infinity
    for(let n=1;n<opposite.length;n++){
      const [a,b]=opposite[n-1]
      const dx=opposite[n][0]-a,dz=opposite[n][1]-b
      const u=clamp(((x-a)*dx+(z-b)*dz)/(dx*dx+dz*dz||1),0,1)
      best=Math.min(best,(x-a-u*dx)**2+(z-b-u*dz)**2)
    }
    separations.push(Math.sqrt(best))
  }
  return separations
}

// Lengths of the approach including the platforms. OSM alignment merges and
// the northbound KORAIL cab ride constrain these approximate turnout locations.
const loop:Record<string,number>={'연천':375,'전곡':339,'청산':360,'소요산':326,'동두천':555,'문산':445,'임진강':290,'도라산':304}
// Uncheon has no loop: photographs show one road at one platform (#29543,
// #31404), so the single road runs on from Munsan to Imjingang.
const through='운천'
const pairs=['연천 전곡','전곡 청산','청산 소요산','소요산 동두천','문산 운천','운천 임진강','임진강 도라산']

// On the four-track Gyeongin line the two mapped local roads straddle
// the express pair. gapAt adds the two 4.15 m offsets in sidingAt, so
// only the residual centre gap belongs here. Reject station fan-outs
// unless at least half the samples support a normal adjacent pair.
const outerRoad=(s:Track['stops'][number])=>s.parallel&&(s.siding==='outer'||s.siding==='through')
const adjacent=(x:number)=>x>=3.7&&x<=5.4

export function fitSections(line:string,stops:{name:string}[],f:Point[][],r:Point[][],tracks:[Track,Track]){
  const jangam=line==='K7'&&stops[0]?.name==='장암',sinnae=line==='K6'&&stops.at(-1)?.name==='신내'
  if(jangam||sinnae){
    // Both directions use OSM way 321131946 at Jangam. The common
    // vertices end at the turnout into 455642404 / 554737600. Sinnae is
    // the other end of Line 6, with one road at its platform. Extend
    // the single road past the drawable terminal margin to avoid a
    // second switch behind the stop. Other sections stay paired.
    const out=jangam?f[0]:f.at(-1)!.toReversed(),back=jangam?r.at(-1)!:r[0].toReversed()
    let shared=0
    for(let i=1;i<Math.min(out.length,back.length);i++){
      const [x,z]=out[i],[u,v]=back[back.length-1-i]
      if(Math.hypot(x-u,z-v)>.1)break
      shared+=Math.hypot(x-out[i-1][0],z-out[i-1][1])
    }
    if(shared>0)for(const [i,t] of tracks.entries()){
      const last=jangam?!!i:!i,d=last?t.stops.at(-1)!.d:0
      const sections:RunningSection[]=t.stops.slice(1).map(()=>({metres:3.86}))
      sections[last?sections.length-1:0].single=last?[d-shared,d+700]:[-700,shared]
      t.sections=sections
    }
    return
  }
  if(!/^K[1c-fhi]/.test(line))return
  const layout:RunningSection[][]=[[],[]]
  for(let i=0;i<f.length;i++){
    const j=f.length-i-1
    const measured=sample(f[i],r[j]).concat(sample(r[j],f[i])).sort((a,b)=>a-b)
    const median=(measured[14]+measured[15])/2
    const p=stops[i].name,q=stops[i+1].name
    // Never infer single track from coincident paths alone. Some route
    // relations use the same OSM way for both directions of a double track.
    const shared=pairs.includes(p+' '+q)&&median<.75
    const offset=line==='K1'&&outerRoad(tracks[0].stops[i])&&outerRoad(tracks[0].stops[i+1])?2*4.15:0
    const gap=median-offset
    const supported=!offset||measured.filter(x=>adjacent(x-offset)).length>=measured.length/2
    const metres=supported&&adjacent(gap)?Math.max(4,Math.round(gap*20)/20):4.3
    for(const k of [0,1]){
      const idx=k?j:i,st=tracks[k].stops
      const fit:RunningSection=layout[k][idx]={metres}
      if(shared)fit.single=[st[idx].d+(loop[k?q:p]??0),st[idx+1].d-(loop[k?p:q]??0)]
    }
  }
  const lone=stops.findIndex(s=>s.name===through)
  if(lone>0&&lone<f.length)for(const k of [0,1]){
    // Both sections carry the whole road, from one loop to the next.
    const i=k?f.length-lone:lone,[u,v]=[layout[k][i-1],layout[k][i]]
    if(u.single&&v.single)u.single=v.single=[u.single[0],v.single[1]]
  }
  tracks[0].sections=layout[0];tracks[1].sections=layout[1]
}

export function spacing(c:Course,d:number){
  const sections=c.track.sections
  if(!sections)return 3.86
  const s=c.before(d),section=sections[s.index]
  if(!section)return 3.86
  const pair=section.single
  if(c.line.code==='K6'||c.line.code==='K7')return pair?section.metres*smoothstep(0,122,Math.max(pair[0]-d,d-pair[1])):section.metres
  if(pair)return 4.3*smoothstep(0,122,Math.max(pair[0]-d,d-pair[1]))
  // Bring the tracks back to a common width on either side of a platform
  // instead of changing lateral position at a station-centre boundary.
  const next=c.stations[s.index+1],distance=Math.min(d-s.d-s.half,next.d-next.half-d)
  const typical=mix(4.3,section.metres,smoothstep(28,198,distance))
  const jungnang=s.stop.code==='K119'?s:next.stop.code==='K119'?next:undefined
  if(!jungnang)return typical
  // OSM 405047359/361 are the two through roads. The return paths
  // sampled above include the platform loops and the Gyeongchun fork.
  const u=(d-jungnang.d)*c.dir
  const main=mix(4.6,4.3,smoothstep(105,165,Math.abs(u)))
  return mix(main,typical,smoothstep(jungnangFork,620,Math.abs(u)))
}
export function sharedRoute(c:Course,d:number,margin=0){
  const section=c.track.sections?.[c.before(d).index]?.single
  return !!section&&d>=section[0]-margin&&d<=section[1]+margin
}
