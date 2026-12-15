import * as T from 'three'
import type {Course} from '../course.ts'
import type {Batch} from './geometry.ts'
import {sharedRoute} from '../seoul/track-spacing.ts'
import {hanPosition} from './han.ts'
import {platformReach} from './turnout.ts'
import {rigidSection} from './rigid-ocs.ts'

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
  // Under portals the auxiliary line is suspended inboard of the
  // registration tube, clear of the diagonal stay.
  return {offset:side*.51,height:6.02,returnOffset:0}
}

export function overhead(c:Course,d:number,axis:number,rigid=false){
  const u=(d-origin)/span,i=Math.floor(u),t=u-i
  const roll=c.frame(d).roll*c.layoutSign(d)
  const stagger=rigid?0:(i%2===0?1:-1)*.155*(1-2*t)
  const h=c.line.train.wire
  const x=axis-h*Math.sin(roll)+stagger*Math.cos(roll)
  const y=h*Math.cos(roll)+stagger*Math.sin(roll)
  // Only the messenger and the feeder sag. The tensioned running
  // wire stays on the pantograph, even on a canted curve.
  const a=attachment(c,supportAt(i),axis),z=attachment(c,supportAt(i+1),axis)
  const feed=axis+a.offset+(z.offset-a.offset)*t
  const height=a.height+(z.height-a.height)*t-1.14*t*(1-t)
  return {x,y,top:y+1.08-1.84*t*(1-t),feed,height,
    returnX:axis+(a.returnOffset||z.returnOffset),returnY:6.25-.87*t*(1-t),
    paired:!!(a.returnOffset&&z.returnOffset)}
}

// Break at every dropper, even when streaming splits a span over multiple
// batches. Never approximate the endpoints using a section's midpoint.
export function aerial(b:Batch,a:number,z:number,axis:(d:number)=>number,rigid=false){
  const c=b.course,step=rigid?2.5:5
  const point=(d:number)=>{
    const p=overhead(c,d,axis(d),rigid)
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
    if(rigid){
      const prev=Math.max(a,origin+step*(i-1))
      b.rod('base',b.coord(prev,p.x,p.y+.087),b.coord(d,q.x,q.y+.087),.066,shade,.081)
    }else{
      b.rod('base',p.high,q.high,.014,messenger,.028)
      b.rod('base',p.upper,q.upper,.017,0x474740,.034)
      // The second, lower wire ends on the last single-line pole.
      if(p.paired)b.rod('base',b.coord(previous,p.returnX,p.returnY),
        b.coord(d,q.returnX,q.returnY),.012,0x5b5752,.024)
      if(d<z&&i%6!==0)drop(q,d)
    }
    if(d>=z)break
    p=q;previous=d
  }
  if(!rigid){
    if((a-origin)%step===0&&(a-origin)%span!==0){
      drop(point(a),a)
    }
    return
  }
  // Rigid conductor on the lower storey of Cheongdam Bridge.
  for(let i=Math.ceil((a-origin)/7.5);origin+i*7.5<z;i++){
    const d=origin+i*7.5,q=point(d)
    const y=q.y+.15
    for(const side of [-1,1]){
      b.box('base',d,q.x+side*.54,6.51,.064,.8,.072,shade)
      b.box('base',d,q.x+side*.54,6.87,.27,.085,.22,bright)
    }
    b.box('base',d,q.x,6.11,1.32,.087,.115,zinc)
    b.box('base',d,q.x,(6.11+y)/2,.049,6.11-y,.05,shade)
    insulator(b,d,q.x,y+.18)
    b.box('paint',d,q.x,y,.26,.08,.12,bright)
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
function mast(b:Batch,d:number,x:number,top:number,metro:boolean,deck:boolean){
  const leg=metro?.127:.174
  // The Yongsan fan sits on fill at -0.52, falling towards the shoulder.
  // Bridge masts instead bolt through a shoe on the outer girder (top +0.396).
  if(deck){
    b.box('base',d,x,.48,.56,.2,.72,shade)
    for(const side of [-1,1])b.box('base',d+side*.27,x,.382,.41,.44,.06,zinc)
  }else{
    const bottom=b.course.line.code.startsWith('K1')?-.81:-.399
    b.box('cement',d,x,(.591+bottom)/2,.72,.591-bottom,.8,0xb7b4a6)
  }
  b.box('base',d,x,.617,.62,.09,.6,shade)
  for(const s of [-1,1]){
    b.box('base',d,x+s*leg,(top+.65)/2,.075,top-.63,.24,zinc)
    for(const sign of [-1,1]){
      b.box('base',d+sign*.137,x+s*leg,(top+.65)/2,.12,top-.63,.036,bright)
      b.box('base',d+sign*.21,x+s*.216,.7,.054,.125,.054,shade)
    }
  }
  const n=Math.ceil((top-.66)/.51)
  for(let i=0;i<n;i++){
    const off=i%2?leg:-leg
    const y=.66+i*(top-.66)/n
    b.rod('base',b.coord(d,x-off,y),b.coord(d,x+off,y+(top-.66)/n),.024,shade,.052)
  }
  for(const y of [.87,3.4,5.71,top])b.box('base',d,x,y,.47,.089,.36,zinc)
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
function headspan(b:Batch,d:number,left:number,right:number,y:number,metro:boolean,columns:number[]){
  const width=right-left,center=(left+right)/2,depth=width>21?.78:metro?.338:.48
  const count=Math.max(6,Math.ceil(width/(depth*1.9)))
  for(const side of [-1,1]){
    const at=d+side*.18
    for(const h of [y,y+depth])b.box('base',at,center,h,width+.36,.075,.097,side===1?shade:zinc)
    for(let j=0;j<count;j++){
      const x=left+j*width/count
      b.rod('base',b.coord(at,x,j%2?y+depth:y),b.coord(at,x+width/count,j%2?y:y+depth),.024,zinc,.055)
    }
  }
  for(const x of columns){
    b.box('base',d,x,y+depth/2,.33,depth+.1,.54,shade)
    // Knee braces connect the portal beam back to both faces of the mast.
    for(const s of [-1,1])for(const z of [d-.18,d+.18]){
      if(x===left&&s<0||x===right&&s>0)continue
      tube(b,z,x,y-.81,x+s*.78,y,.032,zinc)
      b.box('base',z,x+s*.75,y,.21,.121,.119,shade)
    }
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
  tube(b,d,p.feed,top,p.feed,p.height,.022,shade)
  const length=Math.max(.21,top-p.height-.04)
  insulator(b,d,p.feed,p.height+length/2+.015,length,0,0x614632)
  b.box('base',d,p.feed,top,.18,.065,.44,shade)
  b.box('base',d,p.feed,p.height,.091,.068,.13,zinc)
}

const concretePole=new T.CylinderGeometry(.355,.5,1,12)
const steelPole=new T.CylinderGeometry(.47,.5,1,12)
function bracket(b:Batch,d:number,axis:number,post:number,single=false){
  const s=post>axis?1:-1,p=overhead(b.course,d,axis)
  const high=single?7.62:6.87,diameter=single?.287:.354
  const body=single?0xb6bdbe:0xb2afa5
  const pole=single?steelPole:concretePole
  b.place(pole,'base',d,post,(high+.39)/2,diameter,high-.39,diameter,body)
  const band=(y:number)=>{
    const width=diameter*(1-y/high*(single?.06:.29))+.034
    b.place(pole,'base',d,post,y,width,.046,width,shade)
  }
  const bottom=b.course.line.code.startsWith('K1')?-.81:-.417
  b.box('cement',d,post,(.443+bottom)/2,.596,.443-bottom,.635,0xa4a098)
  b.box('base',d,post,.48,.51,.077,.55,shade)
  for(const x of [-.185,.185])for(const z of [-.213,.213])
    b.box('base',d+z,post+x,.545,.058,.072,.058,zinc)
  const upper=p.top+.055,lower=p.y-.225
  for(const y of [lower,upper,high-.328,high])band(y)
  // Inclined compression member passes through the messenger saddle and
  // reaches the upper tie. Insulators follow the slope of each member.
  const end=p.x-.18*s,dx=end-post,dy=upper-lower
  const arm=p.x+s*1.02,armHeight=lower+dy*(arm-post)/dx
  tube(b,d,post,lower,end,upper,.038,bright)
  tube(b,d,post,upper,end,upper,.027,zinc)
  tube(b,d,p.x,upper,p.x,p.top,.027,shade)
  const tint=single?0x596260:porcelain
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
  b.box('base',d-.157,post,2.26,.211,.313,.031,0xedefea)
  for(let j=-1;j<=1;j++)b.box('base',d-.176,post,2.26+j*.068,.126,.026,.012,shade)
  for(const y of [2.165,2.353])band(y)
}

/** Portal shared by station roofs, yard fans, and bridge approaches. */
export function support(b:Batch,d:number,rails:number[],left:number,right:number){
  if(!b.course.line.train.wire||rigidSection(b.course,d))return
  const width=right-left
  const level=6.36
  const c=b.course,station=c.nearest(d)
  const open=Math.abs(station.d-d)>platformReach(c,station,d-station.d)+20
  // Match the merge tolerance for the Han approach rails (way.ts).
  const live:number[]=[]
  for(const x of [...rails].sort((a,b)=>a-b)){
    if(!live.length||x-live[live.length-1]>=.026)live.push(x)
  }
  const han=c.track.han
  const deck=!!han&&hanPosition(han,d)>=0&&hanPosition(han,d)<=1
  if(live.length===1&&c.track.sections&&sharedRoute(c,d)){
    bracket(b,d,live[0],c.dir===1?left:right,true)
    return
  }
  if(open&&live.length===2&&width<11&&/^K[1c-fhi]/.test(c.line.code)&&!deck){
    bracket(b,d,live[0],left)
    bracket(b,d,live[1],right)
    return
  }
  const columns=[left,right]
  // Break up very wide yard portals only where a gap between tracks
  // leaves room for the intermediate footings. Never plant a mast on
  // an island platform.
  if(open&&width>27){
    for(let i=1;i<live.length;i++){
      const x=(live[i]+live[i-1])/2
      if(live[i]-live[i-1]>7.2&&columns.every(p=>Math.abs(x-p)>11))columns.push(x)
    }
  }
  const metro=/^K[23457]/.test(c.line.code)&&width<15
  for(const x of columns)mast(b,d,x,level+(width>21?.91:metro?.438:.63),metro,deck)
  headspan(b,d,left,right,level,metro,columns)
  for(let i=0;i<live.length;i++){
    const x=live[i]
    // Turn hangers away from one another where two running tracks converge.
    const before=x-(live[i-1]??-Infinity),after=(live[i+1]??Infinity)-x
    let side=x<(left+right)/2?-1:1
    if(Math.min(before,after)<1.9)side=before<after?1:-1
    suspension(b,d,x,side,level)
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
