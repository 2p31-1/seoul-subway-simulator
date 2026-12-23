import * as T from 'three'
import {smoothstep} from '../lines.ts'
import type {Course,Platform} from '../course.ts'
import {Batch,HALF,PI,type ProfilePoint,type Shade,tint} from './geometry.ts'
import {daylight} from './airport-stations.ts'
import {canvasMap} from './materials.ts'
import {isKorail,stationFont} from './koreanSigns.ts'
import {stationFont} from './koreanSigns.ts'
import {globe} from './stations/globe-lamp.ts'
import {slats,slatShaft} from './stations/slat-tile.ts'
import {hallGarden,type Garden} from './stations/hall-garden.ts'
import {finishPitch,tactileTint,tileShaft,type Finish} from './platform-finish.ts'
import {nineBeds,nineCeiling,nineClear,nineColumn,nineVault} from './stations/nine-ceiling.ts'
import {ownCeiling,ownHall,type Post} from './stations/own-halls.ts'
import {charcoalBoards,slatCeiling,slatHall,steelHeads} from './stations/line1-halls.ts'
import {nineDesk,nineMural} from './stations/nine-desk.ts'
import {entrances} from './subway-entrances.ts'
import {lineHall} from './stations/line34-halls.ts'
import {inULineOval,uLineFloor,uLineOffice,uLineOval,uLineRing} from './stations/uline-hall.ts'
import {barrel,cofferRise,coffers,crownCeiling,crownOval,hallCrown,inOval,type Crown} from './stations/hall-crown.ts'
import type {signs} from './signs.ts'
import rows from '../seoul/concourse.json' with {type:'json'}

// The ticket hall above a Seoul underground platform. One plan for every
// station: stairs, paid area, gates, open area and two exits. The kit of
// parts is read off photographs. The plan and the sizes are estimates.
// It is only built for a person on foot. See docs/seoul-concourse.md.

const riser=.157,tread=.292
/** Clear height of the hall. */
const room=2.95
/** Behind the stairs, from the stairs to the gates, and on to the exits. */
const back=5,paid=8.6,free=17.5
export const mouthWidth=2.8

export type Flight={
  /** Middle of the first tread, and of the stairs across the track. */
  d:number,x:number,width:number
  /** Treads up to the ceiling of the platform, and up to the hall. */
  low:number,count:number}
export type Hall={
  /** Rail-relative height of its floor. */
  y:number,a:number,gate:number,z:number,left:number,right:number
  flights:Flight[]
  /** The opening above the stairs. */
  well:[number,number]
  /** A second opening behind the landing, over escalators that come up from
   * the other side. */
  moving?:[number,number]
  mouths:number[]
  /** The ceiling of the platform at height `under` is left out this far from
   * both walls, not just over the stairs. The way up crosses at `middle`. */
  open?:{reach:number,middle:number,under:number}
  /** Treads of the exits, as many as fit under the street. Unknown until
   * the land has been asked, and -1 where the hall would break through it. */
  /** Depth of the ground above the ceiling. */spare?:number
  climb?:number
  /** The stairs climb outside the hall and end at doors in its back wall. */
  doors?:boolean
  /** It lies under the platforms, where no ground may cross it. */
  under?:boolean
  /** Lengths of the left and the right wall with windows, in halls above the
   * street. */
  windows?:readonly (readonly [number,number])[]
  /** Outside the gates the hall is this much higher, up to a second storey. */
  tall?:number
  /** Clear height of the whole hall where it is not the usual one. */
  high?:number
  /** The hall lies towards the start of the line: its own distances run
   * backwards from this one, and its sides change places. */
  turn?:number}

/** Distance along the track of a place in the hall. */
export const trackD=(hall:Hall,d:number)=>hall.turn===undefined?d:2*hall.turn-d
const turned=new WeakMap<Hall,Course>()
/** The line as the hall sees it: turned by half a circle where `turn` is set. */
export function hallCourse(c:Course,hall:Hall):Course{
  if(hall.turn===undefined)return c
  let t=turned.get(hall)
  if(!t){
    const side=hall.left+hall.right
    t=Object.create(c) as Course
    t.layoutSign=d=>c.layoutSign(trackD(hall,d))
    t.frame=d=>{
      const q=trackD(hall,d),p=c.place(q,side*c.layoutSign(q))
      return {...p,dx:-p.dx,dz:-p.dz,yaw:p.yaw+PI,pitch:-p.pitch,roll:-p.roll}
    }
    t.nearest=d=>c.nearest(trackD(hall,d))
    turned.set(hall,t)
  }
  return t
}

const halls=new WeakMap<Platform,Hall>()
/** Clear width and height of the doors at the top of outside stairs. */
export const doorSpan=({x,width}:Flight)=>[x-width/2,x+width/2] as const
export const doorHead=2.46
/** Sides of the openings in the floor, in order. */
export const hallHoles=({left,right,open,flights}:Hall)=>!open?
  // Stairs against a wall end there.
  flights.map(({x,width})=>[Math.max(left,x-width/2-.11),Math.min(right,x+width/2+.11)] as const).sort((p,q)=>p[0]-q[0]):
  [[left,left+open.reach],[right-open.reach,right]] as const
/** Where the higher part starts, clear of the signs over the gates. */
const loftAt=(hall:Hall)=>hall.gate+3.4
export const keepHall=(st:Platform,hall:Hall)=>{halls.set(st,hall);return hall}
export const stationHall=(st:Platform)=>halls.get(st)
/** 1 for an eye well inside the hall of a station, 0 outside it. It fades over
 * the last three metres before the doors and over the top of the stairs. */
export function withinHall(c:Course,st:Platform,eye:{x:number,y:number,z:number},near:number){
  const hall=stationHall(st)
  if(!hall)return 0
  const p=c.frame(near),u=eye.x-p.x,v=eye.z-p.z,d=trackD(hall,near+u*p.dx+v*p.dz),x=(v*p.dx-u*p.dz)*c.layoutSign(near),up=eye.y-p.y-hall.y
  if(x<hall.left||x>hall.right||up>6.4)return 0
  return smoothstep(0,3,Math.min(d-hall.a,hall.z-d))*smoothstep(-.6,1,up)
}

/** Whether the hall of a station lies over or under this point of the track. */
export function alongHall(st:Platform,at:number){
  const hall=stationHall(st);if(!hall)return false
  const d=trackD(hall,at)
  return d>hall.a&&d<hall.z
}

/** Treads from the platform to its ceiling, and to the hall above that. */
export function flight(d:number,x:number,width:number,rise:number):Flight{
  const low=Math.ceil(rise/riser)
  return {d,x,width,low,count:low+3}
}
export function planHall(st:Platform,f:number,ceiling:number,left:number,right:number,flights:Flight[],bank?:{from:number,moving:[number,number]}):Hall{
  const {d,count}=flights[0],moving=bank?.moving,end=d+(count-.5)*tread
  // Keep two metres and more over the lower treads.
  const start=bank?.from??d+Math.max(0,(ceiling-f-2.9)/riser)*tread
  const gate=(moving?.[1]??end)+paid,off=Math.min(4.1,(right-left)*.24)
  const mid=(left+right)/2
  const hall:Hall={y:f+count*riser,a:start-back,gate,z:gate+free,left,right,flights,
    well:[start,end],mouths:[mid-off,mid+off],...moving&&{moving}}
  halls.set(st,hall)
  return hall
}
/** Whether the hall lies under the street all along. */
export function buried(c:Course,hall:Hall,ground:(x:number,z:number)=>number){
  if(hall.climb===undefined){
    const loft=loftAt(hall),own=hallCourse(c,hall);let upper=Infinity
    const cover=(d:number,x:number)=>{
      const p=own.place(d,x*own.layoutSign(d),hall.y)
      return ground(p.x,p.z)-p.y
    }
    if(hall.under){
      const fits=[0,.25,.5,.75,1].every(t=>[hall.left,(hall.left+hall.right)/2,hall.right].every(x=>{
        const over=cover(hall.a+(hall.z+1.7-hall.a)*t,x)
        return over< -.05||over>room+.05
      }))
      hall.climb=fits?0:-1
      return fits
    }
    let least=Infinity,exits=Infinity
    for(let i=0;i<=6;i++)for(const x of [hall.left,(hall.left+hall.right)/2,hall.right])
      least=Math.min(least,cover(hall.a+(hall.z-hall.a)*i/6,x))
    // A second storey needs its own cover, or the plain ceiling goes on.
    if(hall.tall)for(let i=0;i<=4;i++)for(const x of [hall.left,hall.right])
      upper=Math.min(upper,cover(loft-ledge+(hall.z-loft+ledge)*i/4,x))
    if(upper<room+(hall.tall??0)+.45)hall.tall=undefined
    for(const x of hall.mouths)exits=Math.min(exits,cover(hall.z+5,x))
    hall.spare=least-room
    hall.climb=least<room+.45||!(exits>room+.45)?-1:Math.min(13,Math.floor((exits-2.95)/riser))
  }
  return hall.climb>=0
}
/** Length of the stairs of an exit, with the landing behind them. */
export const mouthRun=(hall:Hall)=>.6+(hall.climb??0)*.3+1.1

/** Cross bands, bands both ways, a chequerboard, small groups of dark slabs
 * far apart, short dark dashes, longer dark strips that lie both
 * ways, loose dark stones, broad bands that wind across each other, or no
 * inlay at all. */
type Pattern='cross'|'grid'|'check'|'patch'|'dash'|'strips'|'scatter'|'rungs'|'curve'|'slabs'|'line'|'strew'|'plain'
const shades=['wall','floor','inlay','post','mate','stripe','ceiling','booth','door','dado','guide','counter','frame','tree','board','way','lid','foot','cap','screen','over','rail','machine','wave','far'] as const
/** Square panels, tubes along the hall, unbroken rows along or across it, or downlights. */
type Lights='panel'|'along'|'line'|'strip'|'spot'
/** One large feature in the ceiling of the open area, and its colour. */
type Top={crown?:Crown}
/** Large wall panels where the platform has tiles, coloured bands across the
 * ceiling through the rows of columns, and an upper floor that looks down
 * into the high part over a glass or a barred railing. */
/** Side of dark stones let into the floor, in metres, and round lamps on the columns. */
type Inlay={spot?:number,globe?:boolean}
/** `lanes` caps the number of narrow fare gates where a photograph shows them. */
type Extra={gates?:'arms'|'steel'|'blue',lanes?:number,cladding?:'panel'|'brick'|'upright'|'course',gallery?:'glass'|'bars',/** Deep pyramids in a concrete ceiling. */coffer?:boolean,/** Height of a barrel over the open area between the columns. */arch?:number,
  /** Dark stone let into the floor round every column. */pad?:'square'|'round',/** Height of the stone along the foot of the walls. */dadoTop?:number}
/** Depth of the upper floor behind its railing. */
const ledge=3.4
/** Shape and facing of the columns where they differ from the platform's.
 * Clean ones do not take on the darker lower part of the wall. */
type Column={column?:'round'|'square'|'none',shell?:'tile'|'slat'|'panel'|'steel',clean?:boolean,/** Radius in metres. */girth?:number}
type Row={route:string,ids:string[],pattern?:Pattern,lights?:Lights,bench?:boolean,tiled?:boolean,tall?:number,polish?:boolean,reach?:[number,number],rise?:number,bars?:number,stout?:number,atrium?:number,turn?:boolean,eight?:boolean,garden?:string,band?:string}&Column&Top&Extra&Inlay&{crownColor?:string,lattice?:string,hoops?:[number,number,string][]}&Partial<Record<typeof shades[number],string>>
type Paint={pattern?:Pattern,open?:boolean,lights?:Lights,bench?:boolean,tiled?:boolean,tall?:number,polish?:boolean,reach?:[number,number],rise?:number,bars?:number,stout?:number,atrium?:number,turn?:boolean,eight?:boolean,garden?:Garden,bare?:boolean}&Column&Top&Extra&Inlay&{crownColor?:number,lattice?:number,
  /** Hoops round every column: height above the floor, depth and colour. */
  hoops?:[number,number,number][]}&Partial<Record<typeof shades[number],number>>
const paints=new Map<string,Paint>()
for(const row of rows as Row[]){
  const paint:Paint={pattern:row.pattern,open:row.booth==='none',lights:row.lights,bench:row.bench,tiled:row.tiled,tall:row.tall,polish:row.polish,bare:row.band==='none',column:row.column,shell:row.shell,clean:row.clean,girth:row.girth,coffer:row.coffer,arch:row.arch,pad:row.pad,dadoTop:row.dadoTop,crown:row.crown,gates:row.gates,lanes:row.lanes,spot:row.spot,globe:row.globe,
    reach:row.reach,rise:row.rise,bars:row.bars,stout:row.stout,atrium:row.atrium,turn:row.turn,eight:row.eight,garden:row.garden==='basin'?'basin':row.garden?'curb':undefined,cladding:row.cladding,gallery:row.gallery,
    hoops:row.hoops?.map(([at,deep,c])=>[at,deep,parseInt(c.slice(1),16)]),
    lattice:row.lattice?parseInt(row.lattice.slice(1),16):undefined,
    crownColor:row.crownColor?parseInt(row.crownColor.slice(1),16):undefined}
  for(const key of shades){const v=row[key];if(v?.startsWith('#'))paint[key]=parseInt(v.slice(1),16)}
  for(const id of row.ids)paints.set(row.route+'/'+id,paint)
}

/** Halls above the street nobody has described yet. */
const bareHall:Paint={pattern:'plain',open:true,bare:true,lights:'panel',floor:0xbab8b2}

/** Extra height of a hall outside its gates. */
export const hallRise=(route:string,id:string)=>paints.get(route.slice(0,2)+'/'+id)?.tall

/** Ceilings are lit by the floor, which turns them brown. Photographs show
 * them nearly as pale as the walls. */
const pale=(color:number)=>{
  const c=new T.Color(color),g=(c.r+c.g+c.b)/3
  return c.lerp(new T.Color(g,g,g),.35).multiply(new T.Color(.92,.98,1.12))
}

/** Coloured or dark panels over the platforms of Lines 5 to 7 end there. The
 * halls above them have cream ones: photographs 29826, 30075, 27466, 27884,
 * 30490, 21398, 29668, 30409, 30393 and 30380. Beige goes on into the hall
 * as at Gaehwasan (26925). */
export function hallCeiling(code:string,color:number){
  const r=color>>16,g=color>>8&255,b=color&255,most=Math.max(r,g,b)
  return /^K[567]/.test(code)&&(g>r||most-Math.min(r,g,b)>70||most<140)?0xcfcabb:color
}

export type Dress={finish:Finish,wall:number,post:number,ceiling:number,floor:number,line:number,round:boolean}
type Labels=ReturnType<typeof signs>

const box=(p:CanvasRenderingContext2D,color:string,x:number,y:number,w:number,h:number)=>{p.fillStyle=color;p.fillRect(x,y,w,h)}
const write=(p:CanvasRenderingContext2D,text:string,x:number,y:number,size:number,width:number,color:string,weight=700)=>{
  p.fillStyle=color;p.textAlign='center';p.textBaseline='middle'
  p.font=weight+' '+size+'px '+stationFont(false,text)
  p.fillText(text,x,y,width)
}
const arrow=(p:CanvasRenderingContext2D,x:number,y:number,r:number,turn:number,color:string)=>{
  p.save();p.translate(x,y);p.rotate(turn)
  p.strokeStyle=color;p.lineWidth=r*.3;p.lineCap='butt'
  p.beginPath();p.moveTo(0,r);p.lineTo(0,-r*.8)
  p.moveTo(-r*.72,-r*.12);p.lineTo(0,-r*.86);p.lineTo(r*.72,-r*.12);p.stroke();p.restore()
}
/** Exits of a station, in the order of their numbers. */
export function exitNumbers(c:Course,st:Platform){
  const p=c.frame(st.d)
  return entrances.filter(e=>e.station===st.stop.name&&(e.x-p.x)**2+(e.z-p.z)**2<250000&&/^\d/.test(e.exit??''))
    .map(e=>e.exit as string).filter((e,i,all)=>all.indexOf(e)===i).sort((a,b)=>parseFloat(a)-parseFloat(b)).slice(0,12)
}
const css=(c:number)=>'#'+c.toString(16).padStart(6,'0')
function hallSigns(b:Batch,st:Platform,tint?:number,turn=false,board?:number,way=0xf6c21c,over?:number,kiosk=0x2456a6){
  const {kit,course:c}=b,id='Hall '+c.line.code+' '+st.stop.code+' '+c.dir,color=c.line.color
  const number=/^K([1-9])/.exec(c.line.code)?.[1]??''
  const sign=(key:string,w:number,h:number,draw:(p:CanvasRenderingContext2D)=>void)=>{
    if(!kit.has(key))kit.sign(key,canvasMap(w,h,draw),1.05)
    b.ownSign(key)
    return key
  }
  const ends=[c.line.stops[0].name,c.line.stops[c.line.stops.length-1].name]
  if(turn)ends.reverse()
  // Korail prints the whole beam navy, the number in a disc of the line colour.
  const rail=isKorail(c.line,st.stop.code,st.outside)
  // Line 9 hangs charcoal beams with white lettering, and yellow for the way
  // out: photographs 30247, 32379, 27494 and 24128.
  // So do the extensions of Lines 7 and 8 (25222, 41502, 18674, 18662), but
  // the way out keeps a yellow field there. The first sections of both lines
  // hang white boards with a panel in the line colour (25211, 25403, 26823).
  // The Sillim line (45319, 45353, 45247) and GTX-A (6291, 43332, 20219) have
  // the same dark boards.
  const seven=c.line.code.startsWith('K7'),old=seven&&st.stop.code<'751'||c.line.code.startsWith('K8')&&st.stop.code>='810'
  const late=!old&&/^K[78no]/.test(c.line.code)||charcoalBoards(c.line.code,st.stop.code),shade=seven?'#647a3c':old?'#bf3f78':color
  // The Gimpo Goldline has black beams (32860, 32876), and
  // so has the airport railway below ground (24863, 43722).
  const black=c.line.code==='Km'?'#232326':c.line.code==='Ke'?'#2b2d33':c.line.code.startsWith('K9')?'#403e3d':undefined
  // The U Line hangs amber boards throughout (31117, 44756, 43868).
  const amber=c.line.code.startsWith('Kj')
  const nine=black!==undefined,beam=amber?'#e08a22':black??(rail?'#263f80':late?'#34363b':color)
  const kg=c.line.code==='Kg'
  const dark=(key:string,ground:number)=>sign(id+key,1536,96,p=>{
    // White print on a dark ground, as on the Incheon and Seohae lines.
    box(p,css(ground),0,0,1536,96)
    write(p,'타는 곳',690,50,62,240,'#fff');box(p,'#fff',815,24,3,48)
    write(p,'Tracks',905,50,34,150,'#fff',500)
    for(const [i,x] of [300,1236].entries()){
      write(p,ends[i],x,50,48,300,'#fff');arrow(p,x+(i?1:-1)*230,48,30,PI,'#fff')
    }
  })
  const tracks=board!==undefined?dark(' tracks',board):kg?sign(id+' tracks',1536,96,p=>{
    // One dark board with the line's name in a red disc at both ends.
    box(p,'#26272b',0,0,1536,96)
    write(p,'타는 곳',690,48,62,240,'#fff');write(p,'Tracks',890,48,34,130,'#fff',500)
    for(const [i,s] of [-1,1].entries()){
      p.fillStyle='#d4232f';p.beginPath();p.arc(768+s*560,48,38,0,PI*2);p.fill()
      write(p,'신분당',768+s*560,50,26,66,'#fff');write(p,ends[i],768+s*400,48,48,230,'#fff')
      arrow(p,768+s*690,48,30,PI,'#fff')
    }
  }):old?sign(id+' tracks',1536,96,p=>{
    const ink='#1c2024'
    box(p,'#f1f1ec',0,0,1536,96)
    write(p,'타는 곳',690,48,66,250,ink);write(p,'Tracks',900,48,36,140,ink,500)
    for(const [i,s] of [-1,1].entries()){
      const x=768+s*445
      box(p,shade,x-190,0,380,96)
      write(p,ends[i],x-s*50,50,50,230,'#fff')
      p.strokeStyle='#fff';p.lineWidth=5;p.beginPath();p.arc(x+s*130,48,34,0,PI*2);p.stroke()
      write(p,number,x+s*130,50,48,50,'#fff')
      arrow(p,768+s*700,48,34,PI,ink)
    }
  }):sign(id+' tracks',1536,96,p=>{
    box(p,beam,0,0,1536,96);if(beam===color)box(p,'#f7f7f3',560,0,416,96)
    const ink=beam===color?'#1c2024':'#fff'
    write(p,'타는 곳',700,48,62,240,ink);write(p,'Tracks',898,48,34,130,ink,500)
    for(const [i,x] of [270,1266].entries()){
      write(p,ends[i],x,48,50,300,'#fff')
      const s=i?1:-1,o=x+s*(-215)
      p.fillStyle=beam===color?'#fff':late?shade:color;p.beginPath();p.arc(o,48,36,0,PI*2);p.fill()
      write(p,number||c.line.name.slice(0,2),o,50,number?54:26,58,beam===color?color:'#fff')
      arrow(p,x+s*215,48,30,PI,'#fff')
    }
  })
  // The sign over the gates of Incheon Line 2 is orange (19325, 27396, 33046).
  const gateway=over===undefined?tracks:dark(' gateway',over)
  // Over the gates the arrival display fills the middle of the board, so the
  // words stand on either side of it. The display scales with the board.
  const tone=over??board,ground=tone===undefined?beam:css(tone)
  const gates=sign(id+' gates',1536,96,p=>{
    box(p,kg?'#26272b':ground,0,0,1536,96)
    for(const [i,s] of [-1,1].entries()){
      const at=(u:number)=>768+s*u
      p.fillStyle=kg?'#d4232f':ground===color?'#fff':color;p.beginPath();p.arc(at(716),48,37,0,PI*2);p.fill()
      if(kg)write(p,'신분당',at(716),50,25,64,'#fff')
      else write(p,number||c.line.name.slice(0,2),at(716),50,number?54:26,58,ground===color?color:'#fff')
      write(p,ends[i],at(565),48,48,200,'#fff')
      write(p,'타는 곳',at(383),36,36,140,'#fff');write(p,'Tracks',at(383),71,22,120,'#fff',500)
      arrow(p,at(272),48,28,PI,'#fff')
    }
  })
  const list=exitNumbers(c,st)
  const out=sign(id+' out',1024,96,p=>{
    const ink=nine?'#ffc91c':'#1c2024'
    if(board!==undefined)box(p,css(way),0,0,1024,96)
    else{box(p,nine||amber?beam:'#ffc91c',0,0,430,96);box(p,nine||late||amber?beam:'#f7f7f3',430,0,594,96)}
    write(p,'나가는 곳',150,48,58,240,ink);write(p,'Way Out',342,48,34,140,ink,500)
    const pitch=Math.min(72,470/Math.max(1,list.length))
    for(const [i,e] of list.entries()){
      const x=476+pitch*i
      if(board!==undefined)box(p,'#1c2024',x-pitch*.41,18,pitch*.82,60)
      else if(nine||late)box(p,'#ffc91c',x-pitch*.41,18,pitch*.82,60)
      else{p.strokeStyle=ink;p.lineWidth=3;p.strokeRect(x-pitch*.41,18,pitch*.82,60)}
      write(p,e,x,50,pitch*.66,pitch*.74,board!==undefined?css(way):'#1c2024')
    }
    arrow(p,984,48,30,0,nine||late?'#fff':ink)
  })
  const booth=sign(id+' booth',512,64,p=>{
    box(p,'#eef1ef',0,0,512,64)
    p.fillStyle='#2b4f9e';p.beginPath();p.arc(120,32,24,0,PI*2);p.fill()
    write(p,'i',120,33,38,20,'#fff');write(p,st.stop.name+'  안내',290,33,38,280,'#23303c')
  })
  // Printed once for each colour.
  const machine=sign('Hall ticket machine'+(kiosk===0x2456a6?'':' '+css(kiosk)),256,512,p=>{
    box(p,'#c9cdcf',0,0,256,512);box(p,css(kiosk),0,0,256,64)
    write(p,'교통카드 발매·충전',128,33,25,236,'#fff')
    box(p,'#10202c',28,86,200,140);box(p,'#3f8fd0',36,94,184,124)
    for(let i=0;i<6;i++)box(p,i%3===1?'#f2c94a':'#eef4f8',44+i%3*58,104+Math.floor(i/3)*56,50,46)
    box(p,'#5b6469',30,250,92,16);box(p,'#5b6469',30,284,92,16)
    box(p,'#d9443a',150,246,74,58);box(p,'#22282c',158,254,58,42)
    box(p,'#6d767b',28,340,200,72);box(p,'#2a3135',40,352,176,48);box(p,'#a4abaf',0,440,256,72)
  })
  const vend=c.line.code.startsWith('K9')&&sign('Hall ticket machine nine',256,512,p=>{
    // Grey cabinets let into the wall, with a dark head: photograph 39257.
    box(p,'#a5a8a9',0,0,256,512);box(p,'#26282b',0,0,256,58)
    write(p,'교통카드 판매·충전',128,30,25,236,'#f4f4f0')
    box(p,'#1a1d20',14,72,150,122);box(p,'#dfe6ea',20,78,138,110)
    for(let i=0;i<4;i++)box(p,i===1?'#f0b93a':'#5d9ed2',28+i%2*66,102+Math.floor(i/2)*44,58,36)
    box(p,'#e9e2c8',176,72,66,60);box(p,'#d6503c',180,144,58,20);box(p,'#2a2d30',180,172,58,24)
    box(p,'#8b8f91',0,208,256,5)
    box(p,'#2a2d30',28,226,86,40);box(p,'#2a2d30',146,226,86,16);box(p,'#46b45a',146,250,30,14)
    box(p,'#f1ead2',22,286,92,86);box(p,'#f1ead2',142,286,92,86);box(p,'#c9a13c',22,286,92,16);box(p,'#c9a13c',142,286,92,16)
    box(p,'#54585a',40,392,176,46);box(p,'#8b8f91',0,452,256,60)
  })
  const office=over!==undefined?sign('Hall office dark',256,64,p=>{
    box(p,'#2c2a2b',0,0,256,64)
    p.strokeStyle='#ef8a22';p.lineWidth=5;p.beginPath();p.arc(28,32,16,0,PI*2);p.stroke()
    write(p,'i',28,33,24,14,'#ef8a22');write(p,'고객안내센터',112,33,24,122,'#fff')
    box(p,'#ef8a22',180,16,2,32);write(p,'Information',218,25,12,66,'#fff',500);write(p,'Center',218,41,12,66,'#fff',500)
  }):sign('Hall office',256,64,p=>{
    box(p,'#7d868b',0,0,256,64)
    p.fillStyle='#23303c';p.beginPath();p.arc(38,32,20,0,PI*2);p.fill()
    write(p,'i',38,33,30,16,'#fff');write(p,'고객안전실',156,33,34,170,'#fff')
  })
  // Tall panel beside the way down, as on Incheon Line 2 (33071, 33068, 33041).
  const guide=tint===undefined?undefined:sign('Hall guide '+c.line.code+' '+c.dir,256,1024,p=>{
    box(p,css(tint),0,0,256,1024)
    arrow(p,72,92,44,PI*1.25,'#fff')
    p.fillStyle='#fff';p.beginPath();p.moveTo(136,132)
    for(let i=0;i<4;i++){p.lineTo(136+i*22,132-i*21);p.lineTo(136+i*22,111-i*21)}
    p.lineTo(224,48);p.lineTo(224,132);p.fill()
    write(p,'타는 곳',128,214,62,214,'#fff');write(p,'Tracks',128,274,36,200,'#fff',500)
    box(p,'#fff',28,330,200,4)
    for(const [i,e] of ends.entries())write(p,e,128,392+i*66,42,206,'#fff')
  })
  return {tracks,gates,gateway,out,booth,machine:vend||machine,office,guide}
}

/** Kinds of housing on Line 9. Most first-stage gates have grey bodies with
 * raked ends and a pale disc on each side (photographs 32396, 32383). Some
 * stations have square steel ones under a tan lid (32424, 32429, 32409, 47126,
 * 27494, 40869, 41001, 41275, 50523), and the later stages have the same box
 * edged in champagne (24128, 32316). */
type NineGate='disc'|'steel'|'champagne'
const steelGates=new Set(['903','904','905','906','908','913','915','916','917'])
/** Halls of the airport railway whose round shafts have no level joints:
 * photographs 18627, 24631, 24863, 43077 and 27372. */
const plainShaft=new Set(['A01','A02','A03','A04','A11'])
/** Cards on top of its gates and bands on their ends: blue at 43714 and
 * 27342, yellow cards at 24863, 25111 and 33103, white ones at 27389, 24154. */
const arexGates:Record<string,{card:number,band?:number}>={A01:{card:0xe8d33a},A02:{card:0xe9ecec},A03:{card:0xe8d33a},A04:{card:0xe9ecec,band:0xe9ecec},A042:{card:0x2f66b4,band:0x2f5fae},A05:{card:0x2f66b4,band:0x2f5fae},A09:{card:0xe8d33a},A11:{card:0x2f66b4,band:0x2f5fae}}
/** One housing. `open` tells which end shows the green arrow. */
function nineGate(b:Batch,g:number,x:number,y:number,kind:NineGate,open:(s:number)=>boolean){
  // Brushed steel, matched on screen to the mid grey of the photographs.
  const box=kind!=='disc',w=.14,side=tint(0xc8c6c2,.8),edge=kind==='champagne'?tint(0xd0c4a8,.95):tint(0xc0c1c0,.95)
  const lid=kind==='champagne'?edge:kind==='steel'?tint(0xcdb995,.85):0xc0c3c4
  const line:[number,number][]=box?[[-.72,.03],[-.72,.93],[-.64,1],[.64,1],[.72,.93],[.72,.03]]:[[-.64,.03],[-.7,.72],[-.42,1],[.42,1],[.7,.72],[.64,.03]]
  const at=(t:number,h:number,o:number)=>b.coord(g+t,x+o*w,y+h)
  for(const o of [-1,1]){
    b.quad('base',at(...line[0],o),at(...line[5],o),at(...line[4],o),at(...line[1],o),side)
    b.quad('base',at(...line[1],o),at(...line[4],o),at(...line[3],o),at(...line[2],o),box?lid:side)
    if(box)for(const s of [-1,1]){
      b.box('rubber',g+s*.36,x+o*(w+.004),y+.62,.008,.27,.3,0x2b2f34)
      b.box('paint',g+s*.69,x+o*(w+.003),y+.48,.008,.9,.055,edge)
    }else for(const [r,h,c] of [[.12,.01,0xd8cba6],[.075,.016,0x8b8d8e]])
      b.rod('paint',b.coord(g,x+o*w,y+.62),b.coord(g,x+o*(w+h),y+.62),r,c)
  }
  for(let i=1;i<line.length;i++)
    b.quad('base',at(...line[i-1],-1),at(...line[i-1],1),at(...line[i],1),at(...line[i],-1),i===1||i===5?edge:lid)
  for(const s of [-1,1]){
    const lit=open(s),t=box?.727:.695
    b.box('rubber',g+s*t,x,y+(box?.66:.58),.13,.2,.012,0x15191b)
    b.box(lit?'light':'red',g+s*(t+.008),x,y+(box?.66:.58),.075,.075,.008,lit?0x35e070:0xffffff)
    // Card reader on the top, under a small pale plate.
    b.box('rubber',g+s*.5,x,y+(box?1.006:.945),.2,.014,.16,0x20262a,0,box?0:-s*.785)
    b.box('paint',g+s*.3,x,y+1.03,.13,.06,.09,kind==='champagne'?0xd8b338:0xd9b07c)
  }
}
/** Fare gates, 1.25 m long. Old lines turn three arms, newer ones have
 * flaps that stand open. Nobody has to pay, so arms do not block the way. */
function gates(b:Batch,hall:Hall,arms:boolean,line:number,closed=false,nine:NineGate='disc',rail=false,most=9,lid?:number,pane=0xa9d3cd,turn=false){
  // Line 6 has orange end panels with a grab rail that rises from them
  // (photographs 27386, 24850), lines 5 and 7 red panels on plain steel (23435, 25212).
  // Line 7 has olive end panels and caps by now (25218, 25907, 25222, 41502).
  // The Byeollae extension leaves the steel plain (18674, 18662).
  const code=b.course.line.code.slice(0,2),plain=code==='K8'&&b.course.nearest(hall.gate).stop.code<'810',orange=code==='K6',red=/K[58]/.test(code)&&!plain,olive=code==='K7',lime=code==='Kl',azure=code==='Kj',dark=code==='Kg',capped=code==='Kn',violet=code==='Ko',gold=code==='Km',shell=0xd98a35
  // Korail has blue ends and caps with a tall blue rail over the entry
  // (photographs 18870, 31402, 25605, 31435, 23899, 18893, 45176, 19690). Yadang has the
  // plain steel ones without a rail (33096, 25431), and some stations of
  // Line 1 have silver ones with arms ("gates" in concourse.json).
  const blue=0x4a76b8
  const arex=code==='Ke'?arexGates[b.course.nearest(hall.gate).stop.code]:undefined
  const {y,gate:g,left,right}=hall,steel=0xb4b9ba
  const pitch=.92,wide=1.36,from=left+1.5,to=right-4.6
  const lanes=Math.min(azure?4:most,Math.max(2,Math.floor((to-from-wide)/pitch)))
  const total=lanes*pitch+wide,x0=(from+to)/2-total/2
  const posts=Array.from({length:lanes+1},(_,i)=>x0+i*pitch);posts.push(x0+total)
  for(const [i,x] of posts.entries()){
    if(code==='K9')nineGate(b,g,x,y,nine,s=>i===posts.length-1||(i%3===0?s<0:s>0))
    else for(const s of [-1,1]){
      b.box('steel',g+s*.46,x,y+.49,.27,.98,.32,steel)
      b.box('rubber',g+s*.622,x,y+.8,.15,.25,.012,0x15191b)
      // Green arrow for the way through, red for the other.
      const open=i===posts.length-1||(i%3===0?s<0:s>0)
      b.box(open?'light':'red',g+s*.631,x,y+.81,.075,.075,.008,open?0x35e070:0xffffff)
      b.box('steel',g+s*.36,x,y+.12,.275,.24,.5,0x90979a)
      if(orange){
        for(const o of [-1,1])b.box('paint',g+s*.605,x+o*.105,y+.57,.062,.78,.06,shell)
        b.box('paint',g+s*.615,x,y+1.0,.28,.05,.12,shell)
        b.box('paint',g+s*.615,x,y+.2,.285,.09,.06,shell)
        // The rail starts at one side of the housing and leans inwards.
        b.rod('paint',b.coord(g+s*.6,x-.1,y+1),b.coord(g+s*.5,x-.1,y+1.33),.024,shell)
      }
      // Lime end panels under dark rounded tops on the Ui line (23931, 32956).
      // A pale blue band and a rounded blue panel on the U Line (31117, 44756).
      if(azure){b.box('paint',g+s*.36,x,y+.93,.285,.06,.55,0x5b9ad6);b.box('paint',g+s*.34,x,y+.68,.262,.3,.26,0x4f8fd0)}
      if(lime){b.box('paint',g+s*.6,x,y+.5,.05,.98,.325,0xa3c62f);b.box('rubber',g+s*.42,x,y+1.01,.4,.06,.3,0x2a2d2f)}
      // Bronze ends on the wide gate and a bronze handle over every housing of
      // the Gimpo Goldline, 32860 and 43659.
      if(gold){
        if(i===posts.length-1||i===posts.length-2)b.box('paint',g+s*.6,x,y+.34,.33,.62,.06,0x86692f)
        b.rod('paint',b.coord(g+s*.42,x,y+1),b.coord(g+s*.34,x,y+1.24),.022,0x7a6236)
      }
      // Black ends with red edges and a black top on the Shinbundang line (41850, 25887).
      if(dark){
        b.box('rubber',g+s*.6,x,y+.5,.28,1,.33,0x1d1f22);b.box('rubber',g+s*.3,x,y+1.01,.3,.05,.62,0x1d1f22)
        for(const o of [-1,1])b.box('paint',g+s*.766,x+o*.128,y+.5,.014,.94,.006,0xc22a33)
        b.box(open?'light':'red',g+s*.77,x,y+.84,.075,.075,.008,open?0x35e070:0xffffff)
      }
      // Steel with blue tops and a dark panel for the arrow on the Sillim line (32020, 41276, 23719).
      if(capped){
        b.box('paint',g+s*.5,x,y+1.01,.33,.06,.24,0x3f68b4)
        b.box('rubber',g+s*.6,x,y+.7,.275,.2,.012,0x15191b)
        b.box(open?'light':'red',g+s*.609,x,y+.7,.11,.11,.008,open?0x35e070:0xffffff)
      }
      // Lit white strips on the ends, and purple ones at the wide gate, on GTX-A (43332, 20219, 43386).
      if(violet){
        const broad=i>=posts.length-2
        b.box(broad?'paint':'light',g+s*.6,x,y+(broad?.5:.42),.29,broad?.96:.5,.014,broad?0x7c2f63:0xe6f1f4)
      }
      if(olive){
        b.box('paint',g+s*.6,x,y+.46,.285,.88,.05,0x66763a)
        b.box('paint',g+s*.52,x,y+1.035,.29,.03,.24,0x66763a)
        b.box('rubber',g+s*.627,x,y+.8,.19,.27,.012,0x15191b)
        b.box(open?'light':'red',g+s*.635,x,y+.81,.075,.075,.008,open?0x35e070:0xffffff)
      }
      if(rail){
        b.box('paint',g+s*.6,x,y+.49,.285,.98,.05,blue)
        b.box('rubber',g+s*.627,x,y+.8,.15,.25,.012,0x15191b)
        b.box(open?'light':'red',g+s*.635,x,y+.81,.075,.075,.008,open?0x35e070:0xffffff)
        b.box('paint',g+s*.33,x,y+1.03,.3,.035,.6,blue)
        if(s>0)for(const o of [-.11,.11])b.rod('paint',b.coord(g+.5,x+o,y+1.03),b.coord(g+.42,x+o,y+1.3),.02,blue)
        else for(const o of [-.11,.11])b.rod('paint',b.coord(g-.28,x+o,y+1.03),b.coord(g-.2,x+o,y+1.3),.02,blue)
      }
      // Red ends under a dark bent rail on Incheon Line 1 (19380, 25035, 27908).
      if(turn){
        b.box('paint',g+s*.6,x,y+.68,.285,.34,.07,0xa8322c)
        b.rod('rubber',b.coord(g+s*.52,x-.1,y+1.02),b.coord(g+s*.3,x-.1,y+1.3),.024,0x2a2d2f)
      }
      if(arex){
        // A long steel body, a card held up over the entry and a band below the arrow.
        b.box('paint',g+s*.5,x,y+1.15,.22,.14,.012,arex.card);b.box('steel',g+s*.5,x,y+1.05,.03,.1,.012,0x8d9294)
        if(arex.band!==undefined)b.box('paint',g+s*.6,x,y+.4,.15,.5,.05,arex.band)
        for(const o of [-1,1])for(const v of [.45,.72])for(const u of [.1,.28])b.box('rubber',g+s*u,x+o*.137,y+v,.006,.035,.1,0x24282b)
      }
      if(red)for(const o of [-1,1])b.box('paint',g+s*.42,x+o*.139,y+.72,.008,.2,.26,0x8f2f2c)
    }
    if(gold)b.box('paint',g,x,y+1.24,.05,.04,.72,0x7a6236)
    if(rail)for(const o of [-.11,.11])b.rod('paint',b.coord(g-.2,x+o,y+1.3),b.coord(g+.42,x+o,y+1.3),.02,blue)
    if(turn)b.rod('rubber',b.coord(g-.3,x-.1,y+1.3),b.coord(g+.3,x-.1,y+1.3),.024,0x2a2d2f)
    if(orange)b.box('paint',g,x-.1,y+1.33,.05,.035,1.02,shell)
    if(code!=='K9'){
      b.box('steel',g,x,y+.72,.25,.42,.68,steel)
      b.box(lid===undefined?'steel':'paint',g,x,y+1.0,.29,.055,1.27,lid??0xd4d7d6)
      if(arex)b.box('steel',g,x,y+.5,.27,.94,.66,steel)
      b.box('rubber',g+.3,x,y+1.031,.2,.012,.3,0x20262a)
    }
    if(i===posts.length-1)continue
    const last=i===lanes,gap=last?wide:pitch
    if(last||!arms){
      // Low flaps folded back against the housings.
      // They stay inside the housing on Line 9.
      if(code!=='K9')for(const o of [.17,gap-.17])b.box('gate-arm',g,x+o,y+.74,.022,.44,.3,last&&!gold?0x2f6fb0:0x31383c)
      continue
    }
    const hub=b.coord(g+.05,x+.15,y+.78)
    for(const [dx,dy] of [[.52,.02],[.2,-.36],[.16,-.3]] as const)
      b.rod('gate-arm',hub,b.coord(g+.05+(dx===.16?.3:dx===.2?-.26:0),x+.15+dx,y+.78+dy),.02,line)
  }
  // Bent tube barriers with glass close the rest of the line.
  const fence=(u:number,v:number)=>{
    if(v-u<.35)return
    const n=Math.max(1,Math.round((v-u)/1.35)),l=(v-u)/n
    for(let i=0;i<n;i++){
      const m=u+(i+.5)*l,w=l-.09
      for(const s of [-1,1])b.pole('steel',g,m+s*w/2,y+.54,.024,1.08,0xc3c8c9)
      b.box('steel',g,m,y+1.08,w,.045,.045,0xc3c8c9)
      b.box('steel',g,m,y+.2,w,.035,.035,0xc3c8c9)
      b.box('glass',g,m,y+.62,w-.14,.7,.014,pane)
    }
  }
  fence(left+.06,posts[0]-.17);fence(posts[posts.length-1]+.17,closed?right-.06:right-3.62)
  if(!closed)fence(right-.72,right-.06)
  return {x0,x1:x0+total}
}
/** Round glass booth beside the gates. Those of Seoul Metro have a brown base,
 * broad white uprights from the plinth to a flat round lid, and a glass door
 * between two of them: photographs 38748, 39647, 39519 and 36960. The blue
 * ones of Korail keep a white ledge under the glass and stand between blue
 * uprights under a deep white crown (36282, 36914). */
function booth(b:Batch,hall:Hall,color:number,print:string){
  const {y,gate:d,right}=hall,x=right-2.15,r=1.36,white=0xf0f0ec
  const blue=(color&255)>(color>>16)+60,head=blue?2.16:2.42,sill=blue?1.06:1.04
  // A bent sheet round the booth, seen from outside.
  const bent=(key:string,from:number,to:number,low:number,high:number,out:number,c:number)=>{
    const n=Math.max(1,Math.ceil((to-from)/.3)),at=(t:number,h:number)=>b.coord(d+Math.cos(t)*(r+out),x+Math.sin(t)*(r+out),y+h)
    for(let i=0;i<n;i++){
      const t=from+(to-from)*i/n,u=from+(to-from)*(i+1)/n,p=[at(t,low),at(t,high),at(u,high),at(u,low)] as const
      const inside=p[1].clone().sub(p[0]).cross(p[3].clone().sub(p[0])).dot(p[0].clone().sub(b.coord(d,x,y+low)))<0
      if(inside)b.quad(key,p[3],p[2],p[1],p[0],c);else b.quad(key,...p,c)
    }
  }
  b.pole('paint',d,x,y+.08,r+.14,.16,white)
  b.pole('paint',d,x,y+(.16+sill)/2,r,sill-.16,color)
  b.pole('glass',d,x,y+(sill+head)/2,r-.03,head-sill,0xbfd9da)
  if(blue){
    b.pole('paint',d,x,y+.26,r+.03,.2,white);b.pole('paint',d,x,y+.97,r+.06,.2,white)
    b.pole('paint',d,x,y+2.31,r+.1,.3,white)
    for(const s of [-1,1])b.wrap(print,d,x,y+2.31,r+.108,.27,s>0?0:PI)
  }else{
    b.pole('paint',d,x,y+2.47,r+.2,.1,white)
    for(const s of [-1,1])b.wrap(print,d,x,y+2.25,r-.02,.2,s>0?0:PI)
  }
  for(let i=0;i<8;i++){
    const t=PI*(i+.5)/4
    b.pole('steel',d+Math.cos(t)*r,x+Math.sin(t)*r,y+(sill+head)/2,.014,head-sill,0xbfc5c6)
  }
  // Uprights on both sides of the door and of the window opposite.
  const half=blue?.12:.085
  for(const at of [0,PI])for(const s of [-1,1]){
    const t=at+s*.46
    bent('paint',t-half,t+half,.16,head,blue?.1:.025,blue?color:white)
  }
  if(!blue)bent('steel',-.37,.37,.18,sill,.012,0xa9b2b3)
  b.box('paint',d,x,y+1.1,1.4,.05,.6,0x9a8068)
  b.face('shadow',d,x,y+.03,4,4,0,0xffffff,-HALF)
}

/** Ticket office beside the gates: white ribbed steel, a coloured sill and
 * windows to all sides. Read off photographs 25040, 23688 and 30712. */
function office(b:Batch,hall:Hall,color:number,print:string){
  const {y,gate,right}=hall,a=gate-1.9,z=gate+2.2,l=right-3.45,r=right-.02,top=y+room,mid=(l+r)/2
  const sill=y+.94,low=y+1.12,high=y+2.08,white=new T.Color(0xe9e9e4).multiplyScalar(1.22),groove=0x83868a
  const across=(k:string,d:number,u:number,v:number,c:Shade)=>
    b.quad(k,b.coord(d,l,u),b.coord(d,l,v),b.coord(d,r,v),b.coord(d,r,u),c)
  // White boards lapped like weatherboarding, 10 cm each (18891, 19324).
  for(const [u,v] of [[y+.13,sill],[high,top]]){
    b.sweep('base',a,z,[[l,u],[l,v]],white)
    for(const d of [a,z])across('base',d,u,v,white)
    for(let h=u+.1;h<v-.02;h+=.1){
      b.sweep('base',a-.004,z+.004,[[l-.004,h],[l-.004,h+.022]],groove)
      for(const d of [a-.004,z+.004])across('base',d,h,h+.022,groove)
    }
  }
  b.box('base',gate+.15,mid,y+.065,r-l+.02,.13,z-a+.02,0x2a2829)
  b.box('paint',gate+.15,mid,(sill+low)/2,r-l+.06,low-sill,z-a+.06,color)
  // Behind the glass a lit room with a counter.
  b.box('paint',gate+.15,mid+.5,(low+high)/2,r-l-1.1,high-low,z-a-1,0xd9dad6)
  b.sweep('glass',a,z,[[l,low],[l,high]],0xb9cdd2)
  for(const d of [a,z])across('glass',d,low,high,0xb9cdd2)
  for(const d of [a+.03,gate+.15,z-.03])b.box('steel',d,l+.02,(low+high)/2,.06,high-low,.06,0xc3c8c9)
  for(const d of [a+.02,z-.02])for(const x of [mid,r-.03])b.box('steel',d,x,(low+high)/2,.06,high-low,.06,0xc3c8c9)
  b.face(print,z+.012,mid,y+2.36,1.7,.36,PI)
  b.face(print,a-.012,mid,y+2.36,1.7,.36,0)
  b.face(print,gate+.15,l-.012,y+2.36,1.7,.36,-HALF)
}

/** Height of the vault over the paid side, a segment of a circle. */
const vaultAt=({y,left,right}:Hall,rise:number)=>{
  const half=(right-left)/2,mid=(left+right)/2,r=(half*half+rise*rise)/2/rise
  return (x:number)=>y+room+Math.sqrt(Math.max(0,r*r-(x-mid)**2))-r+rise
}
/** Vault with ribs, ducts and a row of spotlights. The suspended ceiling
 * outside the gates ends at `z` in a lattice girder (photographs 31906, 19324, 33046). */
function arched(b:Batch,hall:Hall,z:number,rise:number,wall:Shade,key:string,pitch:number,screen?:number,bars=0){
  const {y,a,left,right}=hall,top=y+room,mid=(left+right)/2,at=vaultAt(hall,rise),n=12
  const xs=Array.from({length:n+1},(_,i)=>left+(right-left)*i/n)
  if(rise<2){
    // A shallow one of white slats with dark joints and a few downlights
    // (Galsan, photograph 23939).
    b.sweep('base',a,z,xs.map((x):ProfilePoint=>[x,at(x),1.7]),0xdfe2dd,1,3.2)
    for(let d=a+.5;d<z-.2;d+=.9)b.sweep('base',d,d+.03,xs.map((x):ProfilePoint=>[x,at(x)-.008]),0x34383a)
    for(let d=a+2.75;d<z-1;d+=2.7)for(const u of [-.55,-.2,.2,.55]){
      const x=mid+u*(right-mid);b.box('lamp',d,x,at(x)-.03,.2,.03,.2,0xf4f6ff)
    }
    for(const d of [a,z])for(let i=0;i<n;i++)
      b.quad(key,b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),wall,pitch)
    return
  }
  b.sweep('base',a,z,xs.map((x):ProfilePoint=>[x,at(x),1.5+.35*Math.abs(x-mid)/(right-mid)]),0xb4b8b3,1,3.2)
  const bay=(z-a)/Math.round((z-a)/2.4)
  for(let d=a+bay/2;d<z-.2;d+=bay){
    const u=d-.09,v=d+.09,low=xs.map((x):ProfilePoint=>[x,at(x)-.2,1.55])
    b.sweep('base',u,v,low,0xc3c7c1)
    for(let i=0;i<n;i++)for(const e of [u,v])
      b.quad('base',b.coord(e,xs[i],at(xs[i])-.2),b.coord(e,xs[i],at(xs[i])),b.coord(e,xs[i+1],at(xs[i+1])),b.coord(e,xs[i+1],at(xs[i+1])-.2),0xa3a7a2)
    // Braces lean from the ribs to the duct along the crown.
    if(d+bay<z)for(const s of [-1,1]){
      const x=mid+s*(right-left)*.24
      b.rod('base',b.coord(d,x,at(x)-.2),b.coord(d+bay/2,mid+s*.5,at(mid)-.3),.05,0xc3c7c1)
      b.rod('base',b.coord(d+bay,x,at(x)-.2),b.coord(d+bay/2,mid+s*.5,at(mid)-.3),.05,0xc3c7c1)
    }
  }
  const h=at(mid)
  b.sweep('base',a,z,[[mid-.5,h],[mid-.4,h-.42,1.5],[mid+.4,h-.42,1.5],[mid+.5,h]],0xc9ccc7)
  for(const s of [-1,1]){
    const x=mid+s*(right-left)*.37,c=at(x)-.5
    b.sweep('base',a,z,Array.from({length:9},(_,i):ProfilePoint=>{
      const t=i*PI/4;return [x+Math.cos(t)*.32,c+Math.sin(t)*.32,1.25-.3*Math.sin(t)]
    }),0xc3c7c2)
  }
  for(let d=a+.8;d<z-.4;d+=1.25)b.box('lamp',d,mid,h-.43,.24,.03,.24,0xf4f6ff)
  // Dark gable behind the end wall, panels over the edge of the low ceiling.
  for(const [d,k,c,t] of [[a,'base',0x6a6d6c,1],[z,key,wall,pitch]] as const)for(let i=0;i<n;i++)
    b.quad(k,b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),c,t)
  for(const g of [.02,.28])b.box('steel',z-.05,mid,top-g,right-left,.05,.06,0x8b9092)
  const parts=Math.round((right-left)/.5)
  for(let i=0;i<parts;i++){
    const l=left+(right-left)*i/parts,r=left+(right-left)*(i+1)/parts
    b.rod('steel',b.coord(z-.05,l,top-(i%2?.04:.27)),b.coord(z-.05,r,top-(i%2?.27:.04)),.018,0x8b9092)
  }
  b.box('paint',z-.6,mid,top+.06,right-left,.24,.2,0xe9ebe8)
  if(screen!==undefined){
    b.box('paint',a+.05,mid,y+.13+(room-.23)/2,5.4,room-.23,.08,screen)
    for(let i=1;i<6;i++)b.box('rubber',a+.093,mid-2.7+i*.9,y+.13+(room-.23)/2,.02,room-.23,.006,0x6d6a62)
    for(let i=0;i<bars;i++)b.box('lamp',a+.12,mid+(i-(bars-1)/2)*.72,y+1.5,.12,2.4,.05,0xf4f6ff)
  }
}

/** The way out under a glazed vault: high white walls, beams across and a
 * grid of green steel (Incheon Bus Terminal, photographs 23972, 23987, 29106). */
function atrium(b:Batch,hall:Hall,a:number,tall:number){
  const {y,z,left,right}=hall,top=y+room,high=y+tall,mid=(left+right)/2,n=12,teal=0x86aca3,white=0xecedea
  if(!b.kit.has(daylight))b.kit.set(daylight,new T.MeshBasicMaterial({color:0xc5e7ff}))
  const lift=high-top,arc=vaultAt(hall,3),at=(x:number)=>arc(x)+lift
  const xs=Array.from({length:n+1},(_,i)=>left+(right-left)*i/n)
  for(const x of [left,right])b.sweep('paving',a,z,[[x,top,1.1],[x,high,1.25]],white,finishPitch.paving)
  b.sweep(daylight,a,z,xs.map((x):ProfilePoint=>[x,at(x)]),0xfff6ea)
  for(const x of xs.slice(1,-1))b.sweep('base',a,z,[[x-.045,at(x)-.02],[x-.045,at(x)-.15],[x+.045,at(x)-.15],[x+.045,at(x)-.02]],teal)
  const bays=Math.round((z-a)/1.05)
  for(let i=0;i<=bays;i++){
    const d=a+(z-a)*i/bays,w=i%4?.045:.1
    b.sweep('base',Math.max(a,d-w),Math.min(z,d+w),xs.map((x):ProfilePoint=>[x,at(x)-(i%4?.14:.24),1.15]),teal)
  }
  for(const d of [a,z])for(let i=0;i<n;i++)
    b.quad(d===a?'paving':'base',b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),d===a?white:0xc9d2cf,finishPitch.paving)
  // Beams bow slightly and run from wall to wall under the glass.
  const across=Math.max(1,Math.round((z-a)/5.4)),bow=(x:number)=>high-.75+.35*(1-((x-mid)/(right-mid))**2)
  for(let i=0;i<across;i++){
    const d=a+(z-a)*(i+.6)/across
    for(const [h,k] of [[0,.85],[.78,1.1]] as const)b.sweep('base',d-.45,d+.45,xs.map((x):ProfilePoint=>[x,bow(x)+h,k]),teal)
    for(const e of [d-.45,d+.45])for(let j=0;j<n;j++)
      b.quad('base',b.coord(e,xs[j],bow(xs[j])),b.coord(e,xs[j],bow(xs[j])+.78),b.coord(e,xs[j+1],bow(xs[j+1])+.78),b.coord(e,xs[j+1],bow(xs[j+1])),teal)
  }
  // Round floodlights along both walls.
  for(let d=a+1.5;d<z-1;d+=3)for(const [x,s] of [[left,1],[right,-1]] as const){
    b.box('steel',d,x+s*.1,top+.45,.2,.2,.2,0xc3c8c9);b.box('lamp',d,x+s*.21,top+.45,.02,.15,.15,0xf4f6ff)
  }
}

/** Platform walls that go on through the ceiling to the floor of the hall. */
function openWalls(b:Batch,{open,left,right,well:[w0,w1],y}:Hall,wall:Shade,key:string,pitch:number){
  if(open)for(const x of [left,right])b.sweep(key,w0,w1,[[x,open.under-.02],[x,y,.8]],wall,pitch)
}
/** A column dressed as a tree: upright fins round the shaft lean out into a
 * round canopy under the ceiling. Read from photograph 29896 of Sangok. */
function treeColumn(b:Batch,d:number,x:number,y:number,h:number,color:number){
  b.pole('paint',d,x,y+h/2,.42,h,color)
  b.pole('paint',d,x,y+h-.07,1.5,.14,color)
  for(let i=0;i<10;i++){
    const u=i/10*Math.PI*2,at=(r:number,t:number)=>b.coord(d+Math.cos(u)*r,x+Math.sin(u)*r,y+t)
    b.rod('paint',at(.44,0),at(.44,h*.62),.07,color)
    b.rod('paint',at(.44,h*.6),at(.72,h*.82),.07,color)
    b.rod('paint',at(.7,h*.8),at(1.42,h-.1),.07,color)
  }
  b.face('shadow',d,x,y+.016,2.6,2.6,0,0xffffff,-HALF)
}


/** Everything above the platform ceiling, apart from the stairs. */
export function buildHall(b:Batch,st:Platform,hall:Hall,dress:Dress,labels:Labels){
  const {y,a,z,gate,left,right,well:[w0,w1],flights,mouths,moving}=hall,{finish}=dress
  const paint=paints.get(b.course.line.code.slice(0,2)+'/'+st.stop.code)??(hall.doors||hall.windows?bareHall:{})
  // Pale walls of the Incheon lines without a stripe come out greyer than photographed.
  const plain=paint.wall??dress.wall,wall:Shade=paint.bare&&/^K[abi]$/.test(b.course.line.code)?new T.Color(plain).multiplyScalar(1.24):plain,tint=paint.post??dress.post,slab=paint.floor??dress.floor
  const round=paint.column?paint.column==='round':dress.round,shell=paint.shell??finish.clad
  // Two lines with halls of their own, see own-halls.ts.
  const own=/^K[em]$/.test(b.course.line.code)
  // A short hall has no room for some of the parts along its walls.
  const fits=(d:number,half:number)=>d-half>a&&d+half<z
  const top=y+(hall.high??room),key='wall-'+(paint.cladding??finish.wall),pitch=finishPitch[key as keyof typeof finishPitch]
  const print=hallSigns(b,st,paint.guide,hall.turn!==undefined,paint.board,paint.way,paint.over,paint.machine)
  // Distance of both rows of columns from the walls.
  const aisle=(right-left)*(flights.length===1?.27:.34)
  // Polished 0.6 m slabs, or matt tiles of 0.4 m.
  const stone=paint.tiled?'paving':'paving-gloss',slabs=paint.tiled?finishPitch.paving:2.4
  const holes=hallHoles(hall),{open}=hall
  // Light falls off slightly between the rows of tubes and towards the walls.
  const lit=(d:number)=>1.02+.1*Math.cos((d-gate)*PI/1.5)
  const floor=(u:number,v:number,l:number,r:number)=>
    b.sweep(stone,u,v,[[l,y],[r,y]],slab,slabs,3.2,undefined,lit)
  floor(a,w0,left,right);floor(moving?.[1]??w1,z,left,right)
  let from=left
  const wells=hall.doors?[]:moving?[[w0,w1],moving]:[[w0,w1]]
  for(const [u,v] of wells){
    from=left
    for(const [l,r] of [...holes,[right,right] as const]){if(l>from+.01)floor(u,v,from,l);from=r}
  }
  // The landing between the two openings lies just over that of the stairs.
  if(moving)b.sweep(stone,w1,moving[0],[[left,y+.003],[right,y+.003]],slab,slabs,3.2,undefined,lit)
  // A darker border and bands across the open area.
  const inlay=paint.inlay??0x77756f
  const band=(u:number,v:number,l:number,r:number)=>b.sweep(stone,u,v,[[l,y+.004],[r,y+.004]],inlay,slabs)
  const pattern=paint.pattern??'cross',l0=left+.42,r0=right-.42
  if(pattern!=='scatter'&&pattern!=='plain')for(const [l,r] of [[left,left+.42],[right-.42,right]])for(const [u,v] of !open?[[a,z]]:[[a,w0],[w1,z]])band(u,v,l,r)
  // Whole squares on both sides of the gates, clear of the stairs.
  const fields:[number,number][]=[[(moving?.[1]??w1)+(pattern==='strew'||pattern==='curve'||paint.spot!==undefined?.7:3.2),gate-1.4],[gate+1.4,z-.8]]
  if(paint.spot===undefined&&(pattern==='cross'||pattern==='grid'))for(let d=gate+3.2;d<z-1;d+=4.8)band(d,d+.6,l0,r0)
  // Pyeongtaek (#24567, #23771): narrow dark lines across pale stone.
  if(pattern==='rungs')for(let d=gate+2.4;d<z-.8;d+=1.8)band(d,d+.2,l0,r0)
  // Dark bands run on inside the gates too (29474, 29136, 26010).
  if(paint.spot===undefined&&(pattern==='cross'||pattern==='grid')&&paint.board!==undefined&&paint.inlay!==undefined)for(let d=gate-2.4;d-.6>(moving?.[1]??w1)+.3;d-=4.8)band(d-.6,d,l0,r0)
  // Single dark stones scattered over the paving, or small ones at its corners
  // (23939, 25421, 19380, 29092). Their order is an estimate.
  if(paint.spot!==undefined)for(const [u,v] of fields)for(let i=0,d=u+.6;d<v-.4;i++,d+=1.6)
    for(let x=l0+.6+(i*5%4)*.8;x<r0-.4;x+=3.2)b.face('base',d,x,y+.005,paint.spot,paint.spot,0,inlay,-HALF)
  // A single dark line along the hall (30704).
  // It passes the opening of the stairs and runs on under the gates.
  if(pattern==='line'){
    let x=l0+(r0-l0)*.36
    for(const [l,r] of holes)if(x+.3>l-.3&&x<r+.3)x=r+.55
    if(x+.4<r0)band(a+.6,z-.8,x,x+.3)
  }
  if(pattern==='grid'&&paint.board!==undefined)for(const x of [left+(right-left)*.36,left+(right-left)*.64])band(fields[0][0],gate-1.4,x-.2,x+.2)
  if(pattern==='grid')for(const x of [left+(right-left)*.36,left+(right-left)*.64])band(gate+1.4,z-.8,x-.2,x+.2)
  if(pattern==='check')for(const [u,v] of fields)for(let i=0,d=u;d+.6<=v;i++,d+=.6)
    for(let x=l0+(i%2)*.6;x+.6<=r0;x+=1.2)band(d,d+.6,x,x+.6)
  if(pattern==='strips')for(const [u,v] of fields)for(let i=0,d=u+.6;d+1.8<=v;i++,d+=2.4)
    for(let j=0,x=l0+.6+(i%2)*1.8;x+1.8<=r0;j++,x+=3.6)(i+j)%2?band(d,d+1.8,x,x+.3):band(d,d+.3,x,x+1.8)
  if(pattern==='patch')for(const [u,v] of fields)for(let i=0,d=u+.9;d+1.8<=v;i++,d+=4.2)
    for(let x=l0+1.2+(i%2)*2.4;x+1.8<=r0;x+=4.8)for(const [p,q] of [[0,.6],[.6,0],[.6,1.2],[1.2,.6]])band(d+p,d+p+.6,x+q,x+q+.6)
  // Seodongtan (#30608, #32922): a few long dark slabs, far apart.
  if(pattern==='slabs')for(const [u,v] of fields)for(let i=0,d=u+.6;d+1.2<=v;i++,d+=3)
    for(let x=l0+.6+(i%3)*1.8;x+3<=r0;x+=6.6)band(d,d+1.2,x,x+3)
  if(pattern==='scatter')for(const [u,v] of fields)for(let i=0,d=u;d+.6<=v;i++,d+=.6){
    // Two in seven rows of stones, in short staggered runs.
    const first=l0+(i*7%11)*.6,wide=i%3?.6:1.2
    if(i%7<5)for(let x=first;x+wide<=r0;x+=6.6)band(d,d+.6,x,x+wide)
  }
  if(pattern==='dash')for(const [u,v] of fields)for(let i=0,d=u;d+.6<=v;i++,d+=.6)
    for(let x=l0+.3+(i%2)*.6;x+.5<r0;x+=1.2)b.face('base',d,x+.25,y+.005,.5,.09,0,inlay,-HALF)
  // Longer ones far apart (19322, 30697).
  if(pattern==='strew')for(const [u,v] of fields)for(let i=0,d=u+.3;d+.1<=v;i++,d+=1.2)
    for(let x=l0+.5+(i%2)*1.2;x+.8<r0;x+=2.4)b.face('base',d,x+.4,y+.005,.8,.15,0,inlay,-HALF)
  // Arcs of one width that cross each other, with a few straight ties
  // (30688, 30685, 30673). Their centres are estimates.
  if(pattern==='curve'){
    const w=r0-l0,h=.17
    const inside=(d:number,x:number)=>x>l0-.12&&x<r0+.12&&fields.some(([u,v])=>d>u&&d<v)
    const strip=(at:(t:number,o:number)=>[number,number],n:number,lift:number)=>{
      const p=(t:number,o:number)=>{const [d,x]=at(t/n,o);return b.coord(d,x,y+lift)}
      for(let i=0;i<n;i++)if(inside(...at((i+.5)/n,0)))
        b.quad(stone,p(i,-h),p(i,h),p(i+1,h),p(i+1,-h),inlay,finishPitch.paving)
    }
    const from=fields[0][0],n=Math.ceil((z-from)/5)
    for(let i=0;i<=n;i++){
      const d=from+i*5,left=i%2===0,x=left?l0+w*.12:r0-w*.12,r=w*(i%3===0?.68:.5),side=left?1:-1
      strip((t,o)=>{const q=(t-.5)*PI*1.1;return [d+Math.sin(q)*(r+o),x+side*Math.cos(q)*(r+o)]},26,.004+i%3*.0008)
      // A tie leans from this arc to the far wall.
      strip((t,o)=>[d+2.1+t*1.5+o*.96,x+side*w*(.3+t*.46)-side*o*.28],8,.0068)
    }
  }
  // Tactile path from the stairs through the wide gate to both exits.
  const guide=(u:number,v:number,l:number,r:number,dots=false)=>
    b.sweep(dots?'bumps':'ribs',u,v,[[l,y+.012],[r,y+.012]],tactileTint,.3)
  const korail=/^K[1cfh]/.test(b.course.line.code)&&isKorail(b.course.line,st.stop.code,st.outside)
  const row=gates(b,hall,paint.gates?paint.gates==='arms':!korail&&(paint.turn||/^K[1-4]/.test(b.course.line.code)),paint.turn?0xa8322c:dress.line,paint.open&&paint.counter===undefined,
    steelGates.has(st.stop.code)?'steel':Number(st.stop.code)>925?'champagne':'disc',korail&&!paint.gates||paint.gates==='blue',paint.lanes,paint.lid,paint.rail,paint.turn)
  const lane=row.x1-.68
  if(open){
    const {middle,reach}=open
    // From the tops of both short flights to the middle, then on to the gates.
    const x=(left+right)/2
    guide(middle-.15,middle+.15,left+reach+.3,right-reach-.3)
    for(const o of [-1,1])guide(middle-1,middle+1,x+o*((right-left)/2-reach-.17)-.15,x+o*((right-left)/2-reach-.17)+.15,true)
    guide(middle+.15,w1+2.4,x-.15,x+.15)
    if(Math.abs(x-lane)>.3)guide(w1+2.4,w1+2.7,Math.min(x,lane)-.15,Math.max(x,lane)+.15)
  }else for(const {x,width} of flights){
    guide(w1+.3,w1+.6,x-width/2,x+width/2,true)
    if(moving){guide(w1+.8,w1+1.1,Math.min(x,lane)-.15,Math.max(x,lane)+.15);continue}
    guide(w1+.6,w1+2.4,x-.15,x+.15)
    if(Math.abs(x-lane)>.3)guide(w1+2.4,w1+2.7,Math.min(x,lane)-.15,Math.max(x,lane)+.15)
  }
  guide(moving?w1+1.1:w1+2.7,gate-.9,lane-.15,lane+.15);guide(gate+.9,z-3.3,lane-.15,lane+.15)
  guide(z-3.3,z-3,Math.min(lane,mouths[0])-.15,Math.max(lane,mouths[1])+.15)
  for(const x of mouths){
    guide(z-3,z-.7,x-.15,x+.15);guide(z-.6,z-.3,x-mouthWidth/2,x+mouthWidth/2,true)
  }
  // Walls with a black skirting and a stripe of the line colour.
  const profile=(x:number):ProfilePoint[]=>[[x,y,.82],[x,y+1.2],[x,top,.92]]
  for(const [i,[x,s]] of ([[left,1],[right,-1]] as const).entries()){
    const [u,v]=hall.windows?.[i]??[z,z]
    b.sweep(key,a,u,profile(x),wall,pitch)
    if(v>u){
      const sill=y+(hall.high?.16:.86),head=hall.high?top-.3:y+2.42,n=Math.round((v-u)/1.4)
      b.sweep(key,v,z,profile(x),wall,pitch)
      b.sweep(key,u,v,[[x,y,.82],[x,sill]],wall,pitch);b.sweep(key,u,v,[[x,head],[x,top,.92]],wall,pitch)
      b.sweep('glass',u,v,[[x,sill],[x,head]],0xc4d6d8)
      for(const h of [sill,head])b.box('paint',(u+v)/2,x+s*.03,h,.16,.06,v-u,paint.frame??0xe9ebea)
      for(let j=0;j<=n;j++)b.box('paint',u+(v-u)*j/n,x+s*.01,(sill+head)/2,.1,head-sill,.07,paint.frame??0xe9ebea)
    }
    b.sweep('base',a,z,[[x+s*.012,y],[x+s*.012,y+.13]],0x2a2829)
    if(!paint.bare)b.sweep('paint',a,z,[[x+s*.012,top-.4],[x+s*.012,top-.28]],dress.line)
  }
  openWalls(b,hall,wall,key,pitch)
  const sheet=(k:string,d:number,l:number,r:number,low:number,high:number,color:Shade,tile=1)=>
    b.quad(k,b.coord(d,l,low),b.coord(d,l,high),b.coord(d,r,high),b.coord(d,r,low),color,tile)
  // Some halls have stone along the foot of the walls and columns.
  const {dado,dadoTop=1.2}=paint
  if(dado!==undefined){
    for(const [x,s] of [[left,1],[right,-1]] as const)
      b.sweep('paving',a,z,[[x+s*.008,y+.13],[x+s*.008,y+dadoTop]],dado,finishPitch.paving)
    sheet('paving',a+.008,left,right,y+.13,y+dadoTop,dado,finishPitch.paving)
  }
  // Outside the gates some halls are open to the storey above. A pale beam
  // runs round the opening at the height of its floor.
  const {tall=0}=hall,loft=tall?loftAt(hall):z,topAt=(d:number)=>d>loft?top+tall:top
  // Only the hall of Line 9 with a storey above has a vault instead of columns.
  const nine=b.course.line.code.startsWith('K9'),vault=nine&&tall>0
  if(tall){
    const beam=vault?0xc9cbca:own?0xe4e4e0:0xdcd3b8,high=top+tall
    for(const [x,s] of [[left,1],[right,-1]] as const){
      b.sweep(key,loft,z,[[x,top],[x,high]],wall,pitch)
      // The walls of the Goldline go up without a beam.
      if(own)continue
      b.sweep('base',loft,z,[[x,top-.02],[x+s*.14,top-.02],[x+s*.14,top+.95],[x,top+.95]],beam)
      b.sweep('steel',loft,z,[[x+s*.143,top+.44],[x+s*.143,top+.47]],0x8f8b80)
    }
    sheet('base',loft,left,right,top-.02,top+.95,beam)
    if(paint.gallery){
      const back=loft-ledge,rail=top+1.95,n=Math.max(2,Math.round((right-left)/1.5)),l=(right-left)/n
      sheet(key,back,left,right,top,high,wall,pitch)
      for(const x of [left,right])b.sweep(key,back,loft,[[x,top],[x,high]],wall,pitch)
      b.sweep('base',back,loft,[[left,top+.95],[right,top+.95]],0xb9b4aa)
      b.box('steel',loft-.1,(left+right)/2,rail,right-left,.06,.06,0xb9bdbe)
      for(let i=0;i<=n;i++)b.box('steel',loft-.1,left+i*l,(top+.95+rail)/2,.05,rail-top-.95,.05,0xb9bdbe)
      if(paint.gallery==='glass')b.box('glass',loft-.1,(left+right)/2,top+1.44,right-left,.8,.016,0xa9c9c6)
      else for(let k=1;k<5;k++)b.box('steel',loft-.1,(left+right)/2,top+.95+k*.2,right-left,.03,.03,0xa7a19a)
      for(let i=0;i<4;i++)b.box('lamp',back+1.6,left+(right-left)*(i+.5)/4,high-.03,1.3,.03,.24,0xe8f0ff)
    }else sheet(key,loft,left,right,top+.95,high,wall,pitch)
    sheet(key,z,left,right,top,high,wall,pitch);if(!own)sheet('base',z-.14,left,right,top-.02,top+.95,beam)
    if(!own)for(const h of [-.02,.95])b.sweep('base',z-.14,z,[[left,top+h],[right,top+h]],beam)
  }
  let side=left
  for(const [l,r] of [...hall.doors?flights.map(doorSpan).sort((p,q)=>p[0]-q[0]):[],[right,right] as const]){
    sheet(key,a,side,l,y,top,wall,pitch);sheet('base',a+.012,side,l,y,y+.13,0x2a2829)
    if(r>l){
      sheet(key,a,l,r,y+doorHead,top,wall,pitch)
      for(const x of [l,r])b.box('steel',a-.08,x,y+doorHead/2,.08,doorHead,.24,0xb9bdbe)
      b.box('steel',a-.08,(l+r)/2,y+doorHead,r-l+.08,.08,.24,0xb9bdbe)
    }
    side=r
  }
  from=left
  const head=y+2.48
  for(const x of [...mouths,right+mouthWidth/2]){
    const l=x-mouthWidth/2
    sheet(key,z,from,l,y,top,wall,pitch);sheet('base',z-.012,from,l,y,y+.13,0x2a2829)
    if(dado!==undefined&&l-from>.01)sheet('paving',z-.008,from,l,y+.13,y+dadoTop,dado,finishPitch.paving)
    if(l<right)sheet(key,z,l,l+mouthWidth,head,top,wall,pitch)
    from=l+mouthWidth
  }
  // Under a vault the suspended ceiling begins outside the gates.
  const rise=paint.rise??0,edge=rise?gate+2.25:a,arc=rise?vaultAt(hall,rise):()=>top
  const sky=paint.atrium?gate+3.2:z
  const roof=(d:number,x:number)=>rise&&d<edge?arc(x):d>sky?y+(paint.atrium??room)-.4:top
  if(paint.atrium)atrium(b,hall,sky,paint.atrium)
  if(rise)arched(b,hall,edge,rise,wall,key,pitch,paint.screen,paint.bars)
  const posts:Post[]=[]
  // Two rows of columns clear of the stairs, the gates and the way out.
  // Stout columns of these lines keep off the tactile path.
  const girth=paint.girth??finish.radius,beam=paint.stout??girth*.95
  const off=paint.stout?Math.min(aisle,right-lane-beam-.4):own&&Math.abs(right-aisle-lane)<girth+.7?right-lane+girth+.7:aisle
  // The barrel needs earth above it, and leaves the columns alone.
  const lift=Math.min(paint.arch??0,(hall.spare??9)-.3)
  const arch=!tall&&lift>.6&&[left+off+girth+.35,right-off-girth-.35] as [number,number]
  // Suspended panels, cross tubes in rows.
  const above=paint.ceiling??hallCeiling(b.course.line.code,dress.ceiling)
  const lid=pale(above),bright=(d:number)=>2.2+.12*Math.cos((d-gate)*PI/1.5)
  const panels=(u:number,v:number,l:number,r:number,h=top)=>
    b.sweep('ceiling-panel',u,v,[[l,h],[r,h]],lid,finishPitch['ceiling-panel'],1.5,undefined,bright)
  const oval=paint.crown&&crownOval(paint.crown,tall?loft:gate,z,left,right)
  // Hoops and the disc hang below a whole ceiling.
  const flush=b.course.line.code.startsWith('Kj')&&hall.under?uLineOval(hall):undefined
  if(flush){uLineRing(b,flush,top);uLineOffice(b,hall);uLineFloor(b,hall,inlay)}
  const slats=tall?undefined:slatHall(b.course.line.code,st.stop.code)
  const recess=oval&&(paint.crown==='louver'||paint.crown==='halo'||paint.crown==='well')
  if(recess){
    if(tall)panels(a,loft,left,right)
    crownCeiling(oval,tall?loft:a,z,left,right,(u,v,l,r)=>panels(u,v,l,r,top+tall))
  }
  else if(slats)slatCeiling(b,{left,right,a,z,gate,y,top},aisle)
  else if(paint.coffer)coffers(b,a,z,gate,left,right,top,lid,panels)
  else if(arch){
    const [u,v]=[loftAt(hall),z-2.4]
    panels(a,u,left,right);panels(v,z,left,right);panels(u,v,left,arch[0]);panels(u,v,arch[1],right)
    barrel(b,u,v,...arch,top,lift,lid)
  }
  else{panels(edge,Math.min(loft,sky),left,right);panels(paint.gallery&&tall?loft-ledge:loft,z,left,right,top+tall)}
  const rim=above
  if(oval)hallCrown(b,paint.crown!,oval,top+tall,paint.crownColor??rim,rim,d=>d>a+1.6&&d<z-2&&Math.abs(d-gate)>1.8)
  if(paint.lattice!==undefined&&!tall){
    const c=paint.lattice,w=.24,strip=(u:number,v:number,l:number,r:number)=>b.sweep('paint',u,v,[[l,top-.006],[r,top-.006]],c)
    for(const x of [left+aisle,right-aisle])strip(a,z,x-w,x+w)
    for(let k=0;k<8;k++)for(const s of [-1,1]){
      const d=gate+s*(3.9+k*7)
      if(d>a+1&&d<z-1)strip(d-w,d+w,left,right)
    }
  }
  const tubes=Math.max(3,Math.round((right-left)/3.4))
  const lights=paint.lights,[w,l]=lights==='panel'?[.33,.33]:lights==='strip'?[(right-left)/tubes/2-.12,.12]:lights==='along'?[.15,.66]:lights==='line'?[.15,1.5]:lights==='spot'?[.1,.1]:[.66,.15]
  const shape={left,right,a,z,gate,y,top,lane}
  if(vault)nineVault(b,left,right,loft,z,top,top+tall)
  const dark=vault?(d:number)=>d>loft:nine?nineCeiling(b,st.stop.code,shape):own?ownCeiling(b,st.stop.code,shape):slats?()=>true:undefined
  if(nine)nineBeds(b,st.stop.code,shape,mouths[0])
  if(lights==='line')for(const [u,v,h] of [[a,loft,top],[loft,z,top+tall]] as const)if(v>u)for(let i=0;i<tubes;i++){
    const x=left+(right-left)*(i+.5)/tubes
    b.sweep('steel',u+.4,v-.4,[[x-w,h],[x-w,h-.045],[x+w,h-.045],[x+w,h]],0xc6c9c8)
    b.sweep('lamp',u+.45,v-.45,[[x-w+.05,h-.06],[x+w-.05,h-.06]],0xe8f0ff)
  }
  for(let d=gate-Math.floor((gate-a-1)/3)*3;d<z-.8;d+=3)for(let i=0;i<tubes;i++){
    if(rise&&d<edge+.5||d>sky-.4)continue
    const x=left+(right-left)*(i+.5)/tubes
    if(paint.crown==='rings'||oval&&inOval(oval,d,x,.8))continue
    if(dark?.(d,x)||arch&&d>loftAt(hall)-.4&&d<z-2&&x>arch[0]-.7&&x<arch[1]+.7||flush&&inULineOval(flush,d,x))continue
    // Swept, as a box would drop a shadow on the floor below.
    if(lights!=='line'){
      const h=topAt(d)
      b.sweep('steel',d-l,d+l,[[x-w,h],[x-w,h-.045],[x+w,h-.045],[x+w,h]],0xc6c9c8)
      b.box('lamp',d,x,h-.052,w*2-(lights==='spot'?.04:.1),.02,l*2-(lights==='spot'?.04:.1),0xe8f0ff)
    }
  }
  // A column carries the disc or stands under the oval.
  const middle=oval&&(paint.crown==='halo'||paint.crown==='drop')
  if(!nine||!nineClear(st.stop.code))for(let k=0;k<8;k++)for(const s of [-1,1]){
    const centre=middle&&k===7&&s>0,d=centre?oval.d:gate+s*3.9+s*k*7
    if(paint.column==='none'||d<a+1.2||d>z-2.4||vault&&d>loft-.8||rise&&d<edge+1||paint.atrium&&d>sky-1)continue
    for(const x of centre?[oval.x]:[left+off,right-off]){
      if(paint.tree!==undefined&&!centre&&s>0&&(k===1||k===2)&&!flights.some(f=>Math.abs(x-f.x)<f.width/2+2&&d>w0-2&&d<w1+3)){
        treeColumn(b,d,x,y,topAt(d-.8)-y,paint.tree);continue
      }
      // Out by the exits the shafts may be of stone with eight sides (29110).
      const far=paint.far!==undefined&&s>0&&k>0,eight=paint.eight||far
      const h=topAt(d-.8)-y+(centre&&recess?.28:paint.coffer?cofferRise:0),r=beam,post=far?paint.far!:paint.mate!==undefined&&k%2?paint.mate:tint
      if(oval&&!centre&&paint.crown!=='rings'&&inOval(oval,d,x,.6))continue
      // None stands in the way of the stairs, where islands lie off the middle.
      if(d>w0-r-.2&&d<(moving?.[1]??w1)+1.5&&flights.some(f=>Math.abs(x-f.x)<f.width/2+r+.3))continue
      const skin=shell==='tile'?round?'post-tile':'post-tile-flat':shell==='steel'?'steel':'base'
      const part=(m:string,at:number,tall:number,grow:number,c:number)=>eight?b.octagon(m,d,x,at,r+grow,tall,c):round?b.pole(m,d,x,at,r+grow,tall,c)
        :b.box(m,d,x,at,(r+grow)*1.6,tall,(r+grow)*1.6,c)
      if(shell==='slat'&&!eight){const q=round?r:r*.8;b.place(slatShaft(q,h),slats(b),d,x,y+h/2,q*2,h,q*2,post)}
      else if(shell==='tile'&&!eight)b.place(tileShaft(round?r:r*.8,h,round),skin,d,x,y+h/2,r*(round?2:1.6),h,r*(round?2:1.6),post)
      else part(eight&&(shell==='tile'||shell==='slat')?'base':skin,y+h/2,h,0,post)
      // Slabs of stone round eight sides, with dark joints (29173, 29175).
      if(eight)for(const at of [.8,1.45,2.1,2.75])part('base',y+at,.012,.003,0x6f6963)
      // The curved panels of Line 9 stand on a slim metal foot.
      if(paint.foot!==undefined&&!far){
        // Large panels over a metal foot, with open joints between them.
        part('steel',y+.075,.15,.012,paint.foot)
        if(shell!=='tile'&&shell!=='slat')for(const at of [.95,1.75,2.55])round?b.hoop('base',d,x,y+at,r+.004,.014,0x8c8f90):part('base',y+at,.014,.004,0x8c8f90)
      }else if(shell==='panel'&&round)part('steel',y+.07,.14,.008,0xb4b6b7)
      else part('base',y+.07,.14,.012,0x2a2829)
      part('steel',y+h-.04,.08,.02,0x9a9c9d)
      // Joints of the curved panels.
      if(nine)nineColumn(b,st.stop.code,d,x,y,r,h)
      if(paint.foot===undefined&&!eight&&finish.clad==='panel'&&shell!=='tile'&&shell!=='slat'&&dress.round&&!(nine&&st.stop.code==='935')&&!plainShaft.has(st.stop.code))for(const at of [.75,1.48,2.21])part('steel',y+at,.014,.004,0x77787a)
      if(paint.cap!==undefined){
        const [u,v]=paint.reach??[2.2,2.55]
        part('base',y+(u+v)/2,v-u,.006,paint.cap)
        for(const at of [u,v])part('steel',y+Math.min(at,room-.1),.05,.014,0xc3c5c2)
      }
      // A pale drum and lamps on brackets over the stone shaft (29097).
      if(paint.globe||far){
        if(!far)b.pole('base',d,x,y+(2.3+h)/2,r+.03,h-2.3,0xd9dcdd)
        for(const k of [-1,1]){
          b.box('rubber',d+k*(r+.1),x,y+2.12,.05,.05,.24,0x2c2e30)
          globe(b,d+k*(r+.2),x,y+2.3,.155)
        }
      }
      // A zigzag of tiles low on the shaft (29127).
      // Short chords, held off the tiles so that none dips into the shaft.
      if(paint.wave!==undefined)for(let i=0;i<24;i++){
        const o=(r+.008)/Math.cos(PI/24),p=(j:number,k:number)=>b.coord(d+Math.cos(PI*j/12)*o,x+Math.sin(PI*j/12)*o,y+k)
        const at=(j:number)=>1.15-.2*Math.abs(j%8-4),lo=at(i),hi=at(i+1)
        b.quad('base',p(i,lo),p(i+1,hi),p(i+1,hi+.16),p(i,lo+.16),paint.wave)
      }
      if(paint.stripe!==undefined)for(const at of [.62,2.24])part('paint',y+at,.2,.006,paint.stripe)
      for(const [at,deep,c] of paint.hoops??[])if(at+deep/2<h-.1)part('paint',y+at,deep,.007,c)
      if(dado!==undefined&&!paint.clean)part('base',y+(.14+dadoTop)/2,dadoTop-.14,.004,dado)
      if(paint.pad==='round')b.pole('base',d,x,y+.004,r+.42,.012,0x34353a)
      else if(paint.pad){
        const e=r+.4;b.sweep('paving-gloss',d-e,d+e,[[x-e,y+.01],[x+e,y+.01]],0x34353a,finishPitch.paving)
      }
      b.face('shadow',d,x,y+.016,2,2,0,0xffffff,-HALF)
      posts.push([d,x,r,h])
      // A round bench hugs the second pair of columns outside the gates where one is photographed.
      if(s>0&&k===1&&round&&paint.bench){
        b.pole('base',d,x,y+.19,r+.1,.38,0x4a4644);b.pole('paint',d,x,y+.41,r+.42,.055,0x9a6f45)
      }
    }
  }
  if(slats?.steel)steelHeads(b,shape,posts)
  // Tiled parapets round the stairs, with a rail on top.
  // Halls open to the platform have glass round the opening (ui-atrium.ts).
  if(!hall.open)for(const [i,[u,v]] of wells.entries())for(const [l,r] of holes){
    // People come out at `open`, where the parapet ends.
    const [shut,open,out]=i?[v,u,1]:[u,v,-1]
    for(const x of [l,r]){
      const s=x===l?-1:1
      b.sweep(key,u,v,[[x,y-.55],[x,y+1.02],[x+s*.12,y+1.02],[x+s*.12,y]],wall,pitch)
      b.sweep('steel',u,v,[[x+s*.03,y+1.02],[x+s*.03,y+1.07],[x+s*.09,y+1.07],[x+s*.09,y+1.02]],0xc3c8c9)
      sheet(key,open,Math.min(x,x+s*.12),Math.max(x,x+s*.12),y,y+1.02,wall,pitch)
    }
    sheet(key,shut,l-.12,r+.12,y-.55,y+1.02,wall,pitch);sheet(key,shut+out*.12,l-.12,r+.12,y,y+1.02,wall,pitch)
    b.box('steel',shut+out*.06,(l+r)/2,y+1.045,r-l+.24,.05,.14,0xc3c8c9)
  }
  if(print.guide)for(const {x} of flights){
    const s=x-left<right-x?1:-1
    b.face(print.guide,w1+.62,(s>0?left:right)+s*.02,y+1.4,.63,2.52,s*HALF)
  }
  if(paint.counter!==undefined)office(b,hall,paint.counter,print.office)
  if(!paint.open)booth(b,hall,paint.booth??0x8f7e70,print.booth)
  // Suspended signs over the gates. Each side reads its own.
  const hang=(d:number,x:number,h:number,w:number,high:number,front?:string,rear?:string)=>{
    b.box('rubber',d,x,h,w+.06,high+.06,.12,0x24282b)
    if(front)b.face(front,d-.064,x,h,w,high,0)
    if(rear)b.face(rear,d+.064,x,h,w,high,PI)
    for(const o of [-.42,.42]){
      const up=rise||paint.atrium?roof(d,x+o*w):topAt(d)
      b.box('steel',d,x+o*w,(h+high/2+up)/2,.035,up-h-high/2,.035,0x7f888b)
    }
  }
  const span=Math.min(8.8,row.x1-row.x0+.8),centre=(row.x0+row.x1)/2
  hang(gate+1.1,centre,y+2.42,span,span/16,undefined,labels.led?print.gates:print.gateway)
  hang(gate-1.1,centre,y+2.42,span*.72,span*.72*96/1024,print.out,flush&&print.tracks)
  for(const x of !open?flights.map(f=>f.x):[centre]){
    hang(w1+.5,x,y+2.45,3.2,.3,print.out);b.face(print.tracks,w1+.566,x,y+2.45,3.2,.2,PI)
  }
  for(const x of mouths)hang(z-1.6,x,y+2.5,2.7,.253,print.out)
  if(labels.led){
    // Set into the board, so that it hides none of the words.
    const k=span/8.8,head=y+2.44+.36*k
    b.box('rubber',gate+1.2,centre,y+2.44,2.46*k,.75*k,.17,0x131719)
    b.face(labels.led,gate+1.29,centre,y+2.44,2.38*k,.67*k,PI)
    for(const o of [-.8,.8])b.box('steel',gate+1.2,centre+o*k,(head+top)/2,.035,top-head,.035,0x7f888b)
  }
  // Ticket machines, prints and the network map along the walls.
  for(let i=0;i<4;i++){
    const d=gate+3+i*.94
    if(!fits(d,.45))continue
    b.box('paint',d,left+.36,y+.95,.68,1.9,.9,paint.machine??(nine?0x9a9d9e:b.course.line.code==='Km'?0x7d6434:0x24406f))
    b.face(print.machine,d,left+.704,y+.97,.84,1.68,HALF)
  }
  const board=(d:number,s:number,k:string,w:number,h:number,at=1.55)=>{
    if(!fits(d,w/2))return
    const x=s>0?left:right
    b.box('steel',d,x+s*.03,y+at,.06,h+.1,w+.1,0x5e666b);b.face(k,d,x+s*.066,y+at,w,h,s*HALF)
  }
  if(labels.map){if(!hall.windows&&paint.garden!=='basin')board(gate+9.6,1,labels.map,4.4,1.1);board(gate-4.4,-1,labels.map,4.4,1.1)}
  const art=own&&ownHall(b,st.stop.code,shape,posts,tall)
  if(!hall.windows&&!art)for(let i=0;i<4;i++)board(gate+5.6+i*2.1,-1,labels.ads[i]??'ad'+i,1.5,1.5)
  for(let i=0;i<2;i++)board(gate-3.4-i*2.1,1,labels.ads[i+1]??'ad'+(i+1),1.5,1.5)
  const up=y+(hall.climb??0)*riser
  lineHall(b,b.course.line.code.slice(0,2)+'/'+st.stop.code,{...shape,posts,ways:mouths.map(x=>({l:x-mouthWidth/2,r:x+mouthWidth/2,z,end:z+mouthRun(hall),top:up+2.48}))})
  if(nine&&Number(st.stop.code)<927&&!nineClear(st.stop.code))nineDesk(b,right,y,gate)
  if(nine)nineMural(b,st.stop.code,(left+right)/2,y,a)
  if(paint.garden)hallGarden(b,hall,paint.garden,Number(st.stop.code.slice(1))||1)
  // Staff room, extinguishers and a hydrant.
  const door=z-2.6
  b.box('steel',door,right-.03,y+1.12,.06,2.24,1.86,0x8a9296)
  for(const o of [-.45,.45])b.box('paint',door+o,right-.065,y+1.05,.05,2.08,.86,paint.door??0x6d777c)
  b.face(print.office,door,right-.1,y+2.36,1.5,.34,-HALF)
  b.box('paint',door-1.9,right-.09,y+.75,.18,1.3,.72,0xc9cccb);b.box('red',door-1.9,right-.19,y+1.52,.05,.11,.11,0xffffff)
  for(const d of [paint.garden?gate+15.2:gate+7.6,gate-6.6])if(fits(d,.1))b.pole('paint',d,left+.2,y+.3,.085,.5,0xb0231c)
  exits(b,hall,wall,key,pitch,sheet)
}
/** Two flights up to the street. The way out goes on from their landing. */
function exits(b:Batch,hall:Hall,wall:Shade,key:string,pitch:number,
  sheet:(k:string,d:number,l:number,r:number,low:number,high:number,color:Shade,tile?:number)=>void){
  const {y,z,mouths}=hall,n=hall.climb??0,run=mouthRun(hall),up=y+n*riser,head=2.48
  for(const x of mouths){
    const l=x-mouthWidth/2,r=x+mouthWidth/2,rise:ProfilePoint[]=[[l,y],[r,y]]
    b.sweep('paving',z,z+.6,rise,0xc9c7c2,finishPitch.paving)
    for(let i=0;i<n;i++){
      const d=z+.75+i*.3
      b.box('granite',d,x,y+(i+.5)*riser,mouthWidth,riser,.3,0xb9b6b0)
      b.box('steel',d-.13,x,y+(i+1)*riser+.002,mouthWidth-.06,.008,.04,0xd9ad48)
    }
    // Solid below the treads, so nobody sees through the flight.
    b.sweep('paving',z+.6+n*.3,z+run,[[l,up],[r,up]],0xc9c7c2,finishPitch.paving)
    for(const [side,s] of [[l,1],[r,-1]] as const){
      b.sweep(key,z,z+run,[[side,y],[side,up+head]],wall,pitch)
      b.rod('steel',b.coord(z+.5,side+s*.09,y+.86),b.coord(z+.6+n*.3,side+s*.09,up+.86),.022,0xc3c8c9)
    }
    // The ceiling climbs with the stairs.
    const low=(d:number)=>head-.02+(up-y)*Math.min(1,Math.max(0,(d-z-.6)/Math.max(.3,n*.3)))
    b.sweep('ceiling-panel',z,z+run,[[l,y],[r,y]],0xdedcd6,finishPitch['ceiling-panel'],.6,undefined,undefined,false,undefined,0,d=>y+low(d))
    sheet(key,z+run,l,r,up,up+head,wall,pitch)
    b.box('lamp',z+run-.5,x,up+head-.06,1.22,.03,.2,0xe8f0ff)
    b.box('lamp',z+run-.02,x,up+2,.9,.3,.02,0x9fe8b4)
  }
}
/** Lining of the stairs as far as it can be seen from the platform, for as
 * long as there is no hall. */
export function buildShaft(b:Batch,hall:Hall,wall:number,finish:Finish,ceiling:number){
  if(hall.doors){
    // A lobby behind each door hides the empty building.
    const {a,y,flights}=hall,z=a+3,high=y+doorHead,key='wall-'+finish.wall,pitch=finishPitch[key as keyof typeof finishPitch]
    for(const [l,r] of flights.map(doorSpan)){
      b.sweep('paving',a-.2,z,[[l,y+.004],[r,y+.004]],0xc9c8c3,finishPitch.paving)
      for(const x of [l,r])b.sweep(key,a-.2,z,[[x,y],[x,high,.8]],wall,pitch)
      b.quad(key,b.coord(z,l,y),b.coord(z,l,high),b.coord(z,r,high),b.coord(z,r,y),wall,pitch)
      b.sweep('ceiling-panel',a-.2,z,[[l,high],[r,high]],ceiling,finishPitch['ceiling-panel'])
      b.box('lamp',a+1.4,(l+r)/2,high-.03,1.2,.03,.2,0xe8f0ff)
    }
    return
  }
  const [w0,w1]=hall.well,end=hall.moving?.[1]??w1+2.4,top=hall.y+2.7,key='wall-'+finish.wall
  const pitch=finishPitch[key as keyof typeof finishPitch]
  openWalls(b,hall,wall,key,pitch)
  if(hall.open){
    // The part of the hall that is seen from the platform and the trains.
    const {y,left,right,open:{reach}}=hall,a=w0-3,z=w1+3,high=y+room
    for(const x of [left,right])b.sweep(key,a,z,[[x,y],[x,high,.8]],wall,pitch)
    for(const d of [a,z])b.quad(key,b.coord(d,left,y),b.coord(d,left,high),b.coord(d,right,high),b.coord(d,right,y),wall,pitch)
    for(const [u,v,l,r] of [[a,w0,left,right],[w1,z,left,right],[w0,w1,left+reach,right-reach]])b.sweep('paving',u,v,[[l,y],[r,y]],0xd8d8d4,finishPitch.paving)
    b.sweep('ceiling-panel',a,z,[[left,high],[right,high]],pale(ceiling),finishPitch['ceiling-panel'],1.5,undefined,()=>2)
    for(let d=a+1.5;d<z;d+=3)for(const x of [left+1.6,left+4.4,(left+right)/2,right-4.4,right-1.6])b.box('lamp',d,x,high-.02,.6,.02,.6,0xe8f0ff)
    return
  }
  for(const {x,width} of hall.flights){
    const l=x-width/2-.11,r=x+width/2+.11,low=hall.y-.52
    for(const side of [l,r])b.sweep(key,w0,end,[[side,low],[side,top,.8]],wall,pitch)
    for(const d of [w0,end])b.quad(key,b.coord(d,l,low),b.coord(d,l,top),b.coord(d,r,top),b.coord(d,r,low),wall,pitch)
    b.sweep('ceiling-panel',w0,end,[[l,top],[r,top]],ceiling,finishPitch['ceiling-panel'])
    for(let d=w0+1.5;d<end;d+=2.6)b.box('lamp',d,x,top-.03,1.2,.03,.2,0xe8f0ff)
  }
}
