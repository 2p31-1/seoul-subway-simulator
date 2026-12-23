import {boxSupport} from './stations/road-boxes.ts'
import * as T from 'three'
import {withJoins} from './yard-joins.ts'
import type {Course} from '../course.ts'
import type {Batch,Shade} from './geometry.ts'
import {sharedRoute} from '../seoul/track-spacing.ts'
import {hanPosition} from './han.ts'
import {platformReach} from './turnout.ts'
import {rigidSection} from './rigid-ocs.ts'
import {cheongdamRoofEnd,spans} from './bridges.ts'
import {soffitAt} from './stations/gyeongin-halls.ts'
import {underSlab} from './stations/gyeongin.ts'
import {roadBeside} from './stations/neighbour.ts'
import {supportType,tubePortal,feederHeight,type SupportType} from './catenary-types.ts'

// Common span grid for the station, open line and all Han River decks.
// Approximate dimensions in metres. The contact shoe is modelled in
// train/equipment.ts with its upper face exactly at train.wire.
export const span=30
export const origin=2
export const supportAt=(i:number)=>i*span+origin
export function supports(a:number,z:number,visit:(d:number,i:number)=>void){
  for(let i=Math.ceil((a-origin)/span);supportAt(i)<z;i++)visit(supportAt(i),i)
}
const zinc=0xaab1ac,shade=0x6d7776,bright=0xcbd0c7,porcelain=0x835f42
const copper=0x53433a,messenger=0x4a504f

// End the stagger at the same section planes used by trackSection.
// The 12 m run-in is a visual estimate. The bar itself stays centred.
const joins=new WeakMap<Course,number[]>()
function runIn(c:Course,d:number){
  if(!c.track?.zones)return 1
  let points=joins.get(c)
  if(!points){
    points=c.track.zones.flatMap(([p,t],i,z)=>i&&t!==z[i-1][1]?[p]:[])
    if(c.line.code==='Ke')for(const s of c.stations){
      if(s.stop.code==='A10'||s.stop.code==='A11')points.push(s.d-s.half,s.d+s.half)
    }
    points.sort((a,b)=>a-b)
    joins.set(c,points)
  }
  let lo=0,hi=points.length
  while(lo<hi){
    const mid=(lo+hi)>>1
    if(points[mid]<d)lo=mid+1
    else hi=mid
  }
  return Math.min(1,((points[lo]??Infinity)-d)/12,(d-(points[lo-1]??-Infinity))/12)
}

// The lower railway deck continues after the road swings away. Only the
// tunnel mouth is an electrical transition. Include Jayang's suspended
// fittings and interpolate the last span to the portal in both directions.
const crossings=new WeakMap<Course,{north:number,bridge:number,roof:number,south:number}>()
function crossing(c:Course){
  if(c.line.code!=='K7')return
  let range=crossings.get(c)
  if(!range){
    const s=c.stations.find(t=>t.stop.code==='728'),deck=spans(c)[0]
    if(!s||!deck)return
    range={north:s.d-c.dir*s.half,bridge:c.dir===1?deck.a:deck.b,
      roof:cheongdamRoofEnd(c,deck),south:c.dir===1?deck.b:deck.a}
    crossings.set(c,range)
  }
  return range
}

// The west-side poles between Dongducheon and Yeoncheon stay on the same
// physical side in both directions. Interpolate attachment coordinates between
// adjacent supports, including the spans straddling a turnout. Never switch a
// feed from one side to the other at an arbitrary chunk or turnout boundary.
function attachment(c:Course,d:number,axis:number){
  if(c.track?.sections&&sharedRoute(c,d)){
    const s=-c.dir
    // Jeongok–Yeoncheon cab views at 8810 and 8970 s show the upper
    // suspension inboard and a second run outside the mast. Offsets estimated.
    // https://www.youtube.com/watch?v=vVKWyFbRGKY&t=8970s
    return {offset:s*1.53,height:6.88,returnOffset:s*(c.line.code.startsWith('K1')?3.04:2.12)}
  }
  // At a track fan, split the feed gradually with the second running rail.
  const side=2*Math.min(1,Math.max(0,axis/3.6))-1
  const deck=crossing(c)
  if(deck&&(d-deck.north)*c.dir>=0&&(d-deck.south)*c.dir<=span){
    // Keep the two auxiliary runs inboard, clear of the outer pull-offs.
    const raised=(d-deck.roof)*c.dir>0&&(deck.south-d)*c.dir>.35
    return {offset:-side*1.12,height:raised?6.85:5.82,returnOffset:0}
  }
  // Under portals the auxiliary line is suspended inboard of the
  // registration tube, clear of the diagonal stay.
  const type=supportType(c,d)
  const reach=type==='airport'||type==='tube'?1.36:type==='concrete'||type==='lattice'?1.17:.51
  return {offset:side*reach,height:feederHeight(type),returnOffset:0}
}

export function overhead(c:Course,d:number,axis:number){
  const u=(d-origin)/span,i=Math.floor(u),t=u-i
  const roll=c.frame(d).roll*c.layoutSign(d)
  const ramp=runIn(c,d)
  const stagger=(i%2===0?1:-1)*.155*(1-2*t)*ramp
  const h=c.line.train.wire
  const x=axis-h*Math.sin(roll)+stagger*Math.cos(roll)
  const y=h*Math.cos(roll)+stagger*Math.sin(roll)
  // Only the messenger and the feeder sag. The tensioned running
  // wire stays on the pantograph, even on a canted curve.
  const a=attachment(c,supportAt(i),axis),z=attachment(c,supportAt(i+1),axis)
  const feed=axis+a.offset+(z.offset-a.offset)*t
  // Duck the two upper conductors below the south portal lintel.
  const deck=crossing(c),dip=deck&&Math.abs(deck.south-d)<12?1-ramp:0
  const height=a.height+(z.height-a.height)*t-1.14*t*(1-t)-.51*dip
  return {x,y,top:y+1.08-1.84*t*(1-t)-.41*dip,feed,height,
    returnX:axis+(a.returnOffset||z.returnOffset),returnY:6.25-.87*t*(1-t),
    paired:!!(a.returnOffset&&z.returnOffset)}
}

// Break at every dropper, even when streaming splits a span over multiple
// batches. Never approximate the endpoints using a section's midpoint.
export function aerial(b:Batch,a:number,z:number,axis:(d:number)=>number){
  const c=b.course,step=5
  const point=(d:number)=>{
    const p=overhead(c,d,axis(d))
    return {...p,shoe:b.coord(d,p.x,p.y+.013),high:b.coord(d,p.x,p.top),upper:b.coord(d,p.feed,p.height)}
  }
  // Running and messenger wire clips are distinct from the vertical drop
  // wire. Make the clips once even if a stream boundary hits a dropper.
  const drop=(q:ReturnType<typeof point>,d:number)=>{
    b.rod('base',q.shoe,q.high,.01,shade,.02)
    b.rod('base',q.high,b.coord(d,q.x,q.top-.082),.025,0x8a7457,.055)
    b.rod('base',q.shoe,b.coord(d,q.x,q.y+.072),.022,0x916842,.045)
  }
  let p=point(a),previous=a
  for(let i=Math.floor((a-origin)/step)+1;;i++){
    const d=Math.min(z,origin+step*i),q=point(d)
    b.rod('base',p.shoe,q.shoe,.013,copper,.026)
    b.rod('base',p.high,q.high,.014,messenger,.028)
    b.rod('base',p.upper,q.upper,.017,0x474740,.034)
    // The second, lower wire ends on the last single-line pole.
    if(p.paired)b.rod('base',b.coord(previous,p.returnX,p.returnY),
      b.coord(d,q.returnX,q.returnY),.012,0x5b5752,.024)
    if(d<z&&i%6!==0)drop(q,d)
    if(d>=z)break
    p=q;previous=d
  }
  if((a-origin)%step===0&&(a-origin)%span!==0)drop(point(a),a)
  // The flexible side owns the termination. Carry the messenger and
  // the feeder to a common lug above the incoming rigid conductor.
  for(const d of [a,z])if(runIn(c,d)===0){
    const q=point(d),lug=b.coord(d,q.x,q.y+.135)
    b.rod('base',q.high,lug,.019,shade,.038)
    b.rod('base',q.upper,q.high,.019,copper,.038)
    b.box('base',d,q.x,q.y+.079,.09,.15,.28,0x987456)
  }
}

// One instanced mesh per ribbed porcelain or composite insulator, with its
// local Y axis running along the tie, including the sloping compression stay.
const ribs=new T.LatheGeometry(Array.from({length:6},(_,i)=>{
  const y=(i-3)/6
  return [new T.Vector2(.041,y),new T.Vector2(.092,y+.047)]
}).flat().concat(new T.Vector2(.041,.5)),5)
function insulator(b:Batch,d:number,x:number,y:number,length=.38,angle=0,tint=porcelain){
  b.place(ribs,'base',d,x,y,1,length,1,tint,0,0,angle)
}
function tube(b:Batch,d:number,x:number,y:number,v:number,h:number,r=.026,color=zinc){
  b.rod('base',b.coord(d,x,y),b.coord(d,v,h),r,color,2*r)
}
function register(b:Batch,d:number,p:ReturnType<typeof overhead>,arm:number,height:number){
  const {x,y,top}=p
  tube(b,d,arm,height,x,y+.067,.023,bright)
  // Bronze contact-wire ear, messenger saddle and keeper.
  b.box('base',d,x,y+.041,.096,.069,.14,0x9d7854)
  b.box('base',d,x,top,.112,.091,.16,shade)
  b.box('base',d,arm,height,.112,.1,.13,shade)
}
function mast(b:Batch,d:number,x:number,top:number,metro:boolean,deck:boolean,laced=false,finish=zinc,angle=shade){
  const leg=metro?.127:.174
  // The Yongsan fan sits on fill at -0.52, falling towards the shoulder.
  // Bridge masts instead bolt through a shoe on the outer girder (top +0.396).
  if(deck){
    b.box('base',d,x,.48,.56,.2,.72,shade)
    for(const side of [-1,1])b.box('base',d+side*.27,x,.382,.41,.44,.06,finish)
  }else{
    const bottom=b.course.line.code.startsWith('K1')?-.81:-.399
    b.box('cement',d,x,(.591+bottom)/2,.72,.591-bottom,.8,0xb7b4a6)
  }
  b.box('base',d,x,.617,.62,.09,.6,shade)
  for(const s of [-1,1]){
    if(!laced)b.box('base',d,x+s*leg,(top+.65)/2,.075,top-.63,.24,finish)
    for(const sign of [-1,1]){
      if(laced){
        // Four open angle sections instead of a solid web. Both the track
        // face and the return face have diagonal lacing.
        b.box('base',d+sign*.146,x+s*leg,(top+.65)/2,.083,top-.63,.036,angle)
        b.box('base',d+sign*.121,x+s*(leg+.024),(top+.65)/2,.038,top-.63,.093,finish)
      }else b.box('base',d+sign*.137,x+s*leg,(top+.65)/2,.12,top-.63,.036,bright)
      b.box('base',d+sign*.21,x+s*.216,.7,.054,.125,.054,shade)
    }
  }
  const n=Math.ceil((top-.66)/.51)
  for(let i=0;i<n;i++){
    const off=i%2?leg:-leg
    const y=.66+i*(top-.66)/n
    const end=y+(top-.66)/n
    if(laced)for(const side of [-1,1]){
      tube(b,d+side*.143,x-off,y,x+off,end,.022,angle)
      b.rod('base',b.coord(d-off*.79,x+side*leg,y),b.coord(d+off*.79,x+side*leg,end),.02,angle,.05)
    }
    else if(!metro)tube(b,d,x-off,y,x+off,end,.024,shade)
  }
  if(metro)b.box('base',d,x,(top+.65)/2,.28,top-.63,.043,shade)
  for(const y of [.87,3.4,5.71,top])b.box('base',d,x,y,.47,.089,.36,finish)
  if(laced){
    b.box('base',d,x,1.02,.45,.75,.36,0x808884)
    b.box('base',d,x,.72,.54,.14,.43,finish)
    b.box('base',d-.179,x,2.24,.246,.394,.035,0xe3e4d6)
    b.box('base',d-.201,x,2.34,.211,.094,.015,0x38506b)
    return
  }
  if(metro){
    // Elevated urban viaducts use narrower towers and a small inspection
    // plate instead of the broad striped yard marker.
    b.box('base',d-.172,x,2.23,.237,.369,.038,0xe8e8dc)
    for(const y of [2.15,2.23,2.31])b.box('base',d-.195,x,y,.126,.027,.018,0x3e4243)
    return
  }
  b.box('base',d,x,1.67,.39,.51,.35,0x6e746d)
  for(let i=0;i<3;i++)b.box('paint',d,x,1.48+i*.17,.407,.074,.37,0xe4b642)
}
function headspan(b:Batch,d:number,left:number,right:number,y:number,depth:number,columns:number[],finish=zinc){
  const width=right-left,center=(left+right)/2
  const count=Math.max(6,Math.ceil(width/(depth*1.43)))
  for(const side of [-1,1]){
    const at=d+side*.18
    for(const h of [y,y+depth])b.box('base',at,center,h,width+.36,.075,.097,side===1?shade:finish)
    for(let j=0;j<count;j++){
      const x=left+j*width/count
      b.rod('base',b.coord(at,x,j%2?y+depth:y),b.coord(at,x+width/count,j%2?y:y+depth),.024,finish,.055)
      if(j%2===1)b.box('base',at,x,y+depth/2,.042,depth,.058,shade)
    }
  }
  for(const x of columns){
    b.box('base',d,x,y+depth/2,.33,depth+.1,.54,shade)
    // Knee braces connect the portal beam back to both faces of the mast.
    for(const s of [-1,1])for(const z of [d-.18,d+.18]){
      if(x===left&&s<0||x===right&&s>0)continue
      tube(b,z,x,y-.81,x+s*.78,y,.032,finish)
      b.box('base',z,x+s*.75,y,.21,.121,.119,shade)
    }
  }
}

// A steel drop post carries two opposing cantilevers. The two lower stays
// are inclined to the messenger saddles, with separate contact wire ears.
function doubleCantilever(b:Batch,d:number,left:number,right:number,level:number){
  const mid=(left+right)/2,lower=4.69,upper=5.8
  b.box('base',d,mid,level,.57,.14,.48,shade)
  for(const sign of [-1,1]){
    const root=mid+sign*.067
    tube(b,d,mid+sign*.21,level,root,upper,.038,shade)
    tube(b,d,root,upper,root,lower,.039,shade)
    const p=overhead(b.course,d,sign<0?left:right)
    const x=p.x+sign*.44,dx=x-root,dy=p.top-lower
    const arm=p.x-sign*.88,y=lower+dy*(arm-root)/dx
    tube(b,d,root,lower,x,p.top,.033,zinc)
    tube(b,d,root,upper,x,p.top,.027,zinc)
    tube(b,d,p.x,p.top,p.x,lower+dy*(p.x-root)/dx,.023,shade)
    tube(b,d,arm,y,p.x-sign*.32,p.top,.023,shade)
    for(const h of [lower,upper]){
      const rise=p.top-h
      insulator(b,d,root+dx*.32,h+rise*.32,.6,-Math.atan2(dx,rise),0x554e44)
    }
    register(b,d,p,arm,y)
    if(p.height<level)underslungFeeder(b,d,p,level)
  }
  for(const y of [lower,upper])b.box('base',d,mid,y,.26,.116,.177,shade)
}

// A separate inverted-U steel frame rises from the upper chord. It carries
// the insulated feeders above the beam, not between the two running wires.
function feederFrame(b:Batch,d:number,axes:number[],chord:number){
  const points=axes.map(x=>overhead(b.course,d,x))
  const lo=points[0].feed-.58,hi=points.at(-1)!.feed+.58
  const top=points[0].height+.67
  for(const x of [lo,hi]){
    b.box('base',d,x,chord,.197,.099,.48,shade)
    tube(b,d,x,chord,x,top,.034,shade)
  }
  tube(b,d,lo-.055,top,hi+.055,top,.032,shade)
  for(const {feed,height} of points){
    tube(b,d,feed,top,feed,height,.021,shade)
    insulator(b,d,feed,top-.32,.49,0,0x514942)
    b.box('base',d,feed,height,.091,.068,.13,zinc)
  }
}
export function suspension(b:Batch,d:number,axis:number,s:number,top:number,edge?:number){
  const p=overhead(b.course,d,axis),arm=p.x+s*1.05
  const reach=edge===undefined ? .75 : Math.min(.75,(edge-arm)*s-.105)
  const stay=arm+s*reach
  // Light ribbed strings on the suspended arms above Line 1 platforms.
  // https://commons.wikimedia.org/wiki/File:20250815_1호선_용산역_승강장.jpg
  const ceramic=b.course.line.code.startsWith('K1')?0xdedfd4:porcelain
  // The beam carries an earthed drop tube. A separate short tension link
  // restrains its toe. The two insulated arms hold the catenary clear of it.
  tube(b,d,arm,top,arm,p.y+.34,.042,shade)
  tube(b,d,stay,top,arm,p.y+.45,.026,zinc)
  tube(b,d,arm,p.top,p.x-.18*s,p.top,.032,bright)
  insulator(b,d,arm-s*.29,p.top,.34,s*Math.PI/2,ceramic)
  insulator(b,d,arm,top-.25,.34,0,ceramic)
  for(const x of [arm,stay])b.box('base',d,x,top,.205,.1,.467,shade)
  register(b,d,p,arm,p.y+.34)
  if(p.height<top)underslungFeeder(b,d,p,top)
}
function underslungFeeder(b:Batch,d:number,p:ReturnType<typeof overhead>,top:number){
  tube(b,d,p.feed,top,p.feed,p.height,.022,shade)
  const length=Math.max(.05,Math.min(.67,top-p.height-.04))
  insulator(b,d,p.feed,p.height+length/2+.015,length,0,0x614632)
  b.box('base',d,p.feed,top,.18,.065,.44,shade)
  b.box('base',d,p.feed,p.height,.091,.068,.13,zinc)
}

const concretePole=new T.CylinderGeometry(.355,.5,1,12)
const steelPole=new T.CylinderGeometry(.47,.5,1,12)
function bracket(b:Batch,d:number,axis:number,post:number,type:SupportType,single=false){
  const s=post>axis?1:-1,p=overhead(b.course,d,axis)
  const steel=single||type==='tube'||type==='airport'||type==='crossbeam'&&b.course.line.code.startsWith('Kc')
  const laced=type==='lattice'||type==='han-bank'
  const high=single?7.62:Math.max(6.87,p.height+.77),diameter=steel?.287:.354
  const pole=steel?steelPole:concretePole
  const band=(y:number)=>{
    if(laced)return b.box('base',d,post,y,.453,.073,.367,shade)
    const width=diameter*(1-y/high*(steel?.06:.29))+.034
    b.place(pole,'base',d,post,y,width,.046,width,shade)
  }
  if(laced)mast(b,d,post,high,false,false,true)
  else{
    b.place(pole,'base',d,post,(high+.39)/2,diameter,high-.39,diameter,steel?0xb6bdbe:0xb2afa5)
    const bottom=b.course.line.code.startsWith('K1')?-.81:-.48
    b.box('cement',d,post,(.443+bottom)/2,.596,.443-bottom,.635,0xa4a098)
    b.box('base',d,post,.48,.51,.077,.55,shade)
    for(const x of [-.185,.185])for(const z of [-.213,.213])
      b.box('base',d+z,post+x,.545,.058,.072,.058,zinc)
  }
  const upper=p.top+.055,lower=p.y-.225
  for(const y of [lower,upper,high-.328,high])band(y)
  // Inclined compression member passes through the messenger saddle and
  // reaches the upper tie. Insulators follow the slope of each member.
  const end=p.x-.18*s,dx=end-post,dy=upper-lower
  const arm=p.x+s*1.02,armHeight=lower+dy*(arm-post)/dx
  tube(b,d,post,lower,end,upper,.038,bright)
  tube(b,d,post,upper,end,upper,.027,zinc)
  tube(b,d,p.x,upper,p.x,p.top,.027,shade)
  const tint=steel?0x596260:porcelain
  insulator(b,d,post+dx*.205,lower+dy*.205,.414,-Math.atan2(dx,dy),tint)
  insulator(b,d,post+dx*.205,upper,.407,s*Math.PI/2,tint)
  for(const y of [lower,upper])
    b.box('base',d,post-s*.134,y,.188,.13,.108,shade)
  register(b,d,p,arm,armHeight)
  // The upper feeder is fastened to the pole cap, independent of the
  // cantilever. On single track the second wire sits on a shorter arm.
  tube(b,d,post+s*.137,high-.065,p.feed-.12*s,high-.065,.034)
  tube(b,d,post,high-.39,p.feed+.22*s,high-.065,.021,shade)
  tube(b,d,p.feed,high-.065,p.feed,p.height,.019,shade)
  insulator(b,d,p.feed,(p.height+high-.065)/2,high-p.height-.173,0,tint)
  b.box('base',d,p.feed,p.height,.122,.084,.124,zinc)
  if(single){
    if(Math.abs(p.returnX-axis)>Math.abs(post-axis)){
      band(p.returnY-.18)
      tube(b,d,post,p.returnY-.51,p.returnX-.08*s,p.returnY-.18,.021,shade)
    }
    tube(b,d,post,p.returnY-.18,p.returnX,p.returnY-.18,.029)
    tube(b,d,p.returnX,p.returnY-.18,p.returnX,p.returnY,.033,shade)
    insulator(b,d,p.returnX,p.returnY-.09,.145,0,tint)
  }
  // Identification plate on the driver's side of the pole and band clamps.
  if(laced)return
  b.box('base',d-.157,post,2.26,.211,.313,.031,0xedefea)
  for(let j=-1;j<=1;j++)b.box('base',d-.176,post,2.26+j*.068,.126,.026,.012,shade)
  for(const y of [2.165,2.353])band(y)
}

// Cheongdam south approach, IMG_2379 and IMG_2424, https://lus-ty.com/67/.
// Laced posts continue under the highway. Short white disc pairs, Y hangers,
// bent pull-offs and lights on the mast faces are visible in the photographs.
// Frame spacing, bracket bends and clearances are visual estimates.
const discs=new T.LatheGeometry([
  [-.13,.028],[-.09,.033],[-.078,.098],[-.062,.098],[-.047,.034],
  [.047,.034],[.062,.098],[.078,.098],[.09,.033],[.13,.028]
].map(([y,r])=>new T.Vector2(r,y)),9)
function pullOff(b:Batch,d:number,p:ReturnType<typeof overhead>,arm:number,s:number){
  const low=p.y+.327,bend=p.x+s*.48
  tube(b,d,arm,low,bend,low,.024,zinc)
  tube(b,d,bend,low,bend-s*.17,low+.045,.023,bright)
  b.place(discs,'base',d,arm-s*.21,low,1,1,1,0xe3e2d6,0,0,Math.PI/2)
  register(b,d,p,bend-s*.17,low+.045)
}
export function cheongdamSuspension(b:Batch,d:number,axis:number,s:number,level:number){
  const p=overhead(b.course,d,axis),arm=axis+1.26*s
  for(const sign of [-1,1]){
    const x=arm+sign*.28
    b.box('base',d,x,level,.159,.097,.46,shade)
    tube(b,d,x,level,arm,p.top-.12,.03,shade)
  }
  tube(b,d,arm,level,arm,p.y+.327,.037,shade)
  tube(b,d,arm,p.top,p.x-s*.16,p.top,.026,zinc)
  b.place(discs,'base',d,arm-s*.21,p.top,1,1,1,0xe3e2d6,0,0,Math.PI/2)
  pullOff(b,d,p,arm,s)
  underslungFeeder(b,d,p,level)
}

function cheongdamPortal(b:Batch,d:number,gap:number,remaining:number){
  // On the southbound grid one registration point falls inside the
  // portal lintel. Bolt the droppers to it instead of erecting a mast.
  if(remaining<.35){
    cheongdamSuspension(b,d,0,-1,5.56)
    cheongdamSuspension(b,d,gap,1,5.56)
    return
  }
  // March 2025, Cheongdam road park. The central Y carries the pull-offs.
  // Two small frames rise above the truss only beyond the highway soffit.
  // https://i.ytimg.com/vi/TAHFE8Fyupc/maxresdefault.jpg
  const level=6.04,mid=gap/2,neck=5.29
  const columns=[-2.15,gap+2.15],finish=0x89766a
  headspan(b,d,columns[0],columns[1],level,.33,columns,finish)
  tube(b,d,mid,neck,mid,4.86,.038,shade)
  for(const s of [-1,1]){
    const axis=s<0?0:gap,p=overhead(b.course,d,axis)
    b.box('base',d,mid+s*.29,level,.165,.082,.47,shade)
    tube(b,d,mid+s*.29,level,mid,neck,.029,zinc)
    pullOff(b,d,p,mid,-s)
    b.box('base',d,p.x,level,.15,.077,.46,shade)
    tube(b,d,p.x,level,p.x,p.top,.023,shade)
    insulator(b,d,p.x,(level+p.top)/2,.243)
    if(p.height>level)feederFrame(b,d,[axis],level+.33)
    else underslungFeeder(b,d,p,level)
    const x=axis+s*2.15
    mast(b,d,x,level+.369,false,false,true,finish)
    b.box('base',d,x-s*.22,1.81,.21,.52,.34,0x6e5d55)
    // Set the short inward-facing shelf above the canted roof envelope.
    b.box('steel',d,x-s*.28,4.19,.39,.059,.18,shade)
    b.box('steel',d,x-s*.42,4.298,.254,.205,.34,0x574c46,0,0,s*.47)
    b.box('dim',d,x-s*.534,4.24,.021,.157,.298,0xf5dfa9,0,0,s*.47)
  }
}

/** Portal shared by station roofs, yard fans, and bridge approaches. */
export function support(b:Batch,d:number,rails:number[],left:number,right:number){
  if(!b.course.line.train.wire||rigidSection(b.course,d))return
  const c=b.course,station=c.nearest(d)
  ;({rails,left,right}=withJoins(c,d,rails,left,right))
  // Where a neighbouring track leaves no room behind the platform, as at
  // Sangbong, the portal reaches over it and stands on the far side.
  const west=roadBeside(c,d,left),east=roadBeside(c,d,right)
  if(west!==undefined)left=west-2.41
  if(east!==undefined)right=east+2.41
  const deckRange=crossing(c)
  if(deckRange&&rails.length===2&&(d-deckRange.bridge)*c.dir>=0&&(deckRange.south-d)*c.dir>=0){
    return cheongdamPortal(b,d,rails[1],(deckRange.south-d)*c.dir)
  }
  const type=supportType(c,d)
  let open=Math.abs(station.d-d)>platformReach(c,station,d-station.d)+20
  // Match the merge tolerance for the Han approach rails (way.ts).
  const live:number[]=[]
  for(const x of [...rails].sort((a,b)=>a-b)){
    if(!live.length||x-live[live.length-1]>=.026)live.push(x)
  }
  if(c.line.code.startsWith('K1')){
    const soffit=soffitAt(c,d)
    if(soffit!==undefined)return underSlab(b,d,live,soffit)
    // The elevated Gyeongui / KTX line crosses the lower approach.
    if(c.track.han){
      const {x,y,z}=c.frame(d)
      const north=(c.track.han.yongsan-d)*c.dir
      if(north>=500&&north<=630&&x>=-840&&x<=-685&&z>=3520&&z<=3718){
        // The two skewed spans of the Yongsan flyover carry the lower
        // contact wires on channels bolted to their girder flanges.
        if(north>=521&&north<=545||north>=551&&north<=572){
          const lo=live[0]-2.4,hi=live.at(-1)!+2.4
          b.box('base',d,(lo+hi)/2,6.44,hi-lo,.197,.261,shade)
          for(const q of [-.56,3.78]){
            const top=30.86-y
            b.box('base',d,q,(6.44+top)/2,.142,top-6.44,.17,zinc)
            b.box('base',d,q,top-.32,.371,.098,.36,shade)
          }
          for(const q of live)suspension(b,d,q,q<(lo+hi)/2?-1:1,6.36)
        }
        return
      }
    }
    const id=station.stop.code
    if(id==='139'&&Math.abs(d-station.d)<475)return
    // The Guro yard supplies all axes together, including Sindorim.
    if(id==='140'&&Math.abs(d-station.d)<=110){
      if(rails.length<=2)return
      open=false
      if(c.dir>0)right=Math.max(right,rails[0]+14.7)
      else left=Math.min(left,rails[0]-14.7)
      const t=(d-station.d)*c.dir
      if(t>=-35.5&&t<=16.5){
        for(const x of live)suspension(b,d,x,x>(left+right)/2?1:-1,7.43)
        return
      }
    }
    if(id==='141'){
      const t=(d-station.d)*c.dir+(c.line.code==='K1G'?63:0)
      if(t<=145&&rails.length<=2)return
      if(Math.abs(t)<=110){
        open=false
        // The outer side platform extends 9.16 m beyond road 1.
        if(c.dir>0)right=Math.max(right,rails[0]+9.85)
        else left=Math.min(left,rails[0]-9.85)
      }
      // At the transfer bridge and southern concourse, use the two
      // explicit roof fixings supplied by the yard instead of a portal.
      const bridge=Math.abs(t+21.6)
      if(bridge<=3.8||t>=123.4&&t<=146){
        if(bridge<.001||Math.abs(t-135)<.001){
          for(const [i,x] of rails.entries()){
            if(bridge<.001&&i>=8)continue
            suspension(b,d,x,(i%2?1:-1)*c.dir,6.18)
          }
        }
        return
      }
    }
  }
  if(open&&boxSupport(b,d,live))return
  const han=c.track.han
  const deck=!!han&&hanPosition(han,d)>=0&&hanPosition(han,d)<=1
  if(han&&Math.abs(d-han.noryangjin)<106){
    // The outer mainline siding ends beside the disused seventh platform.
    // Clear its 1.79 m setback and 5.62 m deck in either travel direction.
    const x=c.dir===1?live.at(-1)!+8.25:live[0]-8.25
    if(c.dir===1)right=x
    else left=x
    const ground=Math.min(-.86,c.surfaceLevel(d)-c.frame(d).y-.3)
    b.box('cement',d,x,(ground-.58)/2,.81,-.58-ground,.91,0x989992)
  }
  if(live.length===1&&c.track.sections&&sharedRoute(c,d)){
    bracket(b,d,live[0],c.dir===1?left:right,type,true)
    return
  }
  if(type==='han-bank'){
    // Each separate deck retains its own support line until the roads
    // converge. Never straddle the open space between the three formations.
    for(let i=0;i<live.length;){
      let j=i+1
      while(j<live.length&&live[j]-live[j-1]<7.1)j++
      const lo=live[i]-2.94,hi=live[j-1]+2.94
      if(j===i+1)bracket(b,d,live[i],i===0?lo:hi,type)
      else portal(b,d,live.slice(i,j),lo,hi,type,open,deck)
      i=j
    }
    return
  }
  if(open&&live.length===2&&right-left<11&&(/^K[1c-fhi]/.test(c.line.code)||type==='concrete')&&!deck){
    bracket(b,d,live[0],left,type)
    bracket(b,d,live[1],right,type)
    return
  }
  portal(b,d,live,left,right,type,open,deck)
}

/** Airport Railroad: one round beam in flanged lengths between round posts
 * that stand a little above it. Yeongjong 44823, 44844, 44845 and Geomam 42454. */
function flangedPortal(b:Batch,d:number,columns:number[],y:number){
  const posts=[...columns].sort((p,q)=>p-q),r=.16
  const round=(l:number,h:number,k:number,color:Shade)=>b.rod('base',b.coord(d,l,y),b.coord(d,h,y),k,color)
  for(const x of posts){
    b.box('cement',d,x,.096,.72,.99,.8,0xb7b4a6)
    b.box('base',d,x,.617,.5,.05,.5,shade)
    b.pole('steel',d,x,(y+.62+.6)/2,.15,y+.62-.6,zinc)
    b.pole('base',d,x,y+.63,.165,.03,shade)
    b.pole('base',d,x,y-.24,.2,.05,shade)
  }
  for(let i=1;i<posts.length;i++){
    const [l,h]=[posts[i-1],posts[i]],n=Math.max(2,Math.round((h-l)/4.6))
    round(l+.12,h-.12,r,zinc)
    // Pairs of flanges, first beside the posts and then at every joint.
    for(let j=0;j<=n;j++){
      const x=j===0?l+.34:j===n?h-.34:l+(h-l)*j/n
      for(const o of [-.035,.035])round(x+o-.012,x+o+.012,r+.075,shade)
    }
  }
}

function tubeColumns(b:Batch,d:number,columns:number[],top:number,deck:boolean){
  for(const x of columns){
    if(deck)b.box('base',d,x,.48,.56,.2,.6,shade)
    else b.box('cement',d,x,-.02,.62,.93,.66,0xa4a098)
    b.place(steelPole,'base',d,x,(top+.44)/2,.32,top-.44,.32,0xb6bdbe)
    b.box('base',d,x,.48,.53,.077,.57,shade)
  }
}

function portal(b:Batch,d:number,live:number[],left:number,right:number,type:SupportType,open:boolean,deck:boolean){
  const width=right-left,level=6.36
  const columns=[left,right]
  const airport=b.course.line.code==='Ke'
  // Break up very wide yard portals only where a gap between tracks
  // leaves room for the intermediate footings. Never plant a mast on
  // an island platform.
  if(open&&width>27){
    for(let i=1;i<live.length;i++){
      const x=(live[i]+live[i-1])/2
      if(live[i]-live[i-1]>7.2&&columns.every(p=>Math.abs(x-p)>11)&&roadBeside(b.course,d,x)===undefined)columns.push(x)
    }
  }
  const metro=type==='urban'&&width<15
  const laced=type==='han-bank'||type==='crossbeam'||type==='gyeongin'||type==='lattice'
  const pipe=tubePortal(b.course,d)
  const depth=airport?.36:pipe?.22:width>21?.78:metro?.338:laced?.66:.48
  const top=level+depth
  // Line 2 carries its wires on slim lattice posts, buff on Dangsan Bridge
  // and pale grey on the viaducts (PLDaffNcbQ0 18 s, SpviukGfpmQ 81 s).
  const lineTwo=metro&&/^K2/.test(b.course.line.code)
  if(airport)flangedPortal(b,d,columns,level+depth/2)
  else if(pipe||type==='tube')tubeColumns(b,d,columns,pipe?level+1.05:top+.35,deck)
  else for(const x of columns){
    if(!lineTwo){mast(b,d,x,top+(laced?.53:.13),metro,deck,laced);continue}
    const tone=deck&&b.course.frame(d).x<0?0xb5a88f:0xc3c6c2
    mast(b,d,x,top+.13,false,deck,true,tone,tone)
    b.box('base',d,x-Math.sign(x-(left+right)/2)*.19,1.98,.02,.34,.46,0xeae9e2)
  }
  if(pipe){
    // One plain tube in collars, a little below the heads of the columns.
    const y=level+.11
    b.rod('base',b.coord(d,left-.28,y),b.coord(d,right+.28,y),.11,0xb6bdbe,.22)
    for(const x of columns)b.box('base',d,x,y,.42,.34,.36,0xb6bdbe)
  }else if(!airport)headspan(b,d,left,right,level,depth,columns)
  const raised=feederHeight(type)>level
  for(let i=0;i<live.length;i++){
    const x=live[i]
    // Turn hangers away from one another where two running tracks converge.
    const before=x-(live[i-1]??-Infinity),after=(live[i+1]??Infinity)-x
    if((raised||type==='gyeongin')&&after>=3.55&&after<5.9&&before>2.7&&(live[i+2]??Infinity)-live[i+1]>2.7){
      doubleCantilever(b,d,x,live[i+1],level)
      if(airport)tube(b,d,(x+live[i+1])/2,level,(x+live[i+1])/2,4.45,.1,zinc)
      if(raised)feederFrame(b,d,[x,live[i+1]],top)
      i++
      continue
    }
    let side=x<(left+right)/2?-1:1
    if(Math.min(before,after)<1.9)side=before<after?1:-1
    suspension(b,d,x,side,level)
    if(raised)feederFrame(b,d,[x],top)
  }
}

export function hanSupport(b:Batch,d:number,tracks:number[]){
  const h=b.course.track.han!
  const truss=hanPosition(h,d)>=.45
  // The two single-track bridges start on a common abutment. Until
  // they separate only the outside edges have room for a steel mast.
  const pairs=Math.abs(tracks[1]-tracks[0])<6.4?[[0,1],[2,3],[4,5]]:[[0],[1],[2,3],[4,5]]
  for(const indices of pairs){
    const rails=indices.map(i=>tracks[i])
    const center=(rails[0]+rails.at(-1)!)/2
    const half=indices[0]<2?2.83+Math.abs(rails[0]-rails.at(-1)!)/2:5.16
    if(!truss){
      support(b,d,rails,center-half,center+half)
    }else{
      // Fasten the cross-arm to the two continuous upper chords instead
      // of creating a second row of free-standing portals inside the truss.
      const top=rails.length===1?7.22:8.04
      b.box('base',d,center,top-.19,half*2,.16,.26,shade)
      for(const side of [-1,1]){
        b.rod('base',b.coord(d,center+side*half,top),b.coord(d,center+side*(half-1.24),6.37),.054,zinc,.098)
        b.box('base',d,center+side*(half-1.24),(top+6.34)/2,.091,top-6.34,.09,shade)
      }
      b.box('base',d,center,6.37,half*2-1.9,.12,.21,zinc)
      for(const x of rails){
        const side=x<center?-1:1
        // The lower channel ends 0.95 m inside each truss. Keep both
        // attachment plates on it even at maximum contact-wire stagger.
        suspension(b,d,x,side,6.37,center+side*(half-.95))
      }
    }
  }
}
