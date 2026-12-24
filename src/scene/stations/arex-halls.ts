import type {Course} from '../../course.ts'
import type {Shed} from './arex-parts.ts'
import {cheongnaHall} from './arex-hall-cheongna.ts'
import {geomamHall} from './arex-hall-geomam.ts'
import {gyeyangHall} from './arex-hall-gyeyang.ts'
import {yeongjongRamp} from './arex-ramp.ts'
import {unseoHall} from './arex-hall-unseo.ts'
import {unseoPlaza} from './arex-unseo-plaza.ts'
import {yeongjongHall} from './arex-hall-yeongjong.ts'

/** Station buildings outside the platforms. Offsets are for the airport-bound course. */
export function hall(s:Shed,lo:number,hi:number){
  const code=s.st.stop.code
  if(code==='A06')gyeyangHall(s)
  else if(code==='A07')geomamHall(s)
  else if(code==='A071')cheongnaHall({...s,anchor:13.6},lo)
  else if(code==='A08'){unseoHall(s,hi);unseoPlaza(s)}
  // The headhouse stands apart from the tracks at its surveyed position.
  else if(code==='A072'){
    const site={...s,anchor:3.4}
    yeongjongHall(site)
    yeongjongRamp(site)
  }
}

// Both stations have the played course on an outer platform track, so the
// far platform track of the map falls outside the drawn station. It would
// repeat the same line under the entrance hall.
const lists=new WeakMap<Course,number[]>()
export function arexMappedSiding(c:Course,x:number,z:number){
  if(c.line.code!=='Ke')return false
  let at=lists.get(c)
  if(!at)lists.set(c,at=c.stations.filter(s=>s.siding==='outer'&&['A07','A072'].includes(s.stop.code)).map(s=>s.d))
  return at.some(d=>{
    const p=c.frame(d),u=x-p.x,v=z-p.z
    if(Math.abs(u)>400||Math.abs(v)>400)return false
    const t=u*p.dx+v*p.dz
    if(Math.abs(t)>330)return false
    const q=c.frame(d+t),side=(q.dx*(z-q.z)-q.dz*(x-q.x))*c.layoutSign(d+t)
    return side<-2.6&&side>-16
  })
}
