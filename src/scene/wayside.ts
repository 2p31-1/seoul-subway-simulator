import {redFootbridge} from './red-footbridge.ts'
import * as T from 'three'
import type {Course} from '../course.ts'
import type {Simulation} from '../simulation.ts'
import {aspectFor,gyeonginRoad,type Aspect,type Road} from './signal-traffic.ts'
import {sharedRoute} from '../seoul/track-spacing.ts'
import {Batch,HALF,PI} from './geometry.ts'
import {hanLayout,hanSiding,onHan} from './han.ts'
import {susaekRails} from './arex-west.ts'
import {gaebongAt} from './gyeongin-station.ts'
import {guroLayout} from './guro-yard.ts'
import {gyeongwonExtra} from './gyeongwon-yard.ts'
import {incheonSpur} from './incheon-terminal.ts'
import {joinAxes} from './yard-joins.ts'
import {yeongdeungpoLayout} from './yeongdeungpo.ts'
import {yongsanNorthAxes} from './yongsan-north-yard.ts'
import {yeojuRoads} from './stations/yeoju-yard.ts'
import {gapAt,isTube,sideRoads,sidingAt} from './way.ts'
import {platformReach,railCentre} from './turnout.ts'
import {sitesIn,type Signal,type Beacon} from './waysidePlan.ts'
import {identifier,lens,marker} from './waysideBoards.ts'
export {aspectFor}

// One colour buffer per track batch. Only its small lens collection changes
// when a train moves into another block; the heads and their hoods are static.
const aperture=new T.CircleGeometry(.5,24)
const barrel=new T.CylinderGeometry(.5,.5,1,32)
const visor=new T.CylinderGeometry(.5,.61,1,24,1,true,-HALF,PI)
const inactive=new T.Color(0x1c2427)
const amber=new T.Color(3.45,1.3,.036),green=new T.Color(.014,2.75,.29)
const red=new T.Color(3.54,.037,.012),white=new T.Color(2.25,2.45,2.53)
// KORAIL cab views vVKWyFbRGKY 20:51, ljT6kYDY1Q4 15:01.
// Relative tints for readability, not measured lamp chromaticities.
const proceed={local:new T.Color(.012,2.82,.53),express:new T.Color(.008,2.4,2.1)}
type Lamp={signal:Signal;index:number;count:number;aspect?:Aspect;road?:Road;adjacent:boolean}
type Cluster={mesh?:T.InstancedMesh;heads:Lamp[];count:number}
const lights=new WeakMap<Batch,Cluster>()

// The mast is on the outside of the active road. On a shared single
// track both directions use axis zero, with heads on opposite sides.
function runningAxis(c:Course,d:number,reverse:boolean){
  if(!reverse||sharedRoute(c,d))return 0
  if(c.tunnel(d)&&isTube(c,d))return
  const gap=gapAt(c,d)
  if(gap<3.65)return
  return gap
}
// Every road beside the player's in this cross section, whichever model
// draws it. A mast has to stand clear of all of them.
export function roadAxes(c:Course,d:number,joins=true):number[]{
  const han=hanLayout(c,d)
  if(han)return [...han.positions,...hanSiding(c,d)]
  const north=yongsanNorthAxes(c,d)
  if(north)return north
  const st=c.nearest(d)
  if(st.stop.code==='139'&&c.line.code.startsWith('K1')&&Math.abs(d-st.d)<475)return yeongdeungpoLayout(c,st,d)
  const guro=guroLayout(c,d)
  if(guro)return guro.positions
  const fork=gaebongAt(c,d)
  if(fork)return [0,...fork.roads,...fork.links].map(x=>typeof x==='number'?x:x(d))
  return [0,gapAt(c,d),...sideRoads(c,d),...gyeongwonExtra(c,d),...susaekRails(c,d),...incheonSpur(c,d),...yeojuRoads(c,d),...(joins?joinAxes(c,d):[])]
}
/** Whether a mast at world coordinates would stand on a road. */
export function onRoad(c:Course,x:number,z:number,near:number){
  const {d,q}=crossSection(c,x,z,near)
  return roadAxes(c,d).some(a=>Math.abs(a-q)<1.85)
}
/** Distance and offset of world coordinates close to a known distance. */
export function crossSection(c:Course,x:number,z:number,near:number){
  let d=near
  for(let i=0;i<3;i++){
    const p=c.frame(d)
    d+=(x-p.x)*p.dx+(z-p.z)*p.dz
  }
  const p=c.frame(d)
  return {d,q:((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d)}
}
export function postPosition(c:Course,d:number,reverse:boolean,margin:number,height=c.line.train.height,adjacent=false){
  let axis=runningAxis(c,d,reverse)
  if(axis===undefined)return
  const s=reverse?1:-1
  const extra=sidingAt(c,d)
  if(adjacent)axis-=s*extra
  const rails=roadAxes(c,d)
  // Allow for the tilt of the coach at the top of the board or signal
  // and its end overhang on a curve. The U Line has a narrow guideway.
  const train=c.line.train,val=train.code==='Kj'
  const lean=-height*Math.sin(c.frame(d).roll)*c.layoutSign(d)
  const overhang=Math.abs(c.curvature(d))*train.length**2*.066
  const clearance=(side:number)=>Math.max(val?1.2:1.7,train.width*.5+Math.max(0,lean*side)+overhang+.045)
  const edge=val?1.77:c.tunnel(d)?2.36:2.26
  for(const f of [s,-s]){
    if(f!==s&&c.tunnel(d)&&!isTube(c,d)&&!extra)continue
    let nearest=Infinity
    for(const x of rails)if((x-axis)*f>.04)nearest=Math.min(nearest,(x-axis)*f)
    const min=clearance(f)+margin,max=Math.min(edge,nearest-clearance(-f)-margin)
    if(min<=max)return axis+f*Math.min(max,Math.max(2.168,min))
  }
}
// SR 도시철도 시스템 일반, §6 (p. 6-17). Model urban ATS as four
// aspects, with YG outdoors and YY in tunnels. Mainline heads use five.
const urban=(h:Signal)=>h.control==='mixed'||h.control==='metro-ats'
function lensCount(h:Signal,tunnel:boolean){
  return h.role==='route'?2:urban(h)&&!tunnel?3:4
}
function housing(b:Batch,h:Signal,x:number,cluster:Cluster,road?:Road,adjacent=false){
  const d=h.d,dir=h.reverse?-1:1,yaw=dir<0?PI:0
  const tunnel=b.course.tunnel(d),cab=h.role==='route'
  const base=tunnel?.253:b.course.line.train.code==='Kj'?.19:-.27
  const short=tunnel||h.control==='mixed'
  const y=h.role==='circuit'?1.73:short||cab?2.21:3.19
  const pitch=short?.226:.267,r=short?.178:.205
  const metal=0x858b8b
  const poleX=x+dir*(tunnel?-.091:.053)
  b.box('cement',d,poleX,(base-.39)/2,.33,base+.39,.385,0x858581)
  b.box('steel',d,poleX,base+.039,.262,.078,.29,0x585d60)
  b.pole('steel',d,poleX,(y+base)/2,short?.063:.08,y-base,metal)
  if(h.role!=='circuit')for(let i=0;i<4;i++){
    b.pole('paint',d,poleX,base+.166+i*.095,short?.066:.084,.094,i%2?0x232729:0xd3a739)
  }
  if(h.role==='circuit'){
    identifier(b,h,x,1.73)
    b.pole('paint',d,poleX,1.22,.073,.07,0x5a5b64)
    return
  }
  if(!short){
    // Galvanised access ladder and a small service platform.
    for(const o of [-1,1]){
      const lx=x+o*.147
      b.pole('steel',d+dir*.346,lx,y*.52,.016,y*.94,metal)
      b.box('steel',d+dir*.224,lx,y-.889,.031,.049,.48,metal)
    }
    for(let j=0;j<10;j++)b.box('steel',d+dir*.346,x,.26+j*.305,.315,.025,.027,metal)
    b.box('steel',d+dir*.27,x,y-.846,.418,.04,.35,0x61666a)
    for(const v of [.23,.72,1.54])b.pole('steel',d,poleX,v,.093,.061,0xa4a7a3)
  }
  const count=road?3:lensCount(h,tunnel),span=(count-1)*pitch
  const at=(dist:number)=>d-dir*dist
  const disc=(key:string,yy:number,a:number,z:number,radius:number,col:number)=>{
    b.place(barrel,key,at((a+z)/2),x,yy,radius*2,z-a,radius*2,col,yaw,HALF)
  }
  const mid=at(.151)
  b.box('rubber',mid,x,y,2*r,span,.155,0x191d20)
  // Rounded black backing, housings and separately rolled half-cylinder shades.
  for(const v of [-1,1]){
    disc('rubber',y+v*span/2,.073,.228,r,0x191d20)
    b.box('steel',d,poleX,y+v*span*.38,.15,.063,.271,0x74797b)
  }
  cluster.heads.push({signal:h,index:cluster.count,count,road,adjacent})
  cluster.count+=count
  const glass=lens(b)
  for(let i=0;i<count;i++){
    const yy=y+span/2-i*pitch
    const radius=pitch*.435
    disc('steel',yy,-.065,.09,radius*1.08,0x41474b)
    disc('paint',yy,.213,.249,radius,0x383e40)
    disc('rubber',yy,.245,.263,radius*.88,0x0c1012)
    b.place(visor,'rubber',at(.363),x,yy,radius*2,.229,radius*2,0x121719,yaw,-HALF)
    b.place(aperture,glass,at(.268),x,yy,radius*1.55,radius*1.55,1,inactive,yaw)
  }
  identifier(b,h,poleX,y-span*.5-r-.249)
  if(h.role==='departure'||h.role==='home'){
    // Relay enclosure on the mast with a folded lid, hinge and latch.
    const box=d+dir*.61
    b.box('base',box,poleX,base+.413,.317,.71,.286,0x8e9592)
    b.box('steel',box,poleX,base+.78,.355,.037,.323,0xb0b6b4)
    b.box('steel',box+dir*.15,poleX,base+.395,.259,.596,.021,0xbfc2bc)
    b.box('rubber',box+dir*.171,poleX+.08,base+.41,.026,.11,.028,0x40454c)
    b.box('rubber',d+dir*.28,poleX,base+.095,.081,.093,.544,0x303539)
  }
}

export function receiver(b:Batch,site:Beacon){
  const {kind,d,reverse}=site,c=b.course
  const axis=runningAxis(c,d,reverse)
  if(axis===undefined)return
  const ats=kind==='ats',etcs=kind==='balise',tag=kind==='tag'
  const right=(reverse?-1:1)*c.layoutSign(d)
  const lim=c.line.train.code==='Kk',guard=onHan(c,d)
  // The LIM reaction rail occupies the middle 480 mm of the track.
  // Leave the inspection cable and both mounting clips in the same channel.
  const shift=right*(lim?.427:ats?guard?.302:.365:0)
  const w=lim?.2:ats?.214:etcs?.457:tag?.268:.302
  const l=ats?.635:etcs?.383:tag?.308:.412
  const tint=ats?0xe5cfaa:etcs?0xf3b824:tag?0xebdc9c:0xcab56f
  const strap=w+(lim?.072:.112)
  // Keep the diverging rail out of the coil and the transverse straps.
  const rail=railCentre(c.line.train.gauge)
  for(const at of [d-l/2,d,d+l/2]){
    for(const x of [0,gapAt(c,at),...sideRoads(c,at)]){
      if(Math.abs(Math.abs(axis+shift-x)-rail)<strap*.5+.08)return
    }
  }
  // Use the same crossfall as the rails, including right-running layouts.
  const roll=b.frame(d).roll*c.layoutSign(d)
  const cos=Math.cos(roll),sin=Math.sin(roll)
  const part=(key:string,along:number,across:number,y:number,width:number,height:number,length:number,col:number)=>{
    const x=shift+across
    b.box(key,d+along,axis+x*cos-y*sin,y*cos+x*sin,width,height,length,col,0,0,roll)
  }
  part('rubber',0,0,-.112,w+.045,.044,l+.035,0x282d32)
  part('paint',0,0,-.064,w,.059,l,tint)
  part('paint',0,0,-.031,w*.77,.009,l*.77,tint)
  for(const v of [-1,1]){
    part('steel',v*l*.33,0,-.145,strap,.035,.061,0x737774)
    for(const u of [-1,1])part('steel',v*l*.413,u*w*.403,-.03,.018,.013,.018,0xb1aaa1)
  }
  if(ats){
    // ATS case centre mark, SR figure 6-33.
    part('paint',0,0,-.025,.105,.002,.009,0x765945)
    part('paint',0,0,-.025,.009,.002,.109,0x765945)
  }
  if(!tag){
    const point=(along:number,x:number,y:number)=>b.coord(d+along,axis+x*cos-y*sin,y*cos+x*sin)
    const start=point(l*.46,shift,-.086),bend=point(l*.5+.227,shift,-.129)
    b.rod('rubber',start,bend,.017,0x27272b)
    b.rod('rubber',bend,point(l*.5+.286,(guard?.424:.552)*right,-.161),.017,0x383a3e)
  }
}

export function updateWayside(b:Batch,sim:Simulation){
  const cluster=lights.get(b)
  if(!cluster)return
  if(!cluster.mesh){
    const mesh=b.group.children.find(m=>m instanceof T.InstancedMesh&&m.geometry===aperture)
    if(!(mesh instanceof T.InstancedMesh))return
    cluster.mesh=mesh
  }
  const mesh=cluster.mesh
  let changed=false
  for(const lamp of cluster.heads){
    const aspect=aspectFor(lamp.signal,sim,lamp.adjacent)
    if(aspect===lamp.aspect)continue
    lamp.aspect=aspect;changed=true
    const i=lamp.index
    if(lamp.count===2){
      mesh.setColorAt(i,aspect==='R'?red:inactive)
      mesh.setColorAt(i+1,aspect==='R'?inactive:white)
    }else{
      // From top to bottom Y R G, plus a second amber for YY.
      mesh.setColorAt(i,aspect.startsWith('Y')?amber:inactive)
      mesh.setColorAt(i+1,aspect==='R'?red:inactive)
      mesh.setColorAt(i+2,aspect.endsWith('G')?(lamp.road?proceed[lamp.road]:green):inactive)
      if(lamp.count===4)mesh.setColorAt(i+3,aspect==='YY'?amber:inactive)
    }
  }
  if(changed&&mesh.instanceColor)mesh.instanceColor.needsUpdate=true
}
export function wayside(b:Batch,a:number,z:number){
  const c=b.course
  if(!c.line.code.startsWith('K')||c.line.code==='Kp')return
  redFootbridge(b,a,z,gapAt(c,(a+z)/2)/2)
  const cluster:Cluster={heads:[],count:0}
  sitesIn(c,a,z,site=>{
    if('reverse' in site){
      receiver(b,site)
      return
    }
    const d=site.kind==='signal'?site.d:site.post??site.d
    const st=c.nearest(d)
    if(Math.abs(st.d-d)<platformReach(c,st,d-st.d)+1.2)return
    if(site.kind==='signal'){
      const tunnel=c.tunnel(d)
      const low=tunnel||site.signal.control==='mixed'||site.signal.role==='route'
      const top=site.signal.role==='circuit'?1.88:low?2.74:3.8
      // The tunnel mast is offset farther from the head than the open
      // mast. Include the projecting lid of the relay cabinet in both.
      const x=postPosition(c,d,site.signal.reverse,tunnel?.27:.231,top)
      const road=gyeonginRoad(c,d)
      if(x!==undefined)housing(b,site.signal,x,cluster,road)
      // The two central tracks are present only on the four-track part
      // of the line. Fit a separate head on the left of each approach.
      if(road&&Math.abs(sidingAt(c,d))>=4.14){
        const paired=gyeonginRoad(c,d,true)
        const other=postPosition(c,d,site.signal.reverse,.231,top,true)
        if(paired&&other!==undefined&&(x===undefined||Math.abs(other-x)>.6)){
          housing(b,site.signal,other,cluster,paired,true)
        }
      }
      return
    }
    const x=postPosition(c,d,false,site.kind==='metres'?.124:.345,2.12)
    if(x===undefined)return
    marker(b,site,x)
  })
  if(cluster.heads.length)lights.set(b,cluster)
}
