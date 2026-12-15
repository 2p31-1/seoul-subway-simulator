import {random} from '../scene/geometry.ts'

// Both the cabin mesh and the per-car display count the same seats, in the
// same order. Camera clipping and turning off passenger rendering must not
// change the underlying passenger load.
export function seatDensity(hour:number){
  const h=hour%24
  if(h===7||h===8||h===18||h===19)return .71
  return h<5||h===23?.16:.41
}

export function seatPlan(car:number,density:number){
  const rng=random(341+car*169)
  return (available=true)=>{
    if(rng()>density||!available)return
    return {style:Math.floor(8*rng()),height:.977+rng()*.055}
  }
}

export function occupiedSeats(car:number,density:number,seats:number){
  let count=0
  const next=seatPlan(car,density)
  for(let i=0;i<seats;i++)if(next())count++
  return count
}
