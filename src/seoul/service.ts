import type {Dir,Journey} from '../lines.ts'
import type {Track} from '../course.ts'
import {unzip} from '../city.ts'

// Seconds since midnight of the service day. Zero arrival means a pass
// (except the first row). The optional fields record an inferred overtake.
export type Call=[station:number,arr:number,dep:number,passAt?:number,other?:string,leave?:number]
export type Run=[number:string,type:string,key:string,dir:Dir,calls:Call[]]
export type Booking={run:Run,day:number,at:number,runs:Run[]}
export type Service={start:number,day?:number,times:Record<number,Call>,passTimes?:Record<number,number>,opposing:Call[][],runs?:Run[]}
export const formatTime=(seconds:number)=>new Date(seconds*1000).toISOString().slice(11,19)
export const local=(r:Run)=>r[1].startsWith('일반')
export const corridor=(key:string)=>key==='K9X'?'K9':key
export const available=(key:string)=>/^K[1-9a-i]/.test(key)&&key!=='KcD'

// The two Line 5 files share indices up to Gangdong and diverge after it.
// Keep the other branch visible on the shared trunk, but never offer a
// truncated run for boarding or interpolate it onto the wrong platform.
export function corridorRuns(data:Run[],key:string){
  const base=data.filter(r=>r[2]===corridor(key))
  if(key!=='K5'&&key!=='K5M')return base
  const numbers=new Set(base.map(r=>r[0]))
  for(const [id,type,other,dir,calls] of data){
    if(other===key||numbers.has(id)||!other.startsWith('K5'))continue
    const shared=calls.filter(([i])=>i<=38)
    if(shared.length>1)base.push([id,type,other,dir,shared])
  }
  return base
}

export async function readRuns(key:string,day:number){
  const data:Run[]=JSON.parse(new TextDecoder().decode(await unzip('./data/service/'+key.slice(0,2)+'-'+day+'.bin')))
  return corridorRuns(data,key)
}
export function departures(runs:Run[],key:string,index:number,dir:Dir,day:number){
  const station=index+Number(key==='K9X')
  return runs.flatMap(run=>{
    if(run[2]!==corridor(key)||run[3]!==dir||key==='K9X'&&local(run))return []
    const at=run[4].findIndex(([i,a,b],j)=>i===station&&(a||!j)&&b)
    return at<0?[]:[{run,at,day,runs}]
  }).sort((a,b)=>a.run[4][a.at][2]-b.run[4][b.at][2])
}

export function applyBooking(plan:Journey,track:Track,booking:Booking,index:number){
  const {run,at,runs}=booking
  const [number,type,,,raw]=run
  const {line,start,dir}=plan
  const key=line.code,shift=Number(key==='K9X')
  const times:Record<number,Call>={}
  const passTimes:Record<number,number>={}
  const stopIndices:number[]=[]
  for(let j=at;j<raw.length;j++){
    const call=raw[j]
    const i=key==='K2'?start+dir*(j-at):call[0]-shift
    if(j!==at&&!call[1]){
      if(call[2])passTimes[i]=call[2]
      continue
    }
    times[i]=call
    stopIndices.push(i)
  }
  const destinationIndex=stopIndices.at(-1)!
  const destination=line.stops[destinationIndex].name
  const first=times[start]
  const t=first[3]?first[1]:first[2]-9.5
  plan.train={number,type,id:number,line:key,dir,from:start,to:null,destination,destinationIndex,
    delay:null,updatedAt:0,progress:0,segmentSeconds:0,basis:'timetable',stopIndices}
  const opposing:Call[][]=[]
  for(const other of runs){
    const calls=other[4]
    if(other[3]===dir||calls.at(-1)![1]<t||calls[0][2]>raw.at(-1)![1]+900)continue
    const result:Call[]=[]
    for(const [id,a,b] of calls){
      let i=key==='K2'?(id-index+43)%43:id-shift
      if(key==='K6'&&i<6)continue
      if(i<0)continue
      if(key==='K2'&&i===0&&(result.length===0?dir>0:dir<0))i=43
      const s=track.stops[dir===1?i:track.stops.length-1-i]
      if(s)result.push([s.d,a,b])
    }
    if(result.length>1)opposing.push(result)
  }
  track.service=plan.service={times,passTimes,start:t,day:booking.day,opposing,runs:/^K[2-8]/.test(key)?runs:undefined}
}

// Interpolate a train on the opposite track at simulated service time.
// Position in these rows is chainage in the player's direction of travel.
export function counterpart(calls:Call[],time:number){
  if(time< (calls[0][1]||calls[0][2])||time>(calls.at(-1)![2]||calls.at(-1)![1]))return
  for(let i=0;i<calls.length;i++){
    const [at,arr,dep]=calls[i]
    if(time<(arr||dep)&&i){
      const [from,,start]=calls[i-1]
      if(from<at)return // discontinuity at the circular line origin
      const dt=(arr||dep)-start
      const t=(time-start)/dt
      return {at:from+(at-from)*t,v:(from-at)/dt,dwell:0}
    }
    if(time<=dep)return {at,v:0,dwell:dep-time}
  }
}
