import type {Course,Platform} from '../../course.ts'
import {fitOut,type Plan,type Style} from './fit-out.ts'
import {wonjongInterior} from './wonjong.ts'

// The underground stations of the Seohae Line share one fit-out: white enamel
// panels on a black skirting, a smooth hood that ends in an unbroken light
// band, round downlights and diffusers in a white ceiling and dark stone bands
// across the floor. Gimpo Airport and Bucheon Stadium, finished five years
// later, have grey panels and single ceiling lights instead of the band.
// Wall photographs from Sosa to Wonsi show no advert frames (389, 3351, 7102).
// Wonjong has two islands and its own fit-out. Dimensions are estimates.
const lights:Plan['lamps']=[['disc',2.05,2.1],['disc',2.85,2.8],['disc',4.7,2.1]]
const usual:Plan={wall:'panel',color:0xe1ded9,lamps:lights,ceiling:'panel',floor:'bands'}
const grey:Plan={wall:'panel',color:0x9c9c99,lamps:[['long',1.7,2.8],['disc',2.7,2.8],['long',4.5,2.8]],ceiling:'panel',floor:'bands'}
const plans:Record<string,Plan>={
  S13:{...grey,posts:{kind:'enamel',color:0x989a99,base:0x8f9191}},
  S15:{...grey,posts:{kind:'panel',color:0xdcd7d2}},
  S16:{...usual,dado:[.78,0x5a5b5e]},
  S17:{...usual,atlas:true},
  S18:usual,
  S19:usual,
  S20:{...usual,posts:{kind:'panel',color:0xdfdcd9}},
  S22:{...usual,posts:{kind:'enamel',color:0xe4e3e1,base:0x969792}},
  S23:usual,
  S24:{...usual,posts:{kind:'enamel',color:0xe2e1de,base:0x969792}},
  S25:{...usual,atlas:true},
  S26:{...usual,dado:[.78,0xb4b2af],lane:1.75},
  S27:{...usual,atlas:0xd18a2c},
  S28:usual
}
export const seohaeUnderground=(c:Course,st:Platform)=>
  c.line.code==='Ki'&&!st.outside&&(st.layout==='side'?plans[st.stop.code]:st.stop.code==='S14')||undefined

export const seohaeBank=25
/** Free width beside the stairs. From Sosa to Wonsi one end of a bank has two
 * escalators (6041, 6042, 211, 6044, 6046) and the other wide stairs with one
 * escalator along the wall (955, 19295, 45628, 212, 6045). */
export const seohaeLane=(code:string)=>code==='S13'||code==='S15'?3.5:2.75
const cove:Style={hood:'cove',bank:seohaeBank,lane:seohaeLane('S16'),mixed:true,partition:true,plaque:{at:[-40.4,-8.4,8.4,40.4],w:4.4,h:.66,y:1.9},
  maps:[0],seats:[-40.4,-8.4,5.4,8.4,40.4],ads:[],fire:[-11.7,11.7],vend:[],doors:[-43.6,43.6],
  signs:{platform:[-39,-5.6,5.6,39],exit:[-11.2,11.2],led:[-41.5,-2,2.4,41.5],dark:0x1c2550,width:2.3}}
const flat:Style={...cove,ads:[-3.1,3.1],hood:'flat',lane:seohaeLane('S13'),mixed:false,partition:false}
type Rest=Parameters<typeof fitOut>
export function seohaeInterior(b:Rest[0],st:Platform,aprons:Rest[2],labels:Rest[3],a:number,z:number,f:number,y:number){
  const code=st.stop.code
  if(code==='S14')return wonjongInterior(b,st,aprons,labels,a,z,f,y)
  fitOut(b,st,aprons,labels,a,z,f,y,plans[code],code==='S13'||code==='S15'?flat:cove)
}
