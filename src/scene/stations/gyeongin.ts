import {baegunCutting} from './baegun-cutting.ts'
import {closedFace} from '../split-side.ts'
import type {Course,Platform} from '../../course.ts'
import type {Apron} from '../openStation.ts'
import {belowConcourse,catenary,layDeck,overpass,stairs,windowWall} from '../openStation.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import {platformEnd} from '../turnout.ts'
import {support,suspension,supports} from '../catenary.ts'
import {gapAt,sidingAt} from '../way.ts'
import {HALF,PI,type Batch,type ProfilePoint} from '../geometry.ts'
import type {signs} from '../signs.ts'
import {baebangHall,bound,bucheonTiles,jemulpoCeiling,pavingPattern,platformBack,stoneDado} from './platform-backs.ts'
import {besideYard,covers,forms,middle,shed,slab,type Form,type Hall} from './gyeongin-halls.ts'
import {onyangSides,onyangWidth} from './onyang.ts'
import {oryuDong} from './oryudong.ts'
import {finishPitch} from '../platform-finish.ts'
import {gasanPosts,gasanStreet} from './gasan-hall.ts'
import {hangGuide} from './direction-boards.ts'
import {pylon} from './forecourt.ts'
import {vergeLand} from '../verge.ts'
import {hoegiPiers,hoegiStair} from './hoegi-stair.ts'
import {drawDongincheon} from './dongincheon.ts'
import {drawOsanCentre,osanFront} from './osan-centre.ts'
import {arcade,archFront,bugaePorch,juanBulge,juanFront,barrelStair,byeongjeomFront,curvedEnd,dongamFront,bowedFront,discSign,floatingRoof,oriel,risingEnd,sweptRoof,brow,frontBlock,frontMouth,jiksanFront,hallFront,hallRoof,liftTower} from './hall-front.ts'
import {doorHead,doorSpan,trackD,type Hall as TicketHall} from '../concourse.ts'
import {deckShell,planDeckHall,planEndHall,planUnderHall} from './bridge-hall.ts'
import {underStation} from './under-station.ts'
import {basketStops,litterBasket,phoneStops,islandRoom,platformShop,roomStops,postPhone,wallSeats,shopStops,vendingPair,vendingStops} from './platform-furniture.ts'

type Labels=ReturnType<typeof signs>
export type Finish=ReturnType<typeof stationSurvey>&ReturnType<typeof platformDetails>

// Gaebong (commons 20240914) and Singil (20230711): two rows of posts carry
// lengthwise girders, a low gable between them and wings which rise towards
// the trains. Juan (20250703) and Dowon have bowed sheets on the same frame.
const valley=4.52
const single=(form:Form)=>form.roof==='wing'||form.roof==='gull'
// Seonghwan (#24528) and Geumcheon-gu Office (#279): wings of a single girder.
function section(form:Form,r:number,reach:number){
  if(single(form))return (u:number)=>{
    const t=Math.max(0,(Math.abs(u)-r)/(reach-r))
    return valley+(form.roof==='wing'?.62*t:.84*Math.sin(t*1.85))
  }
  // Yeoncheon (#18737, #4423).
  if(form.roof==='dish')return (u:number)=>{
    const q=Math.abs(u)
    return q<r?valley-.22+.54*Math.max(0,q/r-.5):valley+.05+.72*(q-r)/(reach-r)
  }
  const fold=form.roof==='fold'
  return (u:number)=>{
    const q=Math.abs(u)
    if(q<r)return valley+(fold?.86*(1-q/r):.98*(1-(q/r)**2))
    const t=(q-r)/(reach-r)
    return valley+(fold?.6*t:.68*Math.sin(t*HALF))
  }
}

// Their arms rise straight from the girder, without struts from the posts.
const plain=new Set(['137','145','146','147','151','P174'])

type Span=[a:number,z:number]
// Soyosan (#499, #502), Cheongsan (#2156, #2159) and Tangjeong (#5849): grey steel from a row of
// posts beside the glazed wall, open at the platform doors. Heights estimated.
const leanWall=5,leanEdge=5.5
// Daebang (#26718, #2933): blue sheets rise from the beam over the windows to
// one row of posts near the doors. Only its two outer platforms have them.
const daebangWall=4.62,daebangPost=1.65
function lean(b:Batch,[a,z]:Span,x:number,w:number,s:number,look:Finish){
  const wall=x+s*(w/2+.02),edge=x-s*(w/2+.42),run=w+.44
  const daebang=b.course.nearest((a+z)/2).stop.code==='137',low=daebang?daebangWall:leanWall
  const y=(u:number)=>low+(daebang?.8:leanEdge-leanWall)*Math.abs(u-wall)/run
  const steel=look.beam??0x706b73,under=look.ceiling??0x5d5a60,ends=s<0?[wall,edge]:[edge,wall]
  b.sweep('roof-deck',a,z,ends.map((u):ProfilePoint=>[u,y(u)+.05,2.2]),under,.8,6)
  b.sweep('base',a,z,ends.map((u):ProfilePoint=>[u,y(u)+.14]),0x8b9094,1,6)
  for(const [u,h] of [[daebang?x-s*(w/2-daebangPost):wall-s*.95,.34],[x-s*.4+(daebang?s*1.6:0),.12],[x-s*1.9+(daebang?s*1.7:0),.12]])
    b.sweep('paint',a,z,[[u-.06,y(u)+.03],[u-.06,y(u)-h],[u+.06,y(u)-h],[u+.06,y(u)+.03]],steel,1,6)
  b.sweep('paint',a,z,[[edge-.03,y(edge)-.16],[edge+.03,y(edge)-.16],[edge+.03,y(edge)+.2],[edge-.03,y(edge)+.2]],look.fascia??(daebang?0x3873a5:0x9da1a3),1,6)
  if(b.course.nearest((a+z)/2).stop.code==='P173'){
    // Tangjeong (#984, #5327): deep white panels along the track side.
    const q=edge+s*.44,h=y(q)
    b.sweep('base',a,z,[[q-.05,h-.9],[q-.05,h],[q+.05,h],[q+.05,h-.9],[q-.05,h-.9]],0xdfe1df,1,6)
    for(const o of [.3,.6])b.sweep('base',a,z,[[q+s*.054,h-o-.006],[q+s*.054,h-o+.006]],0x9da09e,1,6)
    for(let d=a+3.6;d<z-1;d+=9.6)b.box('lamp',d,q+s*.12,h-.35,.1,.16,.3,0xe8eef4)
  }
  const n=Math.max(1,Math.round((z-a)/4.8))
  for(let i=0;i<=n;i++){
    const d=i===0?a+.2:i===n?z-.2:a+i*(z-a)/n
    b.rod('paint',b.coord(d,wall,y(wall)-.14),b.coord(d,edge,y(edge)-.14),.05,steel,.28)
  }
  const tube=x-s*.9,level=y(tube)-.36
  for(let d=a+1.8;d<z-1.3;d+=3.4)b.box('lamp',d,tube,level,.12,.045,1.2,0xdce8f9)
  b.sweep('steel',a,z,[[tube-.075,level+.03],[tube-.075,level+.09],[tube+.075,level+.09],[tube+.075,level+.03]],0x8d9391,1,6)
}
/** Pieces of a span which remain outside the given openings. */
export function clear([a,z]:Span,holes:Span[]):Span[]{
  const out:Span[]=[]
  let from=a
  for(const [p,q] of holes.toSorted((x,y)=>x[0]-y[0])){
    if(q<=from||p>=z)continue
    if(p-from>.4)out.push([from,p])
    from=Math.max(from,q)
  }
  if(z-from>.4)out.push([from,z])
  return out
}

const flight=14.4,riser=.163
// Up to the concourse. The last tread meets the wall of the hall, and the
// glazed cover begins where the climb would reach the gable.
function hallStairs(b:Batch,x:number,f:number,at:number,s:number,labels:Labels,paint:number){
  const top=slab+1.16,n=Math.ceil((top-f)/riser),pitch=flight/n,w=2.14
  // Onsu (#26754) has pale stone.
  const stone=b.course.nearest(at).stop.code==='145'?0xe4e0d6:0x959491
  const foot=at-s*flight,climb=(t:number)=>f+(top-f)*t
  for(let j=0;j<n;j++){
    const d=foot+s*(j+.5)*pitch,h=(j+1)*(top-f)/n
    b.box('cement',d,x,f+h/2,w,h,pitch+.006,stone)
    b.box('steel',d-s*pitch*.41,x,f+h,w,.018,.057,0xcdc9bf)
  }
  const point=(t:number,q:number,h:number)=>b.coord(foot+s*flight*t,x+q,climb(t)+h)
  const lift=2.56,start=.3
  for(const k of [-1,1]){
    const q=k*(w/2+.09)
    b.rod('steel',point(0,q-k*.09,.93),point(1,q-k*.09,.93),.034,0xc7c9c5)
    b.quad('base',point(0,q,0),point(1,q,0),point(1,q,.62),point(0,q,.62),0xd3cdbf,1.2)
    b.quad('glass',point(start,q,.62),point(1,q,.62),point(1,q,lift),point(start,q,lift),0x9fd0c6)
    b.rod('paint',point(start,q,lift),point(1,q,lift),.06,paint,.13)
    for(let i=0;i<=4;i++){
      const t=start+(1-start)*i/4
      b.rod('paint',point(t,q,.62),point(t,q,lift),.045,paint,.09)
    }
  }
  const e=w/2+.24
  b.quad('base',point(start,-e,lift+.1),point(1,-e,lift+.1),point(1,e,lift+.1),point(start,e,lift+.1),0x7f8c90)
  b.box('base',foot-s*.62,x,f+2.41,2.35,.601,.174,0x162434)
  b.face(labels.exit,foot-s*.72,x,f+2.41,2.29,.55,s===1?0:PI)
  for(const k of [-1,1])b.box('steel',foot-s*.62,x+k*.8,(valley+f+2.71)/2,.048,valley-f-2.71,.048,0x899393)
  b.box('bumps',foot-s*.55,x,f+.011,w,.024,.33)
}

function canopy(b:Batch,[a,z]:Span,x:number,form:Form,r:number,reach:number,look:Finish,holes:Span[]){
  const y=section(form,r,reach),steel=look.beam??0xa9b1ac,under=look.ceiling??0x59636a
  // The underside receives light from the floor, which the renderer omits.
  const glow=2.5
  const alone=single(form)
  const inner=alone?[-r,r]:form.roof==='fold'?[-r,0,r]:[-r,-r*.66,-r*.33,0,r*.33,r*.66,r]
  const outer=form.roof==='gull'?[0,.22,.45,.72,1].map(t=>r+(reach-r)*t):form.roof!=='arch'?[r,reach]:[r,r+(reach-r)*.4,reach]
  const skin=(p:number,q:number,us:number[])=>{
    const line=(h:number,k=1):ProfilePoint[]=>us.map(u=>[x+u,y(u)+h,k])
    // Ribs of the folded sheets run down the slope, as in every photograph.
    b.sweep('roof-deck',p,q,line(.05,glow),under,.8,6)
    b.sweep('base',p,q,line(.13),0x6f9fbd,1,6)
  }
  for(const [p,q] of clear([a,z],holes)){
    if(form.skylight){
      const l=inner.findIndex(u=>u>=0)
      skin(p,q,form.roof==='fold'?[-r,-.55]:inner.slice(0,l))
      skin(p,q,form.roof==='fold'?[.55,r]:inner.slice(l+1))
      const c=form.roof==='fold'?.55:r*.33
      // Daylight through milky sheets, carried on glazing bars.
      b.sweep('base',p,q,[[x-c,y(c)+.1,3.4],[x,y(0)+.1,3.4],[x+c,y(c)+.1,3.4]],form.skylight,1,6)
      for(let d=p+.6;d<q-.3;d+=1.2)for(const s of [-1,1])b.rod('paint',b.coord(d,x+s*c,y(c)+.06),b.coord(d,x,y(0)+.06),.03,steel)
    }else skin(p,q,inner)
    if(alone)continue
    // Purlins follow the sheets. The ridge member is deeper.
    b.sweep('paint',p,q,[[x-.07,y(0)+.05],[x-.07,y(0)-.17],[x+.07,y(0)-.17],[x+.07,y(0)+.05]],steel,1,6)
    for(const u of [-r*.5,r*.5])b.sweep('paint',p,q,[[x+u-.04,y(u)+.03],[x+u-.04,y(u)-.08],[x+u+.04,y(u)-.08],[x+u+.04,y(u)+.03]],steel,1,6)
  }
  const fascia=look.fascia??0x3873a5
  for(const s of [-1,1]){
    skin(a,z,outer.map(u=>s*u))
    if(form.patch!==undefined)for(let d=a+4.8;d<z-3;d+=9.6){
      const us=outer.slice(1,-1).map(u=>s*u)
      b.sweep('base',d-1.45,d+1.45,us.map((u):ProfilePoint=>[x+u,y(u)+.035,3]),form.patch,1,6)
      b.sweep('base',d-1.45,d+1.45,us.map((u):ProfilePoint=>[x+u,y(u)+.145]),form.patch,1,6)
    }
    const g=alone?x:x+s*r,e=x+s*reach,m=(r+reach)/2
    // Girder over the posts, with its lower flange visible from the platform.
    if(!alone||s>0)b.sweep('paint',a,z,[[g-.05,valley+.05],[g-.05,valley-.27],[g-.12,valley-.27],[g-.12,valley-.32],
      [g+.12,valley-.32],[g+.12,valley-.27],[g+.05,valley-.27],[g+.05,valley+.05]],steel,1,6)
    b.sweep('paint',a,z,[[x+s*m-.04,y(m)+.03],[x+s*m-.04,y(m)-.08],[x+s*m+.04,y(m)-.08],[x+s*m+.04,y(m)+.03]],steel,1,6)
    b.sweep('paint',a,z,[[e-s*.05,y(reach)-.12],[e,y(reach)-.12],[e,y(reach)+.23],[e-s*.05,y(reach)+.23]],fascia,1,6)
    // Perforated cable tray and the row of tubes beside it.
    const tray=x+s*(r+.42),t=alone?.06:.13
    b.sweep(alone?'paint':'cable-tray',a,z,[[tray-t,valley-.05],[tray-t,valley-.16],[tray+t,valley-.16],[tray+t,valley-.05]],alone?0x8f9691:0xb9ae97,alone?1:.26,6)
    const tube=x+s*(r+(reach-r)*.62),level=y(r+(reach-r)*.62)-.3
    if(look.lights==='line')b.sweep('lamp',a,z,[[tube-.06,level],[tube-.06,level-.045],[tube+.06,level-.045],[tube+.06,level]],0xdce8f9,1,6)
    else for(let d=a+1.8;d<z-1.3;d+=3.4)b.box('lamp',d,tube,level,.12,.045,1.2,0xdce8f9)
    b.sweep('steel',a,z,[[tube-.075,level+.03],[tube-.075,level+.09],[tube+.075,level+.09],[tube+.075,level+.03]],0x8d9391,1,6)
    for(const d of [a,z])for(let i=1;i<outer.length;i++){
      const [u,v]=[outer[i-1],outer[i]].map(u=>s*u)
      b.quad('paint',b.coord(d,x+u,y(u)-.12),b.coord(d,x+v,y(v)-.12),b.coord(d,x+v,y(v)+.23),b.coord(d,x+u,y(u)+.23),fascia)
    }
  }
  for(const d of [a,z]){
    if(holes.some(([p,q])=>d>=p&&d<=q))continue
    for(let i=1;i<inner.length;i++){
      const u=inner[i-1],v=inner[i]
      b.quad('paint',b.coord(d,x+u,y(u)-.12),b.coord(d,x+v,y(v)-.12),b.coord(d,x+v,y(v)+.23),b.coord(d,x+u,y(u)+.23),fascia)
    }
  }
  const n=Math.max(1,Math.round((z-a)/4.8)),pitch=(z-a)/n
  for(let i=0;i<=n;i++){
    const d=i===0?a+.2:i===n?z-.2:a+i*pitch
    const rib=(us:number[],k:number)=>{
      for(let j=1;j<us.length;j++)b.rod('paint',b.coord(d,x+k*us[j-1],y(us[j-1])-.1),b.coord(d,x+k*us[j],y(us[j])-.1),.045,steel,.21)
    }
    if(!holes.some(([p,q])=>d>p-.1&&d<q+.1))rib(form.roof==='fold'?inner:[-r,-r*.5,0,r*.5,r],1)
    for(const s of [-1,1])rib(form.roof==='arch'?[r,(r+reach)/2,reach]:outer,s)
    if(form.globes&&i%2&&i<n)for(const s of [-1,1]){
      const u=reach*.34,h=y(u)-.2
      b.pole('steel',d,x+s*u,h-.03,.17,.06,0xc9c8c0)
      b.pole('lamp',d,x+s*u,h-.11,.13,.1,0xf2efe4)
    }
  }
}

// Deokgye (#1094, #24516), Ganeung (#20501), Mangwolsa (#18846) and Dobong
// (#784, #4168) have their posts against the outer wall and a clear floor.
const wallPosts=new Set(['106','109','112','114'])

// Banghak (#785, #26748) and Dobong (#784): steel frames from wall to wall,
// opaque sheets over the platforms and clear ones over the tracks. Deokgye
// (#24516) and Nogyang have the same plan on curved ribs.
function hangar(b:Batch,a:number,z:number,lo:number,hi:number,form:Form,look:Finish){
  const x=(lo+hi)/2,half=(hi-lo)/2,rise=shed.ridge-shed.eave,bow=form.roof==='vault'
  const y=(u:number)=>shed.eave+rise*(bow?Math.cos(Math.min(1,Math.abs(u)/half)*HALF)**.8:1-Math.abs(u)/half)
  const steel=look.beam??0xc3c8c4,under=look.ceiling??0xb9bdb8,open=3.1
  const code=b.course.nearest((a+z)/2).stop.code
  // Asan (#290, #25343): opaque up to the ridge, with a row of rooflights in
  // every bay.
  const strips=code==='P172',us=strips?[0,half]:bow?[open,half*.55,half*.78,half]:[open,half]
  const bay=(z-a)/Math.round((z-a)/6.4)
  for(const s of [-1,1]){
    const line=(h:number,k=1):ProfilePoint[]=>us.map(u=>[x+s*u,y(u)+h,k])
    if(strips)for(let d=a;d<z-.1;d+=bay){
      const p=d+bay/2-.8,q=p+1.6
      for(const [u,v] of [[d,p],[q,d+bay]])b.sweep('roof-deck',u,v,line(.05,1.9),under,.8,8)
      for(const [k,l] of [[0,.16],[.42,.58],[.86,1]])b.sweep('roof-deck',p,q,[[x+s*half*k,y(half*k)+.05],[x+s*half*l,y(half*l)+.05]],under,.8)
      for(const [k,l] of [[.16,.42],[.58,.86]])b.sweep('glass',p,q,[[x+s*half*k,y(half*k)+.1],[x+s*half*l,y(half*l)+.1]],0xe3efea)
    }else{
      b.sweep('roof-deck',a,z,line(.05,1.9),under,.8,8)
      b.sweep('base',a,z,line(.14),0x8fa7a4,1,8)
      b.sweep('glass',a,z,[[x+s*open,y(open)+.1],[x+s*open*.5,y(open*.5)+.1],[x,y(0)+.1]],0xcfe3dc,1,8)
    }
    for(const u of [open,half*.68])b.sweep('paint',a,z,[[x+s*u-.06,y(u)+.03],[x+s*u-.06,y(u)-.16],[x+s*u+.06,y(u)-.16],[x+s*u+.06,y(u)+.03]],steel,1,8)
    const e=x+s*half
    b.sweep('paint',a,z,[[e-s*.05,shed.eave-.2],[e+s*.12,shed.eave-.2],[e+s*.12,shed.eave+.18]],look.fascia??0x6f8d86,1,8)
    // Asan hangs unbroken lines of tubes well below the sheets (#290).
    for(const u of strips?[half-2.1,half*.66,half*.3]:[half-2.1]){
      const tube=x+s*u,level=strips?shed.eave-.35:y(u)-.42
      for(let d=a+1.8;d<z-1.3;d+=3.4)b.box('lamp',d,tube,level,.13,.05,strips?3.2:1.3,0xdce8f9)
      b.sweep('steel',a,z,[[tube-.08,level+.03],[tube-.08,level+.09],[tube+.08,level+.09],[tube+.08,level+.03]],0x8d9391,1,8)
      if(strips)for(let d=a+3.2;d<z;d+=6.4)b.box('steel',d,tube,(level+y(u))/2,.03,y(u)-level-.1,.03,0xa9adab)
    }
  }
  const n=Math.round((z-a)/(code==='109'?3.2:6.4)),pitch=(z-a)/n
  for(let i=0;i<=n;i++){
    const d=i===0?a+.15:i===n?z-.15:a+i*pitch
    // Ganeung (#20501): close tube trusses below the sheets.
    if(code==='109'){
      const node=(j:number,low:boolean)=>{const u=j*half/9;return b.coord(d,x+u,y(u)-(low?.16+.62*Math.cos(u/half*1.35):.12))}
      for(let j=-8;j<8;j++){
        b.rod('paint',node(j,true),node(j+1,true),.03,steel,.06)
        b.rod('paint',node(j,j%2===0),node(j+1,j%2!==0),.022,steel,.044)
      }
    }
    // Deokgye: each rib turns down beside the wall in one broad curve.
    if(code==='106')for(const s of [-1,1]){
      const knee=[[.1,2],[.16,3.1],[.5,4.15],[1.3,4.95],[2.7,5.7]]
      for(let j=1;j<knee.length;j++){
        const [u,h]=knee[j-1],[v,k]=knee[j]
        b.rod('paint',b.coord(d,x+s*(half-u),h),b.coord(d,x+s*(half-v),k),.13,steel,.34)
      }
    }
    for(const s of [-1,1]){
      const line=bow?[0,half*.3,half*.55,half*.78,half]:[0,half]
      for(let j=1;j<line.length;j++)b.rod('paint',b.coord(d,x+s*line[j-1],y(line[j-1])-.1),b.coord(d,x+s*line[j],y(line[j])-.1),.06,steel,.24)
      b.box('paint',d,x+s*(half-.1),shed.eave/2-.3,.2,shed.eave+.6,.24,steel)
    }
    if(!bow)b.rod('paint',b.coord(d,x-half*.42,y(half*.42)-.2),b.coord(d,x+half*.42,y(half*.42)-.2),.045,steel,.12)
  }
}

// Clad columns read against the 2.1 m doors: Nogyang (#20624, #29673),
// Dobongsan (#783), Namyeong (#29400, #26715), Jihaeng (#4609) and Hoegi
// (#20099, #25763).
const girth:Record<string,number>={'104':.31,'123':.29,'108':.36,'113':.32,'134':.3}

// Colour between two bands: Myeonghak (#282), Sinimun (#789), Gunpo (#33598),
// Nokcheon (#29600, #33392).
// Bands from the photos as height over the platform, width and colour: Nokcheon
// (#742, #786), Namyeong (#26715), Songnae (#24946, #29185), Juan (#27875,
// #33133), Dohwa (#4315), Dowon (#4310)
// and Hwaseo (#28693).
const tiers:Record<string,readonly(readonly[y:number,h:number,color:number])[]>={
  '117':[[1.69,.17,0xd7842f],[1.54,.13,0xd9b04a]],
  '134':[[1.62,.3,0x234f94],[2.98,.26,0x2f64a8]],
  '150':[[1.9,.3,0xb5413f]],
  '156':[[1.42,.2,0xd9a92f],[1.62,.2,0x7a3340],[1.82,.2,0xd9a92f]],
  '157':[[1.74,.2,0xc98a35],[1.52,.24,0x6d3340]],
  '159':[[1.4,.07,0xd9b04a],[1.49,.11,0xb35932],[1.58,.07,0xd9b04a]],
  'P154':[[1.5,.1,0xd9b23a],[1.6,.1,0xb23a34],[1.7,.1,0xd9b23a]]
}
// Tiles around the steps down: Sosa pink (#29374), Juan blue (#27875) and
// Seryu pale pink (#7575).
/** Name board on the arch of the front, not on the roof. */
const facadeName=new Set(['P166','P168'])
const wells:Record<string,number>={'147':0xd3a09b,'156':0x6b8fa3,'P156':0xddc4c6}
const stripe:Record<string,number>={'P148':0xd9b23a,'121':0xe0b040,'P150':0xe3a964}

// H-shaped steel with the flanges towards the tracks. The hollow shows in #742,
// #788, #4171, #503, #274, #7151, #29188, #29185, #4329, #7087, #4320, #27875,
// #4315, #3166, #279, #800, #33449, #29654, #29652, #285, #286, #33435, #29242.
const flanged=new Set(['117','119','145','146','147','149','150','151','155','156','157',
  'P142','P144','P157','P161','P162','P163','P164','P165','P166','P168'])
// Bupyeong (#24557, #4328): the beige band sits over the name plates and has
// a narrower navy one on top.
const high:Record<string,{at:number,over:number}>={'152':{at:2.46,over:0x35548f}}

// Jihaeng (#4609): the round column opens into a wide funnel under the frames.
function funnel(b:Batch,d:number,x:number,low:number,high:number,r:number,wide:number,color:number){
  const n=16,at=(j:number,k:number,y:number)=>b.coord(d+k*Math.cos(j/n*2*Math.PI),x+k*Math.sin(j/n*2*Math.PI),y)
  for(let j=0;j<n;j++){
    b.quad('paint',at(j,r,low),at(j+1,r,low),at(j+1,wide,high),at(j,wide,high),color)
    b.quad('paint',at(j,wide,high),at(j+1,wide,high),at(j+1,wide,high+.34),at(j,wide,high+.34),color)
  }
}

export function post(b:Batch,d:number,x:number,f:number,top:number,look:Finish,labels:Labels,flat:number,wide=false){
  const round=look.round===true,paint=look.postColor??0x8fa8a2,base=look.base??0x2b2f31
  const code=b.course.nearest(d).stop.code,rings=wide?undefined:tiers[code]
  const open=!round&&!wide&&flanged.has(code)
  const r=wide?.42:girth[code]??(round?.165:.15),foot=look.baseHeight??.24,mid=stripe[code]
  if(code==='104'){
    funnel(b,d,x,f+3.55,f+4.35,r,.8,paint)
    b.box('paint',d,x,f+4.86,4.8,.34,.3,0x86a99c)
  }
  if(round){
    b.pole(code==='134'?'steel':'paint',d,x,(f+top)/2,r,top-f,paint)
    if(!wide)b.pole('steel',d,x,f+foot/2,r+.02,foot,base)
    if(rings)for(const [y,h,c] of rings)b.pole('paint',d,x,f+y,r+.008,h,c)
    else if(look.band!==undefined&&!wide){
      const up=high[code]
      b.pole('paint',d,x,f+(up?.at??1.62),r+.008,.3,look.band)
      if(up)b.pole('paint',d,x,f+up.at+.24,r+.008,.18,up.over)
      if(mid!==undefined)b.pole('paint',d,x,f+1.62,r+.012,.1,mid)
    }
  }else if(open){
    // Three plates, for the shaft, its foot and the band.
    const steel=(m:string,y:number,h:number,grow:number,c:number)=>{
      for(const s of [-1,1])b.box(m,d,x+s*(r-.013),y,.026+grow,h,2*r+grow,c)
      b.box(m,d,x,y,2*r-.052,h,.03+grow,c)
    }
    steel('paint',(f+top)/2,top-f,0,paint);steel('steel',f+foot/2,foot,.012,base)
    if(rings)for(const [y,h,c] of rings)steel('paint',f+y,h,.012,c)
    else if(look.band!==undefined){
      steel('paint',f+1.62,mid===undefined?.3:.42,.012,look.band)
      if(mid!==undefined)steel('paint',f+1.62,.24,.018,mid)
    }
  }else{
    b.box('paint',d,x,(f+top)/2,2*r,top-f,2*r,paint)
    b.box('steel',d,x,f+foot/2,2*r+.04,foot,2*r+.04,base)
    if(rings)for(const [y,h,c] of rings)b.box('paint',d,x,f+y,2*r+.016,h,2*r+.016,c)
    else if(look.band!==undefined){
      b.box('paint',d,x,f+1.62,2*r+.016,mid===undefined?.3:.42,2*r+.016,look.band)
      if(mid!==undefined)b.box('paint',d,x,f+1.62,2*r+.024,.24,2*r+.024,mid)
    }
  }
  const drum=code==='118'&&bound(b.course,d,x)===1?.44:0
  if(drum){
    // Wolgye platform 2 (#787, #29598): ivory drums up to the door heads.
    b.pole('base',d,x,f+foot/2,drum,foot,0xdedaca)
    for(const h of [.2,1.05,foot-.03])b.pole('base',d,x,f+h,drum+.004,.02,0x8f8d84)
  }
  // The downpipe runs in the hollow of an open column.
  b.pole('base',d+(open?.075:Math.max(r,drum)+.07),x,(f+top)/2,.045,top-f,0xc8cdcb)
  b.face('shadow',d,x,f+.036,1.5,1.7,0,0xffffff,-HALF)
  if(drum)return
  for(const o of [-1,1]){
    b.box('base',d,x+o*(r+.02),f+1.96,.03,.94,.34,0x24548f)
    b.face(labels.pole,d,x+o*(r+.04+flat),f+1.96,.32,.88,o*HALF)
  }
}

// Doksan platform (#752): four tubes spread from a hazard-painted plinth.
function splayed(b:Batch,d:number,x:number,f:number,y:(u:number)=>number,look:Finish){
  const paint=look.beam??0x7fb5a4
  b.box('cement',d,x,f+.15,.86,.3,.86,0x3a3d3c)
  b.box('paint',d,x,f+.32,.7,.05,.7,0xc9a22e)
  for(const s of [-1,1])for(const t of [-1,1]){
    b.rod('paint',b.coord(d+t*.16,x+s*.14,f+.32),b.coord(d+t*1.5,x+s*1.72,y(1.72)-.12),.085,paint)
  }
  b.face('shadow',d,x,f+.034,1.7,1.7,0,0xffffff,-HALF)
}

// Outer edge of a side platform. Windows come from station-glazing.json.
function edge(b:Batch,st:Platform,x:number,s:number,a:number,z:number,f:number,look:Finish,form:Form){
  const id=st.stop.code,roof=form.roof==='lean'?leanWall:id==='137'?daebangWall:covers(form)?shed.eave:valley+.45
  if(id==='P158'&&look.tile!==undefined){
    b.sweep('base',a,z,[[x,-1.3],[x,roof],[x-s*.122,roof],[x-s*.122,f]],look.tile)
    for(const h of [f+.18,f+1.67])b.sweep('steel',a,z,[[x-s*.139,h],[x-s*.139,h+.046]],0x8c8e87)
    for(let d=a;d<z;d+=2.12)b.box('steel',d,x-s*.122,(f+roof)/2,.021,roof-f,.013,0xb4b1a6)
    return
  }
  if(platformBack(b,closedFace(b.course.line.code,id,x)?'P156':id,x,s,a,z,f,roof,look.tile))return
  if(id==='106'){
    // A deep white panelled sill below the windows (#1094, #24516).
    const q=x-s*.5
    b.sweep('base',a,z,[[x-s*.07,f+1],[x-s*.2,f+.98],[q,f+.72],[q,f]],0xe3e3df)
    b.sweep('rubber',a,z,[[q-s*.012,f],[q-s*.012,f+.1],[q,f+.1]],0x2b2d2f)
    for(let d=a+1.6;d<z;d+=1.6)b.box('base',d,q-s*.003,f+.41,.008,.62,.014,0xb4b5b1)
  }
  if(id==='137'){
    // Daebang (#26718, #2933): white blocks stacked without a bond, dark
    // sliding windows, and pale green posts carrying a deep eaves beam. The
    // roof sheets pass above the beam with a gap. Heights estimated.
    const q=x-s*.16,sill=f+1.4,head=f+2.62,green=0xa9c9bf,dark=0x57534f
    b.sweep('base',a,z,[[x,-1.3],[x,sill],[q,sill],[q,f]],0xc9c9c3)
    for(let h=.28;h<1.3;h+=.28)b.sweep('base',a,z,[[q-s*.004,f+h],[q-s*.004,f+h+.012]],0x8f8c86)
    for(let d=a+.6;d<z;d+=.6)b.box('base',d,q-s*.002,f+.7,.012,1.4,.006,0x8f8c86)
    b.sweep('glass',a,z,[[x,sill],[x,head]],0xb8cdd0)
    for(const h of [sill,head-.07])b.sweep('steel',a,z,[[x-s*.07,h],[x-s*.07,h+.07],[x+s*.03,h+.07]],dark)
    for(let d=a+.75;d<z;d+=.75)b.box('steel',d,x-s*.03,(sill+head)/2,.06,head-sill,.07,dark)
    b.sweep('steel',a,z,[[x-s*.05,head],[x-s*.05,head+.52],[x+s*.05,head+.52],[x+s*.05,head]],0xaeb9b4)
    b.sweep('steel',a,z,[[x-s*.05,head+.02],[x-s*.15,head+.02],[x-s*.15,head+.05],[x-s*.05,head+.05]],0xc3cdc8)
    for(let d=a+3;d<z;d+=6)b.box('steel',d,x-s*.1,(f+roof)/2,.2,roof-f,.24,green)
    return
  }
  if(form.wall==='glazed'){
    // Asan (#25143, #290) and Onyangoncheon (#46433).
    const q=x-s*.14,top=roof-.28
    b.sweep('base',a,z,[[x,-1.3],[x,f+.95],[q,f+.95],[q,f]],look.tile??0xc9c9c3)
    b.sweep('glass',a,z,[[x,f+.95],[x,top]],0xb4d0cf)
    for(const h of [f+.95,(f+.95+top)/2,top])b.sweep('steel',a,z,[[x-s*.1,h-.04],[x-s*.1,h+.05],[x+s*.03,h+.05]],0x93a09d)
    for(let d=a;d<=z;d+=1.6)b.box('steel',d,x-s*.05,(f+.95+top)/2,.09,top-f-.95,.07,0x93a09d)
    return
  }
  if(windowWall(b,st,x,s,a,z,f,roof,look.tile)){
    if(id==='114')stoneDado(b,x,s,a,z,f,roof)
    return
  }
  if(covers(form)){
    // Ganeung and Mangwolsa: tiled dado, a band of windows, ribbed sheet above.
    const q=x-s*.14,tile=look.tile??0xd3d2ca
    b.sweep('base',a,z,[[x,-1.3],[x,f+1.2],[q,f+1.2],[q,f]],tile)
    if(id==='112'){
      // Mangwolsa (#18846): white tiles with ochre fields, ribbed sheets above.
      b.sweep('rubber',a,z,[[q-s*.012,f],[q-s*.012,f+.12],[q,f+.12]],0x2b2d2f)
      for(let h=.4;h<1.15;h+=.27)b.sweep('base',a,z,[[q-s*.004,f+h],[q-s*.004,f+h+.012]],0xb9b2a4)
      for(let d=a+1.3;d<z-1;d+=3.2)b.box('base',d,q-s*.004,f+.65,.012,1.06,1.35,0xd9a55c)
      b.sweep('roof-deck',a,z,[[q-s*.01,f+2.36],[q-s*.01,roof]],0xd6d8d2,.8,6)
    }
    b.sweep('glass',a,z,[[x,f+1.2],[x,f+2.3]],0xb8d0dc)
    b.sweep('base',a,z,[[x,f+2.3],[x,roof],[q,roof],[q,f+2.3]],0xc6cbc5)
    for(const h of [1.2,2.3])b.sweep('steel',a,z,[[q,f+h-.04],[q,f+h+.04]],0x8d9694)
    for(let d=a;d<=z;d+=1.6)b.box('steel',d,x-s*.06,f+1.75,.08,1.1,.06,0x8d9694)
    return
  }
  if(form.wall==='brick'){
    // Hwaseo (#46533): brick parapet and a wire fence on dark posts.
    b.sweep('base',a,z,[[x,-1.3,.6],[x,f+1.06],[x-s*.2,f+1.06],[x-s*.2,f,.8]],0x70463b)
    b.sweep('cement',a,z,[[x+s*.03,f+1.06],[x+s*.03,f+1.13],[x-s*.23,f+1.13],[x-s*.23,f+1.06]],0x9a8f86)
    for(const h of [1.32,1.72,2.12])b.sweep('steel',a,z,[[x-s*.1,f+h],[x-s*.1,f+h+.03]],0x3b4142)
    for(let d=a;d<=z;d+=2.4)b.box('steel',d,x-s*.1,f+1.64,.06,1.04,.06,0x34393a)
    return
  }
  b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.32],[x-s*.16,f+.32],[x-s*.16,f]],0x9b9c98,2)
  for(const h of [.52,.89,1.27])b.sweep('steel',a,z,[[x,f+h],[x,f+h+.042],[x-s*.062,f+h+.042]],0x858d93)
  for(let d=a;d<z;d+=1.8)b.box('steel',d,x,f+.8,.091,1.12,.063,0x8d9499)
}

// Seoksu (#64, #42740), Gwanak (#280), Myeonghak (#282), Uiwang (#18858),
// Jiksan (#5963), Dujeong (#29242), Cheonan (#802) and Asan (#290, #33425): local trains use the outer faces only.
const passing=new Set(['P145','P146','P148','P152','P167','P168','P169','P172'])
/** Outer faces of two islands with a plain railing: both loops at Dobongsan (#783) and Sinchang (#18863, #31533), Baebang (#18862, #34883) and Onyangoncheon (#2077), platform 4 at Uijeongbu. */
export const loopRail=(line:string,code:string,dir:number)=>line.startsWith('K1')?['113','P174','P176','P177'].includes(code)?[true,true]:code==='110'?[dir<0,dir>0]:[false,false]:[false,false]
export const passingRail=(line:string,code:string)=>line.startsWith('K1')&&passing.has(code)
// Backless timber seats, Dohwa and Ganseok platform photographs.
export function timberSeat(b:Batch,d:number,x:number,f:number,color:number){
  for(const o of [-1,0,1])b.box('base',d,x+o*.168,f+.43,.155,.06,1.86,color)
  for(const s of [-1,1]){
    b.box('steel',d+s*.62,x,f+.39,.46,.035,.07,0x8c9192)
    for(const o of [-1,1])b.box('steel',d+s*.62,x+o*.2,f+.195,.045,.39,.07,0x8c9192)
  }
  b.face('shadow',d,x,f+.03,1.1,2.7,0,0xffffff,-HALF)
}

/** Dobongsan (#783, #26750): thick timber top on two pale stone blocks. */
function stoneSeat(b:Batch,d:number,x:number,f:number){
  b.box('base',d,x,f+.45,.44,.09,1.7,0xb98a55)
  for(const s of [-1,1])b.box('granite',d+s*.5,x,f+.2,.4,.4,.42,0xb9b6ae)
  b.face('shadow',d,x,f+.03,1.05,2.4,0,0xffffff,-HALF)
}

export function tiledPost(b:Batch,d:number,x:number,f:number,top:number,hall:Hall){
  const h=top-f,y=(top+f)/2
  if(hall.post==='round'){
    b.pole('base',d,x,y,.41,h,hall.tile)
    for(let j=1;j<h/.52;j++)b.pole('base',d,x,f+j*.52,.413,.014,0x77726a)
    if(hall.belt!==undefined)for(const q of [1.04,1.56,2.6])b.pole('base',d,x,f+q+.13,.416,.25,hall.belt)
    b.pole('base',d,x,f+.1,.42,.2,0x373634)
  }else{
    b.box('base',d,x,y,.76,h,.76,hall.tile)
    // Painted sheet cladding at Anyang (#281), without tile joints.
    if(hall.post==='stone'){
      // Uijeongbu (#19352, #29249): rough stone, darker up to the waist.
      b.box('base',d,x,f+.68,.768,1.36,.768,0x9b958a)
      b.face('shadow',d,x,f+.034,2,2.2,0,0xffffff,-HALF)
      return
    }
    // One large tile a side at Osan (#801).
    if(hall.post==='panel')for(let j=1;j<h/.72;j++)b.box('base',d,x,f+j*.72,.766,.014,.766,0x8d857d)
    else if(hall.post!=='plain'){
      for(let j=1;j<h/.33;j++)b.box('base',d,x,f+j*.33,.766,.012,.766,0x8d857d)
      for(const o of [-.19,0,.19]){
        b.box('base',d,x+o,y,.012,h,.766,0x8d857d)
        b.box('base',d+o,x,y,.766,h,.012,0x8d857d)
      }
    }
    if(hall.belt!==undefined)b.box('base',d,x,f+(hall.post==='panel'?2.45:2.17),.772,hall.post==='panel'?.17:.29,.772,hall.belt)
    b.box('base',d,x,f+.1,.78,.2,.78,0x373634)
  }
  b.face('shadow',d,x,f+.034,2,2.2,0,0xffffff,-HALF)
}

// Changdong (#267): one row of thick plastered columns with haunched heads and
// coloured guards towards both edges. The width is an estimate.
function changdongPost(b:Batch,d:number,x:number,f:number){
  const head=slab-1.25
  b.pole('base',d,x,(f+head)/2,.56,head-f,0xd9d6ce)
  b.pole('base',d,x,f+.07,.572,.14,0x34332f)
  for(const s of [-1,1]){
    b.box('paint',d,x+s*.545,f+.8,.07,1.32,.5,0x2e3a86)
    b.box('paint',d,x+s*.545,f+2.06,.07,1.2,.5,0xe3c63a)
  }
  b.sweep('cement',d-.75,d+.75,[[x-.62,head],[x-1.02,slab-.3],[x+1.02,slab-.3],[x+.62,head],[x-.62,head]],0xb9bab7,2.4,8)
  for(const o of [-1,1])b.quad('cement',b.coord(d+o*.75,x-.62,head),b.coord(d+o*.75,x+.62,head),b.coord(d+o*.75,x+1.02,slab-.3),b.coord(d+o*.75,x-1.02,slab-.3),0xb9bab7,2.4)
  b.box('lamp',d-.6,x,head-.16,.2,.12,.12,0xf3f0e4)
  b.box('lamp',d+.6,x,head-.16,.2,.12,.12,0xf3f0e4)
  b.face('shadow',d,x,f+.034,2.4,2.6,0,0xffffff,-HALF)
}

// Painted steel trusses under the mall (#267, #24792), midway between columns
// over each island, with girders along them. Only shallow beams cross the
// tracks, clear of the overhead line.
function changdongTrusses(b:Batch,a:number,z:number,pitch:number,n:number,aprons:Apron[]){
  const paint=0x7d8283,high=slab-.12,low=slab-.92
  for(const p of aprons){
    const l=p.left-.1,w=p.right-p.left+.2,panels=2*Math.max(2,Math.round(w/3.4)),step=w/panels
    for(let i=0;i<=n;i++){
      const d=Math.max(a+.4,Math.min(z-.4,a+i*pitch))
      b.box('paint',d,l+w/2,low,w,.16,.2,paint)
      for(let j=0;j<panels;j++){
        const up=j%2===0
        b.rod('paint',b.coord(d,l+j*step,up?low:high),b.coord(d,l+(j+1)*step,up?high:low),.06,paint,.12)
      }
    }
    for(const t of [.14,.38,.62,.86]){
      const x=l+w*t
      b.sweep('paint',a+.4,z-.4,[[x-.13,slab-.62],[x+.13,slab-.62],[x+.03,slab-.56],[x+.03,slab-.02]],paint,1,8)
    }
  }
}

/** Closed box following the tracks. `axis` is the middle of the four. */
export function shell(b:Batch,a:number,z:number,l:number,r:number,low:number,high:number,color:number,axis:(d:number)=>number,key='base',ends:readonly number[]=[a,z]){
  b.sweep(key,a,z,[[l,low,.8],[l,high],[r,high,1.05],[r,low,.8],[l,low,.42]],color,2.4,8,axis)
  for(const d of ends){
    const x=axis(d)
    b.quad(key,b.coord(d,x+l,low),b.coord(d,x+r,low),b.coord(d,x+r,high),b.coord(d,x+l,high),color,2.4)
  }
}

function hallOver(b:Batch,st:Platform,hall:Hall,aprons:Apron[],f:number,name?:string,band?:string,blade?:string,upper?:TicketHall){
  const c=b.course,p=st.d+c.dir*hall.from,q=st.d+c.dir*hall.to
  const first=Math.min(p,q),last=Math.max(p,q),axis=(d:number)=>middle(c,d)
  // The curved end stands on the slab beyond the walls of the block.
  const cut=hall.curved===undefined?NaN:st.d+c.dir*hall.curved
  const a=c.dir<0&&cut?cut:first,z=c.dir>0&&cut?cut:last
  const l=c.dir>0?hall.left:-hall.right,r=c.dir>0?hall.right:-hall.left
  const m=middle(c,st.d),s0=sidingAt(c,st.d),g0=gapAt(c,st.d)
  const inside=Math.max(...[0,g0,s0,g0-s0].map(x=>Math.abs(x-m)+3.3),...aprons.flatMap(p=>[p.left,p.right]).map(x=>Math.abs(x-m)+.5))
  const free=(s:number)=>Math.max(inside,besideYard(c,st,s))
  // The ticket hall lays its own floor over the slab.
  const top=slab+(upper?1.11:1.16)
  // Under the curved end the slab keeps to the platforms and their stairs.
  for(const [p,q,u,v] of cut?[[a,z,l,r],c.dir>0?[z,last,-20,30]:[first,a,-30,20]]:[[a,z,l,r]]){
    shell(b,p,q,u,v,slab,top,0x8b8984,axis,'cement')
    b.sweep('cement',p+(p===first?.3:0),q-(q===last?.3:0),[[u+.3,slab-.012,2.9],[v-.3,slab-.012,2.9]],0x8b8984,2.4,8,axis)
  }
  // The stairs of the platforms end at doors in one of the end walls.
  const door=upper&&trackD(upper,upper.a)<(first+last)/2?first+.15:upper?last-.15:NaN
  const doors=upper?upper.flights.map(doorSpan).map(([u,v])=>upper.turn===undefined?[u,v]:[upper.left+upper.right-v,upper.left+upper.right-u]).sort((u,v)=>u[0]-v[0]):[]
  const pieces=(d:number,left:number,right:number,low:number)=>{
    const out:[number,number][]=[];let from=left
    if(Math.abs(d-door)<.01&&low<slab+1.16+doorHead)for(const [u,v] of doors){out.push([from,u]);from=v}
    out.push([from,right]);return out.filter(([u,v])=>v-u>.05)
  }
  shell(b,a+.15,z-.15,l+.15,r-.15,top,hall.top,hall.wall,axis,'front-panel',[a+.15,z-.15].filter(d=>!(Math.abs(d-door)<=.01)&&!(Math.abs(d-cut)<.2)))
  if(cut){
    // The ticket hall runs on below; the block shows above the curved roof.
    const x=axis(cut),e=cut-c.dir*.15
    b.quad('front-panel',b.coord(e,x+l+.15,slab+7),b.coord(e,x+r-.15,slab+7),b.coord(e,x+r-.15,hall.top),b.coord(e,x+l+.15,hall.top),hall.wall,2.4)
    curvedEnd(b,st.d,c.dir,top,hall,axis,s=>free(s),doors.length?[doors[0][0]-axis(door),doors[doors.length-1][1]-axis(door)]:undefined)
  }
  if(upper&&(door>a&&door<z)){
    const x=axis(door),y=slab+1.16,head=y+doorHead
    const wall=(u:number,v:number,low:number,high:number)=>b.quad('front-panel',b.coord(door,u,low),b.coord(door,v,low),b.coord(door,v,high),b.coord(door,u,high),hall.wall,2.4)
    wall(x+l+.15,x+r-.15,head,hall.top)
    for(const [u,v] of pieces(door,x+l+.15,x+r-.15,y))wall(u,v,top,head)
  }
  const eave=hall.eave??.12
  shell(b,a-eave,z+eave,l-eave,r+eave,hall.top,hall.top+.34,hall.trim??hall.roof,axis)
  hallRoof(b,a,z,l,r,hall,axis)
  if(hall.head)risingEnd(b,a,z,l,r,c.dir,slab,hall,axis)
  if(hall.float)floatingRoof(b,(a+z)/2,l,r,hall.float,hall,axis)
  // Bands and glazing for every storey, set just outside the walls.
  const floors=Math.max(1,Math.round((hall.top-slab-1.5)/4.1)),storey=(hall.top-slab-1.3)/floors
  const across=(d:number,s:number,y:number,w:number,h:number,color:number,key='base')=>{
    const m=axis(d)+(l+r)/2
    for(const [u,v] of pieces(d,m-w/2,m+w/2,y-h/2))b.box(key,d+s*.03,(u+v)/2,y,v-u,h,.1,color)
  }
  for(let i=0;i<floors;i++){
    const low=slab+1.3+i*storey,mid=low+storey*.55,h=storey*Math.min(hall.pane??.42,.84)
    for(const [x,s] of [[l+.15,-1],[r-.15,1]]){
      b.sweep(hall.bay===undefined?'steel':'front-panel',a+1.2,z-1.2,[[x+s*.04,mid-h/2],[x+s*.04,mid+h/2]],hall.bay??hall.glass,1,8,axis)
      b.sweep('base',a,z,[[x+s*.05,low],[x+s*.05,low+.34]],hall.stripe,1,8,axis)
    }
    for(const [d,s] of [[a+.15,-1],[z-.15,1]]){
      if(Math.abs(d-cut)<.2)continue
      across(d,s,mid,r-l-2.6,h,hall.glass,'steel')
      across(d,s,low+.17,r-l-.2,.34,hall.stripe)
      const n=Math.floor((r-l-2.6)/3.1)
      for(let j=0;j<=n;j++){
        const x=axis(d)+(l+r)/2+(j-n/2)*3.1
        if(!i&&d===door&&doors.some(([u,v])=>x>u-.2&&x<v+.2))continue
        b.box('base',d+s*.07,x,mid,.34,h+.05,.12,hall.wall)
      }
    }
    const n=Math.floor((z-a-2.4)/4.6)
    for(let j=0;j<=n;j++){
      const d=(a+z)/2+(j-n/2)*4.6,x=axis(d)
      for(const [q,s] of [[l+.15,-1],[r-.15,1]]){
        // Dowon (#25138, #47193): blue tiles with two narrow windows a bay.
        if(hall.bay===undefined)b.box('base',d,x+q+s*.07,mid,.12,h+.05,.42,hall.wall)
        else if(j<n)for(const o of [1.3,3.3])b.box('steel',d+o,axis(d+o)+q+s*.05,mid,.1,h*.82,1.15,hall.glass)
      }
    }
  }
  if(st.stop.code==='155')for(const [x,s] of [[l+.15,-1],[r-.15,1]])if(Math.abs(x)>free(s))arcade(b,a,z,x,s,slab,hall,axis)
  if(hall.vault){
    const points:ProfilePoint[]=[],m=(l+r)/2,w=(r-l)*.36
    for(let i=0;i<=12;i++){
      const t=-1+i/6
      points.push([m+w*t,hall.top+.3+hall.vault*Math.sqrt(Math.max(0,1-t*t))])
    }
    b.sweep('base',a+1,z-1,points,hall.roof,1,8,axis)
    for(const d of [a+1,z-1]){
      const x=axis(d)
      for(let i=1;i<12;i+=2){
        const v=(j:number)=>b.coord(d,x+points[j][0],points[j][1])
        b.quad('steel',b.coord(d,x+points[i-1][0],hall.top+.3),b.coord(d,x+points[i+1][0],hall.top+.3),v(i+1),v(i-1),hall.glass)
      }
    }
  }else if(hall.bow===undefined&&hall.hip===undefined&&!hall.float&&!hall.head)for(const t of [.3,.68])for(const k of [-.2,.24]){
    const d=a+(z-a)*t
    b.box('base',d,axis(d)+(l+r)/2+k*(r-l),hall.top+.95,2.5,1.24,4.6,0xbec0bb)
  }
  // Jemulpo (#23351, #24556): a green glass drum with pale mullions, about a
  // sixth of the length of the front, close behind the one of exit 1.
  if(hall.drum!==undefined){
    const d=(a+z)/2,wide=8.6,tall=11,x=axis(d)+(c.dir>0?l+wide+2.4:r-wide-2.4),y=hall.top+.34
    b.pole('steel',d,x,y+tall/2,wide,tall,hall.drum)
    for(const h of [0,.25,.5,.75,1])b.pole('base',d,x,y+h*tall+.08,wide+.07,.16,h===1?hall.block??0xc9d2cd:0x9fb5ae)
    for(let i=0;i<24;i++){
      const t=i*Math.PI/12
      b.box('base',d+Math.sin(t)*(wide+.02),x+Math.cos(t)*(wide+.02),y+tall/2,.1,tall,.1,0x9fb5ae)
    }
  }
  // Upright name on the pavement; the side and the distance are estimates.
  if(blade){
    const s=-c.dir,d=(a+z)/2+c.dir*((z-a)/2-4),x=axis(d)+(s<0?l:r)+s*7.5,at=b.coord(d,x,0)
    if(vergeLand.get(c)?.plantingClear(at.x,at.z,1)!==false)pylon(b,blade,d,x,7.6)
  }
  // Name board on a frame, lettered towards both sides of the tracks.
  if(name&&hall.disc!==undefined){
    // One over each street front (#27806).
    const d=(a+z)/2-c.dir*(hall.oriel?14:0)
    for(const s of [-1,1]){
      const out=hall.oriel===s*c.dir?6.4:-1.1
      discSign(b,d,axis(d)+(s<0?l:r)+s*out,hall.top+(out>0?1.8:.7),name,hall.disc)
    }
  }else if(name&&st.stop.code!=='P160'&&!facadeName.has(st.stop.code)){
    // Uijeongbu (#18963) and Jiksan (#19099): over one front.
    // Jemulpo (#23351): beside the drum. Hoegi (#25645): on the block by the stairs.
    const code=st.stop.code,side=hall.curved!==undefined?c.dir:code==='P167'||hall.drum!==undefined?-c.dir:code==='123'?c.dir:0
    const d=hall.drum!==undefined?(a+z)/2+c.dir*12:code==='123'?st.d-c.dir*28:(a+z)/2
    const x=axis(d)+(side?(side<0?l:r)-side*(code==='123'?-6.8:1.4):(l+r)/2),y=hall.top+.34+(hall.vault??(hall.bow===undefined?hall.hip===undefined?0:2.7:4.1))*.98+1.95+(hall.drum===undefined?0:2.4)
    const big=st.stop.code==='110'?1.5:1
    b.box('paint',d,x,y+(big-1)*1.25,.5,2.5*big,6.7*big,0xc9cdcd)
    for(const s of [-1,1]){
      b.face(name,d,x+s*.272,y+(big-1)*1.25,6.5*big,2.4375*big,s*HALF)
      for(const k of [-2.4,0,2.4])b.box('steel',d+k,x+s*.2,hall.drum===undefined?y-1.75:y-2.8,.09,hall.drum===undefined?1.3:3.4,.09,0x7d8486)
    }
  }
  // Shops and stairwells occupy the ground floor on both sides of the cut.
  // Uiwang (#19094, #25961): an orange drum beside the entrance. The one of
  // Dowon (#25511, #25138) is tiled like the walls.
  if(hall.corner!==undefined)for(const s of [-1,1]){
    const d=(a+z)/2+c.dir*s*((z-a)/2-6),x=axis(d)+(s<0?l+5.4:r-5.4),y=hall.top+1.3
    // Down to the street where rooms stand below.
    const foot=Math.abs(s<0?l:r)-free(s)<12?slab+1.2:-1.7
    b.pole('front-panel',d,x,(foot+y)/2,6.1,y-foot,hall.corner)
    for(let i=0;i<floors;i++)b.pole('steel',d,x,slab+1.3+(i+.55)*storey,6.13,storey*.34,hall.bay??hall.glass)
    b.pole('base',d,x,y+.1,6.25,.22,0xd9d6cf)
  }
  for(const s of [-1,1]){
    const edge=s<0?l:r,near=free(s)
    // Gasan stands on posts in the west; the rooms and stairs are in the east.
    if(st.stop.code==='P142'&&s===-c.dir){gasanStreet(b,st.d,c.dir,s,hall,axis,band);continue}
    const bowed=hall.oriel===s*c.dir?juanBulge(.09)-.1:0
    if(hall.porch!==undefined&&edge*s>=near)barrelStair(b,(a+z)/2+c.dir*(bowed?-3.6:3.6),c.dir,edge+s*(bowed-.15),s,slab+1.16,hall,axis,band)
    if(hall.lift&&edge*s>=near)liftTower(b,(a+z)/2-c.dir*6.5,edge-s*.15,s,hall,axis)
    if(st.stop.code==='P160'&&s===-c.dir)osanFront(b,(a+z)/2-c.dir*6,edge,s,c.dir,axis,name,band)
    if(st.stop.code==='P157'&&s===-c.dir)byeongjeomFront(b,(a+z)/2,edge,s,hall,axis)
    if(hall.oriel===s*c.dir){
      juanFront(b,a,z,edge,s,c.dir,hall,axis)
      oriel(b,(a+z)/2-c.dir*14,edge+s*(juanBulge(.34)-.9),s,slab+1.16,hall,axis,1.7)
    }
    if(st.stop.code==='151')bugaePorch(b,c.dir>0?z:a,c.dir,edge,s,Math.min(8.2,edge*s-near-.3),hall,axis,band)
    if(hall.brow!==undefined)brow(b,(a+z)/2-c.dir*20,edge-s*.15,s,hall,axis)
    // Dujeong has its arch outside the yard but no rooms behind it.
    if(hall.arch&&edge*s>near)archFront(b,(a+z)/2,edge,s,hall.arch,axis,hall.glass,band,facadeName.has(st.stop.code)?name:undefined)
    if(st.stop.code==='123'){
      // Covered stairs on both sides; the south one hides three of the piers.
      const north=s===c.dir,top=st.d+c.dir*(north?-22.6:-7.4),way=(m:number)=>top+s*m
      if(!north)hoegiPiers(b,a,z,edge,s,axis,[Math.min(way(-2),way(25.5)),Math.max(way(-2),way(25.5))])
      hoegiStair(b,top,edge,s,slab+1.16,axis,band)
    }
    if(edge*s-near<3.6)continue
    if(st.stop.code==='P142'){gasanPosts(b,a,z,near,edge*s,s,slab,axis);continue}
    const [q,v]=s<0?[l+.5,-near]:[near,r-.5]
    shell(b,a+.8,z-.8,q,v,-3.6,slab,hall.wall,axis,'front-panel')
    if(hall.oriel===s*c.dir)continue
    if(st.stop.code==='148')bucheonTiles(b,a+.8,z-.8,s*near,s,f,axis)
    if(st.stop.code==='123'){
      // OSM draws a block 8 m wide before the north wall, beside the stairs.
      const p=st.d-c.dir*32.2,q=st.d-c.dir*23.9,[u,v]=s<0?[l-8.6,l+.2]:[r-.2,r+8.6]
      shell(b,Math.min(p,q),Math.max(p,q),u,v,-1.7,hall.top+1.2,hall.wall,axis,'front-panel')
      b.sweep('base',Math.min(p,q)-.1,Math.max(p,q)+.1,[[u-.1,hall.top+1.2],[v+.1,hall.top+1.2]],hall.roof,1,8,axis)
      b.sweep('front-panel',a,z,[[edge+s*.1,-1.7],[edge+s*.1,slab+1]],hall.wall,2.4,8,axis)
      continue
    }
    if(st.stop.code==='P167'&&s===-c.dir){jiksanFront(b,a,z,edge,s,hall,axis,band);continue}
    if(hall.mouth!==undefined){frontMouth(b,(a+z)/2-c.dir*13,edge-s*.5,s,hall,axis,band);continue}
    // Uijeongbu (#18963, #36074): the walls beside the curved end are blank.
    if(hall.curved!==undefined){b.sweep('front-panel',a,z,[[edge+s*.3,-1.7],[edge+s*.3,hall.top]],hall.wall,2.4,8,axis);continue}
    b.sweep('steel',a+2,z-2,[[edge-s*.45,-1.7],[edge-s*.45,1.2]],hall.glass,1,8,axis)
    hallFront(b,a+.8,z-.8,edge-s*.45,s,hall,axis,hall.block===undefined&&!hall.arch&&hall.bowed!==s*c.dir&&hall.swept!==s*c.dir?band:undefined)
    if(hall.bowed===s*c.dir)bowedFront(b,(a+z)/2,edge,s,(z-a)/2-2,hall,axis,band)
    if(hall.swept===s*c.dir)sweptRoof(b,(a+z)/2,edge,s,-s*c.layoutSign(st.d),(z-a)/2-1,hall,axis,band)
    if(hall.block!==undefined)frontBlock(b,(a+z)/2,edge,s,hall,axis,band)
    b.sweep('base',a+1,z-1,[[edge-s*.45,1.5],[edge+s*1.1,1.5],[edge+s*1.1,1.85],[edge-s*.45,1.85]],hall.stripe,1,8,axis)
  }
  // Transverse beams and the posts on the platforms and outside the tracks.
  const n=Math.max(2,Math.round((last-first)/8.4)),pitch=(last-first)/n
  const start=platformEnd(c,st,-1),end=platformEnd(c,st,1)
  for(let i=0;i<n;i++){
    const d=first+(i+.5)*pitch,x=axis(d)
    const [u,v]=d>a&&d<z?[l,r]:c.dir>0?[-20,30]:[-30,20]
    b.box('cement',d,x+(u+v)/2,slab-.17,v-u-.4,.34,.6,0x6f6e6a)
    for(const s of [u+.9,v-.9])if(Math.abs(s)>free(Math.sign(s))-.6&&Math.abs(s)-free(Math.sign(s))<3)b.box('cement',d,x+s,(slab-3.4)/2,.8,slab+3.4,.9,0xb1aea6)
    if(d<start+1||d>end-1)continue
    for(const p of aprons){
      const w=p.right-p.left,m=(p.left+p.right)/2
      const row=w>7.2?w/2-2.15:0
      // Sinimun (#26742): the columns stand at the outer wall.
      const out=st.stop.code==='121'?Math.sign(m-x)*(w/2-.52):0
      if(st.stop.code==='116'){changdongPost(b,d,m,f);continue}
      for(const s of out?[out]:row?[-row,row]:[0])tiledPost(b,d,m+s,f,slab-.3,hall)
    }
  }
  if(st.stop.code==='116')changdongTrusses(b,Math.max(first,start),Math.min(last,end),pitch,n,aprons)
  const from=Math.max(first,start),to=Math.min(last,end)
  if(to-from<2)return
  for(const p of aprons){
    const m=(p.left+p.right)/2,w=p.right-p.left
    if(hall.ceiling!==undefined){
      const y=slab-1.06
      b.sweep('base',from,to,[[p.left-.1,y+.6],[p.left-.1,y],[p.right+.1,y],[p.right+.1,y+.6]],hall.ceiling,1,8,undefined,
        // Anyang (#281, #24555): the tubes light the grey sheets.
        st.stop.code==='P147'?()=>1.35:st.stop.code==='110'?()=>1.6:undefined)
      for(let k=1;k<w/.9;k++)b.sweep('base',from,to,[[p.left+k*.9-.012,y-.006],[p.left+k*.9+.012,y-.006]],0x6d6a64,1,8)
      if(st.stop.code==='158')jemulpoCeiling(b,p.left,p.right,from,to,y)
    }
    for(const s of [-1,1]){
      const x=m+s*(w/2-1.05),y=hall.ceiling===undefined?slab-1.2:slab-1.13
      // The tubes of Anyang (#281) and Bucheon (#4335, #4336) run on without a gap.
      const whole=st.stop.code==='P147'||st.stop.code==='148'
      if(whole)b.box('lamp',(from+to)/2,x,y,.15,.05,to-from-1.2,0xdce8f9)
      for(let d=from+1.6;d<to-1;d+=3.1){
        if(!whole)b.box('lamp',d,x,y,.15,.05,1.3,0xdce8f9)
        if(hall.ceiling===undefined)b.box('steel',d,x,(y+slab)/2,.03,slab-y,.03,0x747a7b)
      }
    }
  }
}

// Jihaeng (#2521, #18738) and Dongducheon Jungang (#1046): one barrel over
// both islands. Glass follows the shoulders down to a parapet outside the
// outer roads, with a strip of rooflights along the crown.
const rib=[[0,9.7],[3.1,9.6],[7,9.15],[11.2,8.35],[14.2,7.45],[16,6.25],[16.95,4.7],[17.2,2.9],[17.2,1.15]] as const
function barrel(b:Batch,a:number,z:number,x:number,half:number,look:Finish){
  const at=(i:number):[number,number]=>[rib[i][0]*half/17.2,rib[i][1]]
  const steel=look.beam??0xb9bdba,under=look.ceiling??0x9a9d9a
  const line=(s:number,p:number,q:number,h:number,k=1)=>Array.from({length:q-p+1},(_,i):ProfilePoint=>[x+s*at(p+i)[0],at(p+i)[1]+h,k])
  // Yangju (#30097, #60, #33732, #25127) is closed: sheets up to the ridge,
  // white walls with louvres over a row of windows, and small roof lights.
  const code=b.course.nearest((a+z)/2).stop.code,closed=code==='107'
  // Onyangoncheon (#5297, #29631, #46433): sheets from the shoulders to a
  // narrow light along the ridge, on tube trusses.
  const onyang=code==='P176'
  if(closed){
    b.sweep('base',a,z,[...line(-1,0,1,.05,1.8).reverse(),...line(1,1,1,.05,1.8)],under,1,8)
    b.sweep('base',a,z,[...line(-1,0,1,.15).reverse(),...line(1,1,1,.15)],0x8f9a9c,1,8)
    for(let d=a+6.4;d<z-2;d+=12.8)for(const s of [-1,1])b.sweep('glass',d,d+2.4,[[x+s*2.2,9.6],[x+s*3,9.56]],0xe8f0ee)
  }else if(onyang){
    b.sweep('glass',a,z,[[x-.55,9.77],[x,9.79],[x+.55,9.77]],0xeaf1ee,1,8)
    for(const s of [-1,1])b.sweep('roof-deck',a,z,[[x+s*.55,9.74],...line(s,1,1,.05)],under,.8,8)
  }else b.sweep('glass',a,z,[...line(-1,0,1,.06).reverse(),...line(1,1,1,.06)],0xcfe3dc,1,8)
  for(const s of [-1,1]){
    b.sweep('base',a,z,line(s,1,3,.05,1.8),under,1,8)
    b.sweep('base',a,z,line(s,1,3,.15),0x8f9a9c,1,8)
    if(closed){
      b.sweep('base',a,z,line(s,3,5,.05,1.5),under,1,8)
      b.sweep('base',a,z,line(s,3,5,.15),0x8f9a9c,1,8)
      const wall=x+s*at(6)[0],white=0xd9dbd8
      b.sweep('base',a,z,[[x+s*at(5)[0],6.28],[wall,6.24]],under,1,8)
      for(const [p,q] of [[1.15,2.75],[3.95,4.35],[5.55,6.25]])b.sweep('base',a,z,[[wall,p],[wall,q]],white,2,8)
      b.sweep('glass',a,z,[[wall,2.75],[wall,3.95]],0xb4cbd2,1,8)
      for(let h=4.42;h<5.55;h+=.16)b.sweep('base',a,z,[[wall-s*.05,h],[wall+s*.04,h+.11]],0xc9ccc9,1,8)
      for(let d=a+3.2;d<z;d+=3.2)b.box('base',d,wall,4.15,.16,2.9,.5,white)
    }else if(onyang){
      b.sweep('roof-deck',a,z,line(s,3,5,.05),under,.8,8)
      b.sweep('base',a,z,line(s,3,5,.15),0x8f9a9c,1,8)
      b.sweep('base',a,z,[[x+s*.55,9.84],...line(s,1,1,.15)],0x8f9a9c,1,8)
      b.sweep('glass',a,z,line(s,5,8,.06),0x9fb9c2,1,8)
    // The panes of Jihaeng look dark from the road (#2521).
    }else b.sweep('glass',a,z,line(s,3,8,.06),code==='104'?0x5c6d75:0x9fb9c2,1,8)
    for(const u of [5.4,9.6]){
      const level=(u<7?9.33:8.7)-.4
      for(let d=a+1.8;d<z-1.3;d+=3.4)b.box('lamp',d,x+s*u,level,.13,.05,1.3,0xdce8f9)
      b.sweep('steel',a,z,[[x+s*u-.08,level+.03],[x+s*u-.08,level+.09],[x+s*u+.08,level+.09],[x+s*u+.08,level+.03]],0x8d9391,1,8)
    }
    const e=x+s*half
    b.sweep('cement',a,z,[[e-s*.14,-1.3,.5],[e-s*.14,1.15],[e+s*.16,1.15],[e+s*.16,-1.3,.6]],0xc3c2bb,2,8)
    for(const i of [1,3,4,5,6,7]){
      const [u,y]=at(i)
      b.sweep('paint',a,z,[[x+s*u-.05,y+.09],[x+s*u-.05,y-.07],[x+s*u+.05,y-.07],[x+s*u+.05,y+.09]],steel,1,8)
    }
  }
  const n=Math.round((z-a)/6.4)
  for(let i=0;i<=n;i++){
    const d=i===0?a+.15:i===n?z-.15:a+i*(z-a)/n
    for(const s of [-1,1])for(let j=1;j<rib.length;j++){
      const [u,y]=at(j-1),[v,h]=at(j)
      b.rod('paint',b.coord(d,x+s*u,y-.08),b.coord(d,x+s*v,h-.08),.07,steel,.26)
    }
    if(onyang)for(const s of [-1,1]){
      const top=(j:number)=>{const [u,y]=at(j);return b.coord(d,x+s*u,y-.2)}
      const low=(j:number)=>{const [u,y]=at(j),[v,h]=at(j+1);return b.coord(d,x+s*(u+v)/2,(y+h)/2-1.05)}
      b.rod('paint',b.coord(d,x,at(0)[1]-1.1),low(0),.04,steel,.08)
      for(let j=0;j<5;j++){
        if(j<4)b.rod('paint',low(j),low(j+1),.045,steel,.09)
        b.rod('paint',top(j),low(j),.03,steel,.06)
        b.rod('paint',low(j),top(j+1),.03,steel,.06)
      }
    }
  }
}

/** Drop the overhead line from a slab, where a portal would cross it. */
export function underSlab(b:Batch,d:number,axes:number[],soffit:number){
  const lo=Math.min(...axes)-1.95,hi=Math.max(...axes)+1.95,top=Math.min(6.32,soffit-.12)
  b.box('steel',d,(lo+hi)/2,top,hi-lo,.12,.28,0x797f81)
  for(const x of axes){
    if(soffit-top>.2)b.box('base',d,x,(top+soffit)/2,.1,soffit-top,.12,0x757f7f)
    suspension(b,d,x,x<(lo+hi)/2?-1:1,top)
  }
}

export function gyeonginStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number){
  const c:Course=b.course,shape=forms[st.stop.code],hall=shape.hall
  const a=platformEnd(c,st,-1),z=platformEnd(c,st,1)
  const common=stationSurvey(c.line.code,st.stop.code)
  const origin=b.frame(st.d),flat=Math.max(Math.abs(origin.x),Math.abs(origin.z))>=65536?.015:0
  const covered:Span[]=[]
  for(const over of [hall,shape.second])if(over){
    const p=st.d+c.dir*over.from,q=st.d+c.dir*over.to
    covered.push([Math.min(p,q),Math.max(p,q)])
  }
  const deck=st.stop.code==='144'?oryuDong(b,st,aprons,f):undefined
  if(deck)covered.push(deck)
  // The sheets end short of the platforms, which stay open to the sky.
  const whole=covers(shape),tall=whole&&st.stop.code!=='P172'&&(st.layout==='island'||st.siding==='inner'),roofs=clear([a+8,z-8],covered)
  // Bupyeong is reached from below. The building over its tracks has no stairs.
  const flights=(hall&&!belowConcourse(st)?covered.slice(0,1):[]).flatMap(([p,q]):[number,number][]=>
    [[p,1],[q,-1]]).filter(([d,s])=>d-s*(flight+3)>a&&d-s*(flight+3)<z)
  planUnderHall(c,st,aprons,f)
  const under=belowConcourse(st),bridge=!hall&&!under
  // Somebody on foot can go through one end of the building.
  let upper:TicketHall|undefined
  if(hall&&flights.length){
    const [[at,s]]=flights,[p,q]=covered[0],length=Math.min(q-p,30),ends=[at,at+s*length].map(d=>middle(c,d))
    const [l,r]=c.dir>0?[hall.left,hall.right]:[-hall.right,-hall.left]
    upper=planEndHall(st,at,s,length,Math.max(...ends)+l+.5,Math.min(...ends)+r-.5,aprons.map(p=>(p.left+p.right)/2),flight)
  }
  const holes=flights.map(([d,s]):Span=>s>0?[d-flight*.72,d]:[d,d+flight*.72])
  if(bridge)holes.push([st.d-1,st.d+11])
  const below=!hall||under
  // Observations of one side stay on that side when the course reverses.
  const split=st.siding==='outer'||st.siding==='inner'&&st.layout==='side'||(st.layout==='twin'?st.side>0:st.layout==='side'&&st.side===-1&&(!st.siding||st.siding==='through'))
  for(const {left,right,fence} of aprons){
    const w=right-left,x=(left+right)/2,form=w<7.2&&shape.rows===2&&(st.stop.code==='138'||w<4.5)?{...shape,rows:1 as const}:shape,active=left<=st.edge+.05&&right>=-st.edge-.05
    const side=left>0?1:-1,leaning=shape.roof==='lean'||st.stop.code==='137'&&fence!==0
    // Both islands have the same sheets, although only one was photographed.
    const sheets=common.ceiling??[1,-1].map(dir=>platformDetails(c.line.code,st.stop.code,dir).ceiling).find(v=>v!==undefined)
    const look:Finish={...common,ceiling:sheets,...(form.beam===undefined?{}:{beam:form.beam,postColor:form.beam}),...platformDetails(c.line.code,st.stop.code,!split?0:active?c.dir:-c.dir)}
    const reach=w/2+.42,r=single(form)?.2:form.rows===2?Math.min(2.1,w/2-1.62):Math.min(1.9,w*.21)
    for(const end of [a,z]){
      b.box('cement',end,x,(f-.51)/2,w,f+.51,.16,0x777875)
      b.box('granite',end,x,f-.085,w,.161,.18,0xc9ccc8)
      for(let j=0;j<4;j++)b.box('steel',end,x,f+.19+j*.31,w,.04,.04,0x899197)
      const n=Math.ceil(w/1.2)
      for(let j=0;j<=n;j++)b.box('steel',end,left+.043+j*(w-.086)/n,f+.56,.05,1.13,.06,0x888d90)
    }
    if(fence)edge(b,st,fence<0?left:right,fence,a,z,f,look,form)
    pavingPattern(b,st.stop.code,left,right,a,z,f,st.d)
    if(leaning)for(const span of roofs)lean(b,span,x,w,fence||side,look)
    else if(!whole)for(const span of roofs)canopy(b,span,x,form,r,reach,look,holes)
    for(const [d,s] of flights)hallStairs(b,x,f,d,s,labels,look.beam??0x5c7f78)
    if(below){
      stairs(b,st,x,f,labels,false,valley+.4,st.d)
      // Tiled parapet around the opening, Bupyeong and Juan photographs.
      const well=wells[st.stop.code]
      if(well)for(const s of [-1,1]){
        b.sweep('wall-square',st.d-7,st.d+7,[[x+s*1.045,f-5.9],[x+s*1.045,f+1.04]],well,finishPitch['wall-square'],3.5)
        if(st.stop.code!=='147')b.sweep('wall-square',st.d-7,st.d+7,[[x+s*1.222,f],[x+s*1.222,f+1.04]],well,finishPitch['wall-square'],3.5)
      }
      // Sosa (#274): pale granite outside and on top, pink tiles only inside.
      if(st.stop.code==='147'){
        const stone=0xb9b6af,pitch=finishPitch['wall-granite']
        for(const s of [-1,1])b.sweep('wall-granite',st.d-7.1,st.d+7.2,[[x+s*1.225,f],[x+s*1.225,f+1.05],[x+s*1.04,f+1.05]],stone,pitch)
        b.box('wall-granite',st.d+7.13,x,f+.525,2.45,1.05,.14,stone)
      }
      if(under)for(const s of [-1,1])b.box('base',st.d,x+s*1.15,f+.52,.13,1.04,14.1,look.tile??0xc6c4bb)
    }
    const busy=(d:number,m:number)=>flights.some(([p,s])=>d>Math.min(p,p-s*(flight+1.4))-m&&d<Math.max(p,p-s*(flight+1.4))+m)||
      below&&Math.abs(d-st.d)<(bridge?11:7.6)+m
    for(const [p,q] of roofs){
      const n=Math.max(1,Math.round((q-p)/9.6)),pitch=(q-p)/n
      // Myeonghak (#282): the first clear post after the hall stairs is a wide plain cylinder.
      const clear=st.stop.code==='P148'?Array.from({length:n},(_,i)=>p+(i+.5)*pitch).filter(d=>!busy(d,.3)):[]
      const stout=clear.at(c.dir>0?0:-1)
      for(let i=0;i<n;i++){
        const d=p+(i+.5)*pitch,stair=busy(d,.3)
        // Beside a flight the single row gives way to a pair of posts.
        const rows=form.rows===2?[-r,r]:stair?[-1.52,1.52]:[0]
        if(tall){
          const u=Math.abs(x-gapAt(c,st.d)/2)
          let j=1
          while(rib[j][0]<u)j++
          const t=(u-rib[j-1][0])/(rib[j][0]-rib[j-1][0]),top=rib[j-1][1]+(rib[j][1]-rib[j-1][1])*t-.2
          for(const o of stair?[-1.52,1.52]:[0])post(b,d,x+o,f,top,look,labels,flat)
          continue
        }
        if(whole){
          const u=x+(x<gapAt(c,st.d)/2?-1:1)*(wallPosts.has(st.stop.code)?w/2-(st.stop.code==='106'?.72:.36):stair?w/2-.7:0)
          post(b,d,u,f,shed.eave+.5,look,labels,flat)
          continue
        }
        if(leaning){
          const s=fence||side
          if(st.stop.code==='137')post(b,d,stair?x+s*(w/2-.35):x-s*(w/2-daebangPost),f,daebangWall+.25,look,labels,flat)
          else post(b,d,x+s*(w/2-.93),f,leanWall-.2,look,labels,flat)
          continue
        }
        if(form.splay&&!stair){splayed(b,d,x,f,section(form,r,reach),look);continue}
        const wing=single(form)&&stair?section(form,r,reach)(1.52)-.16:valley-.32
        // Gasan Digital Complex (#543): one row on the narrow ends.
        const lone=st.stop.code==='P142'&&!stair&&Math.abs(d-(a+z)/2)>62
        if(lone)b.box('paint',d,x,valley-.38,2*r+.3,.24,.2,look.beam??0xa9b1ac)
        for(const u of lone?[0]:rows)post(b,d,x+u,f,lone?valley-.4:form.rows===2?valley-.28:wing,look,labels,flat,d===stout)
        // Seodongtan (#25522, #30609): grey stone plinths under the posts.
        if(st.stop.code==='P157-1')for(const u of rows)b.box('granite',d,x+u,f+.1,.86,.2,.86,0x85868a)
        if(i%4===1&&!stair&&basketStops.has(st.stop.code))litterBasket(b,d-.62,x+(lone?0:rows[0]),f,st.stop.code==='P167')
        if(i%2===1&&!stair&&st.stop.code==='113')stoneSeat(b,d+c.dir*1.35,x+rows[0],f)
        if(i%6===2&&!stair&&phoneStops.has(st.stop.code))postPhone(b,d,x+rows[0],fence?-fence:side,f)
        if(form.roof==='wing'&&!stair&&!plain.has(st.stop.code))for(const o of [-1,1])
          b.rod('paint',b.coord(d,x+o*.12,valley-1.05),b.coord(d,x+o*1.72,section(form,r,reach)(1.72)-.16),.05,look.beam??0xa9b1ac,.11)
        if(form.rows===1&&!single(form))b.box('paint',d,x,valley-.19,2*r+.3,.25,.2,look.beam??0xa9b1ac)
      }
    }
    // Boards hang from the ridge or from the slab, midway between posts.
    const step=9.6,count=Math.floor((z-a-6)/step),first=(a+z)/2-(count-1)*step/2
    // The shop takes the free bay nearest to the ninth, clear of the stairs.
    const stall=(shopStops[st.stop.code]||roomStops.has(st.stop.code))&&!fence?Array.from({length:count},(_,i)=>i).filter(i=>!busy(first+i*step,3.4)&&i!==13)
      .sort((p,q)=>Math.abs(p-9)-Math.abs(q-9))[0]:-1
    for(let i=0;i<count;i++){
      const d=first+i*step
      if(busy(d,2.2))continue
      const roof=roofs.some(([p,q])=>d>p+1&&d<q-1)
      const hung=covered.some(([p,q])=>d>p&&d<q)
      const soffit=tall?rib[2][1]-.6:whole?shed.eave+.9:roof?valley+.5:hung?slab-.2:0
      const kind=((i%4)+4)%4
      if(i===13&&vendingStops.has(st.stop.code)&&!fence)vendingPair(b,d,x,-side,f,st.stop.code==='160')
      else if(i===stall){
        if(roomStops.has(st.stop.code))islandRoom(b,d,x,f)
        else platformShop(b,d,x,f,shopStops[st.stop.code])
      }
      else if((kind===1||kind===3)&&st.stop.code!=='113'){
        const seat=look.bench??0x8a5a35
        timberSeat(b,d,leaning||wallSeats[st.stop.code]?x+(fence||side)*(w/2-(wallSeats[st.stop.code]??.52)):x,f,seat)
      }
      if(!soffit)continue
      if(kind===0){
        const y=f+2.72
        b.box('steel',d,x,y,.136,.78,3.49,0x4a5055)
        for(const o of [-1,1]){
          b.box('steel',d+o*1.26,x,(y+soffit)/2,.05,soffit-y,.05,0x888d92)
          if(o!==fence)b.face(labels.nameFor(o===st.side),d,x+o*(.072+flat),y,3.38,.704,o*HALF)
        }
      }else if(kind===2&&active&&labels.guide)hangGuide(b,labels.guide,d,x,w,side,f+2.72,soffit,flat,st.stop.code==='112'?labels.exit:undefined)
      else if(active&&(labels.guide?i%8===5:kind===2)){
        const screen=!!labels.guide||i%8===2,sign=screen?labels.led:labels.platform,y=f+2.72,q=x-side*.55
        b.box('rubber',d,q,y,2.49,screen?.756:.576,.17,0x22272b)
        for(const o of [-1,1]){
          b.face(sign,d+o*(.091+flat),q,y,2.38,screen?.67:.484,o>0?PI:0)
          b.box('steel',d,q+o*.83,(soffit+y)/2,.035,soffit-y,.035,0x74787b)
        }
      }
    }
  }
  if(!hall)underStation(b,st,aprons,labels.pole,labels.roofName,labels.line1Entrance)
  if(st.stop.code==='154'){
    const m=middle(c,st.d),s0=sidingAt(c,st.d),g0=gapAt(c,st.d)
    const out=Math.max(...[0,g0,s0,g0-s0].map(x=>Math.abs(x-m)+4.4),...aprons.flatMap(p=>[p.left,p.right]).map(x=>Math.abs(x-m)+1.6))
    for(const s of [-1,1])dongamFront(b,st.d,s*out,s,d=>middle(c,d),labels.roofName,labels.line1Entrance)
  }
  for(const over of [hall,shape.second])if(over)hallOver(b,st,over,aprons,f,over===hall?labels.roofName:undefined,over===hall?labels.line1Entrance:undefined,over===hall?labels.pylon:undefined,over===hall?upper:undefined)
  if(st.stop.code==='153'){
    const m=middle(c,st.d),s0=sidingAt(c,st.d),g0=gapAt(c,st.d)
    baegunCutting(b,st,d=>middle(c,d),Math.max(...[0,g0,s0,g0-s0].map(x=>Math.abs(x-m)))+4.7)
  }
  if(st.stop.code==='P160')drawOsanCentre(b,st)
  if(st.stop.code==='160')drawDongincheon(b,st,labels.roofName)
  if(st.stop.code==='P174')baebangHall(b,st,st.platformDepth,labels.line1Entrance,labels.roofName)
  if(st.layout!=='twin'){
    const far=st.stop.code==='P176'?onyangWidth+1.72:2.36
    const out=Math.min(0,sidingAt(c,st.d)),left=Math.min(...aprons.map(p=>p.left),out-far)
    const right=Math.max(...aprons.map(p=>p.right),gapAt(c,st.d)-out+far)
    const wide=tall?.5:0
    layDeck(b,st,aprons,a,z,left-wide,right+wide)
    if(tall)barrel(b,a,z,(left+right)/2,(right-left)/2+wide-.17,{...common,...platformDetails(c.line.code,st.stop.code,0)})
    else if(whole)hangar(b,a,z,left+.02,right-.02,shape,common)
    // Asan (#290, #33427): the glazed walls stand beyond the outer roads.
    if(whole&&st.siding==='outer')for(const [x,s] of [[left+.02,-1],[right-.02,1]])edge(b,st,x,s,a,z,-.15,common,shape)
    if(st.stop.code==='P176')onyangSides(b,a,z,left,right)
    if(bridge){
      // Somebody on foot can go up into the building over the tracks.
      const fascia=common.fascia??0x2e5986,upper=planDeckHall(b,st,aprons,left,right)
      if(upper)deckShell(b,st,left,right,upper,fascia)
      overpass(b,st.d+5,left,right,fascia,false,undefined,upper)
    }
    catenary(b,st,left,right,false,false)
    return
  }
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
  supports(a,z,d=>{
    const gap=gapAt(c,d),siding=sidingAt(c,d),roads=[0,gap,siding,gap-siding]
    support(b,d,roads,Math.min(lo,...roads.map(x=>x-2.61)),Math.max(hi,...roads.map(x=>x+2.61)))
  })
}
