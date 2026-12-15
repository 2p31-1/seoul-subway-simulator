import {clamp,mix,smoothstep} from '../lines.ts'
import type {Course,HanCrossing,Platform} from '../course.ts'

// Sections across K1 fast, K1 and K1S limited in seoul.json, projected
// normal to the outbound D track. Metres from its north abutment, then
// offsets east to west: B, A, D (down/up), C (down/up). OSM ways
// 298992058,311747034,311747058,37928390,315423454,299211069.
// The six roads bunch up before crossing the north bank. On the south
// bank A first diverges from D and then converges sharply towards it.
const sections=[
  [-500,-10.3,-5.2,0,5.7,15.2,22.6],
  [-450,-10.8,-5.4,0,6.4,11.3,16.8],
  [-300, -8.3,-3.9,0,4.0, 8.6,13.1],
  [-200, -9.0,-4.5,0,4.4, 9.0,13.5],
  [-100,-12.5,-8.5,0,4.2,13.5,17.6],
  [   0,-14.8,-10.3,0,4.4,17.1,21.1],
  [ 150,-16.7,-12.6,0,4.4,19.3,23.4],
  [ 340,-33.8,-15.7,0,4.4,21.9,26.2],
  [ 475,-44.2,-17.8,0,4.4,23.8,28.2],
  [ 750,-53.7,-22.2,0,4.4,27.6,32.3],
  [1111,-57.5,-28.2,0,4.4,32.3,37.4],
  [1161,-59.5,-31.8,0,4.5,30.1,35.6],
  [1211,-58.2,-33.6,0,4.6,28.7,34.2],
  [1261,-54.0,-34.0,0,4.8,24.4,29.4],
  [1311,-45.4,-30.9,0,4.1,19.5,24.4],
  [1361,-36.7,-27.8,0,4.1,17.1,21.8],
  [1411,-29.9,-22.5,0,4.6,17.0,21.7],
  [1461,-25.7,-16.9,0,4.9,17.1,21.8],
  [1511,-24.4,-14.9,0,4.5,16.7,21.2]
]
// On the curve the same cross section 300 m past D's south abutment
// lies farther along the outside roads than the inside ones.
const southRun=[332,319,300,296,287,284]
export function hanPosition(h:HanCrossing,d:number){
  return (d-h.north)/(h.south-h.north)
}
export function onHan(c:Course,d:number){
  if(!c.track.han)return false
  const t=hanPosition(c.track.han,d)
  return t>=0&&t<=1
}
// Station section in metres from the midpoint between local tracks.
// OSM rails 380135998, 380135997, 380136000, 380135999, 45121376,
// 299211068 and sidings 380136024 and 298992063.
const noryangjin=[-28,-18,-2.6,2.6,14.8,18.6]
// East to west under the mall. Platforms 2/3 and 4/5 occupy the
// wider intervals, followed by the single northbound face of 6.
// The centre spacings are estimates. Retain both ends of the existing
// ladder, including the two elevated lines to Hyochang Park.
const yongsan=[-38,-34,-22,-18,-6,-2,10,22,26,38,42,54,58,70]
const yongsanCentre=(pair:number)=>(yongsan[pair+2]+yongsan[pair+3])/2
const yongsanBlend=(pair:number,y:number)=>pair===4?0:1-smoothstep(115,260,Math.abs(y))

// KORAIL cab ride vVKWyFbRGKY at 1:07:20 shows the left-hand
// screen doors on 6. The opposite platform serves 4 and 5.
export function yongsanAprons(c:Course,st:Platform){
  const layout=hanLayout(c,st.d)!
  const origin=layout.gap/2-c.dir*yongsanCentre(layout.pair)
  return [1,3,5].map(i=>{
    const a=origin+c.dir*(yongsan[i]+st.edge)
    // Leave the back fence of 6 inside the platform, clear of intercity stock.
    const z=origin+c.dir*(yongsan[i+1]-st.edge-(i===5?.18:0))
    return {left:Math.min(a,z),right:Math.max(a,z),fence:i===5?c.dir:0}
  })
}

export function hanLayout(c:Course,d:number){
  const h=c.track.han
  if(!h)return
  const y=(d-h.yongsan)*c.dir,n=(d-h.noryangjin)*c.dir
  if(y< -650||n>460)return
  const t=hanPosition(h,d)
  const pair=h.road==='main'?4:h.road==='local'?2:0
  const road=pair+(c.dir===1?0:1)
  const m=t<0?(d-h.north)*c.dir:t>1?1111+(d-h.south)*c.dir*300/southRun[road]:1111*t
  let i=1
  while(i<sections.length-1&&sections[i][0]<m)i++
  const a=sections[i-1],b=sections[i]
  const f=clamp((m-a[0])/(b[0]-a[0]),0,1)
  const pos=(j:number)=>mix(a[j+1],b[j+1],f)
  const isNorth=t<=0
  const yard=isNorth?y:n
  // The unmapped ladder among the platform faces is illustrative.
  const blend=smoothstep(116,isNorth?495:260,isNorth?yard:-yard)
  const fade=1-smoothstep(146,isNorth?624:441,Math.max(0,isNorth?-yard:yard))
  const gauge=noryangjin[pair+1]-noryangjin[pair]
  const spread=pair===4?8.08:.14
  const approach=isNorth?3.86+spread*(1-smoothstep(105,216,Math.abs(yard))):mix(3.86,gauge,fade)
  const gap=mix(approach,pos(pair+1)-pos(pair),blend)
  const centre=c.dir*gap/2
  const shift=(pos(pair)+pos(pair+1))/2
  const hub=yongsanBlend(pair,y)
  const positions=noryangjin.map((_,j)=>{
    if(j===pair||j===pair+1)return j===road?0:gap
    const side=j<pair?-1:1,step=j<pair?pair-j:j-pair-1
    const far=isNorth?[10,22,26,38][step-1]:Math.abs(noryangjin[j]-noryangjin[pair]-gauge/2)
    const station=side*mix(gap/2,far,fade)
    const relative=mix(mix(station,pos(j)-shift,blend),yongsan[j+2]-yongsanCentre(pair),hub)
    return (centre+relative)*c.dir
  })
  return {positions,pair,gap,y}
}

// Positions of the extra Yongsan platform faces, shared by the yard
// formation, clearance envelope and overhead portals. Each additional
// siding tapers onto a running line outside the platform area.
export function hanSiding(c:Course,d:number){
  const h=hanLayout(c,d)
  if(!h)return []
  const {pair,positions:p,y,gap}=h
  const out:number[]=[]
  const spacing=[10,22,26,38,42,54,58,70]
  const hub=yongsanBlend(pair,y)
  for(const s of [-1,1]){
    const last=s<0?pair:4-pair
    const anchor=s<0?p[0]:p[5]
    for(let i=last;i<(s<0?4:8);i++){
      const cut=1-smoothstep(125+13*(i-last),370+28*(i-last),Math.abs(y))
      // The express approach has two extra yard roads east of the
      // active pair and two fewer at the west edge (14 total).
      let x=s*spacing[i]
      if(hub){
        const slot=s<0?pair+1-i:4+pair+i
        const yard=slot<0?yongsan[0]+4*slot:yongsan[slot]
        x=mix(x,yard-yongsanCentre(pair),hub)
      }
      out.push(mix(anchor,gap*.5+c.dir*x,cut))
    }
  }
  const cut=1-smoothstep(135,326,Math.abs(c.track.han!.noryangjin-d))
  out.push(p[1]+c.dir*4.6*cut,p[5]+c.dir*3.8*cut)
  return out
}
