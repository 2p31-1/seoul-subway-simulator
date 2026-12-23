import type {Platform} from '../course.ts'
import {LatheGeometry,Vector2} from 'three'
import {Batch,HALF,PI,random} from './geometry.ts'
import {gapAt,sidingAt} from './way.ts'
import {ballast} from './ballast.ts'
import {platformDetails} from './platform-details.ts'
import {platformAccess,platformEnd} from './turnout.ts'
import {apronHoles,aroundWells,type Room} from './platform-access.ts'
import {stationHall} from './concourse.ts'
import {gullRoom,gullRoomAt,gullWaiting} from './stations/gyeonggang-canopy.ts'
import {sindun,sindunStation} from './stations/sindun.ts'
import {roadBody} from './road-models.ts'
import {tree} from './seoul-facades.ts'
import type {Apron} from './openStation.ts'
import type {signs} from './signs.ts'

type Labels=ReturnType<typeof signs>
type Wells=ReturnType<typeof apronHoles>
/** The room of the ticket hall, with its walls, floor and beams. */
function hallRoom(st:Platform):Room|undefined{
  const hall=stationHall(st)
  return hall&&{from:hall.a-.3,to:hall.z+1.9,left:hall.left-.3,right:hall.right+.3,low:hall.y-.15,high:hall.y+3.9}
}
const porcelain=0xe2e0d4,metal=0xb3b8b6,teal=0x548988,steel=0x737d82
// KORAIL y1SC3C0GhiI, 07:50, 12:34, 23:32, 34:05 and 50:44.
// OSM platform outlines 627904277/8, 627907299/300 and 628199134/7.

// Actual section is asymmetric along its length. The high roof covers
// the hall and the side canopies continue beyond it on the viaduct.
export const vaultLength=(name:string)=>name==='삼동'?40:name==='경기광주'?36:0
export function hallHeight(st:Platform,d:number){
  const half=vaultLength(st.stop.name)
  return half&&Math.abs(d-st.d)<half?st.stop.name==='삼동'?7.8:9.08:0
}

function vault(b:Batch,st:Platform,mid:number,r:number){
  const samdong=st.stop.name==='삼동',half=vaultLength(st.stop.name)
  const a=st.d-half,z=st.d+half
  const peak=samdong?8.08:9.38,base=samdong?4.83:5.58
  const height=(x:number)=>base+(peak-base)*(1-(x/r)**2)
  const n=20
  for(let i=0;i<n;i++){
    const x=r*(2*i/n-1),q=x+r*2/n
    const sun=samdong?(i===9||i===10):Math.abs(i-9.5)<5
    const u=mid+x,v=mid+q,h=height(x),y=height(q)
    b.sweep(sun?'glass':'base',a,z,[[u,h],[v,y]],sun?0xc6e6ec:0xb8bdbe)
    b.sweep('steel',a,z,[[u-.036,h+.03],[u-.036,h-.143],[u+.036,h-.143],[u+.036,h+.03]],metal)
    if(i%2===0)b.sweep('base',a,z,[[u-.035,h-.33],[u,h-.37],[u+.035,h-.33]],0x5e6a70)
  }
  const bays=samdong?10:9
  for(let bay=0;bay<=bays;bay++){
    const d=a+bay*(z-a)/bays
    for(let i=0;i<n;i++){
      const x=r*(2*i/n-1),q=x+r*2/n
      const h=height(x)-.2,y=height(q)-.2
      b.rod('paint',b.coord(d,mid+x,h),b.coord(d,mid+q,y),.13,metal,.263)
      if(samdong)continue
      b.rod('paint',b.coord(d,mid+x,h-.48),b.coord(d,mid+q,y-.48),.072,metal)
      b.rod('steel',b.coord(d,mid+x,h-(i%2?.48:0)),b.coord(d,mid+q,y-(i%2?0:.48)),.036,steel)
    }
    for(const s of [-1,1]){
      const x=mid+s*(r-.28)
      b.box('paint',d,x,base/2,.239,base,.225,porcelain)
      if(samdong)b.rod('paint',b.coord(d,x,3.41),b.coord(d,x-s*1.48,5.45),.12,metal,.209)
    }
  }
  for(const x of [mid-r,mid+r]){
    b.sweep('glass',a,z,[[x,1.13],[x,base]],0x76b1a9)
    for(let d=a+1.5;d<z;d+=1.5)b.box('steel',d,x,base/2,.093,base,.069,metal)
    for(const h of [1.3,2.4,3.59,4.76])b.sweep('paint',a,z,[[x-.05,h],[x+.05,h],[x+.05,h+.067]],metal)
  }
}

// OSM 627904279 and drone oqaX4FKqF3c at 00:45. Green lift tower,
// paired V-shaped supports and the covered path to the forecourt.
function samdongHall(b:Batch,st:Platform,m:number,r:number,labels:Labels,wells:Wells){
  const dir=b.course.dir,x=(q:number)=>m+dir*q,d=(t:number)=>st.d+t*dir
  aroundWells(b,wells,platformAccess(b.course,st),'cement',d(0),m,-4.1,2*r,6.56,80,0xabaaa2,hallRoom(st))
  for(const s of [-1,1]){
    const side=(l:number)=>x(s*(r+l))
    b.box('base',d(0),side(0),-.49,.37,3.28,80,0xe4c594)
    b.box('base',d(0),side(.044),-3.92,.41,3.51,80,porcelain)
    for(let i=-10;i<=10;i++){
      b.box('base',d(i*4),side(.272),-4,.109,3.29,.064,0x8c8e89)
      if(i%4===0&&i<10){
        for(const k of [-1,1])
          b.rod('paint',b.coord(d(i*4+4),side(.201),1.24),b.coord(d(i*4+4+4*k),side(.201),4.77),.229,porcelain,.311)
      }
    }
    for(const h of [-2.31,-.83,1.12,4.84])b.box('base',d(0),side(.22),h,.48,.15,80.49,porcelain)
    b.box('steel',d(-3),side(1.17),-.56,2.12,12.34,3.66,0x397a72)
    for(const k of [-1,1])b.box('base',d(-3+1.82*k),side(1.19),-.55,2.25,12.44,.137,metal)
    for(let k=0;k<6;k++)b.box('base',d(-3),side(2.254),-6.52+k*2.39,.124,.074,3.66,metal)
    b.box('paint',d(-3),side(1.17),5.74,2.36,.26,4.08,metal)
    b.box('base',d(19),side(.46),.03,.43,1.89,8.86,porcelain)
    b.face(labels.exterior,d(19),side(.686),.03,8.64,1.728,s*dir*HALF)
    b.box('steel',d(7),side(.37),-4.89,.25,3.51,11.6,teal)
    for(let t=2;t<=12;t++)b.box('base',d(t),side(.522),-4.89,.083,3.51,.05,metal)
    b.box('paint',d(7),side(.55),-3.13,.194,.36,11.51,0x174a8c)
    for(let j=-18;j<=18;j++){
      const t=j*2.1
      if(t>1&&t<13||Math.abs(t+3)<2)continue
      b.box('base',d(t),side(.266),-4.24,.063,3.91,.042,metal)
    }
    for(const t of [-27,-15,22,32]){
      b.box('steel',d(t),side(.287),-4.93,.089,2.96,2.34,0xa4aba8)
      b.box('paint',d(t),side(.338),-4.93,.027,2.96,.027,steel)
    }
    b.box('glass',d(7),side(7),-2.87,13.4,.122,4.15,0x9ac1b7)
    for(const t of [5.01,8.99]){
      b.box('paint',d(t),side(7),-2.93,13.42,.185,.109,metal)
      for(const q of [1,6.81,12.8])b.pole('paint',d(t),side(q),-5.06,.082,4.28,metal)
    }
  }
}

// The station hall sits below the tracks. In the approach footage the
// canopy has a broad glazed roof and no overhead pedestrian bridge.
function gwangjuHall(b:Batch,st:Platform,mid:number,r:number,labels:Labels,wells:Wells){
  const dir=b.course.dir,q=mid+dir*r
  aroundWells(b,wells,platformAccess(b.course,st),'cement',st.d,mid,-4.17,2*r,6.4,71.83,0xb8b2a1,hallRoom(st))
  for(let i=-3;i<=3;i++){
    const d=st.d+i*9.63
    b.box('steel',d,q,-1.86,.31,5.7,9.47,teal)
    b.box('base',d,q,-5.37,.34,2.08,9.47,porcelain)
    for(let j=-3;j<=3;j++)b.box('base',d+j*1.36,q+dir*.2,-1.83,.087,5.66,.064,metal)
    for(let j=0;j<=5;j++)b.box('base',d,q+dir*.223,-2.12+j*.34,.136,.098,9.68,metal)
    const x=q+4.36*dir
    b.pole('base',d,x,-3.18,.466,7.64,porcelain)
    for(const k of [-1,1])for(const t of [-1,1])
      b.rod('paint',b.coord(d,x,.51),b.coord(d+3.4*t,x+k*2.81,5.7),.163,porcelain)
  }
  const door=q+dir*.39
  b.box('steel',st.d,door,-4.63,.219,3.47,24,0x427674)
  b.box('paint',st.d,door+dir*.19,-2.88,.46,.443,24.42,0x175295)
  for(let j=-12;j<=12;j++)b.box('base',st.d+j,door+dir*.14,-4.67,.099,3.44,.052,metal)
  b.box('base',st.d,q+dir*3.94,5.81,8.74,.38,69,porcelain)
  b.face(labels.exterior,st.d,q+dir*8.36,4.18,12.1,2.42,dir*HALF)
}

// OSM hall outlines in metres relative to the eastbound stop, or
// relative to the middle of the shared island at Yeoju.
// The outer colours follow the Wikimedia station panorama photographs.
const frontage:Record<string,[t:number,q:number,length:number,width:number,h:number,wall:number,trim:number]>={
  '곤지암':[-5,0,78,43,6.11,0xd5cfac,0xe3c738],
  '이천':[19,-33,91,18,8.3,0xb7bba6,0xd3ac39],
  '부발':[-21,65,92,17,9.7,0xb4aca2,0xe08730],
  '세종대왕릉':[4,-32,58,16,9.44,0x92523c,0x364555],
  '여주':[16.85,37,88,17,8.41,0xa28b76,0xb74232]
}
const vase=new LatheGeometry([[9,0],[10.3,2],[11.2,4.7],[11,7],[10.2,10.6],
  [9.3,13.1],[8.3,15.4],[7.7,16.5],[7.8,16.9],[0,16.9]].map(([x,y])=>new Vector2(x,y)),48)
function forecourt(b:Batch,st:Platform,labels:Labels,wells:Wells){
  const name=st.stop.name,dimensions=frontage[name]
  if(!dimensions)return
  const dir=b.course.dir,[t,q,l,w,height,wall,trim]=dimensions
  const access=platformAccess(b.course,st)
  const d=access+dir*t,ground=-6.53
  const x=dir*(q-(dir<0?name==='여주'?14.5:4.3:0))
  const s=q<0?-dir:dir,front=x+s*w/2,roof=ground+height
  const side=name==='곤지암'
  // The hall of this elevated station is below the tracks.
  const top=side?-.84:roof,h=top-ground
  aroundWells(b,wells,access,'base',d,x,ground+h/2,w,h,l,wall,hallRoom(st))
  aroundWells(b,wells,access,'base',d,x,top-.115,w+.7,.29,l+.86,porcelain,hallRoom(st))
  const bays=Math.round(l/2),pitch=l/bays
  for(const k of [-1,1]){
    const edge=x+k*w/2
    b.box('steel',d,edge,ground+h*.466,.135,h*.69,l*.957,0x466569)
    for(let i=0;i<bays;i++){
      const at=d+pitch*(i-(bays-1)/2)
      b.box('base',at,edge+k*.1,ground+h*.458,.102,h*.71,.086,porcelain)
      if(i%6===0)b.box('base',at,edge+k*.24,ground+h/2,.419,h,.49,wall)
    }
    for(const y of [.26,.56,.8])b.box('paint',d,edge+k*.123,ground+h*y,.136,.101,l*.968,metal)
    b.box('paint',d,edge+k*.67,top-.323,1.64,.474,l*.83,trim)
    b.box('steel',d,edge+k*.17,ground+3.09,.32,.152,l,metal)
    if(side&&k===-s)continue
    b.box('base',d,edge+k*.903,top+.941,.168,2.02,9.66,steel)
    b.face(labels.exterior,d,edge+k*1.002,top+.941,9.51,1.901,k*HALF)
  }
  if(!side){
    // Covered access from the hall to the stairs under the railway.
    const gap=gapAt(b.course,access)
    const end=x-s*w/2
    aroundWells(b,wells,access,'cement',access,(end+gap/2)/2,-3.71,Math.abs(end-gap/2),5.44,9.09,0xb8bdb6,hallRoom(st))
    for(const k of [-1,1])aroundWells(b,wells,access,'steel',access+k*4.59,(end+gap/2)/2,-3.6,Math.abs(end-gap/2),2.97,.18,teal,hallRoom(st))
  }
  // Entrance treatment from the individual panorama of each hall.
  if(name==='이천'){
    const u=st.d-dir*.6,v=x+9.3*s
    b.place(vase,'base',u,v,ground,1,1,1,0xe4e1c5)
    for(let i=0;i<24;i++){
      const theta=i*Math.PI/12
      const rx=Math.sin(theta),rz=Math.cos(theta)
      b.rod('steel',b.coord(u+rz*10.85,v+rx*10.85,ground+8.3),
        b.coord(u+rz*9.52,v+rx*9.52,ground+12.8),.136,0x354751)
    }
    b.box('paint',d+dir*17,front+s*3.54,-2.72,7.04,.484,24.8,trim)
  }else if(name==='여주'){
    const u=d+dir*6
    b.pole('base',u,front,ground+4.71,9,9.42,porcelain)
    for(const y of [1.76,6.61,9.78])b.pole('steel',u,front,ground+y,9.09,y>9?.51:3.46,0x486a72)
    for(let i=0;i<38;i++){
      const theta=i*2*Math.PI/38
      b.box('base',u+Math.cos(theta)*9.13,front+Math.sin(theta)*9.13,ground+4.61,.129,9.17,.134,porcelain)
    }
    b.pole('base',u,front,ground+10.24,9.46,.429,metal)
  }else if(name==='세종대왕릉'){
    b.box('paint',d,x,top+.45,w+2.84,.57,l*.67,0x363e49)
    b.box('paint',d,x,top+.98,w+1.79,.48,l*.53,0x506170)
    for(let i=-4;i<=4;i++)b.box('paint',d+i*2.92,front+s*2.31,-3.38,.21,6.27,.195,0x7e483a)
  }else if(name==='부발'){
    for(let j=-5;j<=5;j++){
      const u=d+j*5.7
      b.pole('steel',u,front+s*3.22,-4.58,.133,3.86,metal)
      for(const k of [-1,1])b.rod('paint',b.coord(u,front+s*3.22,-3.31),
        b.coord(u+k*2.62,front+s*3.22,-1.43),.115,metal)
    }
    b.box('base',d,front+s*2.11,-1.33,4.28,.204,63.27,trim)
  }else{
    for(let i=-3;i<=3;i++)b.pole('paint',d+i*4.66,front+s*.95,-3.87,.46,5.31,trim)
    b.box('base',d,front+s*2.23,-1.46,4.85,.22,37.16,steel)
  }
}

// Close the widening gap between the separate rail decks at the throat.
// Width follows the running rails through the taper, including in reverse.
function stationDeck(b:Batch,st:Platform,wells:Wells){
  const c=b.course,center=(d:number)=>gapAt(c,d)/2
  const width=(d:number)=>center(d)-sidingAt(c,d)+.46
  const a=platformEnd(c,st,-1)-137,z=platformEnd(c,st,1)+137
  const r=width(st.d),steps=platformAccess(c,st)
  for(const [u,v] of [[a,steps-7],[steps+7,z]]){
    b.sweep('cement',u,v,[[-1,-1.38],[-1,-.527],[1,-.527],[1,-1.38]],0x8b877e,2,1.7,center,undefined,false,width)
    b.sweep(ballast(b.kit),u,v,[[-r,-.484],[-r/2,-.459],[0,-.448],[r/2,-.459],[r,-.484]],
      0xc7bfb3,1.66,1.55,center,undefined,false,d=>width(d)/r)
  }
  // The steps pass through the deck. The gap is constant along them.
  const middle=center(steps),half=width(steps)
  let from=middle-half
  for(const [p,q] of [...wells,[middle+half,middle+half]]){
    if(p>from+.01){
      b.sweep('cement',steps-7,steps+7,[[from,-1.38],[from,-.527],[p,-.527],[p,-1.38]],0x8b877e,2,1.7)
      b.sweep(ballast(b.kit),steps-7,steps+7,[[from,-.484],[(from+p)/2,-.452],[p,-.484]],0xc7bfb3,1.66,1.55)
    }
    from=q
  }
  for(const k of [-1,1]){
    const lo=platformEnd(c,st,k),hi=lo+k*(st.siding?53:37),u=Math.min(lo,hi),v=Math.max(lo,hi)
    for(const s of st.siding?[-1,1]:[0]){
      const axis=(d:number)=>center(d)+s*(center(d)-sidingAt(c,d)/2)
      b.sweep('cement',u,v,[[-.368,-.501],[-.368,-.345],[.368,-.345],[.368,-.501]],0xaaa8a0,1.21,1,axis)
      for(let d=u+1.24;d<v;d+=1.24)b.box('base',d,axis(d),-.344,.726,.006,.026,0x777572)
      const d=lo+k*3.24,x=axis(d)+.96
      b.box('cement',d,x,-.293,.83,.42,1.25,0x929087)
      b.box('steel',d,x,.44,.691,1.054,1.083,0xb8beb9)
      b.box('paint',d,x,.985,.764,.053,1.15,metal)
      for(let j=0;j<5;j++)b.box('base',d+k*.546,x,.56+j*.053,.513,.024,.023,steel)
    }
  }
  // Centre a full bay over the passage rather than putting a pier in it.
  const access=platformAccess(c,st),pitch=21.53
  for(const k of [-1,1])for(let d=access+k*pitch/2;d>a+1&&d<z-1;d+=k*pitch){
    const w=width(d)
    b.box('cement',d,center(d),-1.61,2*w,.56,1.24,0x8c8d86)
    for(const off of w>5?[-.6,.6]:[0])b.pole('cement',d,center(d)+w*off,-4.43,.74,6.32,0xb4b7ae)
  }
}

// Pier caps transfer the outer halves of the platforms to the same
// columns as the railway. The open area between is used for parking.
let sedan:ReturnType<typeof roadBody>|undefined
let suv:ReturnType<typeof roadBody>|undefined
function undercroft(b:Batch,st:Platform,mid:number,r:number,a:number,z:number){
  const elevated=st.stop.name==='삼동'||st.stop.name==='경기광주'
  const seed=random(st.i+332),dir=b.course.dir
  const wide=st.stop.name==='삼동'?13.4:17.2
  const ground=-6.31
  const marks=0xded8c9
  b.sweep('cement',a,z,[[mid-r,ground-.13],[mid+r,ground-.13]],0x6a6c6c,2.5)
  for(const t of [-64,-46,-28,-10,10,28,46,64]){
    const d=st.d+t
    if(elevated&&Math.abs(t)<38)continue
    b.box('cement',d,mid,-1.67,2*r-.34,1.04,2.06,0xabab9f)
    for(const s of [-1,1]){
      const q=mid+s*(r-2.17)
      b.pole('cement',d,q,-4.48,.77,5.36,0xb5b4a9)
      b.pole('cement',d,q,-2.27,.92,.85,0xb5b4a9)
      b.pole('cement',d,q,ground+.23,.87,.67,0x6d736f)
    }
  }
  if(!elevated)return
  const paint=[0xe5e7df,0x313338,0x202c39,0xd7d9d7,0x8d9094,0xeceae0,0x726e68,0x2e333d]
  const vehicle=(d:number,x:number,yaw:number,y=ground)=>{
    if(!b.kit.has('Seoul road vehicles'))return
    const shape=seed()<.34?(suv??=roadBody('suv',true)):(sedan??=roadBody('sedan',true))
    b.place(shape,'Seoul road vehicles',d,x,y+.012,1,1,1,paint[Math.floor(seed()*paint.length)],yaw)
  }
  for(const s of [-1,1]){
    const q=(v:number)=>mid+s*(r+v),entrance=s===dir
    b.box('cement',st.d,q(wide*.5),ground-.269,wide,.53,78,0xbcb8b0)
    for(let i=-39;i<=39;i+=3)b.box('paint',st.d+i,q(wide*.5),ground,wide,.011,.027,0x827f79)
    b.box('cement',st.d,q(wide),ground-.118,.28,.34,78,0xd4cfba)
    if(entrance){
      b.box('base',st.d,q(wide+3.49),ground-.31,6.82,.439,137.5,0x595959)
      for(let j=-8;j<=8;j++)b.box('paint',st.d+j*7.58,q(wide+3.47),ground-.083,.11,.019,3.65,marks)
      for(let j=-5;j<=5;j++)b.box('paint',st.d+7*dir+j*.66,q(wide+3.53),ground-.073,6.32,.021,.357,marks)
      for(const d of [-31,-18,24,32])if(seed()>.3)vehicle(st.d+d,q(wide+1.48),s<0?0:PI,ground-.09)
      for(const k of [-1,1])b.box('base',st.d+k*65.4,q((wide+6.72)*.5),ground-.329,wide+6.79,.44,6.56,0x595959)
    }
    if(b.kit.has('Seoul foliage'))for(const t of [-35,-25,-15,17,27,36]){
      const d=st.d+dir*t,x=q(wide-2.65)
      b.box('base',d,x,ground+.06,2.39,.138,2.76,0x5e7250)
      const p=b.coord(d,x,ground)
      tree(b,p.x,p.y,p.z,3.57+seed()*1.81,seed,3.1)
    }
    for(const k of [-1,1]){
      b.box('base',st.d+k*55.46,q(-1.51),ground-.218,18.98,.44,30.81,0x696c6c)
      b.box('paint',st.d+k*55.46,q(1.27),ground+.01,.112,.016,28.35,marks)
      for(let i=0;i<=11;i++){
        const d=st.d+k*(41.3+i*2.57)
        b.box('paint',d,q(4),ground+.012,5.31,.019,.102,marks)
        if(i<11&&seed()>.31)vehicle(d+k*1.28,q(3.98),s*HALF)
      }
    }
  }
}

export function gyeonggangStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,a:number,z:number,f:number){
  const wells=apronHoles(aprons)
  const cut=sindun(b.course,st)
  if(cut)sindunStation(b,st,aprons,labels,a,z,f)
  else forecourt(b,st,labels,wells)
  if(st.siding==='inner'||st.side>0)stationDeck(b,st,wells)
  const mid=gapAt(b.course,st.d)/2,name=st.stop.name
  const r=Math.max(...aprons.map(p=>p.right))-mid+.28,samdong=name==='삼동',gwangju=name==='경기광주'
  if(!st.siding&&st.side<0&&!cut)undercroft(b,st,mid,r,a,z)
  if(samdong||gwangju){
    vault(b,st,mid,r)
    if(samdong)samdongHall(b,st,mid,r,labels,wells)
    else gwangjuHall(b,st,mid,r,labels,wells)
  }
  for(const {left,right,fence} of aprons){
    const center=(left+right)/2
    if(samdong){
      const bays=Math.ceil((z-a)/7.3)
      for(let i=0;i<bays;i++){
        const d=a+(i+.5)*(z-a)/bays
        if(Math.abs(d-st.d)>40)continue
        for(const s of [-1,1]){
          const x=center+s*1.67
          const h=7.94-3.25*((x-mid)/r)**2
          b.box('steel',d,x,(h+5.07)/2,.07,h-5.07,.081,steel)
        }
      }
    }
    for(const k of [-1,1]){
      const x=center+k*((right-left)*.5-.86)
      b.sweep('cement',a,z,[[x-.32,-1.34],[x-.24,-1.97],[x+.24,-1.97],[x+.32,-1.34]],0xa6a49a,1.7)
    }
    // Between a main track and its loop, fence does not tell the platforms apart.
    const side=(st.siding==='inner'?0:fence)||Math.sign(center-mid)||1
    for(const s of [-1,1]){
      const t=platformAccess(b.course,st)+s*13.1
      const signX=center-side*(fence?.33:2.1)
      b.box('paint',t,signX,f+2.76,2.73,.536,.11,0x1e3964)
      for(const k of [-1,1]){
        const other=side===1&&st.side<0
        const plate=labels.wayfinding?.[(other?2:0)+(side*k>0?1:0)]??labels.platform
        b.face(plate,t+k*.061,signX,f+2.76,2.68,.502,k<0?0:PI)
        b.box('steel',t,signX+k*.93,f+3.31,.045,1.15,.04,steel)
      }
    }
    const room=gullRoom(b.course,st)
    if(!fence&&room!==undefined)gullWaiting(b,gullRoomAt(b.course,st),center,f,0,room,2.5,7.2)
    if(!fence)continue
    const edge=fence<0?left:right
    if(samdong||gwangju){
      for(const s of [-1,1]){
        const d=s>0?z:a,end=st.d+s*vaultLength(name),u=Math.min(d,end),v=Math.max(d,end)
        b.sweep('glass',u,v,[[edge,1.25],[edge,5.07]],0x8fc3bf)
        for(const h of [1.67,2.86,4.03,4.99])
          b.sweep('steel',u,v,[[edge-.042,h],[edge+.042,h],[edge+.042,h+.065]],metal)
        for(let t=u;t<=v;t+=1.71)b.box('steel',t,edge,3.12,.111,3.91,.083,metal)
        b.box('glass',d,center,3.13,right-left,3.79,.082,0xafcbc1)
        for(let i=0;i<=4;i++)b.box('steel',d,left+i*(right-left)/4,3.06,.099,3.95,.102,metal)
      }
    }
    // Trains run past a glazed waiting room and platform lift. The facing
    // side of the lift has a pair of steel doors under the call panel.
    const d=st.d+b.course.dir*(samdong?-20:19),x=center+fence*(room===undefined?.77:1.6)
    // Clear green glass, but frosted at Icheon. Sejong has a green frame.
    const kh=b.course.line.code==='Kh',sejong=kh&&st.stop.code==='K419'
    liftShaft(b,d,x,fence,kh&&st.stop.code!=='K417',room===undefined?0x8fc0ae:0xb5d3cc,sejong?0xc98a83:porcelain,sejong?0x4f9a80:metal)
    b.box('steel',d,x-fence*1.19,2.36,.096,2.37,1.56,0x929897)
    b.box('rubber',d,x-fence*1.25,2.36,.03,2.37,.024,0x26292b)
    b.box('rubber',d+1.08,x-fence*1.21,2.34,.11,.31,.149,0x333739)
    b.box('base',d,x-fence*1.21,3.864,.046,.115,3.22,0x639e90)
    // Four dark slabs lie in front of the lift at Gyeonggi Gwangju
    // (photograph 19697). Only one platform is photographed.
    if(gwangju)for(let i=0;i<4;i++)
      b.box('granite',d-Math.sign(d-st.d)*3.8,center+(i-1.5)*.95,f+.004,.3,.016,1.9,0x5e5f61)
    if(room!==undefined){
      gullWaiting(b,gullRoomAt(b.course,st),center+fence*1.55,f,-fence,room,2.3,5.6)
      continue
    }
    const q=st.d+b.course.dir*(samdong?19:-20)
    const panel=samdong?platformDetails(b.course.line.code,st.stop.code,-fence*b.course.dir).tile:undefined
    b.box('base',q,x,4.12,2.58,.23,5.36,panel??porcelain)
    if(panel!==undefined){
      // The Samdong waiting room has a mint reveal, narrow panel joints
      // and a guard rail below each window. Keep the central opening clear.
      const front=x-fence*1.172
      b.box('paint',q,front,3.902,.082,.16,5.16,0x678f7d)
      for(const k of [-1,1]){
        const at=q+1.69*k
        b.box('base',q+2.49*k,x,3.89,2.46,.23,.145,panel)
        b.box('paint',q+2.49*k,x,3.729,2.39,.11,.123,0x678f7d)
        for(const u of [.84,2.48]){
          b.box('base',q+k*u,front,2.535,.152,2.817,.108,panel)
          b.pole('steel',q+k*u,front-fence*.24,1.314,.034,.385,metal)
        }
        b.box('steel',at,front-fence*.24,1.5,.063,.063,1.7,metal)
      }
      for(let i=-2;i<=2;i++)b.box('steel',q+i,front-fence*.122,4.12,.018,.228,.011,0x8f918a)
    }
    b.box('glass',q,x+fence*1.18,2.59,.051,2.87,5.11,0x8eb7b0)
    for(const s of [-1,1]){
      b.box('glass',q+2.51*s,x,2.59,2.39,2.87,.045,0x78afa6)
      b.box('glass',q+1.66*s,x-fence*1.14,2.59,.054,2.87,1.71,0x79aea6)
      for(const k of [-1,1])b.box('steel',q+s*2.52,x+k*1.18,2.59,.07,2.87,.084,metal)
    }
    for(const h of [1.21,1.37,3.95])b.box('steel',q,x+fence*1.18,h,.084,.067,5.08,metal)
  }
}

/** Lift tower of clear or frosted green glass in a steel frame. The panelled front
 * faces the nearer platform edge (photographs 677, 19697 and 19796). */
function liftShaft(b:Batch,d:number,x:number,fence:number,clear:boolean,frost:number,front:number,frame:number){
  const w=2.37,l=3.32,lo=1.12,hi=4.66,face=x-fence*w/2
  b.box('base',d,x,lo+.09,w,.18,l,0x55595b)
  const key=clear?'glass':'base',glass=clear?0x5f9a88:frost
  b.box('base',d,x,hi-.2,w,.4,l,porcelain)
  b.box('base',d,face+fence*.06,(lo+hi)/2,.12,hi-lo-.1,l-.1,front)
  for(const k of [-1,1]){
    for(const e of [-1,1])b.box('steel',d+k*(l/2-.06),x+e*(w/2-.06),(lo+hi)/2,.12,hi-lo,.12,frame)
    b.box(key,d+k*(l/2-.04),x,2.79,w-.24,2.98,.04,glass)
    b.box('steel',d+k*(l/2-.02),x,2.75,w-.2,.06,.05,frame)
  }
  const back=x+fence*(w/2-.04)
  b.box(key,d,back,2.79,.04,2.98,l-.24,glass)
  b.box('steel',d,back+fence*.02,2.75,.05,.06,l-.2,frame)
  b.box('steel',d,back+fence*.02,2.79,.05,2.98,.06,frame)
}

/** Samdong: a thick bowed arm springing from the round column to the roof. */
export function samdongArm(b:Batch,d:number,x:number,h:number,side:number,reach:number,color:number){
  const at=(t:number):[number,number]=>[x+side*(.2+(reach-.2)*(1-Math.cos(t*HALF))),h-1.75+1.62*Math.sin(t*HALF)]
  for(let i=0;i<5;i++){
    const [u,p]=at(i/5),[v,q]=at((i+1)/5)
    b.rod('paint',b.coord(d,u,p),b.coord(d,v,q),.1,color,.2)
  }
}
