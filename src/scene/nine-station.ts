import type {Platform} from '../course.ts'
import {HALF,PI,tint,wrapAngle,type Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {platformDetails} from './platform-details.ts'
import {stationSurvey} from './station-survey.ts'
import type {signs} from './signs.ts'
import {carCentres,chains} from './spare-cars.ts'
import {drawHall,nineHall} from './nine-hall.ts'
import {flight,hallRise,planHall,type Hall} from './concourse.ts'
import type {Finish} from './platform-finish.ts'
import {coveAt,coveCeiling,coveHalf,coveSpan,coveTop,ovalAt,ovalCeiling,stairPiers} from './nine-oval.ts'
import {liftBlock,machines,safetyZone} from './stations/nine-machines.ts'

type Signs=ReturnType<typeof signs>

/** Panelled walls and columns of the ticket halls: photos 32435, 30256 and 30229. The radius is estimated. */
export const nineFinish:Finish={wall:'panel',posts:'all',clad:'panel',radius:.72,guide:true,wood:false,cabinet:false,ceiling:0xe4e4e0}
// Escalators at 905 and 932 as well: photos 26005 and 30187.
const moves=(code:number)=>code===905||code===926||code===928||code===929||code===932||code>=934
/** Centre and width of the flights over one platform. */
function accessOf(code:number,{left,right,fence}:Apron,paired:boolean):[number,number]{
  const island=paired||fence===0,moving=moves(code)
  return [island?(left+right)/2:fence>0?right-1.27:left+1.27,island?moving?2.64:2.24:moving?2.26:1.94]
}
const pairs=(st:Platform)=>st.siding==='outer'||st.siding==='inner'
/** The flights leading ahead go on to a ticket hall. Those behind end under
 * their lid as before. */
export const nineConcourse=(st:Platform,aprons:Apron[],f:number,y:number,wall:number,farWall:number)=>{
  const hall=planHall(st,f,y,wall,farWall,aprons.map(p=>flight(st.d+14,...accessOf(Number(st.stop.code),p,pairs(st)),y-f)))
  hall.tall=hallRise('K9',st.stop.code)
  return hall
}

// Yeouido and Saetgang have a broad, ribbed light box and recessed pairs
// above the doors. Bongeunsa uses a narrow strip and Seokchon square lights.
// Dimensions and spacing are estimates from platform views, not surveys.
export function nineStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,
  a:number,z:number,f:number,y:number,wall:number,farWall:number,above?:Hall){
  const code=Number(st.stop.code),first=code<=925,third=code>=931
  const roof=f+3.25,mid=st.d,train=b.course.line.train
  const cars=carCentres(b.course,st)
  const paired=pairs(st)
  // Platform photographs in docs/photo-audit/airport.md. Keep phase
  // defaults where a feature is hidden, e.g. by a train or the crowd.
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  // The local track frame exchanges the two side platforms on reversal.
  // A shared island only receives observations of its common structure.
  const split=st.layout==='side'&&st.side<0&&(!st.siding||st.siding==='through'||st.siding==='bypass')
  const detail=(side:number)=>platformDetails(b.course.line.code,st.stop.code,split?side*b.course.dir:0)
  const finish=survey.tile??(code===915?0xf0efeb:first?0xf4ecdf:0xfafcfa)
  // Straight-down ceiling light needs less lift on upright faces.
  const lift=1.25,wallPaint=tint(finish,lift)
  /** Seokchon Gobun has a raised oval in the ceiling around its middle column. */
  const oval=(d:number,margin=0)=>code===932&&ovalAt(d-mid,-margin)>0
  // Square panels in pairs over every doorway, by the distance of each from
  // its middle: photos 5124, 30190, 5123, 33782, 5120, 5197, 33938, 5117 and
  // 33773. Seokchon and Hanseong Baekje have single ones: 33786 and 33779.
  const doorPair=({931:.66,932:.6,934:.37,936:.72,938:.55} as Record<number,number>)[code]
  const pitches=(pitch:number,offset=0)=>{
    const ds:number[]=[]
    for(let d=mid+offset+Math.ceil((a+.5-mid-offset)/pitch)*pitch;d<z-.5;d+=pitch)ds.push(d)
    return ds
  }

  // The track box continues above the passenger-side suspended ceiling.
  const halls=aprons.map(p=>nineHall(code,p.left,p.right,paired||p.fence===0?1:p.fence,roof))
  const half=halls[0]?.half??0
  const plate=(from:number,to:number,left:number,right:number)=>{
    if(to-from>.01&&right-left>.01)b.sweep('cement',from,to,[[left,y],[right,y]],0x454749,2)
  }
  /** Open over the flights that go on to the ticket hall. */
  const slab=(from:number,to:number,left:number,right:number)=>{
    const [u,v]=above?.well??[z,z],p=Math.min(to,Math.max(from,u)),q=Math.min(to,Math.max(p,v))
    plate(from,p,left,right);plate(q,to,left,right)
    let x=left
    for(const {x:c,width:w} of (above?.flights??[]).toSorted((m,n)=>m.x-n.x)){plate(p,q,x,c-w/2-.05);x=c+w/2+.05}
    plate(p,q,x,right)
  }
  /** The ceiling height over a point, for whatever hangs from it. */
  const over=(d:number,x:number)=>{
    const u=x-(aprons[0].left+aprons[0].right)/2
    if(code===934&&coveAt(d-mid)&&Math.abs(u)<coveHalf)return coveTop(u,roof,y)
    return halls.find(h=>h&&Math.abs(d-mid)<h.half&&x>h.left&&x<h.right)?.top??roof
  }
  if(half){
    slab(a,mid-half,wall,farWall);slab(mid+half,z,wall,farWall)
    let from=wall
    for(const h of halls.filter(h=>!!h).sort((p,q)=>p.left-q.left)){slab(mid-half,mid+half,from,h.left);from=h.right}
    slab(mid-half,mid+half,from,farWall)
  }else slab(a,z,wall,farWall)
  for(const [x,s] of [[wall,1],[farWall,-1]]){
    const panel=detail(s).tile
    const side=aprons.some(p=>p.left===x||p.right===x)
    b.sweep(side?'paint':'cement',a,z,[[x,-.41,.18],[x,f,.58],[x,f+1.73,1.2],[x,roof,.98],[x,y,.25]],
      side?tint(panel===undefined?wallPaint:tint(panel,lift),1.35):0x888a89,1.8)
    const face=x+s*.015
    if(side){
      for(const h of first?[.13,.55,1.15,1.95,2.75]:[.13,.35,1.15,1.95,2.75]){
        b.sweep('base',a,z,[[face,f+h-.012],[face,f+h]],0x686866)
      }
      for(const d of pitches(2.4)){
        b.box('base',d,face,f+1.63,.012,3.21,.012,0x696967)
      }
      // Pale granite dado of the first phase, below the panels
      // and hardly darker than them. Photos 35222, 35226 and 27314.
      if(first)b.sweep('paint',a,z,[[x+s*.012,f+.13],[x+s*.012,f+.54]],tint(0xb1b3b3,lift))
      b.sweep('granite',a,z,[[x+s*.024,f],[x+s*.024,f+.13]],0x515454)
      b.sweep('strip',a,z,[[x+s*.07,roof-.25],[x+s*.07,roof-.2]],0xf5fffd)
      if(code===930)lean(x,s,tint(wallPaint,1.35))
    }else{
      for(const h of [.42,.71,3.84])b.sweep('steel',a,z,[[face,h],[face,h+.11]],0x494f53)
    }
    for(const d of pitches(12,3*b.course.dir)){
      if(side&&Math.abs(d-mid)>=13&&Math.abs(d-mid)<=21)continue
      const h=f+1.55
      // Phase one names are ceramic inserts, flush with the panel seams.
      const inset=side&&panel!==undefined&&first
      b.box(inset?'base':'steel',d,x+s*(inset?.024:.047),h,inset?.018:.077,
        inset?.814:.836,inset?1.614:1.65,inset?0x5a5650:0x6e7174)
      b.face(labels.nameFor(s<0),d,x+s*(inset?.036:.092),h,1.6,.8,s*HALF)
      // Glazed nameboards have upper clips. VHS Medical Center also has a lower pair.
      if(side&&panel!==undefined&&(code===926||code===931||code===938)){
        for(const o of [-1,1]){
          b.box('steel',d+o*.813,x+s*.095,h,.044,.834,.029,0xb8b5b1)
          b.box('steel',d+o*.63,x+s*.104,h+.392,.036,.061,.043,0x777776)
          if(code===938)b.box('steel',d+o*.63,x+s*.104,h-.392,.036,.061,.043,0x777776)
        }
      }
      if(code===906&&panel!==undefined&&s*b.course.dir===-1&&Math.abs(d-mid)<4){
        // Passenger rescue equipment below the Magongnaru-bound name.
        b.box('steel',d,x+s*.104,f+.655,.18,.97,1.57,0x858487)
        b.box('paint',d,x+s*.201,f+1.041,.024,.165,1.53,0xb42621)
        for(const o of [-.49,0,.49])b.box('glass',d+o,x+s*.207,f+.611,.036,.625,.459,0xb8d4d9)
      }
    }
    if(side)for(const d of pitches(24,8.8*b.course.dir)){
      if(Math.abs(d-mid)>=12&&Math.abs(d-mid)<=23)continue
      b.box('steel',d,x+s*.045,f+1.56,.08,1.02,4.06,0x696d6e)
      b.face(labels.map,d,x+s*.093,f+1.56,3.98,.96,s*HALF)
    }
  }

  /** A pair of tubes along the track. They leave gaps and hang in two rows:
   * photos 4411, 18802, 26129 and 27922. */
  // Housings and vents on the ceiling use the unlit material: anything lit
  // would drop a dark patch on the polished floor below.
  const tubes=(d:number,x:number)=>{
    b.box('light',d,x,roof-.02,.27,.036,1.36,0x868789)
    for(const o of [-.06,.06])b.box('strip',d,x+o,roof-.044,.05,.02,1.28,0xfffef9)
  }

  /** Sports Complex: outside the wide middle the wall curves in towards the
   * ceiling and ends below a line of light. Photos 6223 and 6238; the depth of
   * the curve is an estimate. */
  function lean(x:number,s:number,paint:ReturnType<typeof tint>){
    const line=Array.from({length:7},(_,i):[number,number,number]=>{
      const k=i/6,h=1.3+1.82*k
      return [x+s*(.016+.62*k**2.2),f+h,1.12+.1*k]
    })
    for(const [u,v] of [[a,mid-33],[mid+33,z]])if(v-u>1){
      b.sweep('paint',u,v,line,paint,1.8)
      const [tip]=line[6],end=Math.abs(u-mid)<34?u:v
      b.sweep('strip',u,v,[[tip-s*.14,roof-.1],[tip-s*.02,roof-.1]],0xf5fffd)
      for(const h of [1.95,2.75]){
        const g=x+s*(.02+.62*((h-1.3)/1.82)**2.2)
        b.sweep('base',u,v,[[g,f+h-.012],[g,f+h]],0x686866)
      }
      const at=(d:number,i:number,o:number)=>b.coord(d+o,line[i][0]+s*.004,line[i][1])
      for(const d of pitches(2.4))if(d>u&&d<v)for(let i=1;i<7;i++)
        b.quad('base',at(d,i-1,-.006),at(d,i-1,.006),at(d,i,.006),at(d,i,-.006),0x696967)
      for(let i=1;i<7;i++)b.quad('paint',at(end,i-1,0),at(end,i,0),b.coord(end,x,line[i][1]),b.coord(end,x,line[i-1][1]),paint)
    }
  }

  // Positive s points from the glazing into the walking area.
  const doorBay=(edge:number,s:number,cross:boolean)=>{
    const at=(u:number)=>edge+s*u
    b.sweep('base',a,z,[[at(.058),roof],[at(.058),f+2.94],[at(.308),f+2.94],[at(.308),roof]],0x292b31)
    for(let h=2.97;h<3.25;h+=.044)
      b.sweep('paint',a,z,[[at(.313),f+h],[at(.313),f+h+.013]],0x656771)
    b.sweep('granite',a,z,[[at(.31),f+.006],[at(.46),f+.006]],0x7a7e81)
    if(code===925)b.sweep('paint',mid-5,mid+5,[[at(2.2),f+.014],[at(2.39),f+.014]],0xb3374a)
    // Continuous guide strip along the doors (Yeouido, Dongjak and Express Bus Terminal).
    if(code===915||code===920||code===923)b.sweep('ribs',a,z,[[at(1.82),f+.011],[at(2.12),f+.011]],tint(0xfff8e6,1),.3)
    // Six tactile tiles per doorway, aligned to the same rolling-stock
    // coordinates as the sliding leaves, including the opposite platform.
    for(const car of cars)for(const off of train.doors){
      const d=car-off
      b.sweep('bumps',d-.90,d+.90,[[at(.58),f+.014],[at(.88),f+.014]],tint(code===924?0xffbf35:0xfff5e6,1),.30,2,
        undefined,undefined,false,undefined,d)
      for(const o of [-1,1]){
        const q=d+o*.746
        b.sweep('paint',q-.148,q+.148,[[0,f+.017],[-s*.125,f+.017]],0x292729,1,.148,
          ()=>at(.875),undefined,false,t=>Math.max(0,1-Math.abs(t-q)/.148))
      }
      // A third triangle at the middle carries the door number and points
      // away from the doors: photos 39354, 39227, 39183 and 39795.
      b.sweep('paint',d-.148,d+.148,[[0,f+.017],[s*.125,f+.017]],0x292729,1,.148,
        ()=>at(.585),undefined,false,t=>Math.max(0,1-Math.abs(t-d)/.148))
      if(first){
        for(const delta of [-.46,.46]){
          b.box('light',d+delta,at(.77),roof-.024,.246,.052,.63,0x87878b)
          b.box('lamp',d+delta,at(.77),roof-.054,.168,.022,.42,0xf4fcff)
          for(const o of [-1,1])
            b.pole('lamp',d+delta+.21*o,at(.77),roof-.054,.083,.021,0xf4fcff)
        }
      }else if(!third){
        b.pole('light',d,at(.79),roof-.028,.162,.06,0x888889)
        b.pole('lamp',d,at(.79),roof-.06,.128,.022,0xfafaff)
      }
    }
    if(third){
      const panel=(d:number,u:number)=>{
        b.box('light',d,at(u),roof-.018,.674,.04,.674,0x77787b)
        b.box('strip',d,at(u),roof-.04,.59,.016,.59,0xf3fbff)
      }
      if(doorPair)for(const car of cars)for(const off of train.doors)
        for(const o of [-doorPair,doorPair])panel(car-off+o,.87)
      // Songpa Naru has no second row, only the well before the flights: photo 494.
      if(code!==934)for(const d of pitches(3,1.5))for(const u of doorPair?[2.63]:[.87,2.63]){
        if(u>2&&oval(d,.4))continue
        if(cross&&u>2){
          b.box('light',d,at(u),roof-.018,1.34,.04,.236,0x77787b)
          b.box('strip',d,at(u),roof-.04,1.28,.016,.17,0xf3fbff)
          continue
        }
        panel(d,u)
      }
    }else if(code===926||code===927){
      for(const d of pitches(2.4))tubes(d,at(1.72))
    }else if(!first&&!cross){
      b.sweep('strip',a,z,[[at(1.64),roof-.049],[at(1.81),roof-.049]],0xfafaff)
    }
  }

  // Grey steel box under a pale timber lid in the first phase. Later stops
  // have a timber slab in an open steel frame. Photos 35229 and 35197.
  // The timber differs by station: 35220, 35214, 35202 and 35199.
  const timber=({908:0x9a5230,912:0x6b4430,924:0x7d4a2c,927:0x8a5a34,928:0xc08a4a} as Record<number,number>)[code]??(first?0xc99a56:0x7d5638)
  const seat=(d:number,x:number,board=timber)=>{
    if(first){
      b.box('steel',d,x,f+.2,.42,.4,1.74,code===924?0xc9ccd0:0x8f9294)
      b.box('paint',d,x,f+.425,.46,.05,1.8,board)
    }else{
      for(const o of [-1,1]){
        // Flat bar bent into a closed ring at each end: photos 35190 and 35304.
        for(const q of [-.21,.21])b.box('steel',d+o*.86,x+q,f+.29,.035,.58,.09,0x9da2a5)
        for(const h of [.0175,.5625])b.box('steel',d+o*.86,x,f+h,.42,.035,.09,0x9da2a5)
      }
      for(const q of [-.2,.2])b.box('steel',d,x+q,f+.37,.03,.06,1.7,0x9da2a5)
      b.box('paint',d,x,f+.425,.41,.05,1.64,board)
      // Low hoops standing on the board: photos 34752, 35199, 35197, 739 and 6229.
      if(code>=927&&code<=930)for(const o of [-.29,.29]){
        b.box('steel',d+o,x,f+.525,.33,.022,.045,0xc3c7c9)
        for(const q of [-.154,.154])b.box('steel',d+o,x+q,f+.482,.022,.07,.045,0xc3c7c9)
      }
    }
    b.face('shadow',d,x,f+.028,1.1,2.6,0,0xffffff,-HALF)
  }

  /** Board with two low handles on three granite feet: photo 35226. */
  const stoneSeat=(d:number,x:number)=>{
    for(const o of [-.72,0,.72])b.box('granite',d+o,x,f+.2,.4,.4,.2,0xaaa79f)
    b.box('paint',d,x,f+.43,.46,.06,1.8,timber)
    for(const o of [-.3,.3])b.box('steel',d+o,x,f+.505,.3,.03,.03,0xb9bdc0)
    b.face('shadow',d,x,f+.028,1.1,2.6,0,0xffffff,-HALF)
  }

  const board=(d:number,x:number,label:string,w:number,h:number)=>{
    const level=f+2.58
    b.box('rubber',d,x,level,w+.068,h+.066,.14,0x38393b)
    b.face(label,d-.074,x,level,w,h,0)
    b.face(label,d+.074,x,level,w,h,PI)
    for(const side of [-1,1]){
      const top=over(d,x)
      b.box('steel',d,x+side*w*.39,(top+level+h/2)/2,.037,top-level-h/2,.037,0x969698)
    }
  }
  // Flights rise beside each other through an opening in the ceiling and are
  // open to the platform: photos 28553, 18802, 494 and 30203. The wall behind
  // stands where they reach the ceiling. Rise, pitch and positions are estimated.
  const deep=6
  /** Length and height of the opening above a flight, and where its lid ends. */
  const opening=(dir:number)=>above&&dir>0?{shaft:above.well[1]-mid-14,top:above.y-.5,lid:above.well[0]-mid-14}:{shaft:8.9,top:y-.02,lid:8.9}
  const flank=(x:number,d:number,dir:number,width:number,slope:number)=>{
    const {shaft,top,lid}=opening(dir)
    const p=(u:number,q:number,h:number)=>b.coord(d+dir*u,q,h)
    for(const o of [-1,1]){
      const q=x+o*(width/2+.05)
      // Panels under the string, cut along the slope, and the kerb on top.
      b.quad('paint',p(0,q,f),p(deep,q,f),p(deep,q,roof),p(0,q,f+.1),code===938?0xc9cccd:wallPaint)
      b.quad('base',p(0,q+o*.006,f),p(deep,q+o*.006,f),p(deep,q+o*.006,f+.13),p(0,q+o*.006,f+.1),0x3b3d3f)
      for(const h of [.55,1.15,1.95,2.75])
        b.box('base',d+dir*(deep+h/slope)/2,q+o*.004,f+h,.01,.014,deep-h/slope,0x65686c)
      b.box('steel',d+dir*deep/2,q,(f+roof)/2+.05,.13,.12,Math.hypot(deep,roof-f),0xb4b8ba,0,dir*Math.atan((roof-f)/deep))
      // Lit sides of the opening above.
      b.quad('light',p(1.5,q,roof),p(shaft,q,roof),p(shaft,q,top),p(1.5,q,top),0xb9b9b5)
      const end=Math.min(shaft,8.9)
      b.quad('strip',p(1.7,q-o*.03,y-.32),p(end,q-o*.03,y-.32),p(end,q-o*.03,y-.24),p(1.7,q-o*.03,y-.24),0xf5fffd)
    }
    const l=x-width/2-.05,m=x+width/2+.05
    b.quad('light',p(1.5,l,roof),p(1.5,m,roof),p(1.5,m,y-.02),p(1.5,l,y-.02),0xa5a5a2)
    b.quad('light',p(1.5,l,y-.03),p(lid,l,y-.03),p(lid,m,y-.03),p(1.5,m,y-.03),0xc3c4c1)
    if(lid===shaft)b.quad('light',p(shaft,l,roof),p(shaft,m,roof),p(shaft,m,y-.02),p(shaft,l,y-.02),0x8f908e)
    // The back carries the courses and the dark skirting of the walls.
    b.box('paint',d+dir*deep,x,(f+roof)/2,width+.2,roof-f,.16,wallPaint)
    for(const h of [.35,1.15,1.95,2.75])b.box('base',d+dir*deep,x,f+h,width+.208,.014,.168,0x65686c)
    for(const k of [-1,1])b.box('base',d+dir*deep,x+k*width/6,f+1.69,.012,3.1,.168,0x65686c)
    b.box('base',d+dir*deep,x,f+.065,width+.21,.13,.18,0x3b3d3f)
  }
  // The fixed steps are unlit, as the light from straight above misses risers.
  // Steps are solid down to the floor in front of the back wall and thin past it.
  const tread=(key:string,t:number,at:number,x:number,h:number,width:number,run:number,color:number)=>{
    const low=t<deep?0:roof-f+.01
    if(h-low>.02)b.box(key,at,x,f+(h+low)/2,width,h-low,run,color)
  }
  const escalator=(x:number,d:number,dir:number,width:number)=>{
    const green=code===936||code===938,along=(t:number)=>d+dir*t
    const split=code===926||code===934
    const on=dir>0?above?.flights[0]:undefined
    const run=on?.292:.32,rise=on?.157:.17,angle=dir*Math.atan(rise/run),count=on?.count??28
    for(const side of [-1,1]){
      const stairs=split&&side<0
      for(let i=0;i<count;i++){
        const h=rise*(i+1),at=along(i*run),q=x+side*width*.25
        tread(stairs?'light':'base',i*run,at,q,h,width*.5,run+.002,stairs?i%2?0x8b8a85:0x93928c:0x26282c)
        b.box('steel',at-dir*.137,q,f+h,width*.5,.01,.043,stairs?0xe1ded7:0x5e6060)
      }
    }
    for(const q of [x-width/2,x,x+width/2]){
      // Inclined side panels with the rubber return curving into the landing.
      const length=Math.hypot(run,rise)*(count-2),m=(count-2)/2
      b.box('steel',along(m*run),q,f+m*rise+.15,.127,.21,length,0x747779,0,angle)
      b.box(green?'paint':'glass',along(m*run),q,f+m*rise+.57,.082,.678,length,green?0x168163:0xa3babc,0,angle)
      b.box('rubber',along(m*run),q,f+m*rise+.97,.123,.079,length,0x1d2223,0,angle)
      b.box('steel',along(-.22),q,f+.473,.122,.935,.43,0x919393)
      b.box('rubber',along(-.22),q,f+.97,.126,.081,.46,0x1d2223)
      b.box('rubber',along(-.453),q,f+.68,.126,.59,.071,0x1d2223)
      b.box('lamp',along(-.5),q,f+.78,.068,.064,.017,0xffcf57)
    }
    b.box('steel',along(-.61),x,f+.012,width+.12,.024,.87,0x858483)
    if(code===936)for(const o of [-1,0,1]){
      // Olympic Park: low rails lead to the steps, with white posts under black
      // caps at their ends. Photo 19291.
      const q=x+o*(width/2+.14),p=along(-.93),e=along(o?.75:-.6)
      b.box('steel',p,q,f+.5,.09,1,.09,0xe4e5e3);b.box('rubber',p,q,f+1.03,.092,.13,.092,0x1c1e20)
      if(!o)continue
      for(const h of [.2,.88])b.rod('steel',b.coord(p,q,f+h),b.coord(e,q,f+h),.02,0xc9cccd)
      for(let i=1;i<8;i++){const t=p+(e-p)*i/8;b.rod('steel',b.coord(t,q,f+.2),b.coord(t,q,f+.88),.009,0xc9cccd)}
    }
    flank(x,d,dir,width,rise/run)
    board(along(-.9),x,labels.exit,width,.2*width)
  }
  const stair=(x:number,d:number,dir:number,width:number)=>{
    const on=dir>0?above?.flights[0]:undefined,{shaft}=opening(dir)
    const rise=on?.157:.158,run=on?.292:.295,count=on?.count??30
    for(let i=0;i<count;i++){
      const h=(i+1)*rise,t=d+i*run*dir
      tread('light',i*run,t,x,h,width,run+.003,i%2?0x8b8a85:0x93928c)
      b.box('paint',t-.113*dir,x,f+h,width,.017,.052,i%6===0?0xe0b651:0x626566)
    }
    // Steel tube rails on posts, along both sides.
    const at=(u:number,q:number,h:number)=>b.coord(d+dir*u,q,f+u*rise/run+h)
    for(const o of [-1,1]){
      const q=x+o*(width/2-.02)
      for(const h of [.62,.95])b.rod('steel',at(0,q,h),at(shaft-.4,q,h),.024,0xd6d3ce)
      for(let u=.05;u<5;u+=1.2)b.box('steel',d+dir*u,q,f+u*rise/run+.52,.04,.9,.04,0xc9c7c2)
    }
    flank(x,d,dir,width,rise/run)
    board(d-dir*.45,x,labels.exit,width,.2*width)
  }

  // Island columns whose thickness shows in 30250, 2953, 3853, 737, 30174 and 495.
  const thick:Record<number,number>={905:.7,914:.7,920:.7,932:.8,933:.75,937:.8,938:.8}
  // Columns that stand clear of the wall with a passage behind, as distance
  // from the wall and radius: photos 41270, 30239, 736, 26129, 28945 and 6246,
  // and 728, 729, 734 and 40978 for 903, 904, 912 and 915. The radii are read
  // against the height of the screen doors.
  const clear:Record<number,[number,number]>={903:[2.3,.473],904:[2.3,.473],912:[2.3,.62],915:[2.6,.7],909:[2.1,.68],916:[1.62,.473],917:[2.2,.7],927:[2.4,.8],929:[2.7,.6],930:[2.9,.85]}
  // Side platforms photographed without a column or pier along the wall:
  // 30216, 5867, 30203, 29367, 28553 and 30190; 531, 228 and 7379.
  const open=[908,910,919,921,922,924,926,928,931]
  for(const [index,p] of aprons.entries()){
    const {left,right}=p,width=right-left,centre=(left+right)/2
    const observed=detail(index===0?1:-1)
    const round=[909,912,915,917,927,934].includes(code)||(observed.round??survey.round??third)
    const cross=(observed.lights??survey.lights)==='cross'
    const enamel=code===915?0xeae9e5:first?0xe5ecf7:0xf5f8fa
    const post=tint(observed.postColor??survey.postColor??(round?enamel:finish),lift)
    const base=observed.base??survey.base??(third?0x8d8e8c:0x484743),baseH=observed.baseHeight??.13
    const band=observed.band??survey.band
    const paint=observed.ceiling??survey.ceiling
    const ceiling=paint===undefined?(first?0x95908b:0xa8a6a2):tint(paint,.60)
    const island=paired||p.fence===0
    const s=island?1:p.fence
    const at=(u:number)=>s>0?left+u:right-u
    if(island||s===1)doorBay(left,1,cross)
    if(island||s===-1)doorBay(right,-1,cross)
    const lightX=island?centre:at(width-1.1)
    // Diffuse reflected light between the ceiling fixtures. Vary it over
    // the panel bays without adding per-fixture point lights to the scene.
    const hall=halls[index]
    if(hall){
      drawHall(b,hall,mid,roof,ceiling,wallPaint,code===913,code===916?at(width-clear[916][0]):undefined)
      for(const [from,to] of [[left,hall.left],[hall.right,right]])if(to-from>.1)
        b.sweep('light',mid-half,mid+half,[[from,roof,.8],[to,roof,1.1]],ceiling,1,.75)
    }
    // Openings over the flights. On a side platform they run up to the wall.
    const [access,span]=accessOf(code,p,paired),moving=moves(code),wide=span/2+.05
    const hole=island||s>0?access-wide:left,end=island||s<0?access+wide:right
    const cuts=[-1,1].map(e=>[mid+e*15.5,mid+e*(14+deep)].sort((p,q)=>p-q))
    const cutAt=(d:number,x:number,margin=0)=>x>hole-margin&&x<end+margin&&cuts.some(([p,q])=>d>p-margin&&d<q+margin)
    /** Lengthwise spans clear of the openings for something at x. */
    const past=(list:number[][],x:number)=>x<hole||x>end?list:cuts.reduce((all,[p,q])=>
      all.flatMap(([u,v])=>[[u,Math.min(v,p)],[Math.max(u,q),v]].filter(([u,v])=>v-u>.02)),list)
    const inHall=(d:number,margin=0)=>!!hall&&Math.abs(d-mid)<hall.half+margin
    const spans=hall?[[a,mid-half],[mid+half,z]]:code===932?ovalCeiling(b,mid,left,right,roof,y,ceiling,a,z):
      code===934?coveCeiling(b,mid,centre,roof,y,a,z):[[a,z]]
    /** Clear of the lit wells of Songpa Naru. */
    const cove=(d:number)=>code===934&&coveAt(d-mid)
    const shade=[[left,.56],[left+1,1.24],[centre,.85],[right-1,1.24],[right,.56]]
    const lum=(x:number)=>{
      const i=Math.max(1,shade.findIndex(([u])=>u>=x)),[u,k]=shade[i-1],[v,l]=shade[i]
      return k+(l-k)*(x-u)/(v-u)
    }
    const flat=(from:number,to:number,l:number,r:number)=>{
      if(r-l<.02||to-from<.02)return
      const line=[l,...shade.map(([x])=>x).filter(x=>x>l+.001&&x<r-.001),r].map((x):[number,number,number]=>[x,roof,lum(x)])
      b.sweep('light',from,to,line,ceiling,1,.75,undefined,d=>.9-.11*Math.cos((d-mid)*PI/1.5))
    }
    if(code===934)for(const e of [-1,1]){
      const [u,v]=[mid+e*coveSpan[0],mid+e*coveSpan[1]].sort((p,q)=>p-q)
      flat(u,v,left,centre-coveHalf);flat(u,v,centre+coveHalf,right)
    }
    for(const [from,to] of spans){
      for(const [u,v] of past([[from,to]],access))flat(u,v,left,right)
      for(const [p,q] of cuts){
        const [u,v]=[Math.max(from,p),Math.min(to,q)]
        flat(u,v,left,Math.max(left,hole));flat(u,v,Math.min(right,end),right)
      }
      for(let u=1.2;u<width-.4;u+=1.2)for(const [p,q] of past([[from,to]],left+u))
        b.sweep('paint',p,q,[[left+u,roof-.009],[left+u+.016,roof-.009]],0x8f9092)
    }
    for(const d of pitches(1.5))if(!oval(d)&&!inHall(d)){
      const parts=cove(d)?[[left+.05,centre-coveHalf],[centre+coveHalf,right-.05]]:cutAt(d,access)?[[left+.05,hole],[end,right-.05]]:[[left+.05,right-.05]]
      for(const [l,r] of parts)if(r-l>.1)b.box('paint',d,(l+r)/2,roof-.009,r-l,.011,.014,0x8f9092)
    }
    const transverse=(d:number,x:number)=>{
      b.box('light',d,x,roof-.029,1.39,.048,.224,0x868789)
      for(const o of [-1,1])b.box('strip',d+o*.052,x,roof-.064,1.31,.032,.042,0xfffef9)
    }
    if(cross&&!third){
      // Transverse pairs over the aisle, clear of the column line
      // and the smaller door lights. Later phases retain square panels.
      for(const d of pitches(3,1.5))for(const x of island?[left+2.24,right-2.24]:[at(2.44)])
        if(!inHall(d,.7)&&!cutAt(d,x,.72))transverse(d,x)
    }else if(first){
      // The light box stops at the flights of Sinbanpo and the aisle beside
      // them has transverse pairs instead: photos 4654 and 30203.
      if(code===922)for(const d of pitches(3,1.5))
        if(cuts.some(([p,q])=>d>p&&d<q)&&!cutAt(d,at(2.44),.72))transverse(d,at(2.44))
      const r=.52
      const lit=past(hall?spans:[[a,z]],lightX)
      for(const [from,to] of lit)
        b.sweep('base',from,to,[[lightX-r,roof],[lightX-r,roof-.119],[lightX+r,roof-.119],[lightX+r,roof]],0x73757a)
      for(const u of [-1,0,1]){
        const x=lightX+u*r*.65
        for(const [from,to] of lit){
          b.sweep('light',from,to,[[x-r*.309,roof-.125],[x+r*.309,roof-.125]],u===0?0xdfe3e3:0xe9ecec)
          b.sweep('strip',from,to,[[x-r*.295,roof-.13],[x-r*.222,roof-.13]],0xfafaff)
        }
      }
      for(const d of pitches(1.5))if(!inHall(d)&&!cutAt(d,lightX))b.box('light',d,lightX,roof-.14,2*r,.017,.017,0x75797c)
    }
    if((code===926||code===927)&&!island)
      for(const d of pitches(2.4,1.2))if(!cutAt(d,at(3.95),.75))tubes(d,at(3.95))
    for(const d of pitches(4.5,.75)){
      if(inHall(d,.4))continue
      const row=code===934?[left+1.72,right-1.72]:island?[left+2.1,right-2.1]:first?[at(1.8),at(3.03)]:[at(3.42)]
      for(const x of row){
        if(cutAt(d,x,.32))continue
        for(let i=0;i<4;i++){
          const w=.584-i*.118
          b.box('light',d,x,roof-.023-i*.014,w,.033,w,i%2===0?0xcbc8bf:0x2e2e2d)
        }
      }
    }

    for(const dir of [-1,1]){
      const approach=mid+dir*12.89
      if(moving)escalator(access,mid+dir*14,dir,span)
      else stair(access,mid+dir*14,dir,span)
      if(code===934)stairPiers(b,mid+dir*14,dir,access,span,f,roof,wallPaint)
      const dest=code===915||code===920||code===923?2.12:1.78
      // The strip crosses the whole floor at 919 and 932: photos 497 and 30187.
      const ends=code===919||code===932?(island?[left+1,right-1]:[at(1),at(width-.25)]):island?[left+dest,right-dest]:[at(dest),access]
      const yellow=code===930||code===935||code===937
      b.sweep('bumps',approach-.15,approach+.15,[[ends[0],f+.013],[ends[1],f+.013]],tint(yellow?0xf3bd49:0xfff7ea,1.1),.30)
      // The path runs on to the tactile strip of the nearest doorway:
      // photos 39227, 39795, 39136, 30179 and 495.
      for(const [edge,o,x] of island?[[left,1,Math.min(...ends)],[right,-1,Math.max(...ends)]]:[[s>0?left:right,s,ends[0]]]){
        const near=cars.flatMap(car=>train.doors.map(off=>car-off)).reduce((p,q)=>Math.abs(q-approach)<Math.abs(p-approach)?q:p)
        // It need not meet the strip at its middle (#39795, #39136).
        const door=Math.abs(near-approach)<.75?approach:near
        const from=edge+o*.88,to=x+o*.15,tone=tint(yellow?0xf3bd49:0xfff7ea,1.1)
        b.box('ribs',door,(from+to)/2,f+.012,.3,.012,Math.abs(to-from),tone,HALF)
        if(Math.abs(door-approach)>.32&&!(code===915||code===920||code===923)){
          const [p,q]=[Math.min(door,approach)+.15,Math.max(door,approach)-.15]
          b.sweep('ribs',p,q,[[x-.15,f+.012],[x+.15,f+.012]],tone,.3)
        }
      }
      if(code===929){
        // The path loops back from the landing to the aisle: photo 27580.
        const turn=approach-dir*2.7,[p,q]=[Math.min(turn,approach),Math.max(turn,approach)]
        for(const x of ends)b.sweep('ribs',p,q,[[x-.15,f+.012],[x+.15,f+.012]],tint(0xfff7ea,1.1),.3)
        b.sweep('bumps',turn-.15,turn+.15,[[Math.min(...ends)-.15,f+.013],[Math.max(...ends)+.15,f+.013]],tint(0xfff7ea,1.1),.3)
      }
      // Yellow way-out band up the wall before the escalators: photos 18802, 28553, 27580.
      if((code===926||code===928||code===929)&&!island)b.box('paint',mid+dir*10.9,at(width-.02),(f+roof)/2+.06,.03,roof-f-.13,.62,tint(0xe8b11c,lift))
      if(yellow){
        const x=island?centre+1.67:access
        const start=mid+dir*6.5
        b.sweep('ribs',Math.min(start,approach),Math.max(start,approach),[[x-.15,f+.015],[x+.15,f+.015]],0xf3bd49,.3)
      }
    }
    // Sports Complex has one broad dark band along the foot of the wall.
    if(code===930&&!island)b.sweep('granite',a,z,[[Math.min(at(width-1.7),at(width-1.2)),f+.006],[Math.max(at(width-1.7),at(width-1.2)),f+.006]],0x44464b,1)
    for(const d of pitches(6)){
      const t=Math.round(Math.abs(d-mid))
      const span=island?width-2.1:width-1.28
      // The first two stations and the last eight of the later phases have
      // plain floors: photos 18802, 27922, 493, 6738, 494, 498, 495 and 3344.
      if(code!==926&&code!==927&&!third)b.box('granite',d,island?centre:at(1.04+span/2),f+.004,span,.007,first?.16:.087,0x333338)
      // The columns of Sports Complex end with its wide middle: photos 6223 and 6238.
      // The floor before the flights of Songpa Naru is clear: photos 494 and 32310.
      if(t>=13&&t<=21||code===934&&(t===6||t===12)||open.includes(code)||(code===930||code===915)&&t>42)continue
      // The side platforms have service piers against the tiled wall,
      // leaving the path beside the doors clear. Islands have a central row.
      if(island||t%12===0){
        const free=clear[code]
        const x=island?centre:at(width-(free?.[0]??.54))
        const h=over(d,x)-f,r=free?.[1]??(island?thick[code]??.58:.473)
        if(code===933&&t===30&&(d-mid)*b.course.dir>0){
          liftBlock(b,d,x,f,h,r,post,base,labels.nameFor)
          continue
        }
        if(round){
          b.pole('paint',d,x,f+h/2,r,h,post)
          for(const dy of [.14,.91,1.68,2.45,3.22])b.pole('steel',d,x,f+dy,r+.005,.014,0x757677)
        }else if(code===911){
          // Sinmokdong: the piers stand out from the wall and end in a half
          // round, with the level joints of the wall. Photo 733.
          const back=at(width-.25),nose=at(width-.5)
          b.box('paint',d,back,f+h/2,.5,h,1,post);b.pole('paint',d,nose,f+h/2,.5,h,post)
          for(const dy of [.82,1.62,2.42]){
            b.box('base',d,back,f+dy,.5,.016,1.01,0x737477);b.pole('base',d,nose,f+dy,.505,.016,0x737477)
          }
          b.box('base',d,back,f+baseH/2,.5,baseH,1.04,base);b.pole('base',d,nose,f+baseH/2,.52,baseH,base)
        }else{
          b.box('paint',d,x,f+h/2,.92,h,1.12,post)
          for(const dy of [.82,1.62,2.42])b.box('base',d,x,f+dy,.936,.016,1.14,0x737477)
        }
        if(round)b.pole(code===913?'steel':'base',d,x,f+baseH/2,r+.012,baseH,base)
        else if(code!==911)b.box('base',d,x,f+baseH/2,.974,baseH,1.16,base)
        if(code===913)b.pole('steel',d,x,f+2.837,r+.012,.094,0xbab9b5)
        b.face('shadow',d,x,f+.027,2,2,0,0xffffff,-HALF)
        if(code===913&&!inHall(d)){
          const color=observed.beam??survey.beam
          const beam=color===undefined?wallPaint:tint(color,lift)
          b.box('paint',d,centre,roof-.18,width-.68,.36,1.28,beam)
          for(const o of [-1,1])b.box('strip',d+o*.645,centre,roof-.18,width-.72,.072,.014,0xfefdf1)
          b.box('steel',d,centre,roof-.365,width-.68,.016,1.29,0x818181)
        }
        if(code===932&&t%12===0){
          b.pole('granite',d,x,f+.064,r+.4,.128,base)
          b.pole('paint',d,x,f+.143,r+.44,.03,0x9d9c97)
        }
        // Dark stone set flush in the floor around the columns: photos 498, 495,
        // 6738 and 30181.
        if(code===935)b.box('paint',d,x,f+.006,1.75,.012,1.95,0x5c5d5b)
        if(code===933||code===934||code===937)b.pole('paint',d,x,f+.006,r+.44,.012,0x5c5d5b)
        if(code===905&&t%24===0){
          b.pole('red',d+.63,x,f+.288,.115,.5,0xc22326)
          b.pole('steel',d+.63,x,f+.58,.035,.09,0x59595c)
          b.box('rubber',d+.63,x,f+.643,.19,.047,.043,0x2a2a2c)
        }
        if(band!==undefined){
          if(round)b.pole('paint',d,x,f+2.07,r+.007,.21,band)
          else b.box('paint',d,x,f+2.07,.932,.21,1.13,band)
        }
        // Along the island the columns point to the express and all-stop sides.
        const graded=island&&round&&labels.nineGradeLeft&&labels.nineGradeRight
        if(graded)for(const e of [-1,1]){
          const right=(index===0?1:-1)*e*b.course.layoutSign(d)>0
          const label=right?labels.nineGradeRight:labels.nineGradeLeft
          if(first)b.wrap(label!,d,x,f+1.96,r+.012,(r+.012)*wrapAngle/8.5,e>0?0:PI)
          else b.wrap(label!,d,x,f+1.55,r+.01,(r+.01)*wrapAngle/2,e>0?0:PI)
        }
        for(const o of island?[-1,1]:[-s]){
          if(code===913){
            b.box('base',d,x+o*(r+.008),f+1.54,.017,.51,1.023,0x504d47)
            b.face(labels.nameFor(o>0),d,x+o*(r+.021),f+1.54,1,.5,o*HALF)
            continue
          }
          if(round){
            // Name plates follow the curve: ceramic flush with the panels in
            // the first phase, dark glass in a thin frame later.
            const tall=(r+.012)*wrapAngle/2
            const lift=graded&&!first?.01:0
            b.wrap(first?'base':'steel',d,x,f+1.55,r+.007+lift,tall+.035,o*HALF,first?0x5a5650:0x6e7174)
            b.wrap(labels.nameFor(o>0),d,x,f+1.55,r+.012+lift,tall,o*HALF)
            continue
          }
          b.box('steel',d,x+o*.504,f+1.54,.052,.7,.54,0x797b7e)
          b.face(labels.pole,d,x+o*.534,f+1.54,.5,.667,o*HALF)
        }
      }
      if(t===6||t===42){
        if(island&&(code===905||code===913||code===914||code===920)){
          const spacing=code===905?[0]:code===914?[-.33,.33]:[-.53,.53]
          for(const offset of spacing){
            const x=centre+offset
            for(const o of [-1,1]){
              // Centre the two slatted sections in the same physical bay
              // from either direction, between columns rather than across them.
              const q=d-Math.sign(d-mid)*3+o*.882
              b.box('base',q,x,f+.21,.522,.42,1.74,code===905?0xa4978d:code===914?0x8f8d8a:0x544b47)
              const seat=observed.bench??0xd4a25a
              if(code===913){
                for(let i=-2;i<=2;i++)b.box('paint',q,x+i*.107,f+.447,.101,.054,1.744,tint(seat,1.1))
                for(const k of [-1,1])b.box('steel',q+.861*k,x,f+.217,.538,.433,.02,0x524c48)
              }else b.box('paint',q,x,f+.447,.533,.054,1.744,seat)
              for(const h of [.19,.24,.29])for(const side of [-1,1])
                b.box('rubber',q,x+.262*side,f+h,.006,.011,1.67,0x3e3937)
            }
          }
        }else if(island){
          seat(d+3,centre)
        }else if(code===929){
          // Two benches end to end: photos 739 and 35197.
          for(const o of [-.95,.95])seat(d+o,at(width-.49))
        }else if(code===919||code===922||code===924||code===927){
          // Pairs of benches: photos 35209, 35204, 35202 and 34752. One of
          // the two at Sapyeong has a paler board.
          for(const o of code===927?[-.95,.95]:[-1.25,1.25])seat(d+o,at(width-.49),code===924&&o>0?0xc99a62:undefined)
        }else if(code===910||code===911){
          const x=at(width-.36)
          b.box('steel',d,x,f+.22,.58,.44,3.45,0x97989a)
          b.box('base',d,x,f+.452,.59,.032,3.47,0xb6b5b3)
        }else if(code===903&&t===42)stoneSeat(d,at(width-.49))
        else{
          seat(d,at(width-.49))
          if(code===904){
            // Fire extinguisher at the end of the bench: photo 35225.
            b.pole('paint',d+1.12,at(width-.2),f+.27,.08,.46,0xb3261f);b.pole('rubber',d+1.12,at(width-.2),f+.54,.03,.1,0x1d1f21)
          }
          // One long row of seats along the wall: photo 28891.
          if(code===915)for(const o of [-2,2])seat(d+o,at(width-.49))
        }
      }
    }

    // Machines and the safety zone fill a bay without a map or a name board.
    const bay=b.course.dir
    if(island)machines(b,st.stop.code,mid-bay*27,centre-.42,1,f,bay)
    else{
      machines(b,st.stop.code,mid-bay*28.2,at(width-.03),-s,f,bay)
      if(code===926||code===927||code===930)safetyZone(b,mid-bay*28.2,at(width-.03),-s,f,code!==927)
    }

    const local=index===0?left:right,express=index===0?right:left
    const localSign=index===0?labels.nineLocalPlatform:labels.nineFarLocalPlatform
    const expressSign=index===0?labels.nineExpressPlatform:labels.nineFarExpressPlatform
    for(const d of pitches(24,3)){
      if(paired){
        const inward=index===0?1:-1
        board(d,local+inward*1.84,localSign??labels.platform,2.48,.444)
        board(d,express-inward*1.84,expressSign??labels.platform,2.48,.444)
        board(d,centre,labels.exit,2.12,.42)
      }else{
        const reverse=index===1?labels.farPlatform:labels.platform
        if(reverse)board(d,at(1.77),reverse,2.36,.43)
        board(d,at(4.09),labels.exit,2.12,.43)
        // Both faces of the island at 925 and 938 serve trains to Gaehwa.
        const other=aprons.length>1?reverse:labels.farPlatform
        if(island&&other)board(d,right-1.77,other,2.36,.43)
      }
    }
    for(const d of pitches(30,-7.5)){
      const x=paired&&st.siding==='inner'?right-1.92:at(1.92)
      if(index===0)board(d,x,labels.led,2.36,.665)
    }
    chains(b,st,p,f)
  }
}
