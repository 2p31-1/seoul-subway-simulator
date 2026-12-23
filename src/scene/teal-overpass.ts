import {CylinderGeometry} from 'three'
import type {Batch} from './geometry.ts'
import type {Clearance} from './clearance.ts'
import type {SeoulLand} from './seoul-land.ts'

/**
 * The ring expressway past Daegok, chain salts 5008 (south) and 6687
 * (north) in seoul-streets.bin. Its two decks pass low over line 3 some
 * 880 m towards Hwajeong at about 27 degrees. A cab video (4:00-4:10) shows teal
 * plate girders under a pale slab and round white piers with flared caps.
 * https://www.youtube.com/watch?v=yHWBW80aEOk
 * Girder depth, pier radius and spacing are estimates from that video.
 */
export const ringRoad=([x,z,u,v,,,,,freeway,salt]:number[])=>!!freeway&&(salt===5008||salt===6687)&&
  Math.min(x,u)>=-14760&&Math.max(x,u)<=-13100&&Math.min(z,v)>=-10670&&Math.max(z,v)<=-4570
/** The same expressway between Baekseok and Daegok, some 570 m from Daegok.
 * The video (1:27-1:30) shows a pale green girder over the end of the cutting. */
const westSpan=([x,z,u,v,,,,,freeway,salt]:number[])=>!!freeway&&(salt===3814||salt===6894)&&
  Math.min(x,u)>=-15480&&Math.max(x,u)<=-15200&&Math.min(z,v)>=-7560&&Math.max(z,v)<=-7230
export const tealSpan=(row:number[])=>!!row[5]&&(ringRoad(row)||westSpan(row))
/** The map has two lanes per deck, 14 m apart. The real decks meet. */
export const ringLanes={width:13.6,lanes:4}
/** Room under the road surface for slab and girders. */
export const tealDepth=2.75

const shaft=new CylinderGeometry(1,1,1,20,1),flare=new CylinderGeometry(1.75,1,1,20,1)
type Strip=(q:number,y:number,w:number,d:number,color:number,lo?:number,hi?:number)=>void
export function tealGirders(b:Batch,row:number[],a:number,z:number,overlap:number,strip:Strip,land:SeoulLand,clearance:Clearance){
  const [x,s,u,v,width]=row,length=Math.hypot(u-x,v-s)
  const lo=-overlap,hi=length+overlap
  for(const q of [-.5,.5])strip(q*(width+.1),-.42,.34,.84,0xc3c3ba,lo,hi)
  for(const q of [-.44,-.15,.15,.44]){
    const outer=Math.abs(q)>.4
    strip(q*width,-1.62,.16,1.72,outer?0x3fae95:0x2c7566,lo,hi)
    strip(q*width,-2.52,.62,.1,outer?0x37a08a:0x2c7566,lo,hi)
  }
  for(let t=4;t<length;t+=8)strip(0,-1.6,width*.88,.7,0x2a6a5d,t-.09,t+.09)
  if(length<24)return
  const yaw=-Math.atan2(u-x,v-s)
  // Keep the pier beside the running lines on the skew crossing.
  for(const t of [.5,.24,.76,.08,.92]){
    const px=x+(u-x)*t,pz=s+(v-s)*t,top=a+(z-a)*t-tealDepth+.15
    if(clearance.floor(px,pz,width*.6,4,yaw)!==-Infinity)continue
    const foot=Math.min(top-3,land.ground(px,pz)-1)
    if(land.onTrack(px,pz,4,4,0))continue
    b.block('cement',px,top-.55,pz,width*.8,1.1,2.3,0xd6d5ce,-yaw)
    b.solid(flare,'cement',px,top-1.75,pz,1.3,1.3,1.3,0xd6d5ce)
    b.solid(shaft,'cement',px,(top-2.4+foot)/2,pz,1.3,top-2.4-foot,1.3,0xd6d5ce)
    break
  }
}
