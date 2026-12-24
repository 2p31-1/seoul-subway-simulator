import type {Course,Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {belowConcourse,underpassDrop} from '../platform-access.ts'
import {keepHall,type Dress,type Hall} from '../concourse.ts'
import {nineFinish} from '../nine-station.ts'
import {wellCentre,type Apron} from '../openStation.ts'
import {hallLook} from './over-halls.ts'
import {undercroft} from './undercroft.ts'
import {metroStorey} from './metro-storey.ts'

// The ticket hall in the building over the tracks of the Gyeongui, Jungang and
// Gyeongchun lines, of Ansan and Oido, and of Pyeongtaek, Cheonan and Seodongtan. The stairs of the platforms come up through its floor. The
// plan is the one of the underground halls (concourse.ts), shortened to the
// deck. Lengths are estimates. See docs/seoul-concourse.md.
const west=['K335','K330','K329','K328','K327','K326','K325','K324','K323','K322','K321','K320','K319','K317','K316']
const east=['K118','K122','K124','K126','K130','K133','K135','K136','K137','K138']
const built=(c:Course,st:Platform)=>/^K1[SD]?$/.test(c.line.code)&&['P165','P169','P157-1'].includes(st.stop.code)||/^KcS?$/.test(c.line.code)&&(west.includes(st.stop.code)||east.includes(st.stop.code))||
  c.line.code.startsWith('Kf')&&['P126','P122','P140','K118'].includes(st.stop.code)||
  // The Seohae line shares the four buildings from Ilsan to Goksan.
  c.line.code==='Ki'&&['S07','S08','S09','S10'].includes(st.stop.code)||
  /^K4S?$/.test(c.line.code)&&['445','453','456'].includes(st.stop.code)||c.line.code.startsWith('Kd')&&['K255','K258'].includes(st.stop.code)

/** Rail-relative height of the last tread, and the first and the last tread. */
const floor=7.62,foot=-7.8,head=6.6
/** From the opening to the back wall, from the stairs to the gates, and on. */
const back=5,paid=6.5,free=13
const well=[-1.25,head+.02] as const
const gate=well[1]+paid,end=gate+free
/** The middle of the bridge, where it has cladding of its own. */
const plain=[-2.1,12.1] as const

/** Both ends of the deck, from the middle of the platforms. */
export function deckReach(c:Course,st:Platform):readonly [number,number]|undefined{
  if(!built(c,st))return
  const croft=undercroft(c,st)
  return [Math.min(well[0]-back-.5,5-(croft||0)),Math.max(end+2.1,5+croft)]
}
/** Whether the wires hang below the deck here. */
export const underDeckHall=(c:Course,st:Platform,d:number)=>{
  const reach=deckReach(c,st)
  return !!reach&&d>st.d+reach[0]-.4&&d<st.d+reach[1]+.4
}
export function planDeckHall(b:Batch,st:Platform,aprons:readonly Apron[],lo:number,hi:number):Hall|undefined{
  return built(b.course,st)?buildingHall(b,st,aprons,lo,hi):undefined
}
/** The same hall in a building of its own shape, cut short at `reach` past the
 * middle of the platforms. */
export function buildingHall(b:Batch,st:Platform,aprons:readonly Apron[],lo:number,hi:number,reach=end+2.1):Hall{
  const c=b.course,z=Math.min(end,reach-2.1),at=z<gate+9?well[1]+3.6:gate
  const flights=aprons.map(({left,right})=>({d:st.d+foot,x:wellCentre(c,st,left,right),width:2.24,low:0,count:0}))
  const left=lo+.14,right=hi-.14,off=Math.min(4.1,(right-left)*.24),mid=(left+right)/2
  return keepHall(st,{y:floor,a:st.d+well[0]-back,gate:st.d+at,z:st.d+z,left,right,flights,
    well:[st.d+well[0],st.d+well[1]],mouths:[mid-off,mid+off],climb:0,
    // Seodongtan has a high room with tall windows from floor to
    // ceiling (#30608, #32922).
    ...st.stop.code==='P157-1'&&{high:4.05},
    ...z<end?{}:{windows:[[st.d+gate+6.4,st.d+end-.6],st.stop.code==='P157-1'?[st.d+gate-1.5,st.d+end-1]:[st.d+gate+3,st.d+gate+8.2]]}})
}
/** A hall behind the end wall of a larger building over the tracks. The stairs
 * of the platforms climb outside and end at doors in that wall, at `at`, in
 * the direction `s` along the line. */
export function planEndHall(st:Platform,at:number,s:number,length:number,left:number,right:number,stairs:readonly number[],run:number,under?:number,door=2.3):Hall|undefined{
  // Stairs beside the outer wall have doors as wide as themselves.
  const xs=stairs,margin=door<2.3?door/2:1.4
  // Wide enough for the stairs and a row of gates, within the building.
  const mid=(Math.min(...xs)+Math.max(...xs))/2,half=Math.max((Math.max(...xs)-Math.min(...xs))/2+3.1,8)
  const lo=Math.max(left,Math.min(mid-half,right-2*half)),hi=Math.min(right,Math.max(mid+half,left+2*half))
  if(hi-lo<11||length<(under===undefined?22:17)||xs.some(x=>x-margin<lo||x+margin>hi))return
  const a=at+.32,gate=a+Math.min(8.6,(length-2.6)*.36),z=Math.min(gate+17.5,at+length-2.3),off=Math.min(4.1,(hi-lo)*.24)
  return keepHall(st,{y:under??floor,a,gate,z,left:lo,right:hi,flights:xs.map(x=>({d:at-run,x:s<0?lo+hi-x:x,width:door,low:0,count:0})),
    well:[a,a],doors:true,mouths:[(lo+hi)/2-off,(lo+hi)/2+off],...under===undefined?{climb:0}:{under:true},...s<0&&{turn:at}})
}
// These have cross walls or piers of their own under the platforms.
const walled=new Set(['P139','K113'])
const lineTwo=new Set(['210','211','212','213','214','215','231','232','233'])
/** The hall below the broad island of Sangbong, at the foot of the fixed
 * flight. It runs towards the escalators, which come down the other way. */
export function planIslandHall(st:Platform,apron:Apron,well:{d:number,dir:number},f:number){
  const reach=st.d+(well.d-st.d+well.dir*6.82)
  return planEndHall(st,reach,well.dir,27,apron.left-3.7,apron.right+3.7,[(apron.left+apron.right)/2],13.82,f-underpassDrop)
}
/** A hall under the platforms, ahead of the foot of the stairs that lead down
 * to it. It only fits where the ground is lower than its floor or higher than
 * its ceiling. */
export function planUnderHall(c:Course,st:Platform,aprons:readonly Apron[],f:number,access=st.d,wells?:readonly number[]):Hall|undefined{
  const depth=st.platformDepth,storey=metroStorey(c.line.code,st.stop.code)
  // The storey below the platforms of Line 2 is part of line2-elevated.ts.
  const two=c.line.code==='K2'&&lineTwo.has(st.stop.code)
  if(walled.has(st.stop.code)||!two&&!/^K[134cdfh]S?$/.test(c.line.code)&&!['I110','211-1'].includes(st.stop.code)||!belowConcourse(st)||depth===undefined||depth< -8&&!storey?.span&&!two||depth> -5.2&&depth< -1.7)return
  const stairs=wells??aprons.map(({left,right})=>wellCentre(c,st,left,right))
  // The deck carries on over the tracks outside an island.
  const more=aprons.length===1?4:0
  const hall=planEndHall(st,access+6.82,1,27,Math.min(...aprons.map(p=>p.left))-more+.3,Math.max(...aprons.map(p=>p.right))+more-.3,stairs,13.82,f-underpassDrop,wells?2.1:2.3)
  // The storey around it has a row of windows along the street.
  if(hall&&(storey?.span||two&&st.stop.code!=='212')&&hall.right-hall.left>17)hall.windows=[[hall.a+1.2,hall.z-1.2],[hall.a+1.2,hall.z-1.2]]
  return hall
}
/** Closes the gap between a hall under the platforms and the street, which
 * lies up to two metres lower in the terrain data. */
export function hallFooting(b:Batch,st:Platform,hall:Hall,ground:(x:number,z:number)=>number){
  if(!hall.under||b.course.line.code==='K2'||metroStorey(b.course.line.code,st.stop.code)?.span)return
  // From the outer face of the walls to that of the doors at the exits.
  const from=hall.a-.2,to=hall.z+1.7,l=hall.left-.12,r=hall.right+.12,top=hall.y-.02
  let deepest=0
  for(const t of [0,.25,.5,.75,1])for(const x of [l,(l+r)/2,r]){
    const d=from+(to-from)*t,p=b.course.place(d,x*b.course.layoutSign(d),hall.y)
    deepest=Math.max(deepest,p.y-ground(p.x,p.z))
  }
  // Over a valley or a sunken road it would be a wall of its own.
  if(!(deepest>.06&&deepest<3.6))return
  const h=deepest+.35,y=top-h/2
  for(const x of [l+.1,r-.1])b.box('cement',(from+to)/2,x,y,.2,h,to-from,footing)
  for(const d of [from+.1,to-.1])b.box('cement',d,(l+r)/2,y,r-l-.4,h,.2,footing)
}
const footing=0x96938b
/** Seoul Metro halls use the colour of their line, the others the blue of
 * the national railway. */
const lineColor=(line:string,code:string)=>line==='K2'?0x2f9a5c:/^K4S?$/.test(line)&&Number(code)<435?0x3c9fd2:0x2b5da8
export const deckDress=(line:string,st:Platform):Dress=>({finish:{...nineFinish,radius:.5},wall:0xe2e3e0,line:lineColor(line,st.stop.code),
  post:0xe6e6e2,floor:0xc9c8c3,ceiling:nineFinish.ceiling,round:true})

/** Floor of a building over the tracks, open above the stairs. */
export function deckSlab(b:Batch,st:Platform,hall:Hall,from:number,to:number,l:number,r:number,color=0x8b8984){
  const slab=(u:number,v:number,p:number,q:number)=>{
    if(v-u>.01&&q-p>.01)b.box('cement',st.d+(u+v)/2,(p+q)/2,7.03,q-p,1.14,v-u,color)
  }
  slab(from,well[0],l,r);slab(well[1],to,l,r)
  let edge=l
  for(const [p,q] of hall.flights.map(f=>[f.x-f.width/2-.11,f.x+f.width/2+.11]).sort((p,q)=>p[0]-q[0])){slab(well[0],well[1],edge,p);edge=q}
  slab(well[0],well[1],edge,r)
}
/** The hollow building: a slab open over the stairs, walls and a flat roof. */
export function deckShell(b:Batch,st:Platform,lo:number,hi:number,hall:Hall,fascia:number){
  const look=hallLook(b.course,st),{wall=0xc9c8c1,glass=0x9fb8bd,trim=fascia,frame=0xd5d8d6}=look??{}
  const [from,to]=deckReach(b.course,st)!,x=(lo+hi)/2,span=hi-lo+2.6,l=x-span/2,r=x+span/2
  deckSlab(b,st,hall,from,to,l,r)
  b.box('base',st.d+(from+to)/2,x,11.86,span+.4,.22,to-from+.3,trim)
  for(const [u,v] of [[from,plain[0]],[plain[1],to]]){
    const at=st.d+(u+v)/2,length=v-u,n=Math.max(1,Math.round(length/2.3))
    for(const k of [-1,1]){
      const q=x+k*(span/2-.25)
      b.box('base',at,q,8.1,.24,.96,length,wall)
      b.box('glass',at,q,10.1,.06,3.1,length,glass)
      for(let i=0;i<=n;i++)b.box('paint',at+(i/n-.5)*length,q,10.1,.16,3.3,.14,frame)
    }
  }
  for(const d of [from,to]){
    b.box('base',st.d+d,x,8.1,span-.4,.96,.24,wall)
    b.box('glass',st.d+d,x,10.1,span-.5,3.1,.06,glass)
    const n=Math.round(span/2.3)
    for(let i=0;i<=n;i++)b.box('paint',st.d+d,x+(i/n-.5)*(span-.5),10.1,.14,3.3,.16,frame)
  }
  // Shallow beams, clear of the ridges of the canopies below.
  for(let d=plain[1]+2.2;d<to-1;d+=4.4){
    b.box('base',st.d+d,x,6.4,span,.13,.184,0x5f6662)
    b.box('steel',st.d+d,x,6.32,span,.05,.33,0x848e90)
  }
}
