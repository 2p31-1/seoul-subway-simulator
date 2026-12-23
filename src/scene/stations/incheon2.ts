import {incheon2Exit,incheon2Guide} from './incheon2-guide.ts'
import type {Course,Platform} from '../../course.ts'
import {HALF,PI,tint,type Shade,type Batch,type ProfilePoint} from '../geometry.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import {stairHoles,underDeck,underpassDrop,underpassSteps} from '../platform-access.ts'
import {railCrosshead,railFoot} from '../rail-ground.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {stationHall} from '../concourse.ts'
import {planEndHall} from './bridge-hall.ts'
import {geombawiPassages} from './geombawi.ts'
import {grandParkBridge} from './grand-park.ts'
import {shellExits} from './shell-exits.ts'

type Labels=ReturnType<typeof signs>

// The scanned granite is dark and brown. Pale grey stone needs its cast
// taken out and more light than paint.
const cast=tint(0xffffff,1).setRGB(.87,1.02,1.25)
export const stone=(color:Shade,gain:number)=>tint(color,gain).multiply(cast)
// Open band round a post, without the hidden faces of a full disc.
export function band(b:Batch,key:string,d:number,x:number,low:number,high:number,r:number,color:Shade){
  const p=(i:number,y:number)=>b.coord(d+r*Math.cos(PI*i/7),x+r*Math.sin(PI*i/7),y)
  for(let i=0;i<14;i++)b.quad(key,p(i,low),p(i+1,low),p(i+1,high),p(i,high),color)
}

// The elevated stations of Incheon Line 2 share a plan: two side platforms,
// no posts on them, a roof left open above the tracks and the ticket hall
// below the deck. Three roofs are told apart in the photographs linked from
// docs/seoul-elevated-platforms.md. All dimensions are estimated from the
// people, doors and trains in the pictures.
//   shell  Geomdan Oryu, Wanggil: elliptical shed with a window band
//   deck   Geomam, Geombawi: shallow steel roof with exposed beams
//   hall   Incheon Grand Park: suspended white ceiling, folded green front
type Kind='shell'|'deck'|'hall'
const kinds:Record<string,Kind>={I201:'shell',I202:'shell',I207:'deck',I208:'deck',I226:'hall'}
export const incheon2=(c:Course,st:Platform):Kind|undefined=>c.line.code==='Kb'?kinds[st.stop.code]:undefined

const white=0xe9e8e2,aluminium=0x9aa1a6,charcoal=0x34363a,orange=0xe07b2c,wood=0x90613a
const pane=0xb9d2d8,cladding=0xb9bbbd

type Section={
  b:Batch,st:Platform,labels:Labels,f:number,a:number,z:number
  /** Middle of the track pair, and from there to the outer platform edge. */
  c:number,r:number
}

export function incheon2Station(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,gap:number,a:number,z:number){
  const kind=incheon2(b.course,st)!
  const c=gap/2,r=aprons[1].right-c
  const s:Section={b,st,labels,f,a,z,c,r}
  underDeck(b,st.d,a,z,c-r,c+r,stairHoles(b.course,st,gap).map(([l,r])=>[c+l,c+r] as const),0x8e8f8a)
  if(kind==='shell'){shell(s);shellExits(b,st,f-underpassDrop,r-.25)}
  else if(kind==='deck'){deck(s);if(st.stop.code==='I208')geombawiPassages(b,st,c)}
  else{hall(s);grandParkBridge(b,st,c)}
  for(const side of [-1,1])platform(s,side,kind)
  // The part for people on foot takes the building from the foot of the stairs
  // to its end wall. Its windows lie behind those of the outer wall.
  const wells=[-1,1].map(k=>c+k*(st.edge+c+r)/2),at=st.d+6.82
  const room=planEndHall(st,at,1,z+2.1-at,c-r+.5,c+r-.5,wells,13.82,f-underpassDrop)
  // The link to the footbridge of Incheon Grand Park starts beside one door.
  if(room&&kind==='hall')room.mouths=[c-3.1,c+3.1]
  if(room&&kind!=='hall')room.windows=[[room.a+1.2,st.d+12.8],[room.a+1.2,st.d+12.8]]
  ticketHall(s,kind)
}

// Offsets of a repeated frame from one end of the station to the other.
export function frames(a:number,z:number,pitch:number,draw:(d:number,next:number|undefined,i:number)=>void){
  const n=Math.round((z-a)/pitch),step=(z-a)/n
  for(let i=0;i<=n;i++)draw(a+i*step,i<n?a+(i+1)*step:undefined,i)
}
const paints=(b:Batch,st:Platform,side:number)=>{
  const survey={...stationSurvey(b.course.line.code,st.stop.code),
    ...platformDetails(b.course.line.code,st.stop.code,-side*b.course.dir)}
  return {beam:survey.beam??white,ceiling:survey.ceiling??white}
}

// Commons: Q20823454 Geomdan Oryu A02, Q20823455 Wangil A02 and the two
// station panoramas. The skin leans in again below the widest point.
function shell({b,st,a,z,c,r,f}:Section){
  const R=r+.45,yc=2.55,open=1.45,low=a-3.4,high=z+3.4
  const top=(x:number)=>yc+5.02*Math.sqrt(Math.max(0,1-(x/R)**2))
  const sill=f+.62,head=f+2.72
  const out=(y:number)=>R*Math.sqrt(1-((y-yc)/(y>yc?5.02:11))**2)
  // Equal steps of the angle keep the tight shoulder round.
  const start=Math.acos(open/R),end=Math.asin((head-yc)/5.02)
  const roof:[number,number][]=[]
  for(let i=0;i<=7;i++){
    const t=start+(end-start)*i/7
    roof.push([R*Math.cos(t),yc+5.02*Math.sin(t)])
  }
  for(const s of [-1,1]){
    const {beam,ceiling}=paints(b,st,s)
    const line=(points:[number,number][],inset=0,light=1)=>points.map(([x,y])=>[c+s*(x-inset),y-inset*.7,light] as ProfilePoint)
    b.sweep('base',low,high,line(roof),aluminium)
    b.sweep('base',low,high,line(roof,.1,1.5),ceiling)
    b.sweep('base',low,high,[[c+s*open,top(open)-.34],[c+s*open,top(open)+.05],[c+s*(open+.12),top(open)+.05]],beam)
    // Window band with a deep white sill, then the smooth lower panels.
    const glazing:[number,number][]=[[out(head),head],[out((head+sill)/2),(head+sill)/2],[out(sill),sill]]
    b.sweep('glass',low,high,line(glazing),pane)
    const skirt:[number,number][]=[sill,.95,-.3,-1.4].map(y=>[out(y),y])
    b.sweep('base',low,high,line(skirt),cladding)
    b.sweep('base',a,z,[[c+s*out(sill),sill],[c+s*(r-.14),sill],[c+s*(r-.14),f]],white)
    for(const y of [sill,f+1.2,f+1.86,head]){
      const x=c+s*(out(y)-.07)
      b.sweep('paint',low,high,[[x,y-.045],[x-s*.07,y-.045],[x-s*.07,y+.045],[x,y+.045]],white)
    }
    frames(low,high,3.86,(d,next)=>{
      const arc=[...roof,[out(sill),sill] as [number,number]]
      for(let i=1;i<arc.length;i++){
        const [x,y]=arc[i-1],[u,v]=arc[i]
        b.rod('paint',b.coord(d,c+s*(x-.21),y-.18),b.coord(d,c+s*(u-.21),v-(i<arc.length-1?.18:0)),.13,beam,.15)
      }
      if(next===undefined)return
      for(const t of [1/3,2/3])b.rod('paint',b.coord(d+(next-d)*t,c+s*(out(head)-.06),head),b.coord(d+(next-d)*t,c+s*(out(sill)-.06),sill),.027,white,.054)
      // Round purlins run from rib to rib.
      for(const x of [3.9,6.7])b.rod('paint',b.coord(d,c+s*x,top(x)-.42),b.coord(next,c+s*x,top(x)-.42),.1,beam)
    })
    endGlass(b,[a-.12,z+.12],c,s,st.edge+c+.42,R-.16,f,x=>top(x)-.12)
  }
  frames(low,high,3.86,d=>b.box('paint',d,c,top(open)-.19,2*open,.3,.24,white))
  for(const d of [low,high])for(const s of [-1,1])for(let i=1;i<roof.length;i++)
    b.rod('base',b.coord(d,c+s*roof[i-1][0],roof[i-1][1]-.08),b.coord(d,c+s*roof[i][0],roof[i][1]-.08),.11,aluminium,.12)
}

// Glazed screen across the end of each platform, clear of the train.
export function endGlass(b:Batch,ends:number[],c:number,s:number,from:number,to:number,f:number,top:(x:number)=>number){
  const n=5,x=(i:number)=>from+(to-from)*i/n
  for(const d of ends){
    for(let i=0;i<=n;i++){
      const h=Math.max(top(x(i)),f+1)
      b.box('paint',d,c+s*x(i),(h+f)/2,.09,h-f,.11,white)
      if(i===n)continue
      const next=Math.max(top(x(i+1)),f+1)
      b.quad('glass',b.coord(d,c+s*x(i),f),b.coord(d,c+s*x(i+1),f),b.coord(d,c+s*x(i+1),next),b.coord(d,c+s*x(i),h),pane)
    }
    for(let y=f+.78;y<top(to-.9);y+=.78)b.box('paint',d,c+s*(from+to)/2,y,to-from,.05,.08,white)
  }
}

// Panelled screens flank the tracks at either end of the building. They
// stand out past the roof in the front views of all three stations.
function endWalls(b:Batch,ends:number[],c:number,s:number,from:number,to:number,top:number){
  for(const d of ends){
    b.box('base',d,c+s*(from+to)/2,(top-1.4)/2,to-from,top+1.4,.18,0xd9dcdb)
    for(let y=.3;y<top;y+=1.24)b.box('steel',d,c+s*(from+to)/2,y,to-from+.01,.018,.19,0x8f9698)
    for(let i=1;i<4;i++)b.box('steel',d,c+s*(from+(to-from)*i/4),(top-1.4)/2,.018,top+1.4,.19,0x8f9698)
  }
}

// Geomam closes both ends with one skin of silver panels. Its top follows the
// roof round the outer corner and its foot reaches the hall below. Six by ten
// panels are counted roughly from two pictures out of the driver's window.
function panelledEnd(b:Batch,d:number,out:number,x:(u:number)=>number,from:number,to:number,top:(u:number)=>number){
  const cols=[0,1,2,3,4,5].map(i=>from+(to-.62-from)*i/5).concat(to-.16,to+.02)
  const p=(u:number,h:number,lift=0)=>b.coord(d+out*lift,x(u),h)
  for(let i=1;i<cols.length;i++){
    const [u,v]=[cols[i-1],cols[i]]
    b.quad('base',p(u,hallBottom),p(v,hallBottom),p(v,top(v)),p(u,top(u)),0xb3babd)
    if(i<6)b.box('steel',d+out*.01,x(v),(hallBottom+top(v))/2,.02,top(v)-hallBottom,.02,0x868e92)
  }
  for(let h=hallBottom+1.2;h<top(to);h+=1.2)b.box('steel',d+out*.01,x((from+to)/2),h,to-from,.02,.02,0x868e92)
  // The return beside the track hides the edge of the skin.
  b.box('base',d-out*.12,x(from),(hallBottom+top(from))/2,.06,top(from)-hallBottom,.24,0xb3babd)
}

// Commons Q54257 Geomam B02; platform photographs of Geombawi, 2016.
function deck({b,st,a,z,c,r,f}:Section){
  const geomam=st.stop.code==='I207',open=1.62,low=a-2.6,high=z+2.6,wall=r+.12
  const ridge=6.42,eave=5.78
  const y=(x:number)=>ridge-(ridge-eave)*(x-open)/(wall-open)
  const sill=f+(geomam?.98:1.16),head=geomam?5.22:f+3.42
  for(const s of [-1,1]){
    const {beam,ceiling}=paints(b,st,s),x=(u:number)=>c+s*u
    const skin:ProfilePoint[]=geomam?[[x(open),ridge+.2],[x(wall-.62),y(wall-.62)+.2],[x(wall-.16),eave+.02],[x(wall+.02),eave-.5]]:
      [[x(open),ridge+.2],[x(wall+.3),eave+.2],[x(wall+.3),eave-.1],[x(wall),eave-.1]]
    b.sweep('base',geomam?low-.3:low,geomam?high+.3:high,skin,aluminium)
    b.sweep('base',low,high,[[x(open),ridge,1.5],[x(wall-.02),eave,1.5]],ceiling)
    b.sweep('base',low,high,[[x(open),ridge+.2],[x(open),ridge-.42],[x(open+.1),ridge-.42]],white)
    for(let u=open+.7;u<wall-.4;u+=1.06)
      b.sweep('paint',low,high,[[x(u-.04),y(u)-.01],[x(u-.04),y(u)-.13],[x(u+.04),y(u)-.13],[x(u+.04),y(u)-.01]],beam)
    b.sweep('base',low,high,[[x(wall),-1.4],[x(wall),sill]],aluminium)
    b.sweep('base',a,z,[[x(wall-.02),sill],[x(r-.16),sill],[x(r-.16),f]],white)
    b.sweep('glass',low,high,[[x(wall),sill],[x(wall),head]],pane)
    b.sweep('base',low,high,[[x(wall),head],[x(wall),eave]],white)
    for(const h of geomam?[sill,head]:[sill,f+2.3,head])
      b.sweep('paint',low,high,[[x(wall-.04),h-.045],[x(wall-.12),h-.045],[x(wall-.12),h+.045],[x(wall-.04),h+.045]],white)
    if(!geomam)for(const h of [f+.96,f+1.24])b.sweep('chrome',a,z,[[x(r-.34),h-.02],[x(r-.34),h+.02],[x(r-.38),h+.02]],0xc9cccd)
    if(geomam){
      // White balusters stand before the windows, behind the name boards.
      const u=x(r-.23)
      for(const [h,w] of [[f+.12,.018],[f+1.3,.026]])b.sweep('paint',a,z,[[u-s*w,h],[u-s*w,h+2*w],[u+s*w,h+2*w]],white)
      for(let d=a+.1;d<z;d+=.17)b.quad('paint',b.coord(d,u,f+.12),b.coord(d+.024,u,f+.12),b.coord(d+.024,u,f+1.32),b.coord(d,u,f+1.32),white)
      frames(a+.1,z-.1,2.2,d=>b.box('paint',d,u,f+.66,.04,1.32,.045,white))
    }
    frames(low,high,geomam?4.5:4.1,(d,next,i)=>{
      b.box('paint',d,x(wall-.16),(eave+f)/2,.24,eave-f,.26,beam)
      b.rod('paint',b.coord(d,x(open),ridge-.24),b.coord(d,x(wall-.1),eave-.24),.18,beam,.17)
      if(next===undefined)return
      const panes=geomam?5:4
      for(let j=1;j<panes;j++)b.box('paint',d+(next-d)*j/panes,x(wall-.06),(sill+head)/2,.09,head-sill,.055,white)
      // Slender ties cross every other bay under the purlins.
      if(i%2===0)for(const k of [0,1]){
        const u=open+1.2+k*3.3
        b.rod('steel',b.coord(d,x(u),y(u)-.3),b.coord(next,x(u+3.3),y(u+3.3)-.3),.014,0xcfcfca)
        b.rod('steel',b.coord(d,x(u+3.3),y(u+3.3)-.3),b.coord(next,x(u),y(u)-.3),.014,0xcfcfca)
      }
    })
    if(geomam)for(const [d,out] of [[low-.1,-1],[high+.1,1]])
      panelledEnd(b,d,out,x,st.edge+c+.5,wall,u=>u>wall?eave-.5:u>wall-.3?eave+.02:y(u)+.2)
    else endWalls(b,[low-.1,high+.1],c,s,st.edge+c+.5,wall+.9,ridge+.75)
    if(geomam){
      // Large pale green tiles face the platform at the Dokjeong end (#19365).
      const dir=b.course.dir,d=dir>0?low+.02:high-.02,[u,v]=[st.edge+c+.52,wall-.05],flip=(dir>0)===(s>0)
      const [p,q]=flip?[u,v]:[v,u]
      b.quad('square-tile',b.coord(d,x(p),f),b.coord(d,x(q),f),b.coord(d,x(q),eave+.3),b.coord(d,x(p),eave+.3),tint(0xa3c9b8,2.6),2)
    }
  }
  frames(low,high,geomam?4.5:4.1,d=>b.box('paint',d,c,ridge-.2,2*open,.34,.22,white))
}

// Commons Q20823480 Incheon grand park station platform and the street
// views 인천대공원역 2, ITC-Incheon Grand Park Stn-Exit 2.
function hall({b,st,a,z,c,r,f}:Section){
  const open=2.02,low=a-1.8,high=z+1.8,ceilingY=4.92,roof=6.72,wall=r+.1
  for(const s of [-1,1]){
    const {ceiling}=paints(b,st,s),x=(u:number)=>c+s*u
    b.sweep('base',low,high,[[x(open+.52),ceilingY,1.6],[x(wall),ceilingY,1.6]],ceiling)
    // Joints between the ceiling panels.
    for(let u=open+1.22;u<wall;u+=1.2)b.sweep('rubber',low,high,[[x(u-.008),ceilingY-.006],[x(u+.008),ceilingY-.006]],0x8f8e8a)
    b.sweep('base',low,high,[[x(open+.52),ceilingY],[x(open+.24),ceilingY-.17],[x(open),ceilingY+.14],[x(open),roof]],white)
    b.sweep('base',low,high,[[x(open),roof],[x(wall+.5),roof],[x(wall+.5),roof-.2]],0xa9adaf)
    b.sweep('base',a,z,[[x(wall),f+.9],[x(r-.18),f+.9],[x(r-.18),f]],white)
    b.sweep('glass',low,high,[[x(wall),f+.9],[x(wall),ceilingY]],0x5f9f8b)
    for(const h of [f+.94,f+1.78,f+2.92])b.sweep('paint',low,high,[[x(wall-.03),h-.04],[x(wall-.12),h-.04],[x(wall-.12),h+.04],[x(wall-.03),h+.04]],0x7d8a8d)
    frames(low,high,8,(d,next)=>{
      // Panelled piers stand against the windows.
      b.box('base',d,x(r-.42),(ceilingY+f)/2,.74,ceilingY-f,.86,0xe2e6e3)
      b.box('rubber',d,x(r-.42),f+.07,.76,.14,.88,0x2c2e30)
      for(let h=f+.96;h<ceilingY;h+=.96)b.box('steel',d,x(r-.42),h,.755,.018,.875,0x8b9291)
      if(next===undefined)return
      // Bays face the same way on the ground in both running directions.
      const [from,to]=b.course.dir>0?[d,next]:[next,d],at=(t:number)=>from+(to-from)*t
      for(let j=1;j<4;j++)b.box('paint',at(.47*j/3),x(wall-.07),(ceilingY+f+.9)/2,.1,ceilingY-f-.9,.06,0x7d8a8d)
      // The outer white panels have a panelled wall behind them.
      const m=at(.735),long=Math.abs(next-d)*.53
      b.box('base',m,x(wall-.2),(ceilingY+f)/2,.2,ceilingY-f,long,0xdcdedb)
      for(const h of [f+.96,f+1.92,f+2.88])b.box('steel',m,x(wall-.305),h,.012,.016,long,0x8b9291)
      b.box('rubber',m,x(wall-.31),f+.06,.02,.12,long,0x2c2e30)
      facade(b,x,from,to,wall,roof)
    })
    for(const d of [low,high]){
      b.box('base',d,x((open+wall+.5)/2),(roof+ceilingY)/2,wall+.5-open,roof-ceilingY,.2,white)
    }
    endWalls(b,[low-.12,high+.12],c,s,st.edge+c+.5,wall+swing+.25,roof+.3)
  }
  frames(low,high,8,d=>b.box('paint',d,c,ceilingY+.72,2*open,.56,.5,white))
}

// Each bay of the street front swings out from the wall. White panels narrow
// towards the foot, leaving the green curtain wall between them.
function facade(b:Batch,x:(u:number)=>number,d:number,next:number,wall:number,roof:number){
  const foot=hallBottom,out=(t:number)=>wall+.12+swing*t,at=(t:number)=>d+(next-d)*t,cap=roof-.62
  const p=(t:number,h:number,lift=0)=>b.coord(at(t),x(out(t)+lift),h)
  // A white band closes the top of the glass (photographs 19019, 25927).
  b.quad('glass',p(0,foot),p(1,foot),p(1,cap),p(0,cap),0x3f7d70)
  b.quad('base',p(0,cap,.04),p(1,cap,.04),p(1,roof,.04),p(0,roof,.04),0xe6e9e8)
  b.quad('base',p(.62,foot,.05),p(1,foot,.05),p(1,roof,.05),p(.38,roof,.05),0xe6e9e8)
  b.quad('base',b.coord(next,x(wall),foot),p(1,foot),p(1,roof),b.coord(next,x(wall),roof),0xd6dada)
  const left=(h:number)=>.62-.24*(h-foot)/(roof-foot)
  for(let i=1;i<13;i++){
    const h=foot+(cap-foot)*i/13
    b.quad('paint',p(0,h,.03),p(left(h),h,.03),p(left(h),h+.05,.03),p(0,h+.05,.03),0xa8bdb8)
  }
  for(let i=1;i<6;i++){
    const t=i*.095,h=Math.min(cap,foot+(roof-foot)*(.62-t)/.24)
    b.quad('paint',p(t,foot,.03),p(t+.007,foot,.03),p(t+.007,h,.03),p(t,h,.03),0xa8bdb8)
  }
  // Open joints between the cladding panels.
  for(let h=foot+.62;h<roof-.1;h+=.62)
    b.quad('base',p(left(h),h,.056),p(1,h,.056),p(1,h+.022,.056),p(left(h),h+.022,.056),0x9aa3a3)
  for(let t=.5;t<.99;t+=.125){
    const h=Math.max(foot,foot+(roof-foot)*(.62-t)/.24)
    b.quad('base',p(t,h,.056),p(t+.004,h,.056),p(t+.004,roof,.056),p(t,roof,.056),0x9aa3a3)
  }
}

const hallBottom=-5.62,swing=1.45

function platform({b,st,labels,f,a,z,c,r}:Section,s:number,kind:Kind){
  const dir=b.course.dir,near=s===-1
  const edge=st.edge+c,mid=c+s*(edge+r)/2,x=(u:number)=>c+s*u
  const lampY=kind==='hall'?4.88:f+3.42,ceiling=kind==='hall'?4.92:5.7
  // Twin rows of tubes in an open trough, with the cable tray between them.
  const rows=kind==='deck'?[edge+.98,r-1.7]:[edge+1.32,r-1.72]
  for(const u of rows){
    if(kind==='hall'){
      for(let d=a+2;d<z;d+=4.4)b.box('lamp',d,x(u),lampY,.3,.04,1.2,0xf4f8ff)
      continue
    }
    // The row over the doors lies as a pale streak on the polished floor.
    if(u===rows[0])b.sweep('reflection',a+1,z-1,[[x(u+.1),f+.021],[x(u+.5),f+.021]],tint(0xffffff,3),.4)
    const row=(lo:number,hi:number)=>{
      b.sweep('paint',lo,hi,[[x(u-.11),lampY-.01],[x(u-.07),lampY+.08],[x(u+.07),lampY+.08],[x(u+.11),lampY-.01]],0xd6d7d3)
      b.sweep('lamp',lo,hi,[[x(u-.045),lampY-.045],[x(u+.045),lampY-.045]],0xf4f8ff)
    }
    // Geomam has single fittings with gaps between them (#19365, #7996).
    if(st.stop.code==='I207')for(let i=0;a+1.4+i*1.62+1.24<z-1;i++)row(a+1.4+i*1.62,a+2.64+i*1.62)
    else row(a+1,z-1)
    for(let d=a+3;d<z-1;d+=7.7)b.pole('steel',d,x(u),(ceiling+lampY)/2,.017,ceiling-lampY,0xb9bbb8)
  }
  if(kind!=='hall'){
    const u=rows[0]+.62
    b.sweep('steel',a+1,z-1,[[x(u-.16),lampY+.36],[x(u-.16),lampY+.28],[x(u+.16),lampY+.28],[x(u+.16),lampY+.36]],0xc6c9c8)
  }
  stairs(b,st,mid,s,f)
  // Timber benches, boards with an orange border and a drinks machine
  // are all kept against the outside wall.
  for(const t of kind==='hall'?[-18.4,-10.4,13.6,18.2]:[-17,-12.4,11.2,17.4])seat(b,st.d+t*dir,x(r-.62),f)
  for(const t of kind==='hall'?[-14,10]:[-9.4,13.9]){
    const d=st.d+t*dir,q=x(r-.36)
    b.box('rubber',d,q,f+1.2,.13,2.4,1.86,charcoal)
    for(let i=0;i<8;i++)b.box('rubber',d,q-s*.07,f+.12+i*.105,.02,.03,1.84,0x222427)
    b.face(labels.nameFor(near===(st.side===1)),d,q-s*.09,f+1.56,1.74,.98,-s*HALF)
  }
  const vend=st.d+20.1*dir,v=x(r-.6)
  b.box('paint',vend,v,f+.92,.72,1.84,.96,0xeef0ee)
  b.box('light',vend-.08,v-s*.37,f+1.28,.02,.86,.66,0xb9cbd6)
  b.box('paint',vend+1.02*dir,v,f+.94,.7,1.88,.9,0x2a5597)
  for(const [t,screen] of [[-14.6,true],[-3.4,false],[9.6,true],[18.2,false]] as const){
    const d=st.d+t*dir,q=x(edge+1.95),h=f+(screen?2.72:2.66),w=screen?2.1:2.9,k=screen?.6:.378
    for(const j of [-.62,.62])b.box('rubber',d,q+j,(ceiling+h)/2,.045,ceiling-h,.045,0x24262a)
    b.box('rubber',d,q,h,w+.1,k+.09,.18,0x1f2226)
    if(screen)b.box('paint',d,q,h-k/2-.07,w+.1,.045,.22,orange)
    for(const j of [-1,1])b.face(screen?labels.led:incheon2Guide(b,st,near,j*s*b.course.layoutSign(st.d)>0),d+j*.1,q,h,w,k,j>0?PI:0)
  }
}

export function seat(b:Batch,d:number,x:number,f:number){
  b.box('paint',d,x,f+.43,.42,.07,1.9,wood)
  for(const j of [-1,1]){
    b.box('steel',d+j*.62,x,f+.2,.3,.4,.06,0xa9aaa6)
    b.box('chrome',d+j*.34,x,f+.53,.36,.03,.03,0xc4c6c4)
  }
}

// The hall lies below the tracks. Glazed balustrades stand on a stone kerb
// around the opening; the aisle past it keeps to the screen doors.
export function stairs(b:Batch,st:Platform,x:number,s:number,f:number){
  // Plain steel bars at Incheon Grand Park (#423, #6144).
  const d=st.d,bars=st.stop.code==='I226'
  underpassSteps(b,d,x,f)
  b.box('bumps',d-7.32,x,f+.013,2.18,.025,.4)
  for(const k of [-1,1]){
    const q=x+k*1.13
    if(bars)for(const h of [.2,.41,.62,.83])b.pipe('chrome',d-7,d+7,q,f+h,.017,0xc9cccb)
    else{
      b.box('granite',d,q,f+.11,.16,.22,14.1,0xa9a9a5)
      b.box('glass',d,q,f+.62,.024,.78,14,0x8fc2c4)
    }
    b.pipe('chrome',d-7,d+7,q,f+1.05,.032,0xd9dcdc)
    for(let i=0;i<=7;i++)b.box('steel',d-7+2*i,q,f+.63,.05,.84,.05,0xb7babb)
  }
  if(bars)for(const h of [.2,.41,.62,.83])b.box('chrome',d+7,x,f+h,2.24,.034,.034,0xc9cccb)
  else b.box('glass',d+7,x,f+.62,2.24,.78,.024,0x8fc2c4)
  b.box('chrome',d+7,x,f+1.05,2.26,.05,.05,0xd9dcdc)
  // The board hangs over the aisle by the doors and points to the stairs.
  const q=x-s*1.3,side=b.course.layoutSign(d)
  b.box('rubber',d-7.6,q,f+2.66,2.48,.39,.15,0x24262a)
  for(const j of [-1,1])b.face(incheon2Exit(b,st,j*s*side<0,true),d-7.6+j*.082,q,f+2.66,2.4,.3125,j>0?PI:0)
  for(const j of [-.78,.78])b.box('rubber',d-7.6,q+j,f+3.5,.032,1.3,.032,0x24262a)
}

// Panoramas of Geomdan Oryu and Wanggil: the glazing of the hall narrows
// towards the foot, and a glass lift shaft stands before it.
function curtain(b:Batch,st:Platform,x:(u:number)=>number,w:number,low:number,high:number){
  const top=-1.36,foot=hallBottom,u=(h:number)=>w-.2*(top-h)/(top-foot)
  const wide=13,narrow=5.5,sill=foot+.9,side=(h:number)=>narrow+(wide-narrow)*(h-sill)/(top-sill)
  const p=(t:number,h:number,out=0)=>b.coord(st.d+t,x(u(h)+out),h)
  for(const [a,z] of [[low,st.d-wide],[st.d+wide,high]])b.sweep('base',a,z,[[x(u(top)),top],[x(u(foot)),foot]],cladding)
  b.sweep('base',st.d-wide,st.d+wide,[[x(u(sill)),sill],[x(u(foot)),foot]],cladding)
  for(const k of [-1,1]){
    b.quad('base',p(k*narrow,sill),p(k*wide,sill),p(k*wide,top),p(k*wide,top),cladding)
    b.rod('paint',p(k*narrow,sill,.03),p(k*wide,top,.03),.09,0xdfe3e2)
  }
  b.quad('glass',p(-narrow,sill),p(narrow,sill),p(wide,top),p(-wide,top),0x8fc4bf)
  for(let t=-12;t<=12;t+=1.5){
    const h=Math.abs(t)<=narrow?sill:sill+(Math.abs(t)-narrow)*(top-sill)/(wide-narrow)
    b.rod('paint',p(t,h,.02),p(t,top,.02),.04,0xdfe3e2,.08)
  }
  const mid=(sill+top)/2
  b.rod('paint',p(-side(mid),mid,.02),p(side(mid),mid,.02),.05,0xdfe3e2)
  // The shaft passes the window band and ends in a panelled head.
  const q=x(w+1.25),h=6.9
  b.box('base',st.d,q,(foot+sill)/2,2.1,sill-foot,2.7,cladding)
  b.box('base',st.d,q,h+.45,2.1,.9,2.7,cladding)
  b.box('base',st.d,q,.1,2.12,.5,2.72,cladding)
  b.box('glass',st.d,q,(sill+h)/2,2,h-sill,2.6,0x9fcac8)
  b.box('steel',st.d,q,(sill+h)/2,.5,h-sill,.14,0x9aa1a6)
  for(const d of [-1.3,1.3])for(const o of [-1,1])b.box('paint',st.d+d,q+o,(sill+h)/2,.12,h-sill,.12,0xd7dbda)
  for(let y=sill+1.3;y<h;y+=1.3)for(const o of [-1,1])b.box('paint',st.d,q+o*1.01,y,.05,.07,2.6,0xd7dbda)
}

function ticketHall({b,st,f,a,z,c,r}:Section,kind:Kind){
  const floor=f-underpassDrop,low=a-1.6,high=z+1.6,w=r-.1,front=kind==='hall'
  b.sweep('cement',low,high,[[c-w,hallBottom],[c+w,hallBottom]],0x9d9f9c,2)
  const room=stationHall(st),ends=room?[[low,room.a-.1],[room.z+1.7,high]]:[[low,high]]
  for(const [u,v] of ends)if(v-u>.02)b.sweep('granite',u,v,[[c-w+.1,floor],[c+w-.1,floor]],0xb7b2aa,2)
  for(let i=-3;i<=3;i++)if(!room||st.d+i*6.2<room.a-.7)for(const k of [-1,1])b.box('lamp',st.d+i*6.2,c+k*4.4,-1.46,.6,.05,1.2,0xf6f8f4)
  for(const s of [-1,1]){
    const x=(u:number)=>c+s*u
    if(kind==='shell')curtain(b,st,x,w,low,high)
    else if(!front){
      // Metal cladding with a ribbon window along the middle of the hall.
      const from=st.d-13,to=st.d+13,sill=floor+1.02,head=-2.16
      for(const [u,v] of [[low,from],[to,high]])b.sweep('base',u,v,[[x(w),-1.36],[x(w-.2),hallBottom]],aluminium)
      b.sweep('base',from,to,[[x(w),-1.36],[x(w-.05),head]],aluminium)
      b.sweep('base',from,to,[[x(w-.13),sill],[x(w-.2),hallBottom]],aluminium)
      b.sweep('glass',from,to,[[x(w-.05),head],[x(w-.13),sill]],0x9cc3c6)
      for(let i=0;i<=13;i++)b.rod('paint',b.coord(from+2*i,x(w-.05),head),b.coord(from+2*i,x(w-.13),sill),.045,0xdfe3e2)
    }
    for(let i=1;i<4;i++){
      const h=hallBottom+(-1.36-hallBottom)*i/4
      if(!front&&i!==2)b.sweep('steel',low,high,[[x(w+.012-.2*(1-i/4)),h-.012],[x(w+.012-.2*(1-i/4)),h+.012]],0x8d9296)
    }
  }
  for(const d of [low,high])b.box('base',d,c,(hallBottom-1.36)/2,2*w-.2,-1.36-hallBottom,.16,front?white:aluminium)
  for(const t of [-15,0,15]){
    const d=st.d+t,soffit=railCrosshead(b,d,c,hallBottom,2*w-1.2,.9,2,0xb4b2aa)
    for(const k of [-1,1]){
      const q=c+k*5.2,foot=railFoot(b.course,d,q,-11.4,1.5,1.5)
      if(foot<soffit-.1)b.box('column',d,q,(foot+soffit)/2,1.5,soffit-foot,1.5,0xaaa79e)
    }
  }
}
