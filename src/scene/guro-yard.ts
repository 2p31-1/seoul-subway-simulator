import {spacing} from '../seoul/track-spacing.ts'
import {aerial,support,supports} from './catenary.ts'
import {ballast,trackBed} from './ballast.ts'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'

// Looking south from Sindorim. Guro platforms 1–9, followed by the two
// long-distance roads. The Gwangmyeong shuttle marker is 63 m farther south.
export const guroOffsets=[15.2,11,.3,-4.1,-15.3,-19.6,-30.3,-34.1,-45.7,-50.4,-55.2]
export function guroPlayer(c:Course){
  const up=c.dir<0
  if(c.line.code==='K1G')return up?4:8
  if(c.track.han?.road==='main')return up?9:10
  if(c.track.han?.road==='express')return up?5:7
  return c.line.code==='K1'?(up?1:3):(up?0:2)
}
const origins=new WeakMap<Course,number|null>()
export function guroStation(c:Course){
  if(!/^K1[SDG]?$/.test(c.line.code))return
  let origin=origins.get(c)
  if(origin===undefined){
    const st=c.stations.find(s=>s.stop.code==='141')
    origin=st?st.d-(c.line.code==='K1G'?63*c.dir:0):null
    origins.set(c,origin)
  }
  return origin??undefined
}

// Envelope of the running routes projected onto Guro's station axes.
// The offline yard tiles also contain these tracks, offset vertically
// from the game profile. Keep their generic rails and poles off the fan.
const footprint=[
  [-1671,-477,-449],[-1494,-408,-379],[-1278,-332,-292],[-1213,-309,-266],
  [-997,-229,-187],[-864,-185,-149],[-785,-166,-134],[-638,-137,-111],
  [-491,-109,-82],[-412,-94,-66],[-276,-68,-30],[-199,-57,-8],
  [-120,-54,9],[-50,-54,15],[145,-55,16]
]
export function guroMappedYard(c:Course,x:number,z:number){
  const t=-.663*(x+8460.7)+.748*(z-6938.5)
  if(t<footprint[0][0]||t>145||guroStation(c)===undefined)return false
  const q=-.748*(x+8460.7)-.663*(z-6938.5)
  let i=1
  while(t>footprint[i][0])i++
  const a=footprint[i-1],b=footprint[i],f=(t-a[0])/(b[0]-a[0])
  return q>=a[1]+f*(b[1]-a[1])-8&&q<=a[2]+f*(b[2]-a[2])+8
}

// Cross-sections normal to the Gyeongin down road. OSM 335346392,
// 772081513, 773670501, 772081517 and 772081521 at Sindorim, 634612733–6,
// 625354986, 1175012745, 773670502 and 634602538 on the Guro approach.
// Columns are running road 1 through 9 and up/down through roads. Coincident
// entries are one physical road. Hold the platform centres parallel through
// both stations. The north edge tapers into the simulator's two-track scene.
const station=guroOffsets.map(q=>q-guroOffsets[3])
const sections=[
  [-1480, 7.3,7.3,0,0,-4.7,-4.7,-4.7,-11.8,-11.8,-16,-20.2],
  [-1350,11.7,11.7,0,0,-4.3,-4.3,-4.3,-15.3,-15.3,-19.1,-22.9],
  [-1250,14,14,0,0,-4.1,-4.1,-4.1,-18.1,-18.1,-21.9,-25.7],
  [-870,14,14,0,0,-4.1,-4.1,-4.1,-18.1,-18.1,-21.9,-25.7],
  [-800,8.8,8.8,0,0,-4.9,-4.9,-4.9,-11.4,-11.4,-16.3,-20.8],
  [-750,7.9,7.9,0,0,-4.8,-4.8,-4.8,-9.6,-9.6,-14.4,-19.3],
  [-650,5.1,5.1,0,0,-5,-5,-5,-9.8,-9.8,-14.8,-19.8],
  [-550,5.5,5.5,0,0,-5.8,-5.8,-5.8,-9.8,-9.8,-14.7,-19.6],
  [-480,5.9,5.9,0,0,-5.2,-5.2,-5.2,-9.8,-9.8,-14.7,-19.6],
  [-400,7.9,7.9,0,0,-7.2,-7.2,-7.2,-11.3,-11.3,-15.7,-19.9],
  [-374,8.2,8.2,0,0,-7.7,-7.7,-7.7,-12.6,-12.6,-17.3,-21.3],
  [-350,8.5,8.5,0,0,-8.2,-8.2,-9.8,-14.2,-14.2,-18.9,-22.6],
  [-327,8.7,8.7,0,0,-8.1,-8.1,-10.7,-15.6,-15.6,-20.4,-24],
  [-300,9,9,0,0,-6.7,-8,-11.6,-17.2,-17.2,-22.1,-25.7],
  [-274,9.2,9.2,0,0,-6.2,-8.6,-12.7,-18.4,-18.4,-24,-27.6],
  [-250,10.2,9.3,1.3,0,-5.7,-9.3,-13.6,-19.5,-19.5,-26.1,-29.7],
  [-200,12.5,9.1,3.4,0,-6.3,-10.3,-16.2,-21.3,-26.1,-32.2,-36],
  [-150,16.2,12.2,4.3,0,-8,-12.2,-19.9,-24,-34,-39.1,-43.8],
  [-105,...station]
]
const north=-1740
// Divergence chainage, straight road, diverging road. The compact point
// machines and check rails are schematic, not a signalling survey.
const points=[[-374,4,6],[-327,4,5],[-274,1,0],[-274,3,2],[-250,7,8]]
const toes=[...new Set(points.map(p=>p[0]))]
export function guroLimits(c:Course){
  const centre=guroStation(c)
  return centre===undefined?[]:[north,-1480,...toes,-105,105,145].map(t=>centre+t*c.dir)
}
function crossSection(c:Course,d:number,t:number,player:number){
  if(t>=-105)return station
  const first=sections[0]
  if(t<first[0]){
    const ratio=Math.max(0,(t-north)/(first[0]-north))
    const pair=player<4?2:player<9?7:10
    const width=spacing(c,d)
    return station.map((_,i)=>(i<pair?width:0)*(1-ratio)+first[i+1]*ratio)
  }
  let j=1
  while(j<sections.length-1&&t>sections[j][0])j++
  const a=sections[j-1],b=sections[j],f=(t-a[0])/(b[0]-a[0])
  return station.map((_,i)=>a[i+1]+f*(b[i+1]-a[i+1]))
}
export function guroLayout(c:Course,d:number){
  const centre=guroStation(c)
  if(centre===undefined)return
  const t=(d-centre)*c.dir
  if(t<north-.0001||t>145.0001)return
  const player=guroPlayer(c)
  const raw=crossSection(c,d,t,player)
  const positions=raw.map(x=>x===raw[player]?0:(x-raw[player])*c.dir)
  const mate=[2,3,0,1,8,7,7,5,4,10,9][player]
  return {positions,player,t,gap:positions[mate]}
}

function fittings(b:Batch,a:number,z:number,origin:number,roads:(d:number)=>number[]){
  const dir=b.course.dir,at=(t:number)=>origin+t*dir
  const first=Math.min(a*dir,z*dir)-origin*dir,last=Math.max(a*dir,z*dir)-origin*dir
  if(first> -175||last< -374)return
  for(const [toe,main,branch] of points){
    if(first>toe+60||last<toe)continue
    const s=Math.sign(main-branch)*dir
    const d=at(toe+3)
    if(a<=d&&d<z){
      const x=roads(d)[main],q=x-1.57*s
      b.box('base',d,q,-.114,.57,.255,1.05,0x393e3c)
      b.box('steel',d,q,.036,.61,.055,1.09,0x8d938f)
      for(const side of [-1,1])b.box('steel',d+side*.23,x-.51*s,-.119,2.01,.054,.07,0x4d5150)
    }
    // Check rails flank the crossing where the two inner rails intersect.
    let k=1
    const spread=(r:number[])=>Math.abs(r[main+1]-r[branch+1])
    while(k<sections.length-1&&spread(sections[k])<1.502)k++
    const p=sections[k-1],q=sections[k]
    const centre=at(p[0]+(q[0]-p[0])*(1.502-spread(p))/(spread(q)-spread(p)))
    const start=Math.max(a,centre-2.46),end=Math.min(z,centre+2.46)
    if(start>=end)continue
    for(const i of [main,branch]){
      const side=i===main?-s:s
      const axis=(j:number)=>roads(j)[i]+side*(.632-.1*Math.max(0,Math.abs(j-centre)-1.62))
      b.sweep('rail-web',start,end,[[-.04,-.14],[-.032,-.023],[.032,-.023],[.04,-.14]],0x704733,1,.4,axis)
    }
  }
}

// Schematic yard office overlooking the first turnout. Keep the projecting
// eaves behind the outer portal legs on the road 1 side in both directions.
function yardOffice(b:Batch,d:number,outer:number){
  const s=b.course.dir,x=outer+s*6.3
  b.box('cement',d,x,-1.9,4.8,4.4,8.6,0x97968d)
  b.box('base',d,x,1.92,4.5,3.24,8.2,0xd8d3bf)
  b.box('steel',d-2.8*s,x-s*2.25,1.4,.1,2.2,1.1,0x526c73)
  for(const off of [-.8,1,2.8])
    b.box('base',d+off*s,x-s*2.25,2.12,.1,1.06,1.36,0x415964)
  b.box('steel',d,x,3.61,4.9,.14,8.6,0x455c64)
  b.box('base',d,x,4.39,4.5,1.42,8.2,0x334e59)
  for(const end of [-1,1]){
    for(const off of [-1.32,0,1.32])
      b.box('base',d+end*4.1,x+off,4.39,.1,1.42,.14,0xcbd0c7)
  }
  for(let i=-3;i<=3;i++)
    b.box('base',d+i*1.34,x-s*2.25,4.39,.14,1.42,.1,0xcbd0c7)
  b.box('steel',d,x,5.22,5.5,.24,9.2,0x336581)
  b.box('base',d,x,5.39,5.56,.1,9.26,0xcbd0c7)
}

export function guroYard(b:Batch,a:number,z:number,_station:boolean){
  const c=b.course,mid=(a+z)*.5,layout=guroLayout(c,mid)
  if(!layout)return false
  const origin=guroStation(c)!
  const memo=new Map<number,number[]>()
  const roads=(d:number)=>{
    let p=memo.get(d)
    if(!p){
      p=guroLayout(c,d)?.positions??layout.positions
      memo.set(d,p)
    }
    return p
  }
  const lo=(d:number)=>Math.min(...roads(d)),hi=(d:number)=>Math.max(...roads(d))
  const stone=ballast(b.kit)
  for(const s of [-1,1]){
    const edge=s<0?lo:hi
    b.sweep(stone,a,z,[[0,-.42],[s*2.35,-.46],[s*3.6,-.75,.74],[s*8,-11,.4]],0x989083,2,2,edge)
    b.sweep('cement',a,z,[[-.24,-.51],[-.24,-.22],[.24,-.22],[.24,-.51]],0x97948a,1,2,d=>edge(d)+s*2.14)
  }
  // Shared ballast apron: use short constant-width strips to avoid stretching
  // the stone grain as the fan expands from 25 to 70 metres.
  const parts=Math.ceil((z-a)/4)
  for(let k=0;k<parts;k++){
    const p=a+(z-a)*k/parts,q=a+(z-a)*(k+1)/parts
    const left=Math.min(lo(p),lo(q))-.35,right=Math.max(hi(p),hi(q))+.35
    b.sweep(stone,p,q,[[left,-.47],[right,-.47]],0xaba296,1.54,4)
  }
  // way.ts already built the player's road. Even when it shares a parent
  // track with another service, only one set of sleepers and wires is needed.
  const drawn=[layout.player]
  for(let i=0;i<layout.positions.length;i++){
    if(drawn.some(j=>layout.positions[i]===layout.positions[j]))continue
    const axis=(d:number)=>roads(d)[i]
    // Only the immediate neighbours need the stone fragment layer.
    if(Math.abs(axis(mid))<6.5)trackBed(b,a,z,axis,false,.95)
    else b.sweep(stone,a,z,[[-1.87,-.45,.6],[-1.3,-.23],[-.73,-.254,.76],[0,-.235],
      [.73,-.254,.76],[1.3,-.23],[1.87,-.45,.6]],0xc5bbae,1.47,2,axis)
    for(const sign of [-1,1]){
      const x=sign*.751
      b.sweep('rail-web',a,z,[[x-.069,-.152],[x-.015,-.108],[x-.032,-.019],
        [x+.032,-.019],[x+.015,-.108],[x+.069,-.152]],0x724e3d,.91,2,axis)
      b.sweep('chrome',a,z,[[x-.0335,-.023],[x-.031,0],[x+.031,0],[x+.0335,-.023]],0xd2c8bb,1,2,axis)
    }
    for(let k=Math.ceil(a/.625);k*.625<z;k++){
      const d=k*.625,x=axis(d)
      let nearest=Infinity
      for(const j of drawn){
        const delta=roads(d)[j]-x
        if(Math.abs(nearest)>Math.abs(delta))nearest=delta
      }
      // Extend ties only on the exposed side of a diverging road.
      const overlap=Math.max(0,2.45-Math.abs(nearest))
      if(overlap>2.41)continue
      b.box('sleeper',d,x-Math.sign(nearest)*overlap*.5,-.213,2.45-overlap,.122,.238,0x93887c)
    }
    aerial(b,a,z,axis)
    drawn.push(i)
  }
  fittings(b,a,z,origin,roads)
  const office=origin-425*c.dir
  if(a<=office&&office<z)yardOffice(b,office,roads(office)[0])
  supports(a,z,d=>{
    const p=roads(d)
    support(b,d,p,Math.min(...p)-2.63,Math.max(...p)+2.63)
  })
  for(const t of [-21.6,135]){
    const d=origin+t*c.dir
    if(a<=d&&d<z)support(b,d,roads(d),0,0)
  }
  return true
}
