import {random} from './geometry.ts'

// The wood of 인천대공원 comes up to the parapet on the park side of the
// viaduct before the tunnel, and scrub hangs over both walls of the cutting
// behind it. Front view D0nF5q4J4-s, 인천대공원 to 운연, 312 m and 909 m. The
// line is the map's own course of the rails; spacing and heights are
// estimates.
type Row={line:[number,number][],offsets:number[],pitch:number,low:number,tall:number}
const rows:Row[]=[
  {line:[[-19709,13094],[-19691,13103],[-19658,13126],[-19628,13153],[-19603,13184],[-19588,13208]],
    offsets:[8.5,13,19,26,34],pitch:6,low:3.2,tall:8.6},
  {line:[[-19362,13598],[-19339,13630],[-19316,13663],[-19295,13697],[-19279,13734]],
    offsets:[-22,-15.5,-9.5,9.5,15.5,22],pitch:7,low:2.6,tall:5.4}
]
type Plant=(x:number,z:number,height:number,width:number,seed:()=>number)=>void

/** Trees of one 250 m tile. The offsets count to the right of the line. */
export function unyeonWoods(i:number,j:number,plant:Plant){
  if(i<-80||i>-77||j<52||j>54)return
  for(const [n,{line,offsets,pitch,low,tall}] of rows.entries()){
    const seed=random(7319+n)
    let along=0
    for(let k=1;k<line.length;k++){
      const [a,b]=line[k-1],[u,v]=line[k],span=Math.hypot(u-a,v-b),dx=(u-a)/span,dz=(v-b)/span
      for(;along<span;along+=pitch)for(const o of offsets){
        const t=along+(seed()-.5)*pitch*.8,q=o+(seed()-.5)*3.4,edge=Math.abs(o)<10
        const x=a+dx*t-dz*q,z=b+dz*t+dx*q,h=(edge?low:tall)*(.75+seed()*.55),salt=seed()*4294967296
        // Every tile draws the same numbers and keeps its own trees.
        if(Math.floor(x/250)===i&&Math.floor(z/250)===j)plant(x,z,h,Math.min(h*(edge?1.05:.82),edge?3.4:8),random(salt))
      }
      along-=span
    }
  }
}
