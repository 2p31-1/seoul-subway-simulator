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
      // The railway continues beyond the river to the tunnel mouth.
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
// The road turns away before the south portal (OSM 1042090896).
// The final open curve is estimated from 2:53–3:00 of GjxTana-niU.
export function cheongdamRoofEnd(c:Course,span:{a:number,b:number}){
  return (c.dir===1?span.b:span.a)-104*c.dir
}
export function coveredCheongdam(c:Course,d:number){
  return c.line.code==='K7'&&spans(c).some(s=>s.a<=d&&d<=s.b&&c.dir*(d-cheongdamRoofEnd(c,s))<=0)
}
export const onTruss=(c:Course,d:number)=>spans(c).some(s=>s.truss&&s.a<d&&s.b>d)
