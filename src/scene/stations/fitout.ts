import type {Course,Platform} from '../../course.ts'
import {Color} from 'three'
import {HALF,PI,random,tint,wrapAngle,type Batch,type ProfilePoint} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import {carCentres} from '../spare-cars.ts'
import {hallHoles,trackD,type Hall} from '../concourse.ts'
import type {signs} from '../signs.ts'
import {doorMarks,goldline,purifier} from './goldline.ts'
import {doorStuds} from './arex-parts.ts'
import {arexUnderground} from './arex-underground.ts'
import {shinbundang} from './shinbundang.ts'
import {gtx} from './gtx.ts'
import {bundang} from './bundang.ts'
import {gyeonggang} from './gyeonggang.ts'
import {finishPitch,floorFinish} from '../platform-finish.ts'
import {gapAt} from '../way.ts'
import {migeumWave} from './migeum-wall.ts'
import {seohyeonBay} from './seohyeon-wall.ts'
import {smokeGlass} from './smoke-glass.ts'
import {suseoBay} from './suseo-wall.ts'
import {forestBay,platformDetails} from '../platform-details.ts'
import {terminalHall,underVault} from './arex-terminal.ts'

export type Signs=ReturnType<typeof signs>
// Interior finish of an underground platform, read from photographs. Heights
// are above the platform and u runs from the screen doors to the wall. Every
// length is an estimate from door and tile sizes, not a survey.
export type Fit={
  /** Tile colour, and dark insets: [kind, colour]. */
  floor:number
  inlay?:['bars'|'squares'|'bands'|'long'|'weave'|'chevron'|'rows'|'lines'|'planks'|'checker'|'blocks'|'staves'|'line'|'grid'|'frames',number]
  wall:number
  /** Panel length and course height. Odd courses shift by half a panel. */
  panel:[number,number]
  bond?:boolean
  joint?:number
  skirt:number
  roof:number
  ceiling:number
  /** Raised middle, folded wall top, barrel vault or dark slats over the doors. */
  form?:'fold'|'vault'|'slats'|'battens'|'cove'|'arch'|'round'|'hall'
  /** Rows of fittings: distance from the doors (negative: from the wall), kind, pitch. */
  lights:[number,'panel'|'cross'|'line'|'spot'|'along',number][]
  /** Continuous indirect light at the wall top or over the doors. */
  glow?:('wall'|'door')[]
  /** Dark ribbed uprights on the wall, one per pitch. */
  strips?:[number,number,number?]
  /** Two thin black lines from the ends of each name board down to the skirting. */
  stems?:boolean
  /** Timber recess with a warm edge behind the name boards. */
  niche?:boolean
  /** Bent steel benches with three hand loops in the recesses, and none elsewhere. */
  plateBench?:boolean
  /** End of the platform with the stairs and escalators, +1 towards the last stop. */
  stairs?:-1|1
  /** Longer platforms: flights leading outwards from both sides of the middle. */
  wells?:number
  /** Lining between the door heads and the ceiling, ribbed unless said otherwise. */
  lining?:[color:number,plain:boolean]
  /** Unbroken fluorescent row beside the lining. */
  row?:boolean
  /** No guide line along the platform, only the pads at the doors. */
  pads?:boolean
  /** Guide line from a doorway to the foot of the stairs. */
  guide?:boolean
  /** Tint of those pads, for worn orange ones. */
  pad?:number
  /** Every second wall panel in another stone. */
  second?:number
  /** Narrow upright stripes on the wall instead: width, pitch, colour and the
   * colours of the two blocks that cap each of them. */
  stripe?:[width:number,pitch:number,color:number,caps:[number,number]]
  /** Colour of the panels round the stairs where it differs from the walls. */
  core?:number
  /** Darker foot of those panels: height and colour. */
  coreDado?:[number,number]
  /** Row of louvred vents along the top of the wall: height of the row and colour. */
  vents?:[number,number]
  /** Full height way-out panels round the back corner of each flight. */
  exitCorner?:number
  /** Height of the middle of the name boards above the floor, 1.62 m if unset. */
  level?:number
  /** Square of dark stone in the floor under each island column. */
  plinth?:number
  /** Small pictures scattered over the wall. */
  frames?:boolean
  /** Length of a taller room in front of the flight that leads to the hall. */
  tall?:number
  /** Dark polished slab behind each name board, spreading out at the ceiling. */
  flare?:number
  /** One bay of four stone ribs that bend from the wall to the ceiling: colour of the ribs and of the panels between them. */
  ribs?:[number,number]
  /** Short course of another colour behind each name board: length, height and colour. */
  tab?:[number,number,number]
  /** Round columns: radius, pitch, colour, and the look of the shaft. */
  columns?:{r:number,pitch:number,color:number,u?:number,base?:number,style?:'steel'|'rings'|'clay'|'tiled'|'fluted',
    /** Colour of the columns next to the stairs, and columns without a station plate. */
    exit?:number,bare?:boolean,mosaic?:boolean,
    /** Columns stand only next to the stairs. */
    sparse?:boolean,
    /** Colour of every second column on an island, with timber benches between them. */
    other?:number,
    /** Colour of a stone disc let into the floor round every column. */
    disc?:number,
    /** Two rows on an island, each this far from its centre line, with benches between. */
    twin?:number,
    /** Square on plan, r being half the side. */
    square?:boolean,
    /** Timber bench round the shaft, with a rail to lean on. */
    seat?:number,
    /** Painted ring: height, width and colour. */
    ring?:[number,number,number],
    /** Tiled shafts: courses in other colours, height of the middle, width and colour. */
    hoops?:[number,number,number][],
    /** Upright stripes round the shaft: height of the middle, length and one colour per column in turn. */
    slats?:[number,number,number[]]}
  /** Stone cubes with timber tops instead of the long benches. */
  cubes?:boolean
  /** Colour of flat pilasters that follow the curved top of the wall in the 'round' form, or none. */
  pilaster?:number|false
  /** Timber slats under the ceiling in front of the stairs: colour and length. */
  timber?:[number,number]
  /** Darker panels along the foot of the wall: height and colour. */
  dado?:[number,number]
  /** Glazed tiles instead of large panels. */
  tile?:'square'|'brick'|'upright'|'clay'|'herringbone'
  /** Coloured courses along the wall: height of the middle, width and colour. */
  bands?:[number,number,number][]
  /** Painted ceiling strip across the platform, level with each column. */
  crossing?:[width:number,color:number]
  /** Painted ceiling strip along the lights over the doors, on islands. */
  border?:[from:number,to:number,color:number]
  /** Glazed wall beyond the outer tracks of an island, with name boards:
   * colour, foot and its height, then coloured courses as in bands. */
  across?:{wall:number,foot:[number,number],bands:[number,number,number][]}
  /** Stepped tile picture of Seohyeon round the name boards. */
  steps?:boolean
  /** Blue courses and quarter circles of Suseo round the name boards. */
  arcs?:boolean
  /** Smoke glass across the ceiling before the stairs. */
  smoke?:boolean
  /** Green stepped wave of Migeum along the foot of the wall. */
  wave?:boolean
  /** Folded steel sheet with upright ribs instead of wall panels. */
  ribbed?:boolean
  /** Colour of the fire cabinets, where they stand out from the wall. */
  cabinet?:number
  /** Bench seat and the frame around it. */
  bench?:[wood:number,frame:number]
  /** Two benches below every name board, with a timber back on the wall or
   * without. Bundang line photographs, see docs/seoul-bundang-platforms.md. */
  pairs?:'back'|'plain'
  /** Raised brick arch over every name board, in this colour. */
  arches?:number
  /** Slate slabs in front of the doors. */
  slate?:number
  /** Upright station plates on the wall instead of the long name boards. */
  upright?:boolean
  /** Brick arches along both sides of the middle of an island. */
  arcade?:boolean
  /** Vending machines and a wide notice case between the name boards. */
  shops?:boolean
  /** Concrete over the tracks, and down to the door heads on each side. */
  shell?:number
  /** A smooth lining round each platform track, instead of an open box. */
  bore?:number
  /** Closed wall in line with the doors past both ends of the platform, where
   * the hall was built longer than the trains: length, colour, laid in blocks. */
  blind?:[length:number,color:number,blocks?:boolean]
  /** Concrete between the two tracks where the platforms are outside them:
   * separate columns or one wall. Length along the track, pitch and colour.
   * A round shaft takes its radius from the space the trains leave. */
  median?:{form:'slab'|'round'|'wall',length:number,pitch:number,color:number}
  /** The plum branch relief of Yangjae Citizen's Forest between the boards. */
  forest?:boolean
  /** White air purifiers along the wall. */
  purifier?:boolean
  /** A dark air purifier beside a steel bench. */
  cabinetBench?:boolean
  /** Red vending machine between two columns of an island. */
  machine?:boolean
}

export const fitting=(c:Course,st:Platform):Fit|undefined=>
  st.outside?undefined:c.line.code==='Km'?goldline[st.stop.code]:
    c.line.code==='Ke'?arexUnderground[st.stop.code]:
    c.line.code==='Kg'?shinbundang[st.stop.code]:
    c.line.code.startsWith('Ko')?gtx[st.stop.code]:
    c.line.code==='Kd'?bundang[st.stop.code]:
    c.line.code==='Kh'?gyeonggang[st.stop.code]:undefined

const cut=(points:ProfilePoint[],lo:number,hi:number)=>{
  const out:ProfilePoint[]=[]
  for(let i=1;i<points.length;i++){
    const [p,q]=[points[i-1],points[i]]
    if(q[0]<=lo||p[0]>=hi)continue
    // A riser has both of its ends at the same distance.
    const at=(u:number,rest:number):ProfilePoint=>{
      const t=q[0]===p[0]?rest:(u-p[0])/(q[0]-p[0])
      return [u,p[1]+t*(q[1]-p[1]),(p[2]??1)+t*((q[2]??1)-(p[2]??1))]
    }
    if(!out.length)out.push(at(Math.max(lo,p[0]),0))
    out.push(at(Math.min(hi,q[0]),1))
  }
  return out
}

const going=.3,rise=.163
/** Treads of the flight that leads on to a ticket hall. */
const climb=32
/** From the middle of a Goldline platform to its only flight, where that leads
 * on to a hall and still ends on the platform. */
const goldWell=(half:number)=>half-.27-climb*going
/** The hall above a Suin-Bundang, Shinbundang, Gyeonggang, GTX-A or airport railway platform. Of the two banks
 * of stairs the one ahead of the middle leads to it, the other ends at the
 * ceiling. The Goldline has one bank. Where it rises towards the start of the
 * line the hall is turned round. Gurae has its gates on the platform. */
export function fitHall(c:Course,st:Platform,fit:Fit,aprons:readonly Apron[],f:number,y:number,left:number,right:number):Hall|undefined{
  const code=c.line.code,gold=code==='Km'&&st.layout==='side'
  // Chowol lies too close to the street for a hall over its platforms.
  if(!gold&&(!/^K([degh]$|o)/.test(code)||st.stop.code==='K414'||fit.wells===undefined||fit.form==='hall')||code!=='Ke'&&st.siding&&st.siding!=='through'&&!(/^K[dg]$/.test(code)&&st.siding==='inner'))return
  const back=gold&&(fit.stairs??1)*c.dir<0
  const from=st.d+(fit.wells??goldWell(st.half)),end=from+climb*going,mid=(left+right)/2,off=Math.min(4.1,(right-left)*.24)
  const flights=aprons.map(p=>!p.fence?(p.left+p.right)/2:p.fence>0?p.right-1.37:p.left+1.37)
    .map(x=>({d:from+going/2,x:back?left+right-x:x,width:2.52,low:Math.ceil((y-f)/rise),count:climb}))
  const gate=end+8.6,start=from+1.35
  return {y:f+climb*rise,a:start-5,gate,z:gate+17.5,left,right,flights,well:[start,end],mouths:[mid-off,mid+off],...back&&{turn:st.d}}
}

/** Doors' ribbed lining, ceiling, lights, walls, stairs and signs of one station. */
export function fitStation(b:Batch,st:Platform,fit:Fit,aprons:Apron[],labels:Signs,
  a:number,z:number,f:number,y:number,wall:number,farWall:number,upper?:Hall){
  const mid=st.d,roof=f+fit.roof,dir=b.course.dir,train=b.course.line.train
  const cars=carCentres(b.course,st),end=(fit.stairs??1)*dir
  const polished=floorFinish(b.course.line.code,st.stop.code,false)==='paving-gloss'
  // The granite picture is brown and dark. Inlays in a polished floor take the
  // floor's own neutral stone, so that greys and straw keep their colour.
  const stone=polished?'paving-gloss':'granite'
  const goldLine=b.course.line.code==='Km',arexLine=b.course.line.code==='Ke'
  const white=tint(fit.wall,1.98),joint=fit.joint??0x55575a
  // Free height of Terminal 1, with one end under the glass vault.
  const hall=fit.form==='hall',open=(d:number,margin=1)=>hall&&underVault((d-mid)*dir,margin)
  // Each flight: where it starts, its direction and its length.
  const rises=(e:number)=>!!upper&&e>0===(upper.turn===undefined)
  const flights:[number,number,number][]=fit.wells?
    [-1,1].map(e=>[mid+e*fit.wells!,e,hall?10.9:rises(e)?climb*going+.12:7.2]):upper?
    [[mid+end*goldWell(st.half),end,climb*going+.12]]:
    [[mid+end*Math.min(12.1,st.half-6.5),end,st.half-Math.min(12.1,st.half-6.5)-.15]]
  // The taller room reaches up to the slab under the hall.
  const tall=fit.tall&&upper&&!fit.wells?[flights[0][0]-end*fit.tall,flights[0][0]+end*1.35].sort((p,q)=>p-q):undefined
  const inTall=(d:number,margin=0)=>!!tall&&d>tall[0]-margin&&d<tall[1]+margin
  const outside:[number,number][]=tall?[[a,tall[0]],[tall[1],z]]:[[a,z]]
  const inWell=(d:number,margin=0)=>flights.some(([q,e,l])=>(d-q)*e>-margin&&(d-q)*e<l+margin)
  const marks=(pitch:number,offset=0)=>{
    const ds:number[]=[]
    for(let d=mid+offset+Math.ceil((a+.4-mid-offset)/pitch)*pitch;d<z-.4;d+=pitch)ds.push(d)
    return ds
  }
  if(!hall){
    const slab=(u:number,v:number,l:number,r:number)=>b.sweep('cement',u,v,[[l,y],[r,y]],fit.shell??0x55585b,2)
    if(upper){
      const [u,v]=upper.well.map(d=>trackD(upper,d)).sort((p,q)=>p-q)
      const holes=hallHoles(upper).map(([l,r])=>upper.turn===undefined?[l,r] as const:[wall+farWall-r,wall+farWall-l] as const).sort((p,q)=>p[0]-q[0])
      slab(a,u,wall,farWall);slab(v,z,wall,farWall)
      let from=wall
      for(const [l,r] of [...holes,[farWall,farWall] as const]){if(l>from+.01)slab(u,v,from,l);from=r}
    }else slab(a,z,wall,farWall)
  }
  // Concrete and cable brackets where the wall faces the track.
  for(const [x,s] of [[wall,1],[farWall,-1]])if(!aprons.some(p=>p.left===x||p.right===x)&&!(hall&&s===dir)){
    if(fit.across)beyond(fit.across,x,s)
    else b.sweep('cement',a,z,[[x,-.41,.3],[x,f,.7],[x,y,.4]],0x9a9d9d,1.8)
    for(const h of [.42,.71,3.84])b.sweep('steel',a,z,[[x+s*.015,h],[x+s*.015,h+.11]],0x494f53)
  }
  if(fit.median&&st.layout==='side')median(fit.median)
  for(const p of aprons){
    const {left,right,fence}=p,island=fence===0,width=right-left,centre=(left+right)/2
    if(island){
      doorSide(left,1);doorSide(right,-1)
      if(fit.form==='cove')middle(centre,width);else isle(left,right)
      continue
    }
    const s=fence,edge=s>0?left:right
    doorSide(edge,s)
    aisle(edge,s,width)
  }

  function beyond({wall,foot:[top,color],bands}:NonNullable<Fit['across']>,x:number,s:number){
    const pitch=finishPitch['wall-square']/2
    b.sweep('wall-square',a,z,[[x,-.41,.4],[x,f+top,.8]],tint(color,1.5),pitch)
    b.sweep('wall-square',a,z,[[x,f+top,.8],[x,f+2.4,1],[x,y,.5]],tint(wall,1.5),pitch)
    for(const [h,size,c] of bands)b.sweep(h>2?'paint':'wall-square',a,z,[[x+s*.012,f+h-size/2],[x+s*.012,f+h+size/2]],tint(c,h>2?1.8:1.5),pitch)
    const {width:w=1.6,height:h=.8}=labels.plaque??{}
    for(const d of marks(16,8))b.face(labels.nameFor(s<0),d,x+s*.05,f+1.88,w,h,s*HALF)
  }

  /** Strips of coloured panels across the ceiling between u=from and u=to. */
  function crossings(at:(u:number)=>number,from:number,to:number,blocked:(d:number)=>boolean){
    if(!fit.crossing)return
    const pitch=fit.columns?.pitch??9.6
    for(const d of marks(pitch,pitch/2))if(!blocked(d))
      b.box('light',d,at((from+to)/2),roof-.006,Math.abs(to-from),.012,fit.crossing[0],tint(fit.crossing[1],.9))
  }

  /** Yellow ribs from the doorway next to the stairs, across and up to the
   * studs that `descent` lays in front of them. */
  function guide(at:(u:number)=>number,width:number,[well,e]:[number,number,number]){
    const foot=well-e*1.76,want=foot-e*1.5,lane=width-1.37
    const doors=cars.flatMap(car=>train.doors.map(off=>car-off))
    const d=doors.reduce((p,q)=>Math.abs(q-want)<Math.abs(p-want)?q:p),yellow=tint(0xfff0dc,.9)
    if((foot-d)*e<.6||d<a+.5||d>z-.5)return
    b.sweep('ribs',d-.15,d+.15,[[at(fit.pads?1.04:1.76),f+.013],[at(lane+.15),f+.013]],yellow,.29)
    b.sweep('ribs',Math.min(d+e*.15,foot),Math.max(d+e*.15,foot),[[at(lane-.15),f+.013],[at(lane+.15),f+.013]],yellow,.29)
  }

  /** Curved ribs in the clear stretch of wall between a name board and the machines. */
  function ribs(at:(u:number)=>number,width:number,color:number,panel:number){
    const from=mid-end*3.65-2,long=.4,pitch=1.2,n=8
    const curve=(back:number)=>Array.from({length:n+2},(_,i)=>{
      const t=Math.max(0,i-1)/n*HALF
      return [.55-back+1.55*(1-Math.cos(t)),i?f+1.5+(roof-f-1.5)*Math.sin(t):f] as const
    })
    const front=curve(0),deep=curve(.26)
    for(let k=0;k<4;k++){
      const u=from+k*pitch,v=u+long
      b.sweep(stone,u,v,front.map(([q,h]):ProfilePoint=>[at(width-q),h]),color,1.6)
      if(k<3){
        b.sweep('paint',v,u+pitch,deep.map(([q,h]):ProfilePoint=>[at(width-q),h]),tint(panel,1.5))
        for(const h of [1.05,2])b.box('steel',(v+u+pitch)/2,at(width-.3),f+h,.03,.05,pitch-long,0x8b8f91)
      }
      // The outer cheeks close the whole space up to the wall, the inner ones only the step.
      for(const d of [u,v]){
        const whole=d===from||k===3&&d===v
        for(let i=0;i<=n;i++){
          const p=(q:number,h:number)=>b.coord(d,at(width-q),h),[a0,h0]=front[i],[a1,h1]=front[i+1]
          b.quad(stone,p(a0,h0),p(a1,h1),p(whole?0:deep[i+1][0],h1),p(whole?0:deep[i][0],h0),tint(color,.9),1.6)
        }
      }
    }
  }

  function median({form,length,pitch,color}:NonNullable<Fit['median']>){
    const gap=gapAt(b.course,mid),bed=-.42
    // Passing tracks run 4.15 m inside the platform tracks, and the columns
    // stand on both sides of them.
    const through=st.siding==='through',room=through?4.15:gap
    const wide=Math.min(.7,room-train.width-.5)
    // Every fourth column has the round name plate on both faces. Its arrow
    // points to the station on the left of the person who reads it.
    const hand=b.course.layoutSign(mid)
    for(const x of through?[room/2,gap-room/2]:[gap/2]){
      if(form==='wall'){
        b.sweep('cement',a,z,[[x-wide/2,y,.4],[x-wide/2,bed,.8],[x+wide/2,bed,.8],[x+wide/2,y,.4]],color,1.8)
        continue
      }
      b.box('cement',mid,x,bed+.06,wide+.06,.12,z-a,tint(color,.8))
      for(const [i,d] of marks(pitch,pitch/2).entries()){
        if(d-length/2<a||d+length/2>z)continue
        if(form==='round')b.pole('cement',d,x,(bed+y)/2,wide/2,y-bed,color)
        else b.box('cement',d,x,(bed+y)/2,wide,y-bed,length,color)
        if(labels.disc&&form==='slab'&&i%4===1)for(const s of [-1,1])
          b.face(labels.disc[s*hand>0?0:1],d,x+s*(wide/2+.012),f+1.32,.6,.825,s*HALF)
      }
      for(const s of [-1,1])for(const h of [3.5,3.72])
        b.sweep('steel',a,z,[[x+s*(wide/2+.03),h],[x+s*(wide/2+.03),h+.035]],0x3f4447)
    }
  }

  // Springs from the far side of the track, over it and down to the door heads.
  // It keeps to its half of the space beside a passing track.
  function lining(edge:number,s:number,color:number){
    const track=edge-s*st.edge,head=edge+s*.16,low=2.4,rise=3.35,far=2.3,near=2.9
    const points:ProfilePoint[]=[[track-s*2.1,-.41,.5],[track-s*2.2,1,.9]]
    const last=PI-Math.acos((head-track)*s/near)
    for(let i=0;i<=14;i++){
      const t=last*i/14,c=Math.cos(t)
      points.push([track-s*c*(c>0?far:near),low+rise*Math.sin(t),1-.3*Math.sin(t)])
    }
    points.push([head,f+2.92,.7])
    b.sweep('cement',a,z,points,color,3)
    for(const h of [2.62,3.3])b.sweep('steel',a,z,[[track-s*(far-.05),h],[track-s*(far-.09),h],[track-s*(far-.09),h+.05],[track-s*(far-.05),h+.05]],0x4a4d4f)
    // Shaded lamps throw their light down the lining.
    for(const d of marks(9,4.5)){
      b.box('steel',d,track-s*2.17,2.5,.14,.08,.7,0x6d7072)
      b.box('lamp',d,track-s*2.16,2.45,.1,.03,.62,0xfff3dc)
    }
  }

  function doorSide(edge:number,s:number){
    const at=(u:number)=>edge+s*u
    if(fit.bore!==undefined)lining(edge,s,fit.bore)
    if(fit.blind)for(const o of [-1,1]){
      const [length,color,blocks]=fit.blind,e=o<0?a:z,q=e+o*length,lo=Math.min(e,q),hi=Math.max(e,q)
      b.sweep(blocks?'wall-brick':'cement',lo,hi,[[at(.1),-.41,.7],[at(.1),y]],color,blocks?finishPitch['wall-brick']*2:2)
      // A kerb along the foot, and the end of the wall facing the tunnel.
      b.sweep('cement',lo,hi,[[at(0),-.41,.6],[at(0),f-.75,.9],[at(.1),f-.75,1]],tint(color,.8),2)
      b.box('cement',q-o*.15,at(.5),(y-.41)/2,.8,y+.41,.3,color)
    }
    // The enamel leans out from the door heads up to the ceiling.
    const foot=f+2.94,lip=1.02
    const [enamel,plain]=fit.lining??[0xb9bcbe,false]
    if(fit.shell!==undefined){
      b.sweep('cement',a,z,[[at(.16),foot-.02,.8],[at(.16),y]],fit.shell,2)
      // Joints between the cast bays of the slab.
      for(const u of [-.9,-2.3])b.sweep('base',a,z,[[at(u)-.02,y-.006],[at(u)+.02,y-.006]],tint(fit.shell,.42))
    }
    if(!hall)b.sweep('light',a,z,[[at(.31),foot,.8],[at(.42),foot+.1,.92],[at(lip),roof,1.06]],enamel)
    if(plain&&!hall)for(const d of marks(2.4))b.rod('light',b.coord(d,at(.44),foot+.1),b.coord(d,at(lip),roof-.01),.004,tint(enamel,.62),.02)
    if(fit.row){
      b.sweep('steel',a,z,[[at(1.12),roof-.004],[at(1.12),roof-.05],[at(1.34),roof-.05],[at(1.34),roof-.004]],0x8d9194)
      b.sweep('strip',a,z,[[at(1.15),roof-.054],[at(1.31),roof-.054]],0xfafcfa)
    }
    if(!plain)for(let i=1;i<9;i++){
      const t=i/9,u=.42+(lip-.42)*t,h=foot+.1+(roof-foot-.1)*t
      b.sweep('light',a,z,[[at(u+.004),h-.006],[at(u+.018),h+.008]],0x83878a)
    }
    if(fit.slate!==undefined)b.sweep('paving-gloss',a,z,[[at(.32),f+.006],[at(1.62),f+.006]],fit.slate,finishPitch.paving)
    if(fit.glow?.includes('door'))b.sweep('strip',a,z,[[at(lip),roof-.012],[at(lip+.26),roof-.012]],0xf6f8f6)
    // Golden studs at each door, joined by one guide line along the platform.
    for(const car of cars)for(const off of train.doors){
      const d=car-off
      if(goldLine){doorMarks(b,d,at,f);continue}
      if(arexLine)doorStuds(b,d,at,f,st.stop.code==='A042',tint(fit.pad??0xfff0dc,.9))
      else b.sweep('bumps',d-.98,d+.98,[[at(.44),f+.014],[at(1.02),f+.014]],tint(fit.pad??0xfff0dc,.9),.29,2)
      if(!arexLine)for(const o of [-1,0,1]){
        const q=d+o*.8
        b.sweep('paint',q-.13,q+.13,[[0,f+.018],[-s*.2,f+.018]],0x26272a,1,.13,
          ()=>at(1.02),undefined,false,t=>Math.max(0,1-Math.abs(t-q)/.13))
      }
      if(fit.pads)continue
      b.sweep('ribs',d-.15,d+.15,[[at(arexLine?.93:1.04),f+.014],[at(1.46),f+.014]],tint(0xfff0dc,.9),.29)
    }
    if(!fit.pads)b.sweep('ribs',a+1.2,z-1.2,[[at(1.46),f+.012],[at(1.76),f+.012]],tint(0xfff0dc,.9),.29)
    for(const [u,kind,pitch] of fit.lights)if(kind==='spot'&&u>0&&u<1.7){
      for(const d of marks(pitch,pitch/2)){
        b.pole('steel',d,at(u),roof-.012,.105,.03,0xd8dadb)
        b.pole('lamp',d,at(u),roof-.026,.078,.016,0xfffaf0)
      }
    }
  }

  // Ceiling section across a side platform, before lights and openings.
  function section(width:number):ProfilePoint[]{
    const lip=1.02,w=width
    if(fit.form==='vault'){
      const lo=1.95,hi=w-1.2,points:ProfilePoint[]=[[lip,roof,1.02],[lo,roof,.95]]
      for(let i=0;i<=12;i++){
        const t=i/12
        points.push([lo+(hi-lo)*t,roof+(i&&i<12?.1:0)+.92*Math.sin(PI*t),1.24-.46*Math.sin(PI*t)])
      }
      points.push([hi,roof,.95],[w,roof,.98]);return points
    }
    if(fit.form==='fold')return [[lip,roof,1.08],[1.5,roof+.28,.86],[w-2.2,roof+.28,.95],[w-1.7,roof-.02,1.12],[w-1.05,roof-.02,1],[w-1,roof+.34,1.2],[w-.62,roof+.34,.9],[w,roof-.62,1.05]]
    if(fit.form==='slats')return [[lip,roof,1.04],[lip+.18,roof,1.04],[lip+.19,roof+.42,.16],[lip+1.86,roof+.42,.16],[lip+1.87,roof,.95],[w,roof,1]]
    if(fit.form==='arch')return [[lip,roof,1.04],[w*.5,roof,.95],[w-1.5,roof,1],[w-.85,roof-.13,1.1],[w-.4,roof-.44,1.24],[w-.13,roof-.8,1.4],[w-.03,f+2.2,1.5]]
    if(fit.form==='round')return [[lip,roof,1.05],[w*.5,roof,.95],[w-.75,roof,.98],[w-.36,roof-.08,.96],[w-.1,roof-.32,.94],[w,roof-.7,.92]]
    if(fit.form==='battens')return [[lip,roof,1.2],[w*.5,roof,.92],[w*.5+.01,roof+.3,.5],[w,roof+.3,.5]]
    return [[lip,roof,1.06],[w*.45,roof,.93],[w,roof,1.03]]
  }

  function aisle(edge:number,s:number,width:number){
    const at=(u:number)=>edge+s*u,x=at(width),points=section(width)
    const [well]=flights[0],open=width-2.72
    const ceiling=(lo:number,hi:number,from:number,to:number)=>{
      const part=cut(points,lo,hi).map(([u,h,k]):ProfilePoint=>[at(u),h,k])
      b.sweep('light',Math.min(from,to),Math.max(from,to),part,tint(fit.ceiling,.78),1,.8,undefined,
        d=>.96-.05*Math.cos((d-mid)*PI/1.6))
    }
    for(const [u,v] of outside)ceiling(1.02,open,u,v)
    let from=a
    for(const [q,e,l] of flights.toSorted((p,o)=>p[0]-o[0])){
      const [lo,hi]=[tall?q-e*fit.tall!:q+e*1.35,q+e*l].sort((p,o)=>p-o)
      if(lo>from+.2)ceiling(open,width,from,lo)
      from=hi
    }
    if(z>from+.2)ceiling(open,width,from,z)
    if(tall)tallRoom(at,width,open)
    for(const d of marks(1.2))if(!inTall(d))b.box('light',d,at((1.05+(fit.form?1.7:width))/2),roof-.004,(fit.form?.7:width-1.1),.008,.01,0x74787b)
    if(!fit.form)for(let u=2.2;u<open;u+=1.2)for(const [l,r] of outside)b.sweep('light',l,r,[[at(u),roof-.005],[at(u)+.012,roof-.005]],0x7c8083)
    if(fit.form==='vault'){
      // Shallow arch ribs across the vault, in shade on one edge: 521, 30571.
      const arc=points.slice(2,-2),lit=tint(fit.ceiling,.98),shade=tint(fit.ceiling,.47)
      for(const d of marks(1.7))if(!inWell(d,.3))for(let i=2;i<arc.length;i+=2){
        const [p,q]=[arc[i-2],arc[i]],on=(o:number,[u,h]:ProfilePoint,low:number)=>b.coord(d+o,at(u),h-low)
        b.quad('light',on(-.05,p,.05),on(.13,p,.05),on(.13,q,.05),on(-.05,q,.05),lit)
        b.quad('light',on(-.05,p,.05),on(-.05,p,-.03),on(-.05,q,-.03),on(-.05,q,.05),shade)
      }
    }
    wallFace(x,-s,width)
    if(fit.form==='slats')for(let u=1.24;u<2.86;u+=.17){
      b.sweep('light',a,z,[[at(u),roof+.12,.5],[at(u),roof-.01],[at(u+.05),roof-.01],[at(u+.05),roof+.12,.5]],0x3a3d42)
    }
    if(fit.form==='battens')for(let u=width*.5+.12;u<width-.05;u+=.2){
      b.sweep('light',a,Math.min(z,Math.max(a,well)),[[at(u),roof+.12,.7],[at(u),roof],[at(u+.09),roof],[at(u+.09),roof+.12,.7]],0xaaa9a4)
    }
    crossings(at,1.05,width-.03,d=>inWell(d,.3))
    fittings(at,width)
    if(fit.timber!==undefined)for(const [q,e] of flights){
      const [lo,hi]=[q-e*fit.timber[1],q+e*1.3].sort((p,o)=>p-o)
      for(let u=width-2.7;u<width-.06;u+=.2)b.sweep('light',Math.max(a,lo),Math.min(z,hi),
        [[at(u),roof,.25],[at(u),roof-.16,.4],[at(u),roof-.16],[at(u+.08),roof-.16],[at(u+.08),roof-.16,.4],[at(u+.08),roof,.25]],fit.timber[0])
    }
    for(const flight of flights)for(const draw of [descent,coreFoot,exitCorner])draw(at,width,...flight)
    furniture(at,x,s,well)
    if(fit.ribs)ribs(at,width,...fit.ribs)
    if(fit.smoke)for(const [well,e] of flights)smokeGlass(b,well-e*2.3,at,1.1,width-.04,roof)
    if(fit.guide)for(const flight of flights)guide(at,width,flight)
    inlay(at,width,1.9,width-.3)
    if(fit.columns){
      const u=fit.columns.u??3
      for(const [i,d] of marks(fit.columns.pitch,fit.columns.pitch/2).entries()){
        const near=inWell(d,fit.columns.pitch+1.2)
        if(!inWell(d,1.2)&&(near||!fit.columns.sparse))column(d,at(u),i,s,near)
      }
    }
    // Panels, a grey door and a green lamp on the plain end of the platform.
    const back=end>0?a:z,q=back-(-end)*.2
    b.box('paint',q,at((width+.3)/2),(f+y)/2,width-.3,y-f,.05,tint(fit.wall,1.56))
    const shut=fit.wells?width:open
    b.box('paint',(end>0?z:a)-end*.2,at(shut/2+.15),(f+y)/2,shut-.3,y-f,.05,tint(fit.wall,1.56))
    for(const h of [.86,1.75,2.62])b.box('base',q+end*.03,at((width+.3)/2),f+h,width-.3,.012,.012,joint)
    b.box('paint',q+end*.04,at(width*.56),f+1.06,1.02,2.12,.05,tint(0xbcc2c2,1.14))
    b.box('light',q+end*.06,at(width*.56),f+2.34,.36,.17,.05,0x42a874)
  }

  /** Panelled room in front of the flight, open to the slab of the hall, with
   * round floodlights on its walls. Gimpo Airport, photos 6390, 41332, 41473
   * and 43647. The real room is taller still. */
  function tallRoom(at:(u:number)=>number,width:number,open:number){
    const [lo,hi]=tall!,e=end,lid=y-.05,mouth=e>0?lo:hi,back=e>0?hi:lo,rib=.5,[length,course]=fit.panel
    b.sweep('light',lo,hi,[[at(1.02),lid],[at(width),lid]],tint(fit.ceiling,.8),1,.8)
    // Wall above the enamel over the doors, and above the platform wall.
    const sides:[number,number][]=[[1.03,1],[width-.014,-1]]
    for(const [u,k] of sides){
      b.sweep('paint',lo,hi,[[at(u),roof-.01],[at(u),lid]],white,1.02,1.8)
      for(let h=roof+course;h<lid;h+=course)b.sweep('base',lo,hi,[[at(u+k*.006),h-.006],[at(u+k*.006),h+.006]],joint)
      for(const d of marks(length))if(inTall(d))b.box('base',d,at(u+k*.006),(roof+lid)/2,.01,lid-roof,.012,joint)
    }
    // The low ceiling ends in a rounded edge below a panelled front.
    const p=(u:number,t:number)=>b.coord(mouth-e*(rib-rib*Math.sin(t)),at(u),roof+rib-rib*Math.cos(t))
    for(let i=0;i<6;i++){
      const t=i*HALF/6,v=(i+1)*HALF/6
      b.quad('paint',p(1.02,t),p(width,t),p(width,v),p(1.02,v),tint(fit.wall,1.2+.13*i))
    }
    b.box('paint',mouth,at((1.02+width)/2),(roof+rib+lid)/2,width-1.02,lid-roof-rib,.03,white)
    for(let u=1.02+length;u<width;u+=length)b.box('paint',mouth+e*.018,at(u),(roof+rib+lid)/2,.012,lid-roof-rib,.01,joint)
    b.box('paint',mouth+e*.018,at((1.02+width)/2),roof+rib+.01,width-1.02,.014,.01,joint)
    // Above the walkway beside the flight.
    b.box('paint',back,at((1.02+open)/2),(roof+lid)/2,open-1.02,lid-roof,.03,white)
    for(const d of [mouth+e*1.1,back-e*1.6])for(const [u,k] of sides){
      const h=roof+.55
      b.rod('steel',b.coord(d,at(u),h),b.coord(d,at(u+k*.2),h),.03,0xaeb2b4)
      b.rod('base',b.coord(d,at(u+k*.18),h),b.coord(d,at(u+k*.3),h),.17,0xc6cacc)
      b.rod('lamp',b.coord(d,at(u+k*.3),h),b.coord(d,at(u+k*.31),h),.15,0xffffff)
    }
  }

  function fittings(at:(u:number)=>number,width:number){
    const [well,e]=flights[0]
    for(const [row,kind,pitch] of fit.lights){
      const u=row<0?width+row:row
      if(kind==='spot'&&u<1.7)continue
      const level=roof+(fit.form==='fold'&&u<width-2?.28:fit.form==='slats'&&u<2.8?.1:fit.form==='battens'&&u>width*.5?.02:0)
      const clear=(d:number)=>u<width-2.8||!inWell(d,-.9)
      if(kind==='line'){
        const from=e>0?a:z,last=fit.wells||u<width-2.8?(e>0?z:a):well+e*.8
        b.sweep('strip',Math.max(a,Math.min(from,last)),Math.min(z,Math.max(from,last)),[[at(u-.09),level-.012],[at(u+.09),level-.012]],0xf8faf8)
        continue
      }
      for(const d of marks(pitch,pitch/2)){
        if(!clear(d)||inTall(d,.3))continue
        if(kind==='spot'){b.pole('lamp',d,at(u),level-.02,.08,.02,0xfffaf0);continue}
        const [w,l]=kind==='panel'?[.58,.58]:kind==='cross'?[1.16,.26]:[.24,1.16]
        b.box('light',d,at(u),level-.008,w+.06,.02,l+.06,0x9fa3a5)
        b.box('strip',d,at(u),level-.02,w,.014,l,0xfafcfa)
      }
    }
  }

  function wallFace(x:number,s:number,width:number){
    const top=fit.form==='fold'?roof-.62:fit.form==='battens'?roof+.3:fit.form==='arch'?f+2.2:fit.form==='round'?roof-.68:roof
    b.sweep(fit.ribbed?'roof-deck':fit.tile?`wall-${fit.tile}`:'paint',a,z,[[x,-.41,.2],[x,f,.78],[x,f+1.5,1.06],[x,top,1.12],[x,y,.3]],
      fit.tile==='clay'||fit.tile==='herringbone'?0xffffff:fit.tile?tint(fit.wall,1.5):white,fit.ribbed?.8:fit.tile?finishPitch[`wall-${fit.tile}`]:1.8)
    const face=x+s*.012,[length,course]=fit.panel
    b.sweep('granite',a,z,[[x+s*.022,f],[x+s*.022,f+fit.skirt]],0x2b2d30)
    if(fit.dado)b.sweep('paint',a,z,[[x+s*.006,f+fit.skirt],[x+s*.006,f+fit.dado[0]]],tint(fit.dado[1],1.98))
    if(fit.vents){
      const [h,color]=fit.vents,low=top-h
      b.sweep('paint',a,z,[[x+s*.016,low],[x+s*.016,top-.03]],tint(color,.95))
      for(let i=1;i<5;i++)b.sweep('steel',a,z,[[x+s*.018,low+h*i/5],[x+s*.045,low+h*i/5+.02]],color)
      for(const d of marks(length))b.box('paint',d,x+s*.03,low+h/2,.04,h,.12,tint(fit.wall,1.6))
    }
    if(fit.second!==undefined)for(const d of marks(length*2))
      b.box('paint',d+length/2,x+s*.006,(f+top)/2,.01,top-f,length,tint(fit.second,1.98))
    if(fit.stripe){
      const [wide,pitch,color,[cap,low]]=fit.stripe
      for(const d of marks(pitch,pitch/2)){
        if(fit.tile==='square'){
          b.sweep('wall-square',d-wide/2,d+wide/2,[[x+s*.012,f+fit.skirt],[x+s*.012,top]],tint(color,1.5),finishPitch['wall-square'])
          continue
        }
        b.box('paint',d,x+s*.006,(f+top)/2,.01,top-f,wide,tint(color,1.98))
        b.box('paint',d,x+s*.009,f+2.94,.01,.6,wide,tint(cap,1.98))
        b.box('paint',d,x+s*.009,f+2.53,.01,.24,wide,tint(low,1.98))
      }
    }
    if(fit.form==='arch'){
      // Fluted grey band under the lit cove, level with the name boards.
      b.sweep('paint',a,z,[[x+s*.02,f+1.62],[x+s*.02,f+2.18]],tint(0x8d9194,1.02))
      for(let h=1.66;h<2.16;h+=.075)b.sweep('base',a,z,[[x+s*.05,f+h],[x+s*.05,f+h+.03]],0x5f6367)
      b.sweep('strip',a,z,[[x+s*.03,f+2.19],[x+s*.12,f+2.19]],0xf4f7f4)
    }
    if(fit.form==='round'&&fit.pilaster!==false)for(const d of fit.pilaster===undefined?marks(7.2):marks(8,4)){
      // Charcoal bands run up the wall and over the ceiling. Pilasters end with the curve.
      if(inWell(d,.4))continue
      const across=(u:number)=>x+s*u
      b.box('paint',d,across(.012),(f+top)/2,.024,top-f,.34,fit.pilaster===undefined?0x55585c:tint(fit.pilaster,1.8))
      const arc=section(width).slice(2).map(([u,h]):[number,number]=>[across(width-u+.012),h-.012])
      for(let i=1;i<arc.length;i++)b.rod('light',b.coord(d,...arc[i-1]),b.coord(d,...arc[i]),.006,fit.pilaster??0x4c4f53,.34)
      if(fit.pilaster!==undefined)continue
      const near=section(width)[1][0]
      b.box('light',d,across((width-near+width-1.4)/2+.01),roof-.012,width-1.4-(width-near)+.02,.012,.34,0x4c4f53)
    }
    // Coloured courses are laid in the same small tiles below the printed strip.
    for(const [h,size,color] of fit.bands??[]){
      const glazed=(fit.tile==='square'||fit.tile==='upright')&&h<2.7,tile=`wall-${fit.tile as 'square'|'upright'}` as const
      b.sweep(glazed?tile:'paint',a,z,[[x+s*.018,f+h-size/2],[x+s*.018,f+h+size/2]],tint(color,glazed?1.5:1.8),glazed?finishPitch[tile]:1)
    }
    let row=0
    for(let h=fit.skirt;h<top-f&&!fit.ribbed&&!fit.tile;h+=course,row++){
      if(row)b.sweep('base',a,z,[[face,f+h-.006],[face,f+h+.006]],joint)
      const high=Math.min(course,top-f-h)
      if(fit.bond||!row)for(const d of marks(length,fit.bond&&row%2?length/2:0))
        b.box('base',d,face,fit.bond?f+h+high/2:(f+fit.skirt+top)/2,.01,fit.bond?high:top-f-fit.skirt,.012,joint)
    }
    if(fit.glow?.includes('wall'))for(const [u,v] of outside)b.sweep('strip',u,v,[[x+s*.02,top-.2],[x+s*.02,top-.13]],0xf4f7f4)
    // Eight metres apart they are flush slabs under the amber course and the
    // name boards, as at Guryong.
    const flush=fit.strips?.[1]===8
    if(flush)for(const d of marks(8))for(const [u,v] of [[f,f+1.71],[f+2.05,top]])
      b.box(stone,d,x+s*.008,(u+v)/2,.016,v-u,fit.strips![0],0x26282b)
    if(fit.strips&&!flush)for(const d of marks(fit.strips[1],fit.strips[1]/2)){
      b.box('paint',d,x+s*.03,(f+top)/2,.06,top-f,fit.strips[0],fit.strips[2]??0x33363b)
      if(fit.strips[2]!==undefined)continue
      for(let i=0;i<5;i++)b.box('rubber',d+(i-2)*fit.strips[0]/5,x+s*.066,(f+top)/2,.02,top-f,.05,0x1d1f22)
    }
    if(fit.frames){
      // A row of small pictures under the ceiling and loose groups below it.
      // Photos 523, 6714 and 6718. The pictures themselves are not copied.
      const shades=[0x2f3a44,0x51606b,0x3b3029,0x6d7f86,0x28332d,0x7a6a55]
      for(const [n,d] of marks(9.4,1.2).entries()){
        if(inWell(d,3))continue
        for(let i=0;i<14;i++){
          const q=d-2.1+i*.32,h=2.5-.1*Math.sin(i*.45+n)
          b.box('paint',q,x+s*.02,f+h,.02,.2,.13,shades[(i+n)%6])
        }
        for(let i=0;i<7;i++){
          const q=d-2.4+i*.42,h=i%2?1.95:2.12
          b.box('paint',q,x+s*.02,f+h-(i>3?.42:0),.02,.27,.19,shades[(i*2+n)%6])
        }
      }
    }
    // Timber screens and the lit name boards, facing the doors.
    if(!goldLine){
      airport(x,s)
      return
    }
    for(const d of marks(9.4,4.7*dir)){
      const h=f+1.62
      if(fit.niche){
        b.box('lamp',d,x+s*.02,f+1.32,.02,2.5,3.3,0x9a5b1d)
        b.box('paint',d,x+s*.045,f+1.32,.05,2.44,3.1,tint(fit.plateBench?0xd6bd8f:0xa98d5e,fit.plateBench?1.25:1.05))
        for(const o of [-.78,.78])b.box('base',d+o,x+s*.072,f+1.32,.006,2.44,.01,0x5d4a2c)
        if(fit.plateBench){
          // Geolpo Bukbyeon: photo 53820.
          b.box('steel',d,x+s*.29,f+.435,.44,.03,3.06,0xb4b2ae)
          b.box('base',d,x+s*.27,f+.22,.38,.4,3,tint(0xb4b3b0,1.5))
          b.rod('steel',b.coord(d-1.53,x+s*.5,f+.4),b.coord(d+1.53,x+s*.5,f+.4),.05,tint(0xc4c3c0,1.5))
          for(const o of [-.8,0,.8]){
            b.box('steel',d+o,x+s*.3,f+.54,.27,.022,.022,0xd2d3d3)
            for(const q of [.175,.425])b.box('steel',d+o,x+s*q,f+.495,.022,.09,.022,0xd2d3d3)
          }
          b.face('shadow',d,x+s*.3,f+.026,.9,3.5,0,0xffffff,-HALF)
        }
      }
      b.box('paint',d,x+s*.09,h,.07,.74,1.42,fit.niche?0x55472d:0x8a7134)
      b.face(labels.nameFor(s<0),d,x+s*.13,h,1.34,.66,s*HALF)
    }
    if(width<3)return
    // Fire cabinet, notice cases and an emergency telephone between them.
    for(const [k,d] of marks(9.4,0).entries()){
      const h=f+1.35
      if(k%2){
        b.box('steel',d,x+s*.03,f+.95,.06,1.3,.92,0xc6c8c8)
        b.box('red',d+.28,x+s*.05,f+2.02,.08,.09,.09,0x9c2a22)
      }else{
        b.box('paint',d,x+s*.045,h,.09,1.86,1.7,0x3a3e44)
        for(const o of [-.4,.4])b.box('light',d+o,x+s*.095,h+.12,.014,1.1,.7,0xaeb4b6)
        b.box('light',d,x+s*.095,h+.8,.014,.09,.5,0xb9912f)
      }
    }
  }

  function inlay(at:(u:number)=>number,width:number,from:number,to:number){
    if(!fit.inlay)return
    const [kind,color]=fit.inlay,middle=(from+to)/2
    if(kind==='bands'){
      for(const d of marks(4.2))b.box(stone,d,at(middle),f+.004,to-from,.007,.42,color)
      b.sweep(stone,a,z,[[at(width-.36),f+.005],[at(width-.02),f+.005]],color,1)
      return
    }
    const slab=(d:number,u:number,w:number,l:number,c=color)=>{if(u-w/2>from-.05&&u+w/2<to+.05)b.box(stone,d,at(u),f+.004,w,.007,l,c)}
    if(kind==='weave'){
      // Dark slabs laid crosswise and lengthwise in turn.
      for(const [i,d] of marks(1.8).entries())for(let j=0;j<6;j++){
        const u=from+.6+j*1.2
        if((i+j)%2)slab(d,u,1.16,.58);else slab(d+.9,u,.58,1.16)
        if((i+j)%2)slab(d+.6,u+.3,.56,.56,0x8f8c88)
      }
      return
    }
    if(kind==='lines'){
      // Thin slate courses across the platform.
      // On the island of Incheon they are two slabs long and stop short of the
      // middle (photographs 383, 27991 and 42226).
      const parts=from<0?[[from,from+2.3],[to-2.3,to]]:[[from,to]]
      for(const d of marks(1.8))if(from<0||!inWell(d,.1))for(const [lo,hi] of parts)
        b.box(stone,d,at((lo+hi)/2),f+.004,hi-lo,.007,.16,color)
      return
    }
    if(kind==='planks'){
      // Dark slabs lengthwise, four abreast, between pale courses.
      for(const d of marks(3.3)){
        for(let j=0;j<4;j++)slab(d,from+(to-from)*(j+.5)/4,.3,2.2)
        slab(d+1.65,middle,to-from,.28,0xdedbd4)
      }
      return
    }
    if(kind==='frames'){
      // Hanti, photographs 941 and 2069 laid flat: a dark course right across
      // every eight slabs, and between two of them a dark frame, open at one
      // corner, round three by three slabs with rose ones among them.
      const size=Math.min(.6,(to-from-.45)/7),near=from+.45
      b.sweep(stone,a,z,[[at(from-.05),f+.004],[at(near),f+.004]],color,1)
      const piece=(d:number,column:number,wide:number,long:number,c=color)=>
        b.box(stone,d,at(near+(column+wide/2)*size),f+.004,wide*size-.006,.007,long*size-.006,c)
      for(const d of marks(size*8)){
        const row=(i:number)=>d+(i-3.5)*size
        if(!inWell(row(0),.1))piece(row(0),0,7,1)
        if(inWell(d,size*3))continue
        piece(row(2),1,1,1);piece(row(3),2,5,1);piece(row(7),1,5,1)
        for(const column of [2,6])piece(row(5),column,1,3)
        for(const [i,j] of [[4,3],[5,4],[6,3],[4,5],[6,5]])piece(row(i),j,1,1,0xcdb3a2)
      }
      return
    }
    if(kind==='grid'){
      // Seohyeon, photographs 6020 and 33977: one course on each side of the
      // columns, a third near the wall and crosspieces between them.
      const u=fit.columns?.u??middle,wall=to-.75,wide=.42
      for(const o of [-.82,.82])b.sweep(stone,a,z,[[at(u+o-wide/2),f+.005],[at(u+o+wide/2),f+.005]],color,1)
      for(const d of marks(4)){
        if(wall<u+1.6)break
        if(!inWell(d,.3))b.box(stone,d,at((u+1.03+wall)/2),f+.004,wall-u-1.03,.007,wide,color)
        if(!inWell(d+2,2))b.box(stone,d+2,at(wall),f+.004,wide,.007,4-wide,color)
      }
      return
    }
    if(kind==='staves'){
      // Long slabs along the platform in two greys, each row half a step on.
      for(const [i,d] of marks(1.6).entries())for(let j=0;j<4;j++)
        if((i+j)%2)slab(d,from+(to-from)*(j+.5)/4,.58,1.76,(i+j)%4===1?color:tint(color,1.35).getHex())
      return
    }
    if(kind==='blocks'){
      // Dark rings of three by three 0.4 m slabs round a pale one, four to a
      // group. The corner of each that faces the middle of the group is pale.
      const size=.4,near=from+.15
      for(const g of marks(4))for(const o of [-1,1])for(const q of [-1,1]){
        const piece=(row:number,column:number,wide:number)=>{
          const l=g+o*row*size,v=near+(3.5+q*column)*size,w=wide*size/2-.004
          if(inWell(l,.2)||v+w>to)return
          const p=(i:number,k:number)=>b.coord(l+i*(size/2-.004),at(v+k*w),f+.008)
          b.quad(stone,p(-1,-1),p(1,-1),p(1,1),p(-1,1),color)
        }
        piece(3,2,3);piece(2,1,1);piece(2,3,1);piece(1,2.5,2)
      }
      return
    }
    if(kind==='checker'){
      // Chequered field of small slabs along the wall, broken at intervals.
      for(const d of marks(6))for(let i=0;i<9;i++)for(let j=0;j<3;j++)if((i+j)%2){
        const l=d-1.8+i*.4,u=to-.75-j*.4
        if(inWell(l,.3)||u<from)continue
        const p=(o:number,k:number)=>b.coord(l+o*.2,at(u+k*.2),f+.008)
        b.quad(stone,p(-1,-1),p(1,-1),p(1,1),p(-1,1),color)
      }
      return
    }
    if(kind==='rows'){
      // A row of four squares, black at the ends and straw in the middle,
      // then a thin black bar and two black squares apart, every 1.2 m.
      for(const [i,d] of marks(1.2).entries()){
        if(i%3===1){slab(d,middle,2.4,.12);continue}
        if(i%3===2){for(const o of [-.6,.6])slab(d,middle+o,.58,.58);continue}
        for(let j=0;j<4;j++)slab(d,middle-.9+j*.6,.58,.58,j%3?0xb9a566:color)
      }
      return
    }
    if(kind==='chevron'){
      // Two nested arrows across the platform, pointing at the wall.
      for(const d of marks(9,4.5))for(const [tip,reach] of [[to-.35,3.6],[to-1.45,2.3]] as const)for(const o of [-1,1]){
        const p=(l:number,u:number)=>b.coord(d+o*l,at(u),f+.012),deep=tip-from
        if(deep<.8)continue
        const [q,v]=[p(0,tip),p(.42,tip)],[g,h]=[p(reach,from),p(reach+.42,from)]
        if(o*Math.sign(at(1)-at(0))>0)b.quad(stone,q,g,h,v,color);else b.quad(stone,v,h,g,q,color)
      }
      return
    }
    if(kind==='line'){
      // One line of squares down the middle, a little to either side in turn.
      for(const [i,d] of marks(1.2).entries())slab(d,middle+(i%2?.12:-.12),.6,.6)
      return
    }
    for(const [i,d] of marks(kind==='squares'?1.8:1.5).entries()){
      const u=from+(to-from)*[.16,.62,.36,.84,.5][i%5]
      if(kind==='squares')b.box(stone,d,at(u),f+.004,.58,.007,.58,color)
      else if(kind==='long')b.box(stone,d,at(u),f+.004,.15,.007,1.18,color)
      else b.box(stone,d,at(u),f+.004,1.18,.007,.15,color)
    }
  }

  // Two escalators beside the wall and a stair next to them, all rising
  // through an opening in the ceiling. Rise and pitch are estimated.
  function descent(at:(u:number)=>number,width:number,start:number,e:number,shaft:number){
    const core=fit.core??fit.wall
    const along=(t:number)=>start+e*t,lane=(u:number)=>at(width-u)
    const up=rises(e),top=up?y:Math.min(y-.1,roof+1.5)
    for(const u of [.02,2.72]){
      if(u>1)b.box('paint',along((shaft+1.35)/2),lane(u),(roof+top)/2,.06,top-roof,shaft-1.35,white)
      b.box('light',along((shaft+1.35)/2),lane(u===.02?.1:2.6),roof+.62,.03,.07,shaft-1.5,0xf2f4f2)
    }
    if(!tall)b.box('paint',along(1.35),lane(1.37),(roof+top)/2,2.7,top-roof,.06,white)
    if(!up)b.box('light',along((shaft+1.35)/2),lane(1.37),top,2.7,.04,shaft-1.35,0xa3a6a8)
    const run=going,steps=Math.min(hall||up?climb:20,Math.floor(shaft/run))
    const slope=Math.atan(rise/run),length=Math.hypot(run,rise)*steps
    for(let i=0;i<steps;i++){
      const h=rise*(i+1),t=(i+.5)*run
      b.box('light',along(t),lane(2.08),f+h/2,1.14,h,run+.002,i%2?0x8b8a85:0x93928c)
      b.box('paint',along(t-.13),lane(2.08),f+h+.002,1.14,.012,.04,0x55585a)
      for(const u of [.42,1.08]){
        b.box('rubber',along(t),lane(u),f+h/2,.62,h,run+.002,0x24272a)
        b.box('steel',along(t-.13),lane(u),f+h,.6,.008,.03,0x777b7e)
      }
    }
    const rail=(u:number,color:number,key:string,deep:number,h:number)=>
      b.box(key,along(steps*run/2),lane(u),f+steps*rise/2+h,.06,deep,length,color,0,e*slope)
    for(const u of [.08,.75,1.42]){
      rail(u,0x8b9094,'steel',.26,.2)
      rail(u,0x2f7a62,'glass',.6,.62)
      rail(u,0x191c1e,'rubber',.08,.95)
      b.box('steel',along(-.4),lane(u),f+.45,.1,.9,.7,0x9a9ea1)
      b.box('rubber',along(-.45),lane(u),f+.94,.11,.09,.86,0x1b1e20)
      b.box('steel',along(-1.1),lane(u),f+.5,.13,1,.13,0xc3c7c9)
      b.box('light',along(-1.17),lane(u),f+.86,.08,.08,.02,u<1?0x3fae66:0xc64336)
    }
    rail(2.68,0x9da2a5,'steel',.05,.95);rail(2.68,0x9da2a5,'steel',.04,.5)
    b.box('steel',along(-.42),lane(.75),f+.008,1.3,.016,.8,0x7a7e80)
    b.sweep('bumps',Math.min(along(-1.75),along(-1.45)),Math.max(along(-1.75),along(-1.45)),[[lane(0.1),f+.013],[lane(2.65),f+.013]],tint(0xfff0dc,.9),.3)
    // The board hangs before the first step, or it would be in the way of heads.
    hang(along(-.35),lane(1.6),labels.exit,2.2,.4)
    // Cladding below the flight, following the slope of the steps.
    const foot=steps*run,peak=steps*rise
    for(const u of [-.01,2.75]){
      const p=(t:number,h:number)=>b.coord(along(t),lane(u),f+h)
      b.quad('paint',p(0,0),p(foot,0),p(foot,peak+.12),p(0,.12),tint(core,1.5))
      b.quad('steel',p(0,.12),p(foot,peak+.12),p(foot,peak+.2),p(0,.2),0xb4b8ba)
      if(shaft-foot>.05)b.quad('paint',p(foot,0),p(shaft,0),p(shaft,top-f),p(foot,top-f),tint(core,1.5))
      b.quad('base',p(0,0),p(shaft,0),p(shaft,fit.skirt),p(0,fit.skirt),0x2b2d30)
      for(let t=1.2;t<foot;t+=1.2)b.box('paint',along(t),lane(u),f+rise*t/run/2,.008,rise*t/run,.012,fit.joint??0x55575a)
    }
    // Panelled back of the shaft with the doors of a store room and a grille.
    b.box('paint',along(shaft),lane(1.37),(f+top)/2,2.7,top-f,.06,tint(core,1.62))
    const back=along(shaft)+e*.034,seam=fit.joint??0x55575a
    for(const u of [.5,2.24])b.box('paint',back,lane(u),(f+top)/2,.012,top-f,.008,seam)
    for(let h=fit.panel[1];h<top-f;h+=fit.panel[1])b.box('paint',back,lane(1.37),f+h,2.7,.012,.008,seam)
    b.box('base',back,lane(1.37),f+fit.skirt/2,2.7,fit.skirt,.02,0x2b2d30)
    b.box('steel',back,lane(1.37),f+1.07,1.7,2.14,.02,0x9a9fa2)
    for(const o of [-1,1]){
      b.box('paint',back+e*.012,lane(1.37+o*.4),f+1.05,.77,2.04,.02,0xc3c5c4)
      b.box('steel',back+e*.045,lane(1.37+o*.09),f+1.05,.03,.2,.05,0x6f7477)
    }
    for(let i=0;i<5;i++)b.box('steel',back+e*.012,lane(1.37),f+2.32+i*.06,1.1,.034,.02,0x8d9295)
  }

  /** The darker foot of the panels round a flight, laid over them. */
  function coreFoot(at:(u:number)=>number,width:number,start:number,e:number,shaft:number){
    if(!fit.coreDado)return
    const [h,color]=fit.coreDado,shade=tint(color,1.5),low=fit.skirt
    // The cladding rises with the steps from 0.12 m.
    const slope=.163/.3,near=(low-.12)/slope,full=(h-.12)/slope
    for(const [u,o] of [[-.01,-.006],[2.75,.006]]){
      const p=(t:number,v:number)=>b.coord(start+e*t,at(width-u-o),f+v)
      b.quad('paint',p(near,low),p(full,low),p(full,h),p(near,low),shade)
      b.quad('paint',p(full,low),p(shaft,low),p(shaft,h),p(full,h),shade)
    }
    const back=start+e*(shaft+.036)
    for(const u of [.26,2.48])b.box('paint',back,at(width-u),f+(low+h)/2,.5,h-low,.016,tint(color,1.62))
  }

  /** Coloured panel that wraps the corner behind a flight, on every side open to an aisle. */
  function exitCorner(at:(u:number)=>number,width:number,start:number,e:number,shaft:number){
    if(fit.exitCorner===undefined)return
    const low=f+fit.skirt,h=roof-low,back=start+e*shaft,color=tint(fit.exitCorner,1.5)
    for(const o of width<3?[-1,1]:[1]){
      const u=o>0?2.75:-.01
      b.box('paint',back-e*.42,at(width-u-o*.012),low+h/2,.024,h,.92,color)
      b.box('paint',back+e*.052,at(width-u+o*.21),low+h/2,.44,h,.024,color)
    }
  }

  /** The screen and direction sign of the track nearest to a platform edge. */
  function above(edge:number){
    const far=Math.abs(edge)>Math.abs(edge-gapAt(b.course,st.d))
    return far?{led:labels.farLed??labels.led,guide:labels.farPlatform??labels.platform}:{led:labels.led,guide:labels.platform}
  }

  /** Black sign case on two black hangers. */
  function hang(d:number,x:number,label:string,w:number,h:number){
    const level=f+2.62,lid=inTall(d)?y-.05:roof
    b.box('rubber',d,x,level,w+.06,h+.06,.13,0x202226)
    b.face(label,d-.069,x,level,w,h,0);b.face(label,d+.069,x,level,w,h,PI)
    for(const o of [-1,1])b.box('rubber',d,x+o*w*.36,(lid+level+h/2)/2,.045,lid-level-h/2+.05,.045,0x26282b)
  }

  function furniture(at:(u:number)=>number,x:number,s:number,well:number){
    const e=end,w=Math.abs(x-at(0)),{led,guide}=above(at(0))
    if(fit.wells){
      for(const d of marks(26,-6))hang(d,at(w*.42),led,2.1,.59)
      for(const d of marks(26,7))hang(d,at(w*.42),guide,2.3,.46)
      if(fit.pairs)return
      for(const d of marks(13,3))if(!inWell(d,2.5)){
        if(fit.cubes)for(const o of [-1.7,-.85,0,.85,1.7])cube(d+o,x-s*.42)
        else stool(d,x-s*.36)
      }
      return
    }
    hang(mid-e*3.1,at(w*.52),led,2.1,.59)
    hang(mid+e*7.4,at(w*.5),led,2.1,.59)
    hang(mid-e*9.8,at(w*.5),guide,2.3,.46)
    for(const d of [-13.2,-7.1,2.3,7]){
      const q=mid+e*d
      if((well-q)*e<2.4)continue
      stool(q,x-s*.36)
    }
    if(fit.purifier)for(const d of [-11.3,-2.3])purifier(b,mid+e*d,x,-s,f)
    if(fit.cabinetBench){
      // Gochon: photo 524.
      const d=mid-e*2.4,q=x-s*.36
      b.box('base',d,x-s*.33,f+.88,.6,1.68,.78,0x2f3235);b.box('base',d,x-s*.33,f+.03,.52,.06,.7,0x17181a)
      b.box('light',d,x-s*.635,f+1.42,.012,.34,.46,0x55606a);b.box('base',d,x-s*.635,f+.62,.012,.6,.56,0x1d2022)
      b.box('steel',d-e*1.45,q,f+.24,.5,.48,.62,0xb9b7b0)
      for(const o of [-.17,-.06,.05,.16])b.box('steel',d-e*2.7,q+o,f+.42,.07,.05,1.9,0xc2c4c5)
      b.box('steel',d-e*3.6,q,f+.2,.44,.4,.06,0xa8abad)
    }
  }

  /** Timber seat between two black end blocks, with thin steel dividers. */
  function stool(d:number,x:number){
    if(fit.plateBench)return
    // A seat photographed on one side is not repeated on the other.
    const seen=st.layout==='side'?platformDetails(b.course.line.code,st.stop.code,x<0?dir:-dir).bench:undefined
    if(fit.forest&&seen===undefined)return
    const [wood,frame]=fit.bench?[seen??fit.bench[0],fit.bench[1]]:[tint(0xa87443,.9),0x26282c]
    for(const o of [-1,1])b.box(fit.bench?'paint':'rubber',d+o*.86,x,f+.23,.47,.46,.09,frame)
    b.box('paint',d,x,f+.435,.44,.05,1.64,wood)
    b.box(fit.bench?'paint':'rubber',d,x,f+.18,.3,.06,1.64,frame)
    if(fit.bench)return b.face('shadow',d,x,f+.026,.9,2.2,0,0xffffff,-HALF)
    for(const o of [-.29,.29])for(const k of [-1,1])b.box('steel',d+o,x+k*.12,f+.5,.02,.1,.02,0xc3c6c7)
    b.face('shadow',d,x,f+.026,.9,2.2,0,0xffffff,-HALF)
  }

  /** Concrete or steel column with a dark plinth and the station plate. */
  function column(d:number,x:number,i:number,face=0,near=false){
    const {r,base,style,exit,bare,ring,other}=fit.columns!,h=hall?2.95:roof-f
    if(hall)b.pole('steel',d,x,f+h,r+.13,.15,0xb4b8ba)
    const color=near&&exit!==undefined?exit:i%2&&other!==undefined?other:fit.columns!.color
    const shaft=(key:string,y:number,extra:number,h:number,color:Parameters<typeof tint>[0])=>fit.columns!.square?
      b.box(key,d,x,y,(r+extra)*2,h,(r+extra)*2,color):b.pole(key,d,x,y,r+extra,h,color)
    shaft(style==='clay'?'post-clay':'paint',f+h/2,0,h,style==='clay'?0xffffff:tint(color,1.8))
    shaft('base',f+.07,.012,.14,base??0x303337)
    if(fit.columns!.disc!==undefined)b.pole('granite',d,x,f+.005,r*1.62,.01,fit.columns!.disc)
    // Columns in the colour of the stairs are plain.
    if(ring&&color!==exit)shaft('paint',f+ring[0],.008,ring[1],tint(ring[2],1.8))
    const seat=fit.columns!.seat
    if(seat!==undefined){
      b.pole('paint',d,x,f+.2,r+.1,.4,tint(0x6d5c4b,.9))
      b.pole('paint',d,x,f+.43,r+.52,.07,seat);b.pole('paint',d,x,f+.76,r+.07,.17,seat)
    }
    b.face('shadow',d,x,f+.027,r*4,r*4,0,0xffffff,-HALF)
    if(style==='steel'){
      // Brushed casing below a louvred grille.
      b.pole('steel',d,x,f+.98,r+.03,1.7,0xc4c8ca)
      for(let k=0;k<9;k++)b.pole('steel',d,x,f+1.9+k*.09,r+.02,.035,0x8d9295)
      b.pole('steel',d,x,f+2.75,r+.05,.09,0xc9cccd)
    }else if(near&&fit.columns!.mosaic){
      // Glazed mosaic of 3 cm tiles, dark at the foot and paler towards the
      // ceiling with single tiles in other shades. Commons photograph 673 of
      // Chowol shows the run of the colours. The places are not surveyed.
      // The flat sides must clear the round shaft inside them.
      const n=16,q=(r+.006)/Math.cos(PI/n),chord=2*q*Math.sin(PI/n),low=f+.14,rows=20,tall=(roof-low)/rows
      const p=(k:number,y:number,o=0)=>{
        const e=Math.floor(k),u=k-e,at=(m:number)=>[Math.sin(m*2*PI/n)*(q+o),Math.cos(m*2*PI/n)*(q+o)]
        const [v,w]=at(e),[g,h]=at(e+1)
        return b.coord(d+v+(g-v)*u,x+w+(h-w)*u,y)
      }
      const pale=new Color(0xa3b0a8),dark=new Color(color)
      const shade=(t:number)=>tint(dark.clone().lerp(pale,Math.max(0,t-.3)/.7),1.5)
      for(let k=0;k<n;k++)for(let j=0;j<rows;j++)
        b.quad('wall-square',p(k,low+j*tall),p(k+1,low+j*tall),p(k+1,low+(j+1)*tall),p(k,low+(j+1)*tall),shade((j+.5)/rows),chord/2)
      const size=1/8,rng=random(673)
      for(let i=0;i<640;i++){
        // Most of the odd tiles lie in the middle of the shaft.
        const t=.28+.68*(rng()+rng())/2,k=Math.floor(rng()*n*8)*size,y=low+Math.floor(t*(roof-low)/(chord*size))*chord*size
        const c=rng()<.5?tint(dark,rng()<.4?.6:1.7):tint(pale,1.2)
        b.quad('paint',p(k+.012,y+.003,.003),p(k+size-.012,y+.003,.003),p(k+size-.012,y+chord*size-.003,.003),p(k+.012,y+chord*size-.003,.003),c)
      }
      b.pole('steel',d,x,f+.08,r+.03,.16,0x9da1a2)
      b.pole('paint',d,x,roof-.05,r+.42,.1,tint(pale,1.2))
      b.pole('granite',d,x,f+.006,r+.3,.012,0x6a6b6c)
    }else if(style==='fluted'){
      // Narrow upright grooves all round the shaft, with no level joints.
      const n=Math.round(2*PI*r/.13),q=r+.004,half=.009/q
      const p=(t:number,y:number)=>b.coord(d+Math.sin(t)*q,x+Math.cos(t)*q,y)
      for(let k=0;k<n;k++){
        const t=2*PI*k/n
        b.quad('paint',p(t-half,f+.14),p(t+half,f+.14),p(t+half,f+h),p(t-half,f+h),tint(color,1.38))
      }
    }else if(style==='rings'){
      for(const k of [.9,1.8,2.7])b.pole('base',d,x,f+k,r+.004,.012,0x6c7073)
    }else if(style==='clay'){
      // Narrow stainless bands divide the tiled shaft.
      for(const k of [.86,1.72,2.58])b.pole('steel',d,x,f+k,r+.012,.05,0xb9bdbf)
    }else if(style==='tiled'){
      // The glazed wall tiles run round the shaft, some courses in colour.
      const glaze=(lo:number,hi:number,q:number,c:number)=>{
        const n=fit.columns!.square?4:16,o=n===4?.5:0,e=q/Math.cos(PI/n)
        const p=(k:number,y:number)=>b.coord(d+Math.sin((k+o)*2*PI/n)*e,x+Math.cos((k+o)*2*PI/n)*e,y)
        for(let k=0;k<n;k++)b.quad('wall-square',p(k,lo),p(k+1,lo),p(k+1,hi),p(k,hi),tint(c,1.5),finishPitch['wall-square'])
      }
      glaze(f+.14,roof,r+.01,color)
      for(const [y,tall,c] of fit.columns!.hoops??[])glaze(f+y-tall/2,f+y+tall/2,r+.018,c)
    }else for(const k of [1.42,2.84])if(k<h)b.pole('base',d,x,f+k,r+.003,.008,0x7f8386)
    if(fit.columns!.slats){
      const [mid,tall,colors]=fit.columns!.slats,n=Math.round(r*PI/.13),q=r+.012,half=.26*PI/n
      const p=(t:number,y:number)=>b.coord(d+Math.sin(t)*q,x+Math.cos(t)*q,y)
      for(let k=0;k<n;k++){
        const t=2*PI*k/n
        b.quad('paint',p(t-half*2,f+mid-tall/2),p(t+half*2,f+mid-tall/2),p(t+half*2,f+mid+tall/2),p(t-half*2,f+mid+tall/2),tint(colors[Math.floor(i/4)%colors.length],1.5))
      }
    }
    if(i%2||bare)return
    for(const o of face?[-face]:[-1,1]){
      const q=x+o*(r+(style==='steel'?.06:.03))
      const plate=labels.column,face=o===-st.side?labels.pole:labels.farPole
      if(plate&&!fit.columns!.square){
        // The plate follows the curve of the shaft.
        const h=Math.min(1.7,(r+.02)*wrapAngle*plate.height/plate.width)
        b.wrap('steel',d,x,f+1.62,r+.014,h+.04,o*HALF,0x6d7275)
        b.wrap(face,d,x,f+1.62,r+.02,h,o*HALF)
        continue
      }
      b.box('paint',d,q,f+1.6,.05,.9,.68,0x343b43)
      b.face(face,d,q+o*.028,f+1.6,.66,.88,o*HALF)
    }
  }

  /** Stone cube with a timber lid. */
  function cube(d:number,x:number){
    b.box('paint',d,x,f+.2,.46,.4,.46,tint(0xb9b9b5,1.32))
    b.box('paint',d,x,f+.425,.48,.05,.48,tint(0x8a4f35,.9))
  }

  /** Upright name plate. Its arrow follows the train on the side it faces. */
  function plate(d:number,x:number,s:number){
    b.box('steel',d,x+s*.025,f+1.62,.05,1.26,.94,0xb4b8ba)
    b.face(s===-st.side?labels.pole:labels.farPole,d,x+s*.056,f+1.62,.88,1.2,s*HALF)
  }

  /** Airport railway: name boards, notice cases and call points on the wall. */
  function airport(x:number,s:number){
    const plaque=labels.plaque,w=plaque?.width??1.6,h=plaque?.height??.8
    // Full-height glass panels fill the wall from the skirting to the ceiling.
    const level=h>2?f+(fit.skirt+fit.roof)/2:fit.form==='arch'?f+1.9:f+(fit.level??1.62)+(plaque?.lift??0)
    if(fit.wave)migeumWave(b,x,s,f,a,z,d=>inWell(d,-1.4))
    if(fit.arcs)for(const d of marks(16,8*dir))suseoBay(b,d,x,s,f,a,z)
    if(fit.steps)for(const [i,d] of marks(16,8*dir).entries())seohyeonBay(b,d,x,s,f,i%2>0,a,z)
    for(const d of marks(16,8*dir)){
      if(inWell(d,w/2+.3))continue
      if(fit.flare!==undefined){
        const p=(q:number,h:number)=>b.coord(d+q,x+s*.016,h)
        b.box(stone,d,x+s*.008,(f+roof)/2,.014,roof-f,.96,fit.flare)
        for(const o of [-1,1])b.quad(stone,p(o*.48,roof-.62),p(o*.48,roof),p(o*1.2,roof),p(o*1.2,roof-.02),fit.flare)
      }
      if(fit.stems)for(const o of [-1,1])b.box('rubber',d+o*1.2,x+s*.012,(f+.1+level-.18)/2,.024,level-.28-f,.06,0x1d1f22)
      if(fit.tab)b.box('paint',d,x+s*.008,level,.014,fit.tab[1],fit.tab[0],tint(fit.tab[2],1.5))
      if(!fit.upright&&fit.form!=='arch'&&(!plaque||plaque.edge!==undefined))b.box('paint',d,x+s*.03,level,.05,h+.03,w+.03,0x3a4148)
      if(fit.upright){
        plate(d,x,s)
      }else b.face(labels.nameFor(s<0),d,x+s*.066,level,w,h,s*HALF)
      if(fit.arches!==undefined){
        const p=(t:number,k:number)=>b.coord(d-Math.cos(t*PI)*(2.35+k),x+s*.03,f+1.5+Math.sin(t*PI)*(1.02+k))
        for(let i=0;i<12;i++){
          b.quad('paint',p(i/12,0),p((i+1)/12,0),p((i+1)/12,.22),p(i/12,.22),i%2?fit.arches:tint(fit.arches,.86))
        }
        for(const o of [-1,1])b.box('paint',d+o*2.46,x+s*.015,(f+1.5+fit.skirt+f)/2,.03,1.5-fit.skirt,.22,fit.arches)
      }
      if(fit.pairs)for(const o of [-1.2,1.2]){
        if(inWell(d+o,1.2))continue
        stool(d+o,x+s*.4)
        if(fit.pairs==='back')b.box('paint',d+o,x+s*.05,f+.86,.045,.16,1.72,fit.bench?.[0]??0x9a5a34)
      }
    }
    for(const [k,d] of marks(16,0).entries()){
      if(inWell(d,1.4))continue
      if(fit.shops){
        if(k%2)notices(d,x,s);else if(!inWell(d,2.2))machines(d,x,s)
        continue
      }
      if(fit.forest){forestBay(b,d,x,s,f,k%2?1:-1);continue}
      if(k%2&&fit.cabinet!==undefined){
        b.box('paint',d,x+s*.05,f+.95,.1,1.5,1.1,fit.cabinet)
        for(const o of [-.27,.27])b.box('steel',d+o,x+s*.104,f+.95,.008,.16,.03,0x3b3d40)
        // Yellow way-out panel beside the cabinet.
        b.box('paint',d+1.5,x+s*.03,f+1.25,.05,2.1,.9,0xf0bd16)
      }else if(k%2){
        b.box('light',d,x+s*.05,f+1.2,.08,1.5,1.1,0xaeb6ba)
        b.box('steel',d,x+s*.03,f+1.2,.05,1.62,1.22,0x4b4f53)
      }else{
        b.box('steel',d-.5,x+s*.03,f+.95,.05,1.2,.8,0xb9bcbd)
        b.box('steel',d+.5,x+s*.03,f+.95,.05,1.2,.8,0xb9bcbd)
        // Emergency telephone sign: a white handset on a red plate.
        b.box('paint',d+1.2,x+s*.02,f+2,.03,.28,.28,0xb5332c)
        b.box('paint',d+1.2,x+s*.04,f+2.03,.01,.04,.15,0xf1efec)
        for(const o of [-.06,.06])b.box('paint',d+1.2+o,x+s*.04,f+2,.01,.08,.04,0xf1efec)
      }
    }
  }

  /** Dark frame with four sheets of paper behind glass. */
  function notices(d:number,x:number,s:number){
    b.box('paint',d,x+s*.03,f+1.42,.06,1.12,3.1,0x3c4146)
    for(const [i,color] of [0xdfe3e4,0xd2dbe2,0xe6e0cf,0xdde4e0].entries())b.box('paint',d+(i-1.5)*.73,x+s*.063,f+1.38,.008,.92,.68,color)
  }

  /** Two drinks machines and a plain cabinet, 0.75 m deep, on the wall. */
  function machines(d:number,x:number,s:number){
    for(const [i,color] of [0xdcdedd,0x5e666c,0xd9d2a8].entries()){
      const q=d+(i-1)*1.04,front=x+s*.76
      b.box('paint',q,x+s*.39,f+.94,.74,1.84,.98,color)
      b.box('base',q,x+s*.37,f+.04,.68,.08,.94,0x26282a)
      if(i===2){
        // Trolley store: a printed panel above a plain door.
        b.box('paint',q,front,f+1.34,.012,.62,.84,0x93a3b2)
        b.box('steel',q-.38,front,f+.8,.02,.2,.03,0x55595c)
        continue
      }
      b.box('rubber',q-.1,front,f+1.2,.012,1.02,.68,0x1b2126)
      for(let row=0;row<4;row++){
        b.box('light',q-.1,front+s*.008,f+.8+row*.25,.012,.018,.66,0xe8edf0)
        for(let k=0;k<5;k++)b.box('paint',q-.1+(k-2)*.126,front+s*.01,f+.9+row*.25,.012,.15,.07,
          [0xb03b32,0x2f6e9c,0xd6b13c,0x3b8a57,0xe3e3de,0x7a4a33][(k*2+row*3+i)%6])
      }
      b.box('steel',q+.37,front,f+1.16,.014,.4,.14,0x9a9fa3)
      b.box('rubber',q-.1,front,f+.42,.014,.2,.6,0x1b1d1f)
    }
    b.face('shadow',d,x+s*.5,f+.026,1.7,3.6,0,0xffffff,-HALF)
  }

  /** Island platform with central columns, stairs and two rows of light. */
  function isle(left:number,right:number){
    const centre=(left+right)/2,half=(right-left)/2,span=half-1.02
    const slab=(lo:number,hi:number,from:number,to:number)=>b.sweep('light',from,to,
      [[centre+lo,roof,1.02],[centre+(lo+hi)/2,roof,.92],[centre+hi,roof,1.02]],tint(fit.ceiling,.78),1,.8,undefined,
      d=>.96-.05*Math.cos((d-mid)*PI/1.6))
    if(hall)terminalHall({b,st,aprons,labels,a,z,f,gap:left+right},roof,
      flights.map(([q,e,l])=>[(q+e*1.35-mid)*dir,(q+e*l-mid)*dir].sort((p,o)=>p-o) as [number,number]),centre)
    else{
      slab(-span,-1.5,a,z);slab(1.5,span,a,z)
      let from=a
      for(const [q,e,l] of flights.toSorted((p,o)=>p[0]-o[0])){
        const [lo,hi]=[q+e*1.35,q+e*l].sort((p,o)=>p-o)
        slab(-1.5,1.5,from,lo);from=hi
      }
      slab(-1.5,1.5,from,z)
      for(const d of marks(1.35))if(!inWell(d,-1.3))b.box('light',d,centre,roof-.004,span*2,.008,.012,tint(fit.ceiling,.5))
      crossings(u=>centre+u,-span,span,d=>inWell(d,.3))
    }
    for(const s of [-1,1]){
      const at=(u:number)=>centre+s*(half-u)
      if(fit.border)b.sweep('light',a,z,[[at(fit.border[0]),roof-.006],[at(fit.border[1]),roof-.006]],tint(fit.border[2],.9))
      for(const [row,kind,pitch] of fit.lights)for(const d of marks(pitch,pitch/2)){
        // Rows counted from the back wall belong to side platforms only.
        if(row<0||row>=half-1.5&&inWell(d,-1)||open(d,.2))continue
        if(kind==='spot'){
          b.pole('steel',d,at(row),roof+.02,.15,.08,0x8f9395)
          b.pole('lamp',d,at(row),roof-.03,.115,.02,0xfffaf0)
          continue
        }
        const [w,l]=kind==='panel'?[.58,.58]:kind==='cross'?[1.3,.3]:[.24,1.2]
        b.box('light',d,at(row),roof-.008,w+.06,.02,l+.06,0x9fa3a5)
        b.box('strip',d,at(row),roof-.02,w,.014,l,0xfafcfa)
      }
      const u=fit.arcade?1.5:fit.columns!.twin!==undefined?1.6:2.2
      for(const d of marks(26,-6))if(!open(d))hang(d,at(u),above(at(0)).led,2.1,.59)
      for(const d of marks(26,7))if(!open(d))hang(d,at(u),above(at(0)).guide,2.3,.46)
    }
    const twin=fit.columns!.twin
    if(twin!==undefined){
      for(const [i,d] of marks(fit.columns!.pitch,fit.columns!.pitch/2).entries())for(const s of [-1,1])
        column(d,centre+s*twin,i,0,inWell(d,2))
      for(const d of marks(4.8,1))if(!inWell(d,2.6))stool(d,centre)
    }else for(const [i,d] of marks(fit.columns!.pitch,fit.columns!.pitch/2).entries()){
      if(inWell(d,fit.columns!.r+.5)||fit.arcade&&Math.abs(d-mid)<12.6)continue
      column(d,centre,i,0,inWell(d,fit.columns!.pitch+1.2))
      if(fit.columns!.other!==undefined){
        const o=d+fit.columns!.pitch/2
        if(o<z-2&&!inWell(o,1.3))stool(o,centre)
        continue
      }
      if(fit.plinth!==undefined)b.box(stone,d,centre,f+.006,2.9,.009,2.9,fit.plinth)
      if(i%2===0&&fit.columns!.seat===undefined)for(const o of [-1,1])for(const k of [-.36,.36])
        if(!inWell(d+o*(fit.columns!.r+1.2),.6))cube(d+o*(fit.columns!.r+1.1),centre+k)
    }
    if(fit.machine){
      // Digital Media City: photo 24642. No maker's mark is copied.
      const c=marks(fit.columns!.pitch,fit.columns!.pitch/2).find((d,i)=>i%2>0&&d>mid-2*fit.columns!.pitch&&!inWell(d,4))
      if(c!==undefined){
        const d=c+fit.columns!.r+.75
        b.box('paint',d,centre,f+.93,.8,1.82,1.12,0xa8232a)
        for(const o of [-1,1]){
          b.box('light',d-.14,centre+o*.405,f+1.28,.012,.92,.7,0xdfe6e4)
          for(let i=0;i<3;i++)b.box('base',d-.14,centre+o*.413,f+.98+.29*i,.012,.13,.64,[0x9c4a3f,0x4a7f9c,0xb98f3e][i])
          b.box('rubber',d-.1,centre+o*.405,f+.4,.012,.2,.62,0x22262a)
        }
      }
    }
    if(fit.arcade)for(const s of [-1,1])arcade(centre,s)
    if(fit.smoke)for(const [well,e] of flights)smokeGlass(b,well-e*2.3,u=>centre+u,-half+1.1,half-1.1,roof)
    // The flights rise beside each other in the middle of the island.
    for(const flight of flights)for(const draw of [descent,coreFoot,exitCorner])draw(u=>centre-1.37+u,2.74,...flight)
    // Islands have no wall behind them. The plates hang on the stair panels.
    if(fit.upright)for(const [q,e,l] of flights)for(const o of [-1,1])plate(q+e*Math.min(l-.8,5.3),centre+o*1.385,o)
    inlay(u=>centre+u,2*half,-half+1.9,half-1.9)
    // Incheon, photograph 383: a dark course follows the side of the stair.
    if(fit.inlay?.[0]==='lines')for(const [q,e,l] of flights)for(const s of [-1,1])
      b.box(stone,q+e*l/2,centre+s*1.86,f+.004,.1,.007,l+.96,fit.inlay[1])
    for(const d of [a+.2,z-.2])b.box('paint',d,centre,(f+y)/2,2*half-.4,y-f,.05,tint(fit.wall,1.32))
  }

  /** Grey brick wall with six arches trimmed in red brick, a carved stone panel
   * on every pier and a bench behind it. Incheon, Naver 220645849211 and
   * Commons Q497898. Openings 1.9 m wide are estimated from the doors. */
  function arcade(centre:number,s:number){
    const x=centre+s*1.76,deep=.42,open=.95,spring=1.72,pitch=3.8,top=roof
    const grey=0x8a888d,red=0xa8573c
    const at=(d:number,u:number,h:number)=>b.coord(d,x+u,f+h)
    const pier=(d:number)=>{
      const l=pitch-open*2
      for(const o of [-1,1]){
        const u=o*deep/2
        b.quad('wall-brick',at(d-l/2,u,0),at(d-l/2,u,spring),at(d+l/2,u,spring),at(d+l/2,u,0),grey,finishPitch['wall-brick'])
      }
      // Carved panel in a red frame towards the doors.
      const u=x+s*deep/2
      b.box('wall-brick',d,u,f+1.32,.05,1.34,1.02,red)
      b.box('granite',d,u+s*.022,f+1.32,.03,1.2,.88,0x46464a)
      for(let k=0;k<6;k++)b.box('granite',d,u+s*.038,f+.86+k*.185,.012,.035,.8,0x5f5f63)
      stool(d,x-s*.44)
      for(const o of [-1,1])b.box('wall-brick',d+o*(l/2-.12),x,f+spring/2,deep+.04,spring,.24,red)
    }
    for(let i=0;i<=6;i++)pier(mid+(i-3)*pitch)
    for(let i=0;i<6;i++){
      const d=mid+(i-2.5)*pitch,n=12
      const arc=(k:number,q:number)=>[d-Math.cos(k*PI/n)*q,spring+Math.sin(k*PI/n)*q] as const
      for(const o of [-1,1]){
        const u=o*deep/2,edge=o*(deep/2+.02)
        for(let k=0;k<n;k++){
          const [g,h]=arc(k,open),[m,v]=arc(k+1,open)
          b.quad('wall-brick',at(g,u,h),at(g,u,top-f),at(m,u,top-f),at(m,u,v),grey,finishPitch['wall-brick'])
          const [q,w]=arc(k,open+.24),[e,j]=arc(k+1,open+.24)
          b.quad('wall-brick',at(g,edge,h),at(q,edge,w),at(e,edge,j),at(m,edge,v),red,finishPitch['wall-brick'])
        }
        // Brickwork over the piers.
        for(const [q,e] of [[d-pitch/2,d-open],[d+open,d+pitch/2]])
          b.quad('wall-brick',at(q,u,spring),at(q,u,top-f),at(e,u,top-f),at(e,u,spring),grey,finishPitch['wall-brick'])
      }
      for(let k=0;k<n;k++){
        const [g,h]=arc(k,open),[m,v]=arc(k+1,open)
        b.quad('wall-brick',at(g,-deep/2-.02,h),at(g,deep/2+.02,h),at(m,deep/2+.02,v),at(m,-deep/2-.02,v),red,finishPitch['wall-brick'])
      }
    }
    // Plain ends of the wall.
    for(const o of [-1,1]){
      const d=mid+o*(3*pitch+pitch/2-open)
      b.box('wall-brick',d,x,(f+top)/2,deep+.02,top-f,.06,grey)
      b.box('wall-brick',mid+o*(3*pitch+(pitch/2-open)/2),x,(f+spring+top)/2,deep,top-f-spring,pitch/2-open,grey)
    }
  }

  // An island with a raised, wavy light well between two low ceilings.
  function middle(centre:number,width:number){
    const half=width/2,lip=1.02,high=roof+.42
    const wave=(d:number)=>half*.4+half*.13*Math.cos((d-mid)*PI/9.3)
    const shade=(d:number)=>.96-.05*Math.cos((d-mid)*PI/1.6)
    for(const s of [-1,1]){
      const n=48
      for(let i=0;i<n;i++){
        const [p,q]=[a+(z-a)*i/n,a+(z-a)*(i+1)/n]
        const v=(d:number,x:number,h:number)=>b.coord(d,centre+s*x,h)
        b.quad('light',v(p,half-lip,roof),v(q,half-lip,roof),v(q,wave(q),roof),v(p,wave(p),roof),tint(fit.ceiling,.76*shade((p+q)/2)))
        b.quad('strip',v(p,wave(p),roof),v(q,wave(q),roof),v(q,wave(q)-.02,roof+.16),v(p,wave(p)-.02,roof+.16),0xf4f6f4)
        b.quad('light',v(p,wave(p)-.02,roof+.16),v(q,wave(q)-.02,roof+.16),v(q,wave(q)-.5,high),v(p,wave(p)-.5,high),tint(fit.ceiling,1.02))
        b.quad('light',v(p,wave(p)-.5,high),v(q,wave(q)-.5,high),v(q,0,high),v(p,0,high),tint(fit.ceiling,.8))
      }
      for(const d of marks(3.1,1.55))b.box('strip',d,centre+s*(half-1.75),roof-.016,.3,.014,1.16,0xfafcfa)
    }
    // Suspended oval over the middle bench.
    for(let i=0;i<28;i++){
      const g=(k:number,r:number)=>b.coord(mid+2.9*r*Math.cos(k*PI/14),centre+1.15*r*Math.sin(k*PI/14),roof+.2)
      b.quad('strip',g(i,1),g(i+1,1),g(i+1,.9),g(i,.9),0xf8f4e8)
      b.quad('light',g(i,.9),g(i+1,.9),g(i+1,.3),g(i,.3),tint(fit.ceiling,.92))
    }
    for(const e of [-1,1]){
      // Charcoal totems with a name board on both faces.
      const d=mid+e*6.2
      b.box('paint',d,centre,f+1.3,.42,2.6,1.5,0x4b4e54)
      for(let i=0;i<14;i++)b.box('rubber',d,centre,f+.5+i*.06,.43,.02,1.42,0x2f3236)
      for(const o of [-1,1]){
        b.box('light',d,centre+o*.215,f+1.86,.02,.7,1.4,0x33363a)
        b.face(labels.nameFor(o>0),d,centre+o*.235,f+1.86,1.34,.66,o*HALF)
      }
      b.face('shadow',d,centre,f+.026,1.4,2.4,0,0xffffff,-HALF)
      for(const o of [-1,1])hang(mid+e*3,centre+o*1.6,above(centre+o*half).led,1.9,.53)
      stool(mid+e*1.3,centre+.42);stool(mid+e*1.3,centre-.42)
      // Fare gates across the end of the platform, then a glazed screen.
      const g=mid+e*(st.half-3.4),span=width-2.7
      for(let i=0;i<5;i++){
        const x=centre+(i-2)*span/5
        b.box('steel',g,x,f+.5,.2,1,1.3,0xb7bbbd)
        b.box('rubber',g,x,f+1.02,.21,.05,1.32,0x26292c)
        b.box('light',g-e*.67,x,f+.82,.1,.1,.02,i%2?0x3fae66:0xc64336)
        if(i<4)b.box('rubber',g,x+span/10,f+.72,span/5-.5,.12,.08,0x2b2e31)
      }
      const w=mid+e*(st.half-.35)
      for(let i=0;i<=5;i++)b.box('steel',w,centre+(i/5-.5)*(width-.8),f+1.32,.07,2.64,.09,0xb4b8ba)
      b.box('glass',w,centre,f+1.3,width-.9,2.5,.02,0xb4cbc8)
      b.box('steel',w,centre,f+2.6,width-.8,.12,.1,0xb4b8ba)
      b.box('paint',w,centre,f+1.06,width-.9,.09,.03,0xb89b35)
      b.box('paint',w,centre,(f+2.66+roof)/2,width-.8,roof-f-2.6,.08,tint(fit.wall,1.68))
      b.box('paint',w+e*.25,centre,(f+roof)/2,width-.5,roof-f,.04,tint(fit.wall,1.32))
      b.box('rubber',w+e*.2,centre,f+1.15,2.1,2.3,.04,0x2b2e31)
      hang(mid+e*(st.half-1.3),centre,labels.exit,2.2,.4)
      // One guide strip runs across from door to door outside the totem and
      // meets another from the fare gates. Photos 6363, 19298 and 30561.
      const cross=cars.flatMap(car=>train.doors.map(off=>car-off)).reduce((p,q)=>Math.abs(q-mid-e*8.6)<Math.abs(p-mid-e*8.6)?q:p)
      const last=mid+e*(st.half-1),pad=tint(0xfff0dc,.9)
      b.sweep('ribs',cross-.15,cross+.15,[[centre-half+.82,f+.012],[centre+half-.82,f+.012]],pad,.29)
      b.sweep('ribs',Math.min(cross+e*.3,last),Math.max(cross+e*.3,last),[[centre-.15,f+.012],[centre+.15,f+.012]],pad,.29)
      b.sweep('bumps',cross-.3,cross+.3,[[centre-.3,f+.013],[centre+.3,f+.013]],pad,.3)
    }
    inlay(u=>centre+u,width,-half+2,half-2)
  }
}
