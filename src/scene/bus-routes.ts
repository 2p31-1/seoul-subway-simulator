import data from '../../native/metal/src/port/data/bus-stops.json' with {type:'json'}

export type BusStop={
  id:string
  name:string
  type:string
  x:number
  z:number
  blue:string[]
  green:string[]
}
export const busTerminals:Record<string,string[]>=data.routes
const cells=new Map<number,BusStop[]>()
const key=(ix:number,iz:number)=>ix*65536+iz
const cell=(n:number)=>Math.floor(n/250)
for(const stop of data.stops as BusStop[]){
  const k=key(cell(stop.x),cell(stop.z))
  if(!cells.has(k))cells.set(k,[])
  cells.get(k)!.push(stop)
}

export function nearbyBusStops(x:number,z:number,radius:number):BusStop[]{
  const found:BusStop[]=[]
  if(!Number.isFinite(x+z+radius)||radius<0)return found
  if(radius>2000)return (data.stops as BusStop[]).filter(stop=>(stop.x-x)**2+(stop.z-z)**2<=radius**2)
  for(let i=cell(x-radius);i<=cell(x+radius);i++)for(let j=cell(z-radius);j<=cell(z+radius);j++){
    const stops=cells.get(key(i,j))
    if(stops)for(const stop of stops)if((stop.x-x)**2+(stop.z-z)**2<=radius**2)found.push(stop)
  }
  return found
}

// The stop and its listed routes are from Seoul. The choice of vehicle for
// a nearby road is a scenery estimate, not a tracked bus or a route trace.
export function getBusRoute(x:number,z:number,kind:'blue'|'green',seed:number):string|undefined{
  let nearest:BusStop|undefined
  let best=240**2
  for(const stop of nearbyBusStops(x,z,240)){
    if(!stop[kind].length)continue
    const distance=(stop.x-x)**2+(stop.z-z)**2
    if(distance<=best){nearest=stop;best=distance}
  }
  const routes=nearest?.[kind]
  if(routes)return routes[Math.abs(Math.trunc(seed))%routes.length]
}
