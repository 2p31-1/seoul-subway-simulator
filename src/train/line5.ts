// Woojin set 501. Car order is defined from the Hanam / Macheon end.
// See Seoul's 2022 introduction photos and seat layout:
// https://mediahub.seoul.go.kr/archives/2003699
const cars=['5101','5201','5301','5401','5501','5601','5701','5001'] as const
export function lineFiveCar(lead:string,index:number){
  return cars[lead==='5001'?7-index:index]
}
type Named={name:string}
export function lineFiveLead(route:readonly Named[],calls:readonly Named[]|undefined,destination:string){
  const first=route.findIndex(s=>s.name===calls?.[0]?.name)
  const last=route.findIndex(s=>s.name===(calls?.at(-1)?.name||destination))
  return destination==='방화'||last>=0&&first>last?'5001':'5101'
}
export function lineFiveCollector(lead:string,index:number){
  const car=lineFiveCar(lead,index)
  return car==='5201'||car==='5601'
}

export const lineFiveSeats={ordinary:0xb67bc2,pregnant:0xe491ba,accessible:0x90c6da,priority:0xe5bf62}
export function lineFiveBench(a:number,b:number,side=1){
  const mid=(a+b)/2
  // The four pale blue seats sit between two wider pink ones on ONE row.
  // https://mediahub.seoul.go.kr/archives/2003699
  // https://news.seoul.go.kr/traffic/archives/27958
  const priority=b-a<2,accessible=side===1&&Math.abs(mid)<1
  const count=priority?Math.min(3,Math.floor((b-a)/.48)):6
  let z=mid-.24*count-(accessible?.05:0)
  return Array.from({length:count},(_,j)=>{
    const pink=accessible&&(j===0||j===count-1)
    const color=priority?lineFiveSeats.priority:pink?lineFiveSeats.pregnant:accessible?lineFiveSeats.accessible:lineFiveSeats.ordinary
    const from=z
    z+=pink?.53:.48
    return {from,to:z,color}
  })
}
