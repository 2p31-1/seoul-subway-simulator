import type {Course} from '../course.ts'
import {yongsanTrainPath} from './yongsan-tracks.ts'

type Row={number:string,type:string,line:string,days:string,stops:[string,number][]}
export type YongsanPassage={
  number:string,kind:'eum',days:string,forward:1|-1,
  calls:{at:number,time:number}[]
}
type Rail=NonNullable<ReturnType<typeof yongsanTrainPath>>

// Distance references relative to Yongsan in the game's network. The Line 1
// and Gyeongui–Jungang station centres supply the *lengths* of the two legs,
// never the geometry of the flyover. There is no published intermediate time.
const seoul=-3150,cheongnyangni=12753
export function yongsanPassages(rows:Row[]){
  const paths=new Map<string,YongsanPassage>()
  for(const row of rows){
    if(row.type!=='KTX-이음'||(row.line!=='강릉선'&&row.line!=='중앙선'))continue
    const i=row.stops.findIndex(([name])=>name==='서울역')
    const j=row.stops.findIndex(([name])=>name==='청량리')
    if(i<0||j<0||Math.abs(i-j)!==1)continue
    const start=row.stops[i][1],end=row.stops[j][1]
    const forward=i<j?1:-1
    if((end-start)*forward<=0)continue
    // A coupled Gangneung/Jungang train has two numbers but uses the
    // same single track at the same time. Keep one background model.
    const key=start+'/'+end
    const shared=paths.get(key)
    if(shared){
      shared.days=[...new Set(shared.days+row.days)].join('')
      continue
    }
    const calls=[{at:seoul,time:start},{at:cheongnyangni,time:end}]
    if(forward<0)calls.reverse()
    paths.set(key,{number:row.number,kind:'eum',days:row.days,forward,calls})
  }
  return [...paths.values()]
}

export function yongsanTraffic(c:Course,rows:Row[]){
  if(!c.track.han&&c.line.code!=='Kc')return
  const rail=yongsanTrainPath(c)
  if(!rail)return
  // Leave the final turnout empty. The branch comes within 3.5 m of
  // the commuter road 269 m north of Yongsan, before the nominal rail end.
  return {rail:{...rail,end:Math.min(rail.end,-310)},paths:yongsanPassages(rows)}
}

// Both directions share one bridge. Keep a whole formation inside the
// mapped alignment, with the body supported by the two bogie pivots.
export function yongsanCars(rail:Rail,path:YongsanPassage,at:number,lengths:readonly number[]){
  let remaining=lengths.reduce((total,length)=>total+length,0)/2
  if(at-remaining<rail.start||at+remaining>rail.end)return
  return lengths.map((length,i)=>{
    const centre=at+path.forward*(remaining-length/2)
    remaining-=length
    const pivot=.35*length*path.forward
    return {i,p:rail.point(centre-pivot),q:rail.point(centre+pivot)}
  })
}
