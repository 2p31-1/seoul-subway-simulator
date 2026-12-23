import {layDeck} from '../openStation.ts'
import {Color,MeshBasicMaterial} from 'three'
import type {Course,Platform} from '../../course.ts'
import {HALF,PI} from '../geometry.ts'
import {daylight} from '../airport-stations.ts'
import {beam,ends,wayBoard,type Shed} from './arex-parts.ts'
import {platformAccess} from '../turnout.ts'
import {underpassDrop} from '../platform-access.ts'
import {maglevBody} from './maglev-body.ts'
import {maglevParking} from './maglev-parking.ts'
import {maglevTerminal,paradiseArch} from './maglev-terminal.ts'

// Incheon Airport Maglev, 102 to 106. White steel sheds with skylights,
// dark lamp standards on yellow feet and fully glazed sides. The
// plan sizes follow the mapped outlines. Heights are read from photos.
export type Form={
  from:number;to:number
  /** Half width of the roof outline t metres from the station centre. */
  half:(t:number)=>number
  base:number;rise:number;dome:boolean
  /** Length of the skylight in every bay, and the depth of the rim. */
  light:number;rim:number
}
const forms:Record<string,Form>={
  '102':{from:-25,to:25,half:t=>15.4*Math.sqrt(Math.max(.02,1-(t/29)**2)),base:4.8,rise:0,dome:false,light:1.15,rim:0},
  '103':{from:-23,to:22,half:t=>t>8?12.6*(Math.max(.02,1-((t-8)/21)**3))**(1/3):12.6,base:4.7,rise:.35,dome:false,light:1.15,rim:.6},
  '104':{from:-46,to:27,half:()=>12,base:4.35,rise:1.3,dome:true,light:0,rim:.36},
  '105':{from:-29,to:36,half:t=>13-Math.max(0,Math.abs(t-3.5)-32)*.8,base:4.8,rise:.15,dome:true,light:0,rim:.8},
  '106':{from:-26,to:26,half:t=>12.4*(Math.max(.02,1-(Math.abs(t)/31)**4))**.25,base:4.7,rise:.35,dome:false,light:1.15,rim:.8}
}
export const maglevStop=(c:Course,st:Platform)=>c.line.code==='Kp'&&(st.stop.code==='101'||st.stop.code in forms)
export const maglevForm=(st:Platform)=>forms[st.stop.code]
const white=0xd9dbd8,frame=0xe4e6e4
export const roofHeight=(s:Shed,x:number)=>{
  const {base,rise}=maglevForm(s.st)
  return s.f+base+rise*(1-Math.min(1,Math.abs((x-s.gap/2)/12))**2)
}

/** Pale polished stone with a warm tone (photos 6522 and 6526), whiter inside the terminal. */
export const maglevFloor=(st:Platform)=>st.stop.code==='101'?0xf2f4f4:0xc3bbb1

/** An upright rod, with fewer sides than a full column. */
function stub(b:Shed['b'],key:string,d:number,x:number,y:number,r:number,h:number,color:number){
  b.rod(key,b.coord(d,x,y-h/2),b.coord(d,x,y+h/2),r,color)
}
// The two arms reach across the platform: photos 6550, 6523 and 1006.
function lantern(s:Shed,d:number,x:number){
  const {b,f}=s,dark=0x565a5e,yellow=0xe0ac2a
  stub(b,'paint',d,x,f+1.72,.085,3.44,dark)
  stub(b,'paint',d,x,f+.11,.2,.22,yellow)
  stub(b,'paint',d,x,f+.25,.13,.08,yellow)
  for(const k of [-1,1]){
    b.rod('paint',b.coord(d,x,f+3.2),b.coord(d,x+k*.46,f+3.38),.045,dark)
    stub(b,'paint',d,x+k*.46,f+3.27,.21,.11,dark)
    b.pole('lamp',d,x+k*.46,f+3.205,.15,.035,0xfff6e6)
  }
}

/** Reddish timber on two pale stone feet, without a back: photos 6526, 6523 and 6505. */
function bench({b,f}:Shed,d:number,x:number){
  for(const o of [-.62,.62])b.box('base',d+o,x,f+.19,.38,.38,.24,0xb4b3ae)
  for(const q of [-.156,0,.156])b.box('paint',d,x+q,f+.41,.148,.06,1.9,0x9c4f2c)
  b.face('shadow',d,x,f+.028,1.1,2.6,0,0xffffff,-HALF)
}
/** Two screens in one blue case on blue tubes: photos 6550, 6517 and 6545. */
function display({b,f,labels}:Shed,d:number,x:number,roof:number){
  const y=f+2.75,blue=0x2c5fa8
  b.box('paint',d,x,y,2.36,.6,.16,blue)
  for(const o of [-1,1]){
    b.face(labels.led,d+o*.086,x,y,2.16,.45,o>0?PI:0)
    b.box('paint',d+o*.088,x,y,.07,.46,.01,blue)
    b.box('paint',d,x+o*.42,(roof+y)/2,.05,roof-y,.05,0x3a78c4)
  }
}
/** Stainless hand rail in front of the panes where no train stands: photos 616 and 6539. */
function edgeRail({b,f}:Shed,from:number,to:number,x:number){
  if(to-from<1)return
  for(const [y,r] of [[1.04,.028],[.8,.018],[.3,.018]])b.pipe('steel',from,to,x,f+y,r,0xc6cbcd)
  const n=Math.max(1,Math.round((to-from)/1.6))
  for(let i=0;i<=n;i++)b.box('steel',from+(to-from)*i/n,x,f+.52,.04,1.04,.05,0xb9bfc1)
}

export function maglevStation(s:Shed,stairs:(x:number)=>void){
  if(s.st.stop.code==='101')return maglevTerminal(s)
  if(s.st.stop.code==='102')maglevParking(s)
  if(s.st.stop.code==='104')paradiseArch(s)
  const {b,st,aprons,labels,a,z,f}=s,dir=b.course.dir,form=maglevForm(st)
  const from=st.d+(dir>0?form.from:-form.to),to=st.d+(dir>0?form.to:-form.from)
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
  if(!b.kit.has(daylight))b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
  ends(s)
  layDeck(b,st,aprons,from,to,lo+.06,hi-.06,0x8b8c88)

  // Frames across the hall, with purlins between them. Most roofs are flat
  // and have a skylight in every bay: photos 6550, 6516 and 6505. Paradise
  // City and Water Park have one glass dome instead, built with the roof.
  const bays=Math.round((to-from)/(form.dome?3.65:3.1)),pitch=(to-from)/bays,n=8
  const at=(i:number)=>lo+(hi-lo)*i/n
  for(let i=0;i<=bays;i++){
    const d=from+i*pitch
    for(let j=0;j<n;j++)beam(b,'paint',d,at(j),roofHeight(s,at(j))-.3,at(j+1),roofHeight(s,at(j+1))-.3,.3,.15,white)
    if(i===bays||form.dome)continue
    const mid=d+pitch/2
    for(let j=0;j<n;j++){
      const x=at(j),y=roofHeight(s,x)-.1,q=at(j+1),h=roofHeight(s,q)-.1
      beam(b,daylight,mid,x,y,q,h,.03,form.light,0xf2f4ee)
    }
  }
  for(let j=1;j<n;j++){
    const x=at(j),y=roofHeight(s,x)
    b.sweep('paint',from,to,[[x-.05,y-.1],[x-.05,y-.27],[x+.05,y-.27],[x+.05,y-.1]],new Color(white).multiplyScalar(1.5))
  }

  for(const {left,right,fence} of aprons){
    const k=fence||1,wall=k<0?left:right,m=(left+right)/2,track=k<0?right:left
    // Round columns stand just inside the glazing.
    const posts=Math.round((to-from)/6.2),gapd=(to-from)/posts
    for(let i=0;i<=posts;i++){
      const d=Math.min(to-.4,Math.max(from+.4,from+i*gapd)),x=wall-k*.5
      b.pole('paint',d,x,(f+roofHeight(s,x)-.3)/2,.24,roofHeight(s,x)-.3-f,0xeceeec)
      stub(b,'paint',d,x,f+.05,.27,.1,0x7e8284)
    }
    // Long Term Parking has dark bands across the floor, the others rows of
    // dark tiles, staggered as in the photographs.
    if(st.stop.code==='102')for(let d=from+2;d<to-1;d+=2.4){
      const near=Math.abs(d-st.d)<7.6
      for(const [u,v] of near?[[track+k*.75,m-k*1.25],[m+k*1.25,wall-k*.3]]:[[track+k*.75,wall-k*.3]])
        b.box('base',d,(u+v)/2,f-.001,Math.abs(v-u),.012,.95,0x4b4d50)
    }else for(let d=a+1.1,i=0;d<z-.6;d+=1.5,i++)for(let j=0;j<2;j++){
      const x=track+k*(1.55+j*1.9+(i%2)*.95)
      if(Math.abs(x-m)<1.3&&Math.abs(d-st.d)<8.7)continue
      // No dark tile lies under the guiding path.
      if(Math.abs(x-wall+k*1.45)<.48)continue
      b.box('base',d,x,f+.004,.62,.012,.24,0x45474a)
    }
    // None stands before the gate posts: photos 6440, 466 and 44106.
    for(const t of [-16.2,8.4,10.8,16.2])lantern(s,st.d+t,m)
    for(const [i,t] of [-13,13].entries()){
      const d=st.d+t
      if(i)wayBoard(s,d,m-k*.25,f+2.75,2.2,.46,roofHeight(s,m)-.3,k,k===st.side)
      else display(s,d,m-k*.25,roofHeight(s,m)-.3)
      for(const o of [-1.3,1.3])bench(s,d+o,wall-k*1.02)
    }
    // The name plate hangs on the glazing and faces the train.
    for(const t of [-11.4,0,11.4]){
      const d=st.d+t,x=wall-k*.82
      b.box('steel',d,x+k*.02,f+1.86,.03,.05,2.4,0x9aa1a4)
      b.face(labels.nameFor(k===st.side),d,x-k*.05,f+1.86,2.72,.5,-k*HALF)
      for(const e of [-1,1])b.box('steel',d+e*1.1,x+k*.2,f+1.86,.4,.05,.05,0x9aa1a4)
    }
    // The train stops short of both ends of the deck.
    const {count,length}=b.course.line.train,reach=count*length/2+.6
    edgeRail(s,a+.3,st.d-reach,track+k*.36);edgeRail(s,st.d+reach,z-.3,track+k*.36)
    // Hand rail in front of the glass.
    for(const y of [.62,1.02])b.sweep('steel',from,to,[[wall-k*.24,f+y],[wall-k*.24,f+y+.05],[wall-k*.29,f+y+.05],[wall-k*.29,f+y]],0xb7bdbf)
    stairs(m)
    balustrades(s,m)
    maglevSide(s,wall,k,from,to)
  }
  maglevBody(s,form)
}

// Both flights keep the ends of the common 14 m opening, but run straight.
// The drop is read when a station is built, as the modules import each other.
const treads=38,pitch=.35,fall=()=>underpassDrop/treads/pitch
/** Two escalators side by side fill the opening of 102 to 106: photos 6440, 6438, 466, 6512 and 44106. */
export function maglevSteps(b:Shed['b'],d:number,x:number,f:number){
  b.box('rubber',d,x,f-underpassDrop-.242,2.16,.039,14.02,0x202423)
  b.box('rubber',d+6.65,x,f-underpassDrop-.066,2.14,.132,.7,0x313339)
  for(const k of [-1,1]){
    b.box('cement',d,x+k*1.08,f-3,.052,6,14,0xd2d0c8)
    for(let i=0;i<treads;i++){
      const at=d-7+(i+.5)*pitch,top=f-(i+1)*underpassDrop/treads
      b.box('steel',at,x+k*.54,top-.115,.98,.23,pitch+.002,0x3a3d40)
      // Orange lines mark the nosing and both sides of every step.
      b.box('paint',at-pitch/2+.02,x+k*.54,top+.003,.74,.006,.03,0xd0762a)
      for(const o of [-.36,.36])b.box('paint',at,x+k*.54+o,top+.003,.03,.006,pitch,0xd0762a)
    }
  }
}

/** Glass sides, dark hand belts and gate posts of the pair of escalators. */
function balustrades({b,st,f}:Shed,m:number){
  const d=platformAccess(b.course,st),slope=fall(),lean=Math.atan(slope),from=-6.6,to=6.7,run=to-from,l=run/Math.cos(lean),mid=d+(from+to)/2
  // Height above the platform of a line parallel to the steps.
  const above=(h:number)=>f+h-slope*((from+to)/2+7)
  for(const u of [-.98,-.11,.11,.98]){
    const x=m+u,belt=(a:number,z:number,y:number,h:number)=>
      b.rod('paint',b.coord(d+a,x,f+y),b.coord(d+z,x,f+h),.035,0x1b1e20,.075)
    belt(-7.5,-7.62,.52,.72);belt(-7.62,-7.5,.72,.93);belt(-7.5,from,.93,.95);belt(from,to,.95,.95-run*slope)
    // The balustrade follows the belt and stays clear of the treads.
    b.box('glass',d-7.05,x,f+.6,.02,.6,.9,0x8fc4b8)
    b.box('glass',mid,x,above(.8),.02,.6*Math.cos(lean),l,0x8fc4b8,0,lean)
  }
  for(const [u,w] of [[-.98,.16],[0,.34],[.98,.16]]){
    b.box('steel',mid,m+u,above(.33),w,.36*Math.cos(lean),l,0x55595c,0,lean)
    b.box('steel',d-7.05,m+u,f+.16,w,.32,.9,0x55595c)
  }
  // Dark landing plate with a red and a blue disc, and a post in one lane.
  b.box('steel',d-7.62,m,f+.006,2.1,.012,1.24,0x4a4d50)
  for(const [k,colour] of [[-1,0xc23a3a],[1,0x2f5fb0]]){
    const x=m+k*.54,y=f+.0135
    b.pole('paint',d-8,x,y,.2,.003,colour);b.pole('paint',d-8,x,y+.002,.165,.003,0xe9eae8)
    if(k<0)b.box('paint',d-8,x,y+.005,.24,.003,.06,colour)
    else{
      b.box('paint',d-8.03,x,y+.005,.055,.003,.16,colour)
      for(let i=0;i<3;i++)b.box('paint',d-7.94+i*.03,x,y+.005,.18-i*.06,.003,.031,colour)
    }
  }
  stub(b,'chrome',d-7.78,m+.54,f+.47,.045,.94,0xc6c9c9)
  // White posts carry a dark signal head and a column of yellow stickers.
  for(const u of [-1.2,-.1,.1,1.2]){
    b.box('paint',d-8.3,m+u,f+.56,.13,1.12,.16,0xe4e6e5)
    b.box('paint',d-8.3,m+u,f+.04,.136,.08,.166,0x26292c)
    b.box('paint',d-8.385,m+u,f+.98,.11,.2,.012,0x1f2327)
    for(let i=0;i<4;i++)b.box('paint',d-8.385,m+u,f+.34+i*.125,.06,.06,.012,0xe0ac2a)
    b.box('paint',d-8.385,m+u,f+.2,.1,.07,.012,0x3a78c4)
  }
}

/** Full height glazing of one side with slats below the eaves. */
function maglevSide(s:Shed,wall:number,k:number,from:number,to:number){
  const {b,f,st}=s,sill=f+.3,head=f+3.35,top=roofHeight(s,wall)-.05
  b.sweep('glass',from,to,[[wall,sill],[wall,head]],0xa9cbd4)
  b.sweep('base',from,to,[[wall+k*.06,-.45],[wall+k*.06,sill],[wall-k*.1,sill],[wall-k*.1,f-.05]],0xe3e5e3)
  for(const y of [sill,f+1.3,f+2.4,head])b.sweep('paint',from,to,[[wall+k*.05,y-.04],[wall+k*.05,y+.04],[wall-k*.07,y+.04],[wall-k*.07,y-.04]],frame)
  const slats=Math.max(3,Math.round((top-head)/.2))
  for(let i=1;i<slats;i++){
    const y=head+(top-head)*i/slats
    b.sweep('paint',from,to,[[wall+k*.07,y-.05],[wall-k*.05,y+.05]],0xd4d7d6)
  }
  const n=Math.round((to-from)/1.55),step=(to-from)/n
  for(let i=0;i<=n;i++)b.box('paint',from+i*step,wall-k*.01,(sill+top)/2,.13,top-sill,.075,frame)
  // Paradise City has one red bay just before the way down: photo 6440.
  if(st.stop.code==='104'){
    const bay=Math.round((platformAccess(b.course,st)-9.5-from)/step-.5)+.5
    for(const l of [.03,.05,.07,.09,.11])
      b.box('glass',from+bay*step,wall-k*l,(sill+head)/2,.02,head-sill,step-.1,0xd8201c)
  }
}
