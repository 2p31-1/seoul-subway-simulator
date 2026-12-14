import type {Course} from '../course.ts'

export function spans(c:Course){
  const split=(c.track.water||[]).map(([a,b])=>[a,b] as [number,number])
  const merged:[number,number][]=[]
  for(const [a,b] of split){
    const prev=merged.at(-1)
    if(prev&&a-prev[1]<112)prev[1]=b
    else merged.push([a,b])
  }
  return merged.map(([a,b])=>{
    const length=b-a,mid=(a+b)/2
    if(c.track.han)return {a,b,mid,truss:false}
    if(c.line.code==='K7'){
      // The upper road continues beyond the river to the tunnel mouth.
      const station=c.stations.find(s=>s.stop.name==='자양')
      if(station){
        const edge=station.d+c.dir*(station.half+3)
        const portal=c.track.zones.find(([d,buried])=>c.dir*(d-edge)>0&&buried===(c.dir===1?1:0))
        if(portal&&Math.abs(portal[0]-edge)<1800){
          const lo=Math.min(edge,portal[0]),hi=Math.max(edge,portal[0])
          return {a:lo,b:hi,mid:(lo+hi)/2,truss:false}
        }
      }
    }
    const truss=c.line.code==='T'&&length>490
    const size=truss?1236:length+.24*Math.min(170,length)
    return {a:mid-size/2,b:mid+size/2,mid,truss}
  })
}
export const onTruss=(c:Course,d:number)=>spans(c).some(s=>s.truss&&s.a<d&&s.b>d)
