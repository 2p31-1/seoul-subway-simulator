import type * as T from 'three'
import type {Course,Platform} from '../../course.ts'
import {HALF,PI,tint,type Batch,type Shade} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import {stationHall} from '../concourse.ts'
import {planting} from './hall-garden.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import type {signs} from '../signs.ts'
import {carCentres} from '../spare-cars.ts'
import {cowl,glint,phoneFlag} from './fit-out.ts'
import {incheon2Exit,incheon2Guide,incheon2Mark} from './incheon2-guide.ts'
import {band,incheon2,seat,stone} from './incheon2.ts'

type Labels=ReturnType<typeof signs>

// The underground stations of Incheon Line 2 were fitted out as one set:
// large pale enamel panels with dark joints, a black skirting, a white
// hood above the orange screen doors and stairs in the middle of the
// platform with narrow aisles towards both ends. No posts stand on the
// platforms except at Gajeong and Incheon City Hall. The plan below keeps
// what the platform photographs linked from docs/seoul-station-survey.md
// show to differ. Dimensions are estimated from doors, people and trains.
type Lamp='cross'|'long'|'disc'
type Plan={
  /** Continuous light slot between the hood and the ceiling, by width. */
  cove?:number
  /** The same along the outer wall. */
  wash?:boolean
  /** Fixture, distance from the platform edge and pitch. */
  lamps:[Lamp,number,number][]
  posts?:number
  /** The posts line the whole passage (#6248), not only the ends. */
  row?:boolean
  floor?:'bars'|'dashes'|'edge'|'wave'
  /** Only the tactile line along the doors, no second one. */
  single?:boolean
  stone?:boolean
  blue?:boolean
  /** Shrubs grow in a bay below the landing of the stairs. */
  garden?:boolean
  /** Escalators between colourless glass, not green (#1974, #7272, #20479). */
  clear?:boolean
  /** Round stickers on the floor before the escalators. */
  marks?:boolean
  /** Round air outlets. */
  cowls?:boolean
  /** A pale flower box stands under a name plate (3591). */
  box?:boolean
  /** Unyeon lies in a cutting under an open steel deck. */
  deck?:boolean
}
const red=0xb51f2c,shell=0xdedbd4
const plans:Record<string,Plan>={
  I203:{clear:true,cove:.14,lamps:[['long',3.9,4.2],['disc',2.1,4.2]],floor:'bars',blue:true,single:true},
  I204:{cove:.14,lamps:[['cross',3.3,4.2],['disc',1.9,4.2]],floor:'bars'},
  I205:{cove:.5,lamps:[['cross',2.9,4.2]]},
  I206:{clear:true,marks:true,cove:.5,wash:true,lamps:[['cross',2.7,4.2]]},
  I209:{marks:true,cove:.42,lamps:[['cross',2.9,4.2],['disc',1.9,4.2]],floor:'dashes'},
  I210:{lamps:[['cross',2.9,4.2],['disc',1.25,4.2]],floor:'dashes'},
  I211:{lamps:[['cross',2.7,2.8],['disc',1.1,2.8]],posts:shell,floor:'bars'},
  I212:{lamps:[['cross',2.9,2.1],['disc',1.1,4.2]]},
  I213:{clear:true,marks:true,lamps:[['cross',2.9,4.2],['disc',1.2,2.8]],garden:true},
  I214:{lamps:[['long',3.2,4.2],['disc',1.2,4.2],['disc',2.4,4.2]],garden:true},
  I215:{cove:.2,lamps:[['disc',2.3,2.8]],floor:'dashes',box:true},
  I216:{wash:true,lamps:[['cross',2.8,4.2],['disc',1.2,4.2]]},
  I217:{lamps:[['cross',2.8,4.2],['disc',1.2,2.8]]},
  I218:{cove:.2,lamps:[['cross',2.9,4.2]],floor:'edge',single:true},
  I219:{cowls:true,lamps:[['long',1.1,1.75],['long',3.1,4.2],['disc',2.3,4.2]],floor:'wave'},
  I220:{cowls:true,lamps:[['long',1.1,1.75],['long',3.1,4.2],['disc',2.3,4.2]],floor:'wave'},
  I221:{lamps:[['disc',1.2,2.8],['disc',2.4,4.2],['cross',3.2,8.4]],posts:red,row:true},
  I222:{lamps:[['cross',2.9,4.2],['disc',1.2,4.2]]},
  I223:{lamps:[['cross',2.8,2.8],['disc',1.2,4.2]],stone:true},
  I224:{lamps:[['cross',1.3,4.2],['long',2.9,4.2],['disc',2.1,4.2]],floor:'bars'},
  I225:{lamps:[['cross',1.3,4.2],['long',3,4.2],['disc',2.1,4.2]],floor:'bars',single:true},
  I227:{lamps:[],deck:true}
}
/** Unyeon lies in an open cutting and has its hall beside the track. */
export const incheon2Hall=(st:Platform)=>!plans[st.stop.code]?.deck
export const incheon2Underground=(c:Course,st:Platform)=>
  c.line.code==='Kb'&&!st.outside&&!incheon2(c,st)?plans[st.stop.code]:undefined

const joint=0x585a5b,charcoal=0x2a2c2f
// Service rooms narrow the platform beyond the stairs.
export const aisle=3.5
const room=16.2,foot=12.4,rise=.157,run=.292,steps=33
// Half length of the opening in the ceiling over the stairs.
const shaft=foot-1.9

export function incheon2Interior(b:Batch,st:Platform,aprons:Apron[],labels:Labels,
  a:number,z:number,f:number,y:number){
  const plan=plans[st.stop.code],dir=b.course.dir
  // The box over the tracks stays under the floor of the ticket hall.
  if(stationHall(st))y=Math.min(y,f+steps*rise-.24)
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  // Panel edges and fittings keep their place on the ground in both
  // running directions. Local chainage runs the other way on the return.
  const at=(t:number)=>st.d+t*dir
  const end=Math.min(st.d-a,z-st.d)
  const run_=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>{
    const p=at(from),q=at(to);draw(Math.min(p,q),Math.max(p,q))
  }
  const span=(from:number,to:number,pitch:number,draw:(t:number)=>void)=>{
    for(let i=Math.ceil(from/pitch-1e-6);i*pitch<=to+1e-6;i++)draw(i*pitch)
  }
  const roof=plan.deck?y-.5:f+3.55,upper=y+2.1
  // Over the tracks the box stays dark above the hood.
  lid(b,a,z,aprons[0].left,aprons[1].right,y+.16,[st.d],[[aprons[0].left,aprons[0].right-aisle],[aprons[1].left+aisle,aprons[1].right]],plan.deck?0x8b8e90:0x454749)

  // A pale concrete wall stands between the tracks. Its openings, with a
  // post in each, show in the front views of Asiad Stadium and Gajeong.
  const axis=(aprons[0].right+aprons[1].left)/2,wall=plan.deck?0x9b9a96:0xb9b8b2
  const count=Math.floor((end*2-.6)/6.3),half=count*3.15
  for(let i=0;i<count;i++){
    const t=-half+(i+.5)*6.3
    b.box('cement',at(t),axis,(y+.16-.41)/2,.28,y+.57,4.5,tint(wall,1.5))
    b.box('cement',at(t+3.15),axis,(y+.16-.41)/2,.24,y+.57,.4,tint(wall,1.3))
    b.box('cement',at(t+3.15),axis,y-.55,.26,1.4,1.8,tint(wall,1.1))
    for(const k of [-1,1])b.box('steel',at(t),axis+k*.17,2.9,.06,.07,6.3,0x55585a)
  }

  for(const [index,p] of aprons.entries()){
    const near=index===0,s=near?1:-1,edge=near?p.right:p.left
    const width=p.right-p.left,x=(u:number)=>edge-s*u,yaw=s*HALF
    const detail=platformDetails(b.course.line.code,st.stop.code,near?dir:-dir)
    const panel=tint(detail.tile??survey.tile??0xdad8d3,2.6)
    const pale=tint(detail.ceiling??survey.ceiling??0xd0cecb,.86)
    const white=tint(0xe9e8e4,3.1)

    // A lined wall from chainage offset t to v. Rows are .9 m high.
    const lined=(t:number,v:number,u:number,top:number)=>{
      const face=x(u)+s*.012
      run_(t,v,(lo,hi)=>{
        b.sweep(plan.stone?'granite':'paint',lo,hi,[[x(u),f,.62],[x(u),f+.9,.86],[x(u),f+2.2,1.02],[x(u),top,.84]],plan.stone?stone(detail.tile??survey.tile??0xaaa8ae,16):panel,1.6,2.4)
        b.sweep('granite',lo,hi,[[x(u)+s*.02,f],[x(u)+s*.02,f+.13]],0x343536)
        for(let h=.86;h<top-f-.2;h+=.9)b.sweep('base',lo,hi,[[face,f+h],[face,f+h+.016]],joint)
      })
      span(t+.2,v-.2,1.8,q=>b.box('base',at(q),face,(f+top)/2,.012,top-f,.014,joint))
    }
    lined(-room,room,width,roof)
    for(const k of [-1,1]){
      lined(Math.min(k*room,k*end),Math.max(k*room,k*end),aisle,roof)
      // Return of the service rooms.
      const w=width-aisle,mid=x(aisle+w/2)
      b.box('paint',at(k*room),mid,(f+roof)/2,w,roof-f,.03,panel)
      b.box('granite',at(k*(room-.03)),mid,f+.065,w,.13,.03,0x343536)
      for(let h=.86;h<roof-f-.2;h+=.9)b.box('base',at(k*(room-.018)),mid,f+h,w,.016,.014,joint)
      // Steel service door.
      b.box('steel',at(k*(room-.03)),x(aisle+1.05),f+1.05,.96,2.1,.05,0xa7a8a6)
      b.box('rubber',at(k*(room-.06)),x(aisle+1.42),f+1.02,.05,.14,.05,0x2f3133)
    }
    if(plan.blue)for(const t of [-15.3,14.4,19.8]){
      const u=Math.abs(t)>room?aisle:width
      b.box('paint',at(t),x(u)+s*.012,(f+roof)/2+.07,.014,roof-f-.16,.44,tint(0x9dc0d3,2.4))
    }

    hood(b,a,z,x,f,roof,y,plan,white,true)
    doorLamps(b,st,x,s,f,labels.led,near?labels.header:labels.farHeader)
    if(plan.deck)deck(b,a,z,x,width,y,f)
    else ceiling(b,plan,x,width,roof,pale,at,end,run_,span)
    // The stairs climb along the track in both directions, as the ticket hall
    // does. No photograph tells which end of the platform has them.
    access(b,x,width,f,roof,upper,t=>st.d+t,(from,to,draw)=>draw(st.d+Math.min(from,to),st.d+Math.max(from,to)),
      white,1,false,false,stationHall(st)?hallSill(f):upper,aisle,false,plan.garden,plan.clear?0x9aa5a4:undefined)
    pavement(b,plan,x,width,f,at,end,span)

    if(plan.posts!==undefined)for(const t of plan.row?[-4,-3,-2,-1,0,1,2,3,4].map(i=>i*4.84):[-19.6,-14.5,14.5,19.6]){
      const u=aisle-.75,d=at(t),h=roof-f
      b.pole('paint',d,x(u),f+h/2,.55,h,tint(plan.posts,plan.posts===red?2.3:2.6))
      b.pole('steel',d,x(u),f+.07,.565,.14,0x9d9e9c)
      for(let q=.86;q<h-.2;q+=.9)band(b,'base',d,x(u),f+q-.008,f+q+.008,.575,plan.posts===red?0x71151d:joint)
    }

    // Boards, benches, map cases and fire points against the walls.
    for(const t of [-14.5,18.9]){
      const u=Math.abs(t)>room?aisle:width
      b.box('paint',at(t),x(u)+s*.035,f+1.62,.07,1.03,1.79,0xe0692a)
      b.face(labels.nameFor(!near),at(t),x(u)+s*.074,f+1.62,1.74,.98,yaw)
      for(const k of [-1,1])for(const h of [-1,1])b.box('steel',at(t+k*.6),x(u)+s*.08,f+1.62+h*.49,.03,.07,.05,0xc7c8c6)
    }
    if(plan.box){
      const t=-15.2,v=width-.27
      b.box('paint',at(t),x(v),f+.35,.52,.7,2.2,0xd9dad8)
      b.box('paint',at(t),x(v),f+.71,.58,.05,2.26,0xe6e7e5)
      b.box('base',at(t),x(v),f+.738,.44,.01,2.12,0xb9b6aa)
      planting(b,3591,9,.6,(q,u)=>b.coord(at(t-.9+1.8*q),x(v+.14*(u*2-1)),f+.72))
      for(let i=0;i<14;i++)b.box('paint',at(t-.92+i*.14),x(v+((i*5%7)/7-.45)*.36),f+.86+(i*3%5)*.045,.075,.07,.075,[0xe9a821,0xb3252c,0xe58a1f][i%3])
    }
    for(const t of plan.posts===undefined?[-19.2,20.9]:[-17.6,21.7]){
      b.box('rubber',at(t),x(aisle)+s*.05,f+1.62,.1,1.32,2.7,charcoal)
      b.face(labels.map,at(t),x(aisle)+s*.103,f+1.52,2.6,.65,yaw)
      b.box('strip',at(t),x(aisle)+s*.1,f+2.18,.012,.12,2.6,0xd9e6e8)
    }
    for(const [t,u] of [[-21,aisle],[14.6,width],[17.2,aisle]] as const)seat(b,at(t),x(u-.34),f)
    const fire=at(-13.1)
    b.box('steel',fire,x(width)+s*.03,f+1.05,.06,1.5,1.15,0xd8d8d5)
    b.box('red',fire-dir*.24,x(width)+s*.064,f+1.32,.012,.72,.5,tint(0xb02020,.7))
    for(const h of [.62,1.05,1.48])b.box('glass',fire+dir*.3,x(width)+s*.066,f+h,.012,.3,.38,0x50565a)
    phoneFlag(b,fire-dir*.5,x(width),s,f+2.42,false)
    const vend=at(15.75)
    b.box('paint',vend,x(width-.42),f+.92,.72,1.84,.8,0xeef0ee)
    b.box('light',vend,x(width-.79),f+1.3,.02,.84,.62,0xb9cbd6)

    // Black direction boards, yellow exit boards and paired screens.
    const hang=(t:number,u:number,w:number,h:number,k:number,key:string,front:string,dark:number)=>{
      for(const o of [-.32,.32])b.box('rubber',at(t),x(u+o*w),(roof+h)/2,.032,roof-h,.032,0x24262a)
      b.box('rubber',at(t),x(u),h,w+.08,k+.07,.15,dark)
      for(const v of [-1,1])b.face(v*dir<0?key:front,at(t)+v*.082,x(u),h,w,k,v>0?PI:0)
    }
    // The arrow points to the doors on either face.
    const guide=(v:number)=>incheon2Guide(b,st,near,v*s*b.course.layoutSign(st.d)<0)
    for(const t of [-8.6,17.6])hang(t,1.95,2.9,f+2.7,.378,guide(-dir),guide(dir),charcoal)
    const out=(v:number)=>incheon2Exit(b,st,v*s*b.course.layoutSign(st.d)>0)
    for(const k of [-1,1])hang(k*(plan.posts===undefined?14.9:13),1.92,2.4,f+2.7,.3125,out(-dir),out(dir),0x24262a)
    if(plan.marks)for(const k of [-1,1])b.face(incheon2Mark(b,k>0),at(14.95),x((aisle+width)/2+k*(width-aisle)*.24),f+.012,.5,.5,dir>0?PI:0,0xffffff,-HALF)
    for(const t of [-11.4,10.6]){
      hang(t,1.95,2.1,f+2.72,.6,labels.led,labels.led,0x15171a)
      b.box('paint',at(t),x(1.95),f+2.36,2.18,.045,.2,0xd0632a)
    }
  }
}

export type X=(u:number)=>number
export type At=(t:number)=>number
export type Run=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>void
type Span=(from:number,to:number,pitch:number,draw:(t:number)=>void)=>void

// Dark cover over the track box. It leaves out the shafts that rise above
// the banks of stairs, or the lit hall over them would be shut off.
export function lid(b:Batch,a:number,z:number,left:number,right:number,h:number,banks:readonly number[],shafts:readonly (readonly [number,number])[],color=0x454749){
  let from=a
  const whole=(to:number)=>{if(to>from)b.sweep('cement',from,to,[[left,h],[right,h]],color,2)}
  for(const d of [...banks].sort((p,q)=>p-q)){
    whole(d-shaft)
    let edge=left
    for(const [lo,hi] of [...shafts,[right,right] as const]){
      if(lo>edge+.01)b.sweep('cement',d-shaft,d+shaft,[[edge,h],[lo,h]],color,2)
      edge=hi
    }
    from=d+shaft
  }
  whole(z)
}

// The hood leans over the platform from the head of the screen doors. A
// ribbed grille runs along it. Its back closes the gap to the track box.
/** The cover over the screen doors. It carries on from the lintel, or with
 * `whole` hides it and runs in one piece from the orange strip to the ceiling. */
export function hood(b:Batch,a:number,z:number,x:X,f:number,roof:number,y:number,plan:{deck?:boolean},white:ReturnType<typeof tint>,whole=false){
  const sill=f+3.21,lip=plan.deck?.34:.62,top=plan.deck?f+3.72:roof
  b.sweep('base',a,z,[[x(.05),sill,.4],[x(.05),plan.deck?top:y+.16,.3]],0x9b9d9e)
  b.sweep('paint',a,z,whole?[[x(.325),f+2.342,.74],[x(.335),f+2.75,.84],[x(.38),f+3.1,.94],[x(plan.deck?.4:.47),top-.1,1],[x(plan.deck?.42:lip),top,1.06]]:
    [[x(.312),f+2.905,.78],[x(.318),sill,.84],[x(.335),sill+.12,.9],[x(.42),top-.1,1],[x(plan.deck?.43:lip),top,1.06]],white)
  if(plan.deck)b.sweep('paint',a,z,[[x(.43),top],[x(.05),top]],white)
  if(whole)b.sweep('base',a,z,[[x(.382),f+3.1],[x(.385),f+3.108]],0x6f7374)
  else if(!plan.deck)for(let i=0;i<3;i++){
    const h=sill+.05+i*.028,u=.331+i*.008
    b.sweep('base',a,z,[[x(u),h],[x(u),h+.011]],0x7f8384)
  }
}

/** A red lozenge lights over every door of Incheon Line 2, and one door of
 * each car has a small display above it, the others the names (#7992). Sizes are estimates. */
function doorLamps(b:Batch,st:Platform,x:X,s:number,f:number,led:string,names:string|undefined){
  for(const car of carCentres(b.course,st))b.course.line.train.doors.forEach((off,i)=>{
    const d=car-off
    b.box('red',d,x(.337),f+2.44,.03,.045,.17,0xd8323a)
    if(i){
      if(names)b.face(names,d,x(.358),f+2.69,2.22,.37,-s*HALF)
      return
    }
    b.box('paint',d,x(.35),f+2.7,.03,.2,.58,0xb5c43a)
    b.box('rubber',d,x(.357),f+2.7,.026,.17,.55,0x17181a)
    b.face(led,d,x(.372),f+2.7,.52,.15,-s*HALF)
  })
}

function ceiling(b:Batch,plan:Plan,x:X,width:number,roof:number,pale:ReturnType<typeof tint>,at:At,end:number,run_:Run,span:Span){
  const from=.62+(plan.cove??0),inner=aisle+.02,wash=plan.wash?.22:0
  // Diffuse light returned by the floor, fuller between the fixtures.
  const lit=(lo:number,hi:number,u:number,v:number)=>b.sweep('light',lo,hi,[[x(u),roof,.8],[x((u+v)/2),roof,1],[x(v),roof,.82]],pale,1,2.1)
  run_(-end,end,(lo,hi)=>lit(lo,hi,from,inner))
  const f=roof-3.55
  if(plan.cove)run_(-end+.3,end-.3,(lo,hi)=>b.sweep('reflection',lo,hi,[[x(1.06),f+.021],[x(1.4),f+.021]],tint(0xffffff,3),.34))
  const mouth=foot-1.9
  for(const k of [-1,1])run_(k*mouth,k*room,(lo,hi)=>lit(lo,hi,inner,width-wash))
  for(let u=1.2;u<inner;u+=1.2)run_(-end,end,(lo,hi)=>b.sweep('paint',lo,hi,[[x(u),roof-.006],[x(u+.012),roof-.006]],0x77797a))
  span(-end+.3,end-.3,1.2,t=>b.box('paint',at(t),x((from+inner)/2),roof-.005,inner-from,.008,.012,0x77797a))
  if(plan.cove)run_(-end,end,(lo,hi)=>{
    b.sweep('strip',lo,hi,[[x(.62),roof+.05],[x(from),roof+.05]],0xffffff)
    b.sweep('paint',lo,hi,[[x(from),roof],[x(from),roof+.05]],0xdadbd9)
  })
  if(wash)for(const k of [-1,1]){
    run_(k*mouth,k*room,(lo,hi)=>b.sweep('strip',lo,hi,[[x(width-wash),roof+.03],[x(width),roof+.03]],0xffffff))
    run_(k*room,k*end,(lo,hi)=>b.sweep('strip',lo,hi,[[x(aisle-.2),roof-.012],[x(aisle),roof-.012]],0xffffff))
  }
  for(const [kind,u,pitch] of plan.lamps){
    const beyond=u>inner
    span(-end+.8,end-.8,pitch,q=>{
      const t=q,o=Math.abs(t)
      if(beyond&&(o<mouth+.7||o>room-.7))return
      const d=at(t),q2=x(u)
      glint(b,d,q2,f,...(kind==='disc'?[.3,.34]:kind==='cross'?[1.2,.3]:[.3,1.5]) as [number,number])
      if(kind==='disc'){
        b.pole('lamp',d,q2,roof-.008,.11,.02,0xf4f6ff)
        return
      }
      const w=kind==='cross'?1.2:.3,l=kind==='cross'?.3:1.2
      b.box('steel',d,q2,roof-.012,w+.05,.024,l+.05,0xb8babb)
      for(const v of [-.07,.07])b.box('lamp',d+(kind==='cross'?v:0),q2+(kind==='cross'?0:v),roof-.03,kind==='cross'?w:.075,.014,kind==='cross'?.075:l,0xeaf2ff)
    })
  }
  // Air grilles between the fixtures.
  span(-end+3,end-3,plan.cowls?5.6:8.4,t=>{
    if(plan.cowls)return cowl(b,at,x,t+2.1,2.1,roof)
    b.box('steel',at(t+2.1),x(2.2),roof-.012,.62,.02,.62,0xb5b7b6)
    for(let i=0;i<4;i++)b.box('rubber',at(t+2.1),x(1.98+i*.147),roof-.024,.05,.008,.54,0x3b3d3e)
  })
}

// Unyeon: corrugated deck on steel beams, cable trays and bare tubes.
function deck(b:Batch,a:number,z:number,x:X,width:number,y:number,f:number){
  const under=y-.5
  b.sweep('base',a,z,[[x(-.2),y,.7],[x(width),y,.7]],0x9b9fa2)
  for(let u=.2;u<width;u+=.72)b.sweep('base',a,z,[[x(u),y-.002,.55],[x(u+.1),y-.08,.8],[x(u+.34),y-.08,.8],[x(u+.44),y-.002,.55]],0xa6aaad)
  for(let d=a+1.4;d<z;d+=4.2)b.box('steel',d,x(width/2),y-.25,width,.38,.2,0x73777b)
  for(const u of [1.15,3.1]){
    const h=f+3.5
    b.sweep('steel',a,z,[[x(u-.12),h],[x(u-.08),h+.08],[x(u+.08),h+.08],[x(u+.12),h]],0xbabcbc)
    b.sweep('strip',a,z,[[x(u-.04),h-.012],[x(u+.04),h-.012]],0xffffff)
    for(let d=a+2;d<z;d+=5.6)b.pole('steel',d,x(u),(h+under)/2,.016,under-h+.4,0x9d9fa0)
  }
  for(const [u,r] of [[1.95,.07],[2.2,.05],[2.46,.09]] as const)
    b.sweep('steel',a,z,[[x(u)-r,under],[x(u)-r*.6,under-r*.8],[x(u)+r*.6,under-r*.8],[x(u)+r,under]],0xb4b7b8)
  b.sweep('steel',a,z,[[x(3.5),under+.1],[x(3.5),under],[x(4.05),under],[x(4.05),under+.1]],0x8c9092)
}

/** What the common ticket hall needs to know of a bank of stairs that climbs
 * along the track from `d`, its middle: the flight, the opening over it and
 * the one over the escalators that face it. `x` lies in the middle of the
 * opening, and `width` is all of it. */
export function bankFlight(d:number,x:number,width:number){
  const top=d-foot+steps*run
  return {flight:{d:d-foot+run/2,x,width:width-.22,low:Math.ceil(3.55/rise),count:steps},
    from:d-shaft,moving:[top+1.9,d+shaft] as [number,number]}
}
/** Height at which the ticket hall takes over the lining of the stairs. */
export const hallSill=(f:number)=>f+steps*rise-.52

// Stairs from one side and a pair of escalators from the other lead to the
// same landing above. White panels close the space under both flights.
/** Facing of the block under the stairs where it goes with the wall. */
export type Flank={color:Shade,/** Material of tiles laid in courses. */tiles?:string,/** Bright strips instead of dark joints. */line?:number}
// Four courses of a tile picture, .69 m high.
const course=.1725
export function access(b:Batch,x:X,width:number,f:number,roof:number,upper:number,at:At,run_:Run,
  white:ReturnType<typeof tint>,dir:number,open=false,unlit=false,cut=upper,lane=aisle,mixed=false,garden=false,tone=0x4f8f7b,flank?:Flank){
  const lo=lane+.12,hi=width-.12,w=hi-lo,mid=x((lo+hi)/2),hall=f+steps*rise
  const top=-foot+steps*run
  // Where `mixed`, one escalator climbs beside the stairs, along the wall.
  const split=mixed?hi-1.24:hi,flight=split-lo,step=x((lo+split)/2)
  for(let j=0;j<steps;j++){
    const h=(j+1)*rise,t=-foot+(j+.5)*run
    b.box('granite',at(t),step,f+h-.1,flight-.12,.2,run+.003,stone(0xb9b7b1,4.2))
    b.box('steel',at(t-run/2+.02),step,f+h+.001,flight-.12,.008,.04,0x77787a)
  }
  // Escalators, stationary: dark step bands between glass balusters.
  const start=foot-.4,finish=top+1.9
  const moving=(start:number,finish:number,lanes:readonly number[],wide:number,rails:readonly number[])=>{
    const len=Math.hypot(start-finish,hall-f),tilt=Math.atan((hall-f)/(start-finish)),out=Math.sign(start-finish)
    const mt=(start+finish)/2,mh=(f+hall)/2
    for(const q of lanes)b.box('rubber',at(mt),q,mh+.02,wide-.3,.1,len,0x1b1c1e,0,-dir*tilt)
    for(let j=0;j<32;j++){
      const t=start+(finish-start)*(j+.5)/32,h=f+(hall-f)*(j+.5)/32
      for(const q of lanes)b.box('steel',at(t),q,h+.085,wide-.34,.012,.05,0x6c6f72)
    }
    for(const q of rails){
      b.box('steel',at(mt),q,mh+.14,.16,.24,len,0xaeb0b0,0,-dir*tilt)
      b.box('glass',at(mt),q,mh+.62,.03,.72,len,tone,0,-dir*tilt)
      b.box('rubber',at(mt),q,mh+1.02,.09,.07,len,0x1d2022,0,-dir*tilt)
      newel(b,(o,h)=>b.coord(at(start+out*o),q,f+h),tone)
      b.box('steel',at(start+out*.4),q,f+.15,.16,.3,.8,0xaeb0b0)
      b.box('rubber',at(start+out*.86),q,f+.15,.17,.24,.2,0x1a1b1d)
    }
    // Slim black posts with a strip of yellow pictograms and a signal light
    // (#23128, #1977, #7272, #23132). One of them stops, the others are dark.
    rails.forEach((q,i)=>{
      const t=start+out*1.35
      b.box('paint',at(t),q,f+.53,.13,1.06,.16,0x1f2123)
      b.box('paint',at(t+out*.076),q,f+.52,.1,.62,.02,0xe6e6e2)
      for(let j=0;j<4;j++)b.box('paint',at(t+out*.084),q,f+.31+j*.14,.066,.066,.02,0xe2b71f)
      b.box(i?'paint':'light',at(t+out*.076),q,f+.97,.08,.08,.02,i?0x33383a:0xe0303c)
    })
    // A bare post keeps trolleys off one of the lanes.
    if(lanes.length>1)b.pole('steel',at(start+out*1.2),lanes[1]+(rails[0]-rails[1])*.12,f+.47,.03,.94,0xc4c7c7)
    b.box('steel',at(start+out*.6),(rails[0]+rails[rails.length-1])/2,f+.012,wide*lanes.length,.024,1,0x8a8c8c)
  }
  moving(start,finish,[-1,1].map(k=>mid+k*w*.25),w*.5,[-1,0,1].map(u=>mid+u*(w/2-.09)))
  if(mixed)moving(.4-foot,top,[x((split+hi)/2)],hi-split,[x(split+.09),x(hi-.09)])

  // Stringers, handrails and the panelled block below.
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(u),h)
  const mid0=(lo+hi)/2
  for(const u of [lo-.02,hi+.02]){
    const o=u<mid0?-.016:.016,sill=hall-.34
    const line=(t:number,v:number,low:number,high:number)=>b.quad('base',p(t,u+o,low),p(v,u+o,low),p(v,u+o,high),p(t,u+o,high),flank?.line??joint)
    const face=flank&&u<mid0?flank.tiles?tint(0xc9c7c2,1.9):flank.color:white,deep=flank?.line?.045:.016,plain=!flank?.tiles||u>mid0
    // White wall panels fill the flank. The steel stringer is a narrow band.
    for(const [low,high] of [[-foot,top],[start,finish]] as const){
      const slope=(t:number)=>f+(hall-f)*(t-low)/(high-low)
      // With a bay below the landing the panels stop where the flight passes
      // the ceiling.
      const open=garden&&u<mid0,stop=open?low+(high-low)*(roof-f)/(hall-f):high
      b.quad('paint',p(low,u,f),p(stop,u,f),p(stop,u,open?roof:hall),p(low,u,f+.01),face)
      if(open)b.quad('paint',p(stop,u,roof),p(high,u,roof),p(high,u,hall),p(stop,u,roof+.01),white)
      b.quad('steel',p(low,u+o*1.3,f),p(high,u+o*1.3,sill),p(high,u+o*1.3,hall+.12),p(low,u+o*1.3,f+.12),0xb4b6b5)
      if(!plain&&!open)for(let h=0;h+course<sill-f;h+=course){
        const t=low+(high-low)*(h+course+.3)/(hall-f)
        run_(t,high,(d,e)=>b.sweep(flank!.tiles!,d,e,[[x(u+o*.6),f+h],[x(u+o*.6),f+h+course]],flank!.color,.69))
      }
      if(plain)for(let h=.86;h<sill-f;h+=.9){
        const t=low+(high-low)*(h+.34)/(hall-f)
        if(!open||f+h+.34<roof)line(t,stop,f+h,f+h+deep)
      }
      if(plain)for(let q=1.8;q<Math.abs(high-low);q+=1.8){
        const t=high-Math.sign(high-low)*q,k=slope(t)-.34-f
        if(k>.2&&(!open||slope(t)<roof))line(t-.007,t+.007,f,f+k)
      }
    }
    const bay=garden&&u<mid0,base=bay?roof:f
    if(!bay)b.box('granite',at((top+finish)/2),x(u+o*1.4),f+.065,.01,.13,finish-top+3,0x343536)
    if(plain)for(let h=.86;h<hall-f;h+=.9)if(f+h>base)line(top,finish,f+h,f+h+deep)
    if(plain||bay)b.quad('paint',p(top,u,base),p(finish,u,base),p(finish,u,hall),p(top,u,hall),face)
    else run_(top,finish,(d,e)=>b.sweep(flank!.tiles!,d,e,[[x(u),f],[x(u),hall]],flank!.color,.69))
    const hold=mixed&&u>mid0?split-.06:u
    for(const h of [.62,.92])b.rod('steel',p(-foot,hold,f+h),p(top,hold,hall+h),.022,0xd3d5d4)
  }
  for(let j=0;j<=8;j++){
    const t=-foot+(top+foot)*j/8,h=f+(hall-f)*j/8
    for(const u of open?[lo-.02,hi+.02]:[lo-.02])b.box('steel',at(t),x(u),h+.46,.035,.92,.035,0xd3d5d4)
  }
  if(garden)planted(b,x,at,lo,hi,f,roof,hall,[[-foot,top],[start,finish]],white)
  run_(top,finish,(d,e)=>b.sweep('granite',d,e,[[x(lo),hall],[x(hi),hall]],stone(0xb9b7b1,4.2),2))
  if(unlit)return
  // The opening through the ceiling and the lit hall above it. It ends at
  // `cut` where the ticket hall takes over (concourse.ts).
  const mouth=shaft,lit=tint(0xdddcd8,.8)
  run_(-mouth,mouth,(d,e)=>{
    // Its walls are lit from above, out of reach of the platform lights.
    b.sweep('light',d,e,[[x(lane),roof,.62],[x(lane),cut,.8]],lit,2)
    b.sweep('light',d,e,[[x(width),roof,.66],[x(width),cut,.84]],lit,2)
    if(cut===upper){
      b.sweep('light',d,e,[[x(lane),upper],[x(width),upper]],tint(0xd4d3d0,.86))
      b.sweep('strip',d,e,[[x(lane+.9),upper-.02],[x(lane+1.05),upper-.02]],0xffffff)
    }
    for(let h=roof+.75;h<cut;h+=.9)for(const u of [lane+.01,width-.01])b.sweep('base',d,e,[[x(u),h],[x(u),h+.016]],joint)
  })
  for(const k of [-1,1]){
    b.box('paint',at(k*mouth),x((lane+width)/2),(roof+cut)/2,width-lane,cut-roof,.05,white)
    b.box('steel',at(k*(mouth+.03)),x((lane+width)/2),roof+.02,width-lane,.05,.03,0x8e9092)
  }
}

// Rounded foot of a glass balustrade: the handrail turns down and back in a
// half circle. `p` takes the way out from the first step and the height.
function newel(b:Batch,p:(out:number,h:number)=>T.Vector3,tone:number){
  const r=.37,from=.5,mid=1.02-r,n=6
  const ring=(i:number):[number,number]=>[from+r*Math.sin(i*Math.PI/n),mid+r*Math.cos(i*Math.PI/n)]
  b.rod('rubber',p(-.02,1.02),p(from,1.02),.042,0x1d2022)
  for(let i=0;i<n;i++)b.rod('rubber',p(...ring(i)),p(...ring(i+1)),.042,0x1d2022)
  // Glass on both sides of the pane, in upright strips.
  const pane=(a:number,c:number,ah:[number,number],ch:[number,number])=>{
    b.quad('glass',p(a,ah[0]),p(c,ch[0]),p(c,ch[1]),p(a,ah[1]),tone)
    b.quad('glass',p(c,ch[0]),p(a,ah[0]),p(a,ah[1]),p(c,ch[1]),tone)
  }
  pane(0,from,[mid-r,mid+r],[mid-r,mid+r])
  for(let i=0;i<n/2;i++){
    const [a,h]=ring(i),[c,k]=ring(i+1)
    pane(a,c,[2*mid-h,h],[2*mid-k,k])
  }
}

// The bay below the landing: sloping soffits at both ends, two lamps and a bed
// of shrubs behind a granite curb (#6474, #43870, #40659 at I214, #38262 at
// I213). The bed in the photographs lies under the back of one flight; here it
// takes the middle, between the two. Its size is an estimate.
function planted(b:Batch,x:X,at:At,lo:number,hi:number,f:number,roof:number,hall:number,
  flights:readonly (readonly [number,number])[],white:ReturnType<typeof tint>){
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(u),h),back=hi-.03
  const ends=flights.map(([low,high])=>{
    const at_=(h:number)=>low+(high-low)*(h+.34-f)/(hall-f),edge=at_(roof),wall=at_(f+2.35)
    b.quad('paint',p(edge,lo,roof),p(edge,back,roof),p(wall,back,f+2.35),p(wall,lo,f+2.35),white)
    b.quad('paint',p(wall,lo,f),p(wall,back,f),p(wall,back,f+2.35),p(wall,lo,f+2.35),white)
    return {edge,wall}
  })
  const [a,z]=ends,m=(a.edge+z.edge)/2
  b.quad('paint',p(a.edge,lo,roof),p(z.edge,lo,roof),p(z.edge,back,roof),p(a.edge,back,roof),white)
  for(const o of [-1.1,1.1])b.pole('lamp',at(m+o),x((lo+hi)/2),roof-.008,.11,.02,0xf4f6ff)
  const from=a.wall+.05,to=z.wall-.05,front=lo+.55,curb=stone(0xb9b7b1,5)
  b.box('granite',at((from+to)/2),x(front),f+.25,.34,.5,to-from,curb)
  b.quad('base',p(from,front,f+.45),p(to,front,f+.45),p(to,back,f+.62),p(from,back,f+.62),0x4b6136)
  planting(b,2140,26,2,(t,u)=>p(from+.3+(to-from-.6)*t,front+.4+(back-front-.8)*u,f+.46))
  // Flowers along the curb.
  for(let i=0;i<13;i++)b.box('paint',at(from+.4+(to-from-.8)*i/12),x(front+.3+(i*7%4)*.07),f+.55,.16,.14,.2,[0xd8b72e,0x8f7cc4,0xb9a58d][i%3])
}

function pavement(b:Batch,plan:Plan,x:X,width:number,f:number,at:At,end:number,span:Span){
  const dark=0x48474a,wide=(t:number)=>Math.abs(t)>foot+.3&&Math.abs(t)<room?width:aisle
  const tile=(t:number,u:number,w:number,l:number)=>b.box('paving-gloss',at(t),x(u),f+.004,w,.007,l,dark)
  if(plan.floor==='bars')span(-end+1,end-1,4.8,t=>{const w=wide(t);tile(t,(w+.95)/2,w-.95,.16)})
  if(plan.floor==='dashes')span(-end+1,end-1,1.6,t=>{
    const i=Math.round(t/1.6)
    if(i%2===0)tile(t,1.35+(Math.abs(i*7)%5)*.4,.16,.95)
    else if(i%3===0)tile(t,2.2,.95,.16)
  })
  if(plan.floor==='wave'){
    // Dark slabs lie scattered beside the stairs (#30689, #30686). Towards
    // both ends a dark band winds along instead and meets straight ones
    // (#1058 at I219, #23131 at I220).
    span(-foot,foot,1.2,t=>{
      const i=Math.round(t/1.2)
      for(let j=0;j<3;j++)if((i+j)%2===0)tile(t+(j%2?.2:0),1.25+j*.82,.6,.6)
    })
    const mid=at(0)
    for(const k of [-1,1]){
      const p=at(k*(foot+1.2)),q=at(k*(end-1))
      if(end-1<foot+2)continue
      b.sweep('paving-gloss',Math.min(p,q),Math.max(p,q),[[x(1.68),f+.006],[x(2.06),f+.006]],dark,1,1.2,d=>x(.62*Math.sin((d-mid)*Math.PI/9.6))-x(0))
      span(foot+1.2,end-1,9.6,t=>{const w=wide(t);tile(k*t,(w+.95)/2,w-.95,.3)})
    }
  }
  if(plan.floor==='edge')for(const k of [-1,1]){
    const t=k*(room+end)/2
    tile(t,aisle-.3,.3,end-room)
  }
  // A second guiding line runs about 1.7 m inside the one along the doors and
  // is tied to it ahead of the stairs (#6498, #1975, #6487, #41265, #30701).
  if(!plan.single){
    const u=plan.posts===undefined?2.4:1.9,e=end-1.2,lo=Math.min(at(-e),at(e)),hi=Math.max(at(-e),at(e))
    b.sweep('ribs',lo,hi,[[x(u-.15),f+.013],[x(u+.15),f+.013]],0xfbd484,.3)
    for(const k of [-1,1])b.box('bumps',at(k*(foot+1.3)),x((.8+u+.3)/2),f+.013,u-.5,.027,.3)
  }
  // Tactile lines ahead of the first treads.
  for(const k of [-1,1]){
    const t=k*(foot+1.15+(k*(at(1)-at(0))>0?.7:0))
    b.box('bumps',at(t),x((aisle+width)/2),f+.013,width-aisle-.2,.025,.3)
  }
}
