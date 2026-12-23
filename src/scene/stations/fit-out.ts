import {mosaic,mosaicPitch} from './mosaic-tile.ts'
import type {Course} from '../../course.ts'
import {slats} from './slat-tile.ts'
import {incheon1Exit,incheon1Guide} from './incheon1-guide.ts'
import {wallMaps} from './seohae-maps.ts'
import {seohaeExit,seohaeGuide} from './seohae-guide.ts'
import type {Platform} from '../../course.ts'
import {HALF,PI,tint,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import type {Apron} from '../openStation.ts'
import {stationHall} from '../concourse.ts'
import {platformDetails} from '../platform-details.ts'
import {floorFinish} from '../platform-finish.ts'
import {stationSurvey} from '../station-survey.ts'
import type {signs} from '../signs.ts'
import {globe} from './globe-lamp.ts'
import {access,hallSill,hood,lid,type X} from './incheon2-underground.ts'
import {band,seat,stone} from './incheon2.ts'

type Labels=ReturnType<typeof signs>

// Common construction of the underground side platforms whose fit-out is
// described by a plan: lined wall, hood over the screen doors, ceiling with
// its fixtures, posts, floor inlays and two banks of stairs and escalators.
export type Stripe=readonly [h:number,height:number,color:number]
type Motif='drip'|'crosses'|'tees'|'steps'|'plaid'|'arcs'|'bows'|'deltas'
export type Post={
  kind:'tile'|'enamel'|'square'|'mosaic'|'panel'|'chamfer'
  color:number
  stripes?:Stripe[]
  rings?:boolean
  /** Tiles half as wide as those of the wall. */
  fine?:boolean
  /** Narrow upright tiles in a running bond. */
  bond?:boolean
  /** Shade of the skirting. */
  base?:number
  /** Shade of the ornamental panel at the middle of the post. */
  sash?:number
  /** Blue tiles climb and fall around the shaft (Dongmak). */
  zigzag?:number
  /** Shade of a stone ring in the floor around the foot. */
  halo?:number
  /** A round plate where the shaft meets the ceiling. */
  crown?:boolean
  /** Only the first one past each end of the stairs. */
  few?:boolean
  /** Share of the light, on a platform out of use. */
  dim?:number
}
export type Plan={
  wall:'tile'|'panel'|'granite'
  color?:number
  stripes?:Stripe[]
  /** Polished stone below the lining, by height and shade. */
  dado?:readonly [number,number]
  /** Air comes through round cowls, not square grilles. */
  cowls?:boolean
  /** Narrow upright tiles in place of the plain grid. */
  slats?:boolean
  /** Advert boxes lean out over the doors. */
  ads?:boolean
  /** Shade of the stone strips that break the wall every 8.4 m. */
  pier?:number
  motif?:Motif
  /** Panels of `arcs` after one in the wall colour. */
  tones?:readonly number[]
  /** The upper wall bends inwards over the platform. */
  curved?:boolean
  posts?:Post
  /** Cross fixtures in rows from the edge, or long rows. */
  lamps:readonly (readonly ['cross'|'long'|'short'|'disc'|'square',number,number])[]
  ceiling:'panel'|'slats'|'domes'|'coffers'
  trim?:number
  /** Lit panels of three maps. A number also sets the shade of the upright
   * strips on the wall by the stairs. */
  atlas?:boolean|number
  /** Alternate field colour of the ceiling. */
  field?:number
  /** Round steel air outlets hang from the ceiling, this far from the edge. */
  drums?:number
  /** Coloured panels between pale slats: from the edge, from the wall, shade. */
  middle?:readonly [number,number,number]
  /** Granite bench along the foot of the wall. */
  ledge?:boolean
  floor?:'studs'|'bars'|'diamonds'|'bands'|'gems'|'chips'|'patches'|'lanes'|'shards'
  /** Ribbed guide line beside the stairs, by its distance from the doors. */
  lane?:number
  /** Shade of the lining beside the stairs, where it differs from the wall. */
  flank?:number
  /** Shade of the inlays of `floor`. */
  inlay?:number
}
/** Bluish silver of the older hoods on Incheon Line 1 (589, 590, 5570, 4288). */
export const silver=tint(0xb9c6d2,1.9)
/** How the hood meets the ceiling, and where the fittings stand. Positions
 * count from the middle of the platform. */
export type Style={
  hood:'tubes'|'flat'|'cove'
  bank:number
  /** Free width beside the stairs. */
  lane?:number
  /** One escalator climbs beside each flight of stairs. */
  mixed?:boolean
  /** A wall with windows instead of piers between the tracks. */
  partition?:boolean
  plaque:{at:number[];w:number;h:number;y:number;back?:number;tall?:boolean}
  maps:number[];seats:number[];ads:number[];fire:number[];vend:number[];doors:number[]
  signs:{platform:number[];exit:number[];led:number[];dark:number;width:number;
    /** Height and depth of the direction boards. */
    tall?:number;deep?:number}
}

const navyTile=0x3b5a80,joint=0x646665,charcoal=0x2a2c2f
// Two banks of stairs and escalators face one another across the middle.
export const mouth=10.5,rail=12.9
const aisle=3.5

export function fitOut(b:Batch,st:Platform,aprons:Apron[],labels:Labels,
  a:number,z:number,f:number,y:number,plan:Plan,style:Style){
  const dir=b.course.dir,{bank,lane=aisle}=style,flush=style.hood==='flat'
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const at=(t:number)=>st.d+t*dir
  const end=Math.min(st.d-a,z-st.d)
  const run=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>{
    const p=at(from),q=at(to);draw(Math.min(p,q),Math.max(p,q))
  }
  const span=(from:number,to:number,pitch:number,draw:(t:number,i:number)=>void)=>{
    for(let i=Math.ceil(from/pitch-1e-6);i*pitch<=to+1e-6;i++)draw(i*pitch,i)
  }
  const beside=(t:number,reach=mouth)=>Math.abs(Math.abs(t)-bank)<reach
  // The stretches between and beyond the banks.
  const bays=[[-end,-bank-mouth],[-bank+mouth,bank-mouth],[bank+mouth,end]] as const
  const roof=f+3.55,upper=y+2.1

  lid(b,a,z,aprons[0].left,aprons[1].right,y+.16,[at(-bank),at(bank)],[[aprons[0].left,aprons[0].right-lane],[aprons[1].left+lane,aprons[1].right]])
  // Piers and a beam carry the box between the tracks.
  const axis=(aprons[0].right+aprons[1].left)/2
  b.sweep('cement',a,z,[[axis-.14,y+.16],[axis-.14,y-.62],[axis+.14,y-.62],[axis+.14,y+.16]],tint(0x8b918b,1.2),2)
  if(style.partition){
    // A wall with windows, seen beside the trains in the front view of the
    // Seohae Line (Ym81vVETkzY). The windows are placed by estimate.
    const wall=tint(0xb3b0a8,1.25),pitch=8.4,window=1.5
    for(const [low,high] of [[-.41,1],[3.1,y-.62]])run(-end,end,(lo,hi)=>b.sweep('cement',lo,hi,
      [[axis-.14,low,.8],[axis-.14,high],[axis+.14,high],[axis+.14,low,.8]],wall,2.4,2.4))
    for(let t=-end;t<end-1e-6;t+=pitch){
      const l=Math.min(pitch-window,end-t)
      b.box('cement',at(t+l/2),axis,2.05,.28,2.1,l,wall)
    }
  }else span(-end+1,end-1,4.2,t=>b.box('cement',at(t),axis,(y-.62-.41)/2,.28,y-.21,.7,tint(0x8b918b,1.3)))

  for(const [index,p] of aprons.entries()){
    const near=index===0,s=near?1:-1,edge=near?p.right:p.left
    const width=p.right-p.left,x:X=u=>edge-s*u,yaw=s*HALF
    const detail=platformDetails(b.course.line.code,st.stop.code,near?dir:-dir)
    const color=plan.color??detail.tile??survey.tile??0xddd8d1
    const gain=plan.wall==='granite'?17:plan.wall==='tile'?3.1:2.5
    const pale=tint(detail.ceiling??survey.ceiling??0xd0cecb,.86),white=tint(0xe9e8e4,3.1)
    const key=plan.slats?slats(b):plan.wall==='tile'?'square-tile':plan.wall==='granite'?'granite':'paint'
    const repeat=plan.slats?.36:plan.wall==='tile'?.69:1.8

    lining(b,plan,x,s,width,f,roof,at,run,span,bays,key,color,gain,repeat,end,bank)
    if(flush)flat(b,a,z,x,f,roof,y,at,end,span)
    else hood(b,a,z,x,f,roof,y,{},style.hood==='tubes'?silver:white)
    ceiling(b,plan,x,width,roof,pale,style.hood,at,run,span,bays,end,beside,lane)
    if(plan.ads)adverts(b,x,s,f,at,span,end)
    for(const k of [-1,1])access(b,x,width,f,roof,upper,t=>at(k*(bank+t)),
      (from,to,draw)=>run(k*(bank+from),k*(bank+to),draw),white,dir*k,false,false,dir*k>0&&stationHall(st)?hallSill(f):upper,lane,style.mixed,false,undefined,
      style.mixed?undefined:{color:tint(plan.flank??color,plan.wall==='granite'?1.9:gain*.9),tiles:plan.wall==='tile'&&!plan.slats?key:undefined,line:plan.wall==='granite'?plan.stripes?.[0][2]:undefined})
    pavement(b,plan,x,width,f,at,run,span,end,beside,bank,lane)
    if(plan.posts)posts(b,plan.posts,x,f,roof,at,end,beside)

    const {plaque,signs:boards}=style,face=x(width)
    for(const t of plaque.at){
      if(plaque.back!==undefined)b.box(plaque.tall?'steel':'paint',at(t),face+s*.03,f+plaque.y,.06,plaque.h+.06,plaque.w+.06,plaque.back)
      b.face(labels.nameFor(!near),at(t),face+s*.066,f+plaque.y,plaque.w,plaque.h,yaw)
    }
    for(const t of style.maps){
      b.box('rubber',at(t),face+s*.05,f+1.62,.1,1.32,2.7,charcoal)
      b.face(labels.map,at(t),face+s*.103,f+1.52,2.6,.65,yaw)
      b.box('strip',at(t),face+s*.1,f+2.18,.012,.12,2.6,0xd9e6e8)
    }
    if(plan.atlas)for(const t of [-3.75,3.75])wallMaps(b,at(t),face,s,f)
    if(typeof plan.atlas==='number')for(const t of [-10.94,10.94])b.box('paint',at(t),face+s*.012,f+1.72,.02,3.24,.36,plan.atlas)
    if(!plan.ledge)for(const t of style.seats)seat(b,at(t),x(width-.36),f)
    // Lit posters, without a trade name.
    for(const [i,t] of style.ads.entries()){
      const n=(i+index*2)%4
      b.box('steel',at(t),face+s*.05,f+1.55,.1,1.5,1.5,0x60656a)
      b.face(labels.ads[n]??'ad'+n,at(t),face+s*.104,f+1.55,1.4,1.4,yaw,tint(0xffffff,.8))
    }
    for(const t of style.fire){
      const d=at(t)
      b.box('steel',d,face+s*.03,f+1.05,.06,1.6,.86,0xb9bbb9)
      b.box('red',d,face+s*.066,f+1.5,.014,.2,.2,tint(0xb02020,.8))
      b.box('rubber',d+.36,face+s*.066,f+1.05,.014,.12,.04,0x3a3c3d)
      phoneFlag(b,d-.2,face,s,f+2.36,true)
    }
    if(b.course.line.code==='Ki')for(const t of [style.seats[0],style.seats[style.seats.length-1]])wireBin(b,at(t+(t>0?1.7:-1.7)),x(width-.36),f)
    for(const t of style.vend){
      b.box('paint',at(t),x(width-.42),f+.92,.72,1.84,.8,plaque.tall?0x3b6da8:0xeef0ee)
      b.box('light',at(t),x(width-.79),f+1.3,.02,.84,.62,0xb9cbd6)
    }
    for(const t of style.doors)if(Math.abs(t)<end-.6){
      b.box('steel',at(t),face+s*.03,f+1.05,.06,2.1,.98,plaque.tall?0xb6b8b6:0x9b9c9a)
      b.box('rubber',at(t+.36),face+s*.07,f+1.02,.03,.13,.05,0x2f3133)
    }

    const hang=(t:number,u:number,w:number,h:number,k:number,key:string|((v:number)=>string),dark:number,deep=.15)=>{
      for(const o of [-.32,.32])b.box('rubber',at(t),x(u+o*w),(roof+h)/2,.032,roof-h,.032,0x24262a)
      b.box('rubber',at(t),x(u),h,w+.08,k+.07,deep,dark)
      for(const v of [-1,1])b.face(typeof key==='string'?key:key(v),at(t)+v*(deep/2+.007),x(u),h,w,k,v>0?PI:0)
    }
    // The arrow points to the doors on either face.
    const draw=b.course.line.code==='Ki'?seohaeGuide:incheon1Guide
    const guide=(v:number)=>draw(b,st,near,v*s*b.course.layoutSign(st.d)<0)
    for(const t of boards.platform)hang(t,2.1,boards.width,f+2.68,boards.tall??boards.width*.192,guide,boards.dark,boards.deep)
    const seohae=b.course.line.code==='Ki'
    for(const t of boards.exit){
      // On the Seohae Line the arrow leaves the doors for the stairs.
      if(seohae&&seohaeExit(b,st,'left'))hang(t,2.1,1.64,f+2.68,.44,v=>seohaeExit(b,st,v*s*b.course.layoutSign(st.d)>0?'right':'left')!,0x2b2a26)
      else if(!seohae&&incheon1Exit(b,st))hang(t,2.2,1.3,f+2.68,.42,()=>incheon1Exit(b,st)!,0x2b2a26)
      else hang(t,2.3,2.08,f+2.68,.44,labels.exit,0xe9c51d)
    }
    if(seohae&&seohaeExit(b,st,'ahead'))for(const t of [-44.2,44.2])if(Math.abs(t)<end-1)hang(t,2.2,2.6,f+2.7,.44,()=>seohaeExit(b,st,'ahead')!,0x2b2a26)
    for(const t of boards.led)hang(t,2,2.1,f+2.7,.6,labels.led,0x15171a)
  }
}

/** Emergency telephone flag beside the hydrant, square to the wall: red on
 * Incheon Line 1 (#23123, #1097) and the Seohae Line (#389, #6166), green with
 * a cross on Incheon Line 2 (#23128, #23132). `x` is the face of the wall. */
export function phoneFlag(b:Batch,d:number,x:number,s:number,h:number,red:boolean){
  const key='Emergency phone '+(red?'red':'green')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(256,208,(p,w,k)=>{
    p.fillStyle=red?'#b3202c':'#1f8a43';p.fillRect(0,0,w,k)
    p.strokeStyle='#f4f4f1';p.lineWidth=5;if(red)p.strokeRect(8,8,w-16,k-16)
    // Handset.
    const m=red?70:104
    p.lineWidth=25;p.lineCap='round';p.beginPath();p.arc(154,m,64,Math.PI*.72,Math.PI*1.28);p.stroke()
    p.lineWidth=31;p.beginPath();p.moveTo(112,m-50);p.lineTo(128,m-44);p.moveTo(112,m+50);p.lineTo(128,m+44);p.stroke()
    p.fillStyle='#f4f4f1'
    if(red){p.textAlign='center';p.textBaseline='middle';p.font='700 44px Seoul,sans-serif';p.fillText('비상전화',w/2,170)}
    else{p.fillRect(186,30,16,48);p.fillRect(170,46,48,16)}
  }))
  b.ownSign(key)
  b.box('paint',d,x+s*.25,h,.44,.36,.05,0xe9e9e4)
  for(const k of [-1,1])b.face(key,d+k*.027,x+s*.25,h,.42,.34,k>0?PI:0)
}

// Clear bag in a ring of steel bars (#389, #516).
function wireBin(b:Batch,d:number,x:number,f:number){
  const h=.72,r=.25
  b.pole('glass',d,x,f+h/2+.03,r-.02,h-.08,0xdfe6e6)
  for(const o of [.03,h])b.pole('steel',d,x,f+o,r,.035,0xaeb2b2)
  b.pole('rubber',d,x,f+h+.012,r-.04,.012,0x2c2f31)
  for(let i=0;i<8;i++){
    const t=i*PI/4
    b.box('steel',d+Math.cos(t)*r,x+Math.sin(t)*r,f+h/2,.018,h,.018,0xaeb2b2)
  }
}

// Light boxes hang aslant from the row of tubes over the doors (#980, #29104,
// #29107). The prints are plain; their size and pitch are estimates.
const prints=[['#c8323c','이 자리에 광고를 싣습니다'],['#5a3f8c','광고 자리 안내'],['#2f6fb0','승강장 광고 모집']] as const
function adverts(b:Batch,x:X,s:number,f:number,at:At,span:Span,end:number){
  const tilt=.32,h=f+3.02,u=.86
  span(-end+5,end-5,15.2,(t,i)=>{
    const [ground,text]=prints[((i%3)+3)%3],key='Hood advert '+ground
    if(!b.kit.has(key))b.kit.sign(key,canvasMap(1024,328,(p,w,k)=>{
      p.fillStyle=ground;p.fillRect(0,0,w,k)
      p.fillStyle='#ffffff';p.textAlign='center';p.textBaseline='middle'
      p.font='700 82px Seoul,sans-serif';p.fillText(text,w/2,k/2,w-90)
    }))
    b.ownSign(key)
    b.box('steel',at(t),x(u),h,.12,.9,2.62,0xb9bcbe,0,0,s*tilt)
    b.face(key,at(t),x(u+.064*Math.cos(tilt)),h-.064*Math.sin(tilt),2.5,.8,-s*HALF,0xffffff,tilt)
  })
}

export type At=(t:number)=>number
export type Run=(from:number,to:number,draw:(lo:number,hi:number)=>void)=>void
export type Span=(from:number,to:number,pitch:number,draw:(t:number,i:number)=>void)=>void
type Bays=readonly (readonly [number,number])[]

// The wall between the stairs may bend over the platform; beside them it
// rises straight to the hall above.
const bend:readonly (readonly [number,number])[]=[[0,0],[0,2.5],[.05,2.72],[.2,3],[.5,3.28],[1,3.48],[1.36,3.55]]

function lining(b:Batch,plan:Plan,x:X,s:number,width:number,f:number,roof:number,at:At,run:Run,span:Span,
  bays:Bays,key:string,color:number,gain:number,repeat:number,end:number,bank:number){
  const shade=key==='granite'?stone(color,gain):tint(color,gain)
  const straight=(lo:number,hi:number)=>b.sweep(key,lo,hi,[[x(width),f,.62],[x(width),f+.9,.86],[x(width),f+2.2,1.02],[x(width),roof,.84]],shade,repeat,2.4)
  if(plan.curved){
    for(const [from,to] of bays)run(from,to,(lo,hi)=>b.sweep(key,lo,hi,
      bend.map(([u,h],i)=>[x(width-u),f+h,[.7,1,1.02,1,.96,.9,.86][i]]),shade,repeat,2.4))
    for(const k of [-1,1]){
      run(k*(bank-mouth),k*(bank+mouth),straight)
      // The gable where the bend ends.
      for(const t of [bank-mouth,bank+mouth])b.box('paint',at(k*t),x(width-.68),f+3.27,1.36,.56,.04,shade)
    }
  }else run(-end,end,straight)
  const skin=x(width)+s*.012,face=(t:number,h:number,l:number,k:number,c:number)=>
    b.box('paint',at(t),x(width)+s*.008,f+h,.008,k,l,tint(c,gain))
  run(-end,end,(lo,hi)=>{
    b.sweep('granite',lo,hi,[[x(width)+s*.03,f],[x(width)+s*.03,f+.13],[x(width),f+.13]],0x343536)
    for(const [h,k,c] of plan.stripes??[])b.sweep(key==='granite'?'paint':key,lo,hi,
      [[x(width)+s*.01,f+h],[x(width)+s*.01,f+h+k]],tint(c,key==='granite'?2.6:gain),repeat,2.4)
  })
  if(plan.dado)run(-end,end,(lo,hi)=>b.sweep('granite',lo,hi,
    [[x(width)+s*.02,f+.13],[x(width)+s*.02,f+plan.dado![0]],[x(width),f+plan.dado![0]]],stone(plan.dado![1],10),1.8,2.4))
  if(plan.wall!=='tile'){
    const row=plan.wall==='granite'?.6:plan.stripes?1.1:.9,column=plan.wall==='granite'?1.2:plan.stripes?2.4:1.8
    run(-end,end,(lo,hi)=>{for(let h=row;h<(plan.curved?2.5:3.4);h+=row)
      b.sweep('base',lo,hi,[[skin,f+h],[skin,f+h+.01]],joint)})
    const top=plan.curved?2.5:3.55
    if(plan.motif!=='arcs')span(-end+.2,end-.2,column,t=>b.box('base',at(t),skin,f+top/2,.01,top,.009,joint))
  }
  if(plan.pier)span(-end+4.2,end-1,8.4,t=>b.box('granite',at(t),x(width)+s*.02,(f+roof)/2,.04,roof-f,.8,stone(plan.pier!,14)))
  const free=(t:number)=>Math.abs(Math.abs(t)-bank)>mouth+1
  if(plan.motif==='drip')span(-end+2,end-3,11.5,(t,i)=>{
    if(!free(t)||!free(t+1.6))return
    // Blue tiles hang from the ceiling in columns of uneven length.
    for(let j=0;j<10;j++){
      const l=.46+((j*j*5+i*i*3+j*7)%8)*.23
      face(t+j*.1725,3.45-l/2,.155,l,0x7fa9cf)
    }
  })
  if(plan.motif==='steps')span(-end+1,end-3,5.52,t=>{
    if(!free(t)||!free(t+2.6))return
    for(let j=0;j<12;j++)face(t+j*.23,2.9-j*.23,.23,.23,0x6ba3cc)
  })
  // Red tiles climb the wall in crossing flights (#23122 at Gyesan).
  if(plan.motif==='crosses')span(-end+2,end-3,8.28,t=>{
    if(!free(t-1.3)||!free(t+1.3))return
    for(let j=0;j<14;j++)for(const k of [-1,1])if(j!==6||k>0)face(t+k*(j-6)*.17,3.2-j*.21,.17,.21,0x9c4a3c)
  })
  // Blue tiles in stepped wedges under a broken line, between two short
  // ladders (#25582 at Bupyeong-gu Office).
  if(plan.motif==='tees')span(-end+2,end-3,8.28,t=>{
    if(!free(t-2.7)||!free(t+2.7))return
    const blue=0x5d80cf
    for(const [j,l] of [1.72,1.38,1.04,.69].entries())face(t,2.93-j*.21,l,.2,blue)
    for(let j=0;j<4;j++)face(t,2-j*.27,.35,.17,blue)
    for(const k of [-1,1]){
      for(const u of [1.12,1.42,1.72])face(t+k*u,2.93,.17,.2,blue)
      for(let j=0;j<4;j++)face(t+k*2.6,2.93-j*.31,.17,.2,blue)
    }
  })
  if(plan.ledge)span(-end+1.05,end-1.05,2.1,t=>{
    // It stops at doors and hydrants.
    if(!free(t-1)||!free(t+1)||[-20.3,21.6,-70.4,70.4,5.6].some(v=>Math.abs(v-t)<1.6))return
    b.box('granite',at(t),x(width-.2),f+.21,.4,.42,2.08,stone(0xb7b5b6,6))
    b.box('granite',at(t),x(width-.21),f+.44,.43,.05,2.1,stone(0xc3c1c2,6))
  })
  if(plan.motif==='plaid')run(-end,end,(lo,hi)=>{
    // Slate-coloured courses cross the white field.
    for(let h=.46;h<3.4;h+=.92)b.sweep(key,lo,hi,[[x(width)+s*.008,f+h],[x(width)+s*.008,f+h+.115]],tint(0x767c80,gain),repeat,2.4)
  })
  if(plan.motif==='plaid')span(-end+.3,end-.3,.92,t=>free(t)?b.box('paint',at(t),x(width)+s*.009,f+1.77,.006,3.5,.1,tint(0x767c80,gain)):undefined)
  if(plan.motif==='deltas'){
    // Navy triangles rest on the band; a slim dark post carrying a bowl
    // lamp stands at the foot of each (Bupyeong).
    const p=(t:number,h:number)=>b.coord(at(t),x(width)+s*.012,f+h)
    span(-end+2,end-2,4.5,t=>{
      if(!free(t)||!free(t+1.3)||!free(t-1.3))return
      b.quad('paint',p(t-.3,2.06),p(t+.3,2.06),p(t+1.25,3.2),p(t-1.25,3.2),tint(navyTile,1.3))
      b.pole('granite',at(t),x(width-.14),f+1.35,.14,2.7,0x4a4648)
      b.pole('lamp',at(t),x(width-.14),f+2.79,.2,.13,0xffe9c4)
    })
  }
  // Upright panels along the bent wall, `tones` in turn.
  const panels=(from:number,tones:readonly (readonly [number,number])[])=>{
    let t=from
    for(const [l,c] of tones){
      const q=t
      run(q,q+l,(lo,hi)=>b.sweep('paint',lo,hi,bend.map(([u,h])=>[x(width-u-.012),f+Math.max(.14,h-.012)]),tint(c,gain),1,2.4))
      t+=l
    }
  }
  if(plan.motif==='arcs'){
    const tones=(plan.tones??[]).map(c=>[1.15,c] as const),pitch=(tones.length+1)*1.15
    span(-end+1,end-3,pitch,t=>{if(free(t)&&free(t+pitch-1.15))panels(t,tones)})
  }
  // Ganseogogeori: grey strips frame a pink one, split by a dark slot under a
  // brass bowl (#6099, #18937).
  if(plan.motif==='bows')span(-end+1,end-3,6.9,t=>{
    if(!free(t)||!free(t+1.9))return
    panels(t,[[.55,0xaeb0b0],[.8,0xdba38d],[.55,0xaeb0b0]])
    const m=t+.95
    b.box('rubber',at(m),x(width-.02),f+1.36,.02,2.4,.06,0x33291d)
    b.pole('steel',at(m),x(width-.07),f+2.5,.075,.16,0x7b6335)
  })
}

// Flat hood of the later stations: plain panels up to the ceiling.
export function flat(b:Batch,a:number,z:number,x:X,f:number,roof:number,y:number,at:At,end:number,span:Span){
  const sill=f+3.21,skin=tint(0xd2d2d0,3)
  b.sweep('base',a,z,[[x(.05),sill,.4],[x(.05),y+.16,.3]],0x9b9d9e)
  b.sweep('paint',a,z,[[x(.312),f+2.905,.8],[x(.314),sill,.86],[x(.322),roof,1]],skin)
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(u),h)
  span(-end+.5,end-.5,2.1,t=>b.quad('base',p(t-.007,.306,sill),p(t+.007,.306,sill),p(t+.007,.326,roof),p(t-.007,.326,roof),joint))
}

/** Whether the lamps show in the floor of the station around `d`. */
export const mirrors=(b:Batch,d:number)=>floorFinish(b.course.line.code,b.course.nearest(d).stop.code,false)==='paving-gloss'

/** A ceiling light mirrored in the polished floor, fixed below its lamp. */
export function glint(b:Batch,d:number,x:number,f:number,w:number,l:number,power=5){
  b.face('reflection',d,x,f+.021,w*1.25,l*.8,0,tint(0xffffff,power),-HALF)
}

export function ceiling(b:Batch,plan:Plan,x:X,width:number,roof:number,pale:ReturnType<typeof tint>,style:Style['hood'],
  at:At,run:Run,span:Span,bays:Bays,end:number,beside:(t:number,reach?:number)=>boolean,inner=aisle){
  const from=style==='flat'?.32:style==='cove'?.98:.62,deep=plan.curved?width-1.36:width
  const lit=(lo:number,hi:number,u:number,v:number)=>b.sweep('light',lo,hi,[[x(u),roof,.8],[x((u+v)/2),roof,1],[x(v),roof,.82]],pale,1,2.1)
  const f=roof-3.55,gloss=mirrors(b,at(0))
  // The unbroken light over the doors lies as one pale streak on the stone.
  if(gloss&&style!=='flat')run(-end+.3,end-.3,(lo,hi)=>b.sweep('reflection',lo,hi,[[x(1.06),f+.021],[x(1.4),f+.021]],tint(0xffffff,3),.34))
  run(-end,end,(lo,hi)=>lit(lo,hi,from,inner))
  for(const [p,q] of bays)run(p,q,(lo,hi)=>lit(lo,hi,inner,deep))
  const across=(t:number)=>beside(t)?inner:deep
  if(plan.middle){
    const [u,edge,color]=plan.middle,shade=tint(color,.8),v=deep-edge
    const sheet=(lo:number,hi:number,l:number,r:number)=>b.sweep('light',lo,hi,[[x(l),roof-.004],[x(r),roof-.004]],shade,1,2.1)
    run(-end,end,(lo,hi)=>sheet(lo,hi,u,Math.min(inner,v)))
    if(v>inner)for(const [p,q] of bays)run(p,q,(lo,hi)=>sheet(lo,hi,inner,v))
    // Narrow slats run along the platform on both sides.
    const slat=(q:number)=>(lo:number,hi:number)=>b.sweep('paint',lo,hi,[[x(q),roof-.006],[x(q+.014),roof-.006]],0x8b8f8b)
    for(let q=from+.17;q<u;q+=.17)run(-end,end,slat(q))
    for(let q=v+.17;q<deep;q+=.17)for(const [p,z] of bays)run(p,z,slat(q))
  }
  const seam=plan.trim??0x77797a,thick=plan.trim?.05:.012
  if(plan.ceiling==='panel'){
    for(let u=1.2;u<deep;u+=1.2){
      if(plan.middle&&(u<plan.middle[0]||u>deep-plan.middle[1]))continue
      const line=(lo:number,hi:number)=>b.sweep('paint',lo,hi,[[x(u),roof-.006],[x(u+thick),roof-.006]],seam)
      if(u<inner)run(-end,end,line)
      else for(const [p,q] of bays)run(p,q,line)
    }
    const start=from,p=(t:number,u:number)=>b.coord(at(t),x(u),roof-.007)
    span(-end+.3,end-.3,1.2,t=>{const m=plan.middle,from=m?m[0]:start,v=m?Math.min(across(t),deep-m[1]):across(t),e=thick/2;b.quad('paint',p(t-e,from),p(t+e,from),p(t+e,v),p(t-e,v),seam)})
  }else if(plan.ceiling==='slats')span(-end+.1,end-.1,.46,t=>{
    // Narrow metal strips lie across the platform with open joints.
    const v=across(t);b.box('rubber',at(t),x((from+v)/2),roof-.004,v-from,.006,.035,0x55534e)
  })
  else span(-end+.6,end-.6,1.2,(t,i)=>{
    const v=across(t)
    b.box('paint',at(t+.6),x((from+v)/2),roof-.005,v-from,.008,.014,seam)
    for(let u=1.55;u<v-.4;u+=1.2){
      const p=(o:number,q:number,h:number)=>b.coord(at(t)+o,x(u)+q,roof-h)
      if(plan.ceiling==='domes'){
        // Raised rings of two sizes alternate.
        const r=(i+Math.round(u))%2?.44:.27
        for(const [k,h,c] of [[1,.012,tint(0xb3a78e,.86)],[.72,.018,pale]] as const){
          octagon(b,at,x,t,u,r*k,roof-h,'light',c)
        }
      }else for(const [e,h,c] of [[.46,.012,tint(0xb3a482,.86)],[.38,.018,pale]] as const)
        b.quad('light',p(-e,-e,h),p(e,-e,h),p(e,e,h),p(-e,e,h),c)
    }
  })
  if(plan.field)span(-end+2,end-3,plan.field===0xc9b23c?2.4:4.8,(t,i)=>{
    const wide=plan.field===0xc9b23c?1.2:.6+(i%2+2)%2*.6
    const u=plan.field===0xc9b23c?4.75:(i%2?2.95:4.1)
    if(beside(t)&&u+.6>inner)return
    b.box('light',at(t),x(u),roof-.009,1.18,.01,wide,tint(plan.field!,.8))
  })
  // Drums of polished steel, one between every three lights (#2038, #6117).
  if(plan.drums)span(-end+5,end-5,8.4,t=>{
    if(plan.drums!>inner-.4&&beside(t,mouth+.8))return
    b.pole('steel',at(t),x(plan.drums!),roof-.15,.42,.3,0xb9bab6)
    b.pole('rubber',at(t),x(plan.drums!),roof-.306,.33,.012,0x55564f)
  })
  // Twin tubes run along the head of the rounded hood.
  if(style==='cove')run(-end,end,(lo,hi)=>{
    // One unbroken diffuser fills the gap between hood and ceiling.
    b.sweep('strip',lo,hi,[[x(.62),roof+.02],[x(.94),roof+.02]],0xffffff)
    b.sweep('paint',lo,hi,[[x(.94),roof+.02],[x(.94),roof-.012],[x(.98),roof-.012],[x(.98),roof]],0xd9dad9)
  })
  if(style==='tubes')run(-end,end,(lo,hi)=>{
    b.sweep('steel',lo,hi,[[x(.6),roof-.05],[x(.6),roof-.1],[x(.86),roof-.1],[x(.86),roof]],0x8d8f90)
    for(const u of [.65,.75])b.sweep('strip',lo,hi,[[x(u),roof-.106],[x(u+.055),roof-.106]],0xffffff)
  })
  if(style==='tubes')span(-end+.7,end-.7,1.4,t=>b.box('steel',at(t),x(.73),roof-.1,.26,.03,.07,0x7b7d7e))
  for(const [kind,u,pitch] of plan.lamps){
    if(u>deep-.4)continue
    span(-end+.8,end-.8,pitch,t=>{
      if(u>inner-.3&&beside(t,mouth+.8))return
      const d=at(t),q=x(u)
      if(gloss)glint(b,d,q,f,...(kind==='disc'?[.3,.34]:kind==='square'?[.57,.8]:kind==='cross'?[1.24,.3]:kind==='short'?[.3,.75]:[.3,1.5]) as [number,number])
      if(kind==='disc'){b.pole('lamp',d,q,roof-.008,.11,.02,0xf4f6ff);return}
      if(kind==='square'){b.box('steel',d,q,roof-.01,.64,.02,.64,0xc6c8c8);b.box('lamp',d,q,roof-.024,.57,.012,.57,0xeef3ff);return}
      const cross=kind==='cross',w=cross?1.24:.3,l=cross?.3:kind==='short'?.62:1.24
      b.box('steel',d,q,roof-.012,w+.05,.024,l+.05,0xb8babb)
      for(const v of [-.07,.07])b.box('lamp',d+(cross?v:0),q+(cross?0:v),roof-.03,cross?w:.075,.014,cross?.075:l,0xeaf2ff)
    })
  }
  if(style==='cove'){
    span(-end+2,end-2,5.6,t=>{for(const u of [1.75,4.35])if(u<inner||!beside(t,mouth+.6))
      for(const [r,h,c] of [[.3,.014,0x8e9092],[.24,.02,0xd8d9d8],[.13,.026,0x9b9d9e]] as const)octagon(b,at,x,t,u,r,roof-h,'paint',c)})
    return
  }
  // A square grille hangs between each two of the short lights (#23126).
  const short=plan.lamps.find(([k])=>k==='short')
  span(-end+3,end-3,short?short[2]:8.4,t=>{
    if(plan.cowls)return cowl(b,at,x,t+1.9,1.9,roof)
    if(short){
      b.box('steel',at(t+short[2]/2),x(short[1]),roof-.012,.42,.02,.42,0xb5b7b6)
      for(let i=0;i<4;i++)b.box('rubber',at(t+short[2]/2),x(short[1]-.15+i*.1),roof-.024,.035,.008,.36,0x3b3d3e)
      return
    }
    b.box('steel',at(t+1.9),x(1.7),roof-.012,.62,.02,.62,0xb5b7b6)
    for(let i=0;i<4;i++)b.box('rubber',at(t+1.9),x(1.48+i*.147),roof-.024,.05,.008,.54,0x3b3d3e)
  })
}

// A flat round plate of sixteen sides, on the floor or below the ceiling.
function plate(b:Batch,at:At,x:X,t:number,u:number,r:number,h:number,key:string,c:number|ReturnType<typeof tint>){
  const p=(i:number)=>b.coord(at(t)+Math.cos(PI*i/8)*r,x(u)+Math.sin(PI*i/8)*r,h)
  for(let i=0;i<7;i++)b.quad(key,p(i),p(i+1),p(14-i),p(15-i),c)
}

/** A round air outlet: rings round a dark gap (#1058, #4287). */
export function cowl(b:Batch,at:At,x:X,t:number,u:number,roof:number){
  for(const [r,h,c] of [[.32,.012,0xb9bbbb],[.27,.018,0x4a4c4d],[.24,.024,0xd5d6d5]] as const)plate(b,at,x,t,u,r,roof-h,'paint',c)
}

// A flat eight-sided plate below the ceiling.
function octagon(b:Batch,at:At,x:X,t:number,u:number,e:number,h:number,key:string,c:number|ReturnType<typeof tint>){
  const g=e*.414,p=(o:number,q:number)=>b.coord(at(t)+o,x(u)+q,h)
  b.quad(key,p(-e,-g),p(-g,-e),p(g,-e),p(e,-g),c)
  b.quad(key,p(-e,-g),p(e,-g),p(e,g),p(-e,g),c)
  b.quad(key,p(-e,g),p(e,g),p(g,e),p(-g,e),c)
}

export function posts(b:Batch,post:Post,x:X,f:number,roof:number,at:At,end:number,beside:(t:number,reach?:number)=>boolean,u=3.95){
  const h=roof-f,glow=post.dim??1
  // Tiles need facets as wide as two of them; the joints then stay true.
  const drum=(t:number,r:number,lo:number,hi:number,color:number,key=post.bond?'wall-brick':'square-tile')=>{
    const n=post.bond?18:post.zigzag?12:11,at_=(i:number,k:number)=>{
      const q=2*PI*i/n;return b.coord(at(t)+Math.cos(q)*r,x(u)+Math.sin(q)*r,f+k)
    }
    for(let i=0;i<n;i++)b.quad(key,at_(i,lo),at_(i+1,lo),at_(i+1,hi),at_(i,hi),tint(color,3*glow),post.bond?.426:post.fine?.345:.69)
  }
  for(let i=-8;i<=8;i++){
    const t=i*8.4,d=at(t)
    if(Math.abs(t)>end-3||beside(t,rail+1.3)||post.few&&!beside(t,rail+1.3+8.4))continue
    if(post.halo){
      plate(b,at,x,t,u,1.3,f+.005,'granite',stone(post.halo,4.6))
      plate(b,at,x,t,u,.96,f+.008,'granite',stone(0xaca7a1,4.6))
    }
    if(post.crown)plate(b,at,x,t,u,1.12,roof-.034,'paint',tint(0xb9bab8,1.7))
    if(post.kind==='tile'){
      drum(t,.61,0,h,post.color)
      for(const [q,k,c] of post.stripes??[])drum(t,.617,q,q+k,c)
      if(post.zigzag)for(let i=0;i<12;i++){
        // The band rises over two facets and falls over the next two.
        const p=(j:number,k:number)=>b.coord(d+Math.cos(PI*j/6)*.618,x(u)+Math.sin(PI*j/6)*.618,f+k)
        const lo=[.4,.85,1.3,.85][i%4],hi=[.85,1.3,.85,.4][i%4]
        b.quad('square-tile',p(i,lo),p(i+1,hi),p(i+1,hi+.26),p(i,lo+.26),tint(post.zigzag,3*glow),.345)
      }
      b.pole(post.base?'steel':'granite',d,x(u),f+.07,.63,.14,post.base??0x2f3031)
    }else if(post.kind==='enamel'){
      b.pole('paint',d,x(u),f+h/2,.55,h,tint(post.color,2.5))
      b.pole(post.base?'steel':'granite',d,x(u),f+.07,.57,.14,post.base??0x2f3031)
      for(const q of post.rings?post.sash?[1.1,2.2,2.86]:[.95,2.55]:[.9,1.8,2.7]){const g=post.rings?.035:.006;band(b,post.rings?'steel':'base',d,x(u),f+q-g,f+q+g,.575,post.rings?0xc3c5c5:joint)}
      if(post.sash)b.pole('paint',d,x(u),f+2.53,.556,.62,tint(post.sash,2.6))
    }else if(post.kind==='chamfer'){
      // Stone posts of the City Hall platform: cut corners, a violet drum
      // above the shaft and globes on brackets.
      const e=.52,g=.3,top=2.95,ring=[[-e,-g],[-g,-e],[g,-e],[e,-g],[e,g],[g,e],[-g,e],[-e,g]]
      const p=(i:number,k:number,o=1)=>b.coord(d+ring[i%8][0]*o,x(u)+ring[i%8][1]*o,f+k)
      for(let i=0;i<8;i++){
        b.quad('granite',p(i,0),p(i+1,0),p(i+1,top),p(i,top),stone(post.color,14))
        for(const q of [.7,1.45,2.2])b.quad('base',p(i,q,1.004),p(i+1,q,1.004),p(i+1,q+.016,1.004),p(i,q+.016,1.004),joint)
      }
      b.pole('granite',d,x(u),f+.07,.63,.14,0x2f3031)
      b.pole('paint',d,x(u),f+(top+h)/2,.47,h-top,tint(0x6a5f70,1.6))
      for(const k of [-1,1]){
        b.box('rubber',d+k*.64,x(u),f+2.42,.05,.05,.26,0x2c2e30)
        globe(b,d+k*.72,x(u),f+2.6,.16)
      }
    }else if(post.kind==='panel'){
      b.box('paint',d,x(u),f+h/2,.92,h,.92,tint(post.color,2.5))
      b.box('granite',d,x(u),f+.065,.96,.13,.96,post.base??0x343536)
      if(post.sash)b.box('paint',d,x(u),f+2.8,.93,.42,.93,tint(post.sash,2.6))
      if(post.rings)for(const q of [1.3,2.57,3.03])b.box('steel',d,x(u),f+q,.945,.05,.945,0xc3c5c5)
      else for(const q of [.9,1.8,2.7])b.box('base',d,x(u),f+q,.928,.01,.928,joint)
    }else{
      const tile=post.kind==='mosaic'
      if(tile)for(const k of [-1,1]){
        const p=(o:number,q:number,g:number)=>b.coord(at(t)+o,x(u)+q,f+g)
        b.quad(mosaic(b),p(-.5,k*.5,0),p(.5,k*.5,0),p(.5,k*.5,h),p(-.5,k*.5,h),tint(post.color,glow),mosaicPitch)
        b.quad(mosaic(b),p(k*.5,-.5,0),p(k*.5,.5,0),p(k*.5,.5,h),p(k*.5,-.5,h),tint(post.color,glow),mosaicPitch)
      }else b.box('granite',d,x(u),f+h/2,1,h,1,stone(post.color,14))
      b.box('granite',d,x(u),f+.07,1.04,.14,1.04,0x2f3031)
      if(!tile)b.box('paint',d,x(u),f+2.86,1.03,.1,1.03,0x3f3c3b)
      if(post.sash)for(const k of [-1,1])b.box('light',d+k*.52,x(u),f+1.5,.8,1.5,.04,tint(post.sash,.8))
    }
  }
}

/** Whether a doorway of the stopped train lies within reach of t metres. */
function besideDoor(c:Course,t:number,reach=1.05){
  const l=c.line.train.length,n=c.line.train.count
  return Array.from({length:n},(_,i)=>(i-(n-1)/2)*l).some(o=>c.line.train.doors.some(d=>Math.abs(t-o-d)<reach))
}

export function pavement(b:Batch,plan:Plan,x:X,width:number,f:number,at:At,run:Run,span:Span,end:number,beside:(t:number,reach?:number)=>boolean,bank:number,inner=aisle){
  const dark=plan.inlay??0x55504e,wide=(t:number)=>beside(t,rail)?inner:width
  const key=mirrors(b,at(0))?'paving-gloss':'granite',shade=(c:number,gain:number)=>key==='granite'?stone(c,gain):c
  const tile=(t:number,u:number,w:number,l:number,c=dark)=>b.box(key,at(t),x(u),f+.004,w,.007,l,shade(c,4))
  if(plan.floor==='bars')span(-end+1,end-1,4.8,t=>{const w=wide(t);tile(t,(w+.95)/2,w-.95,.3)})
  if(plan.floor==='bands')span(-end+4,end-2,9,t=>{
    // Next to a doorway the band stops at the warning tiles. Elsewhere it
    // meets the screens (Commons, Siheung Neunggok 02).
    const w=wide(t),from=besideDoor(b.course,t)?.8:.16
    tile(t,(w+from)/2,w-from,.3,0x3a393b)
  })
  if(plan.floor==='studs')span(-end+1,end-1,1.2,(t,i)=>{for(let u=1.5+(i&1)*.6;u<wide(t)-.2;u+=1.2)tile(t,u,.1,.1)})
  // Diamonds of pinkish stone, about four slabs each.
  const gem=(t:number,u:number,e:number,c:number)=>{
    const p=(o:number,q:number)=>b.coord(at(t)+o,x(u)+q,f+.006)
    b.quad(key,p(-e,0),p(0,e),p(e,0),p(0,-e),shade(c,4.8))
  }
  if(plan.floor==='diamonds')span(-end+1.5,end-1.5,1.8,t=>{for(let u=1.9;u+.88<wide(t);u+=1.8)gem(t,u,.88,0xb79c8f)})
  if(plan.floor==='gems')span(-end+2,end-2,3.6,(t,i)=>{const u=i&1?2.2:4.3;if(u+.7<wide(t))gem(t,u,.7,0x7d4f47)})
  // Single grey slabs, scattered.
  if(plan.floor==='chips')span(-end+1,end-1,1.8,(t,i)=>{
    const u=1.5+Math.abs(i*7)%8*.6
    if(u+.3<wide(t))tile(t,u,.3,.6,Math.abs(i)%3?0xb5b2ad:0x6f6c6a)
  })
  // Triangles of pink and dark stone lie scattered (#5570, #5572).
  if(plan.floor==='shards')span(-end+1,end-1,1.2,(t,i)=>{
    const u=1.6+Math.abs(i*5)%7*.6,e=.3,o=i&1?1:-1
    if(u+e>wide(t)-.1)return
    const p=(d:number,q:number)=>b.coord(at(t)+d,x(u)+q,f+.006)
    b.quad(key,p(-e,-e*o),p(e,-e*o),p(0,e*o),p(0,e*o),shade(Math.abs(i)%3?0xb58f80:0x625c58,4.8))
  })
  // Single slabs of terracotta in every other row (#18811, #25423).
  if(plan.floor==='patches')span(-end+1,end-1,1.8,(t,i)=>{for(let u=1.7+(i&1)*1.2;u+.3<wide(t);u+=2.4)tile(t,u,.6,.6)})
  // Two lanes of pink stone run the whole way. The guide line lies between
  // them away from the stairs (#27925, #18810).
  if(plan.floor==='lanes'){
    for(const u of [1.75,2.85])run(-end,end,(lo,hi)=>b.sweep(key,lo,hi,[[x(u),f+.004],[x(u+.6),f+.004]],shade(dark,4),.6))
    run(-bank+15,bank-15,(lo,hi)=>b.sweep('ribs',lo,hi,[[x(2.45),f+.009],[x(2.75),f+.009]],0xfbd484,.3))
  }
  // A ribbed line passes the stairs on the side of the doors (Choji: Commons,
  // 20260905 서해선 초지역 승강장 원시 방면). The middle of the platform has none.
  if(plan.lane)for(const k of [-1,1])run(k*(bank-13.7),k*(bank+14.4),(lo,hi)=>
    b.sweep('ribs',lo,hi,[[x(plan.lane!-.15),f+.009],[x(plan.lane!+.15),f+.009]],0xfbd484,.3))
  // Tactile lines before the first treads.
  for(const k of [-1,1])for(const j of [-1,1]){
    const t=k*(bank+j*13.4+(j>0?.7:0))
    b.box('bumps',at(t),x((inner+width)/2),f+.013,width-inner-.2,.025,.3)
  }
}
