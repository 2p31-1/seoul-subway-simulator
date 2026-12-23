import {platformDetails,type PlatformDetails} from './platform-details.ts'
import type {Course,Platform} from '../course.ts'
import {stationSurvey} from './station-survey.ts'
import {smoothstep} from '../lines.ts'
import {spacing} from '../seoul/track-spacing.ts'
import {stop as buffer} from './buffer-stop-model.ts'
import {support,supports} from './catenary.ts'
import {type Batch,HALF,PI} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {stationDoors} from './openStation.ts'
import type {signs} from './signs.ts'
import {junction} from './turnout.ts'

// Distances along the terminal increase towards the ticket hall. Datum is
// the formation centre on track 1, 100 m before OSM node 5902085994.
// Buffer nodes 2394400586, 2394400540 and 2394400539 project to +118.2,
// +182.5 and +182.6 m. The rebuilt track 2 boarding area is 80 m closer
// to the hall than stop node 5204562065 (NIB, youtube.com/watch?v=Xfu1MQ4NKJA).
const offset=64.3,throat=-197,clearance=118.2
const ice=0xe1e5e4,navy=0x164789,metal=0x788081
type Labels=ReturnType<typeof signs>
type Bench=(d:number,x:number,s:number)=>void
type Rails=(b:Batch,a:number,z:number,second:boolean,siding:number,axis:(d:number)=>number)=>void

function origin(c:Course,st:Platform){return st.d+(c.dir<0?offset:0)}
export function incheonStart(c:Course){
  if(c.line.code!=='K1')return
  const st=c.dir>0?c.stations.at(-1):c.stations[0]
  if(st?.stop.code==='161')return origin(c,st)+c.dir*throat
}
export function incheonGap(c:Course,st:Platform,d:number,base:number){
  const u=(d-origin(c,st))*c.dir
  return base+(2*st.edge+st.width!-base)*smoothstep(throat,-105,u)
}

/** The spur beside track 2 or 3, where it is drawn. */
export function incheonSpur(c:Course,d:number){
  const start=incheonStart(c)
  if(start===undefined||(d-start)*c.dir<0)return []
  const st=c.dir>0?c.stations.at(-1)!:c.stations[0]
  const main=c.dir>0?incheonGap(c,st,d,spacing(c,d)):0
  return [main+c.dir*4.32*smoothstep(throat,-99,(d-origin(c,st))*c.dir)]
}

// Local x is positive from track 1 to track 3. Reverse the whole plan,
// including the spur and concourse, when driving out of the station.
function layout(c:Course,st:Platform,gap:number){
  const dir=c.dir,zero=origin(c,st)
  const at=(u:number)=>zero+dir*u
  const x=(q:number)=>dir>0?q:gap-q
  const axes=[0,gap,gap+4.32]
  const centres=[0,offset,offset]
  const roads=axes.map((q,i)=>({x:x(q),centre:at(centres[i]),face:at(centres[i]+clearance)}))
  return {at,x,roads,zero}
}

export function incheonTrack(b:Batch,a:number,z:number,rails:Rails){
  const c=b.course,dir=c.dir,st=dir>0?c.stations.at(-1)!:c.stations[0]
  const {at,x,roads,zero}=layout(c,st,2*st.edge+st.width!)
  // Beyond the buffers there is a level pedestrian connection between
  // both platforms. Keep the overhead contact lines out of this area too.
  const lo=dir>0?a:Math.max(a,at(188)),hi=dir>0?Math.min(z,at(188)):z
  if(hi<=lo)return
  const gap=(d:number)=>incheonGap(c,st,d,spacing(c,d))
  const main=(d:number)=>dir>0?gap(d):0
  // Spur 317148744 diverges about 197 m before the datum. The pair of
  // crossovers to the remaining yard is outside this three-track model.
  const spur=(d:number)=>incheonSpur(c,d)[0]??main(d)
  const tracks=[(d:number)=>dir>0?0:gap(d),main,spur]
  for(const [i,{x:q,face}] of roads.entries()){
    const start=dir>0?a:Math.max(a,face-2.26)
    const end=dir>0?Math.min(z,face+2.26):z
    if(end>start)rails(b,start,end,i!==(dir>0?0:1),0,tracks[i])
    if(face>=a&&face<z)buffer(b,face,q,dir)
  }
  const toe=at(throat)
  if(toe>=a&&toe<z)junction(b,toe,at(-99),main,spur)
  const edges=[x(-4),x(25)].sort((l,r)=>l-r)
  b.sweep('stone',lo,hi,[[edges[0],-.53,.61],[edges[1],-.53,.61]],0xafa99c,1.7)
  supports(lo,hi,d=>{
    const u=(d-zero)*dir
    if(u>offset+clearance)return
    const axes=tracks.map(track=>track(d))
    if(u>clearance)axes.shift()
    const east=x(u>121?2.1:-2.82),west=x(24.5)
    support(b,d,axes,Math.min(east,west),Math.max(east,west))
  })
}

function panel(b:Batch,n:number){
  const key='incheon-plate-'+n
  if(!b.kit.has(key)){
    const tex=canvasMap(n?192:1024,192,(p,w,h)=>{
      p.fillStyle=n?'#163b72':'#e4e2d9'
      p.fillRect(0,0,w,h)
      p.fillStyle=n?'#fff':'#123869'
      p.textAlign='center'
      p.textBaseline='middle'
      p.font='700 '+(n?146:107)+'px "Noto Sans KR Variable",sans-serif'
      p.fillText(n?String(n):'인  천  역',w/2,n?h*.48:62)
      if(!n){
        p.font='600 42px "Inter Variable",sans-serif'
        p.fillText('Incheon Station',w/2,150)
      }
    })
    b.kit.sign(key,tex,.68)
  }
  b.ownSign(key)
  return key
}

// A shallow folded metal roof, with the suspended signs in the central
// aisle. Dimensions and the spacing of the trusses are visual estimates.
function canopy(b:Batch,a:number,z:number,m:number,w:number,f:number,labels:Labels,bench:Bench,third:boolean,detail:PlatformDetails){
  const dir=b.course.dir,round=detail.round===true,plinth=detail.baseHeight??.52
  const h=5.16,l=m-w/2,r=m+w/2
  b.sweep('base',a,z,[[l,h-.14],[l,h],[m,h+.42],[r,h],[r,h-.14]],ice)
  b.sweep('base',a,z,[[r,h-.14],[m,h+.25],[l,h-.14]],detail.ceiling??ice)
  for(const x of [l,r]){
    b.sweep('paint',a,z,[[x,h+.04],[x,h-.23]],navy)
    b.sweep('steel',a,z,[[x,h-.23],[x,h-.26]],metal)
  }
  for(let d=a+.8;d<z;d+=1.25){
    for(const s of [-1,1])b.rod('steel',b.coord(d,m,h+.436),b.coord(d,m+s*w*.5,h+.018),.017,0xabb4b7,.027)
  }
  for(const x of [m-w*.24,m+w*.24]){
    b.sweep('base',a,z,[[x-.095,h-.08],[x+.095,h-.08]],metal)
    for(let d=a+3;d<z-2;d+=5){
      b.box('steel',d,x,h-.19,.19,.086,2.62,metal)
      b.box('lamp',d,x,h-.25,.135,.042,2.54,0xfff9eb)
    }
  }
  // Fix the support grid to the Dongincheon end, even on a return run.
  for(let j=0,t=3;t<z-a-1;t+=10,j++){
    const d=dir>0?a+t:z-t
    if(round){
      b.pole('tile',d,m,(f+h)/2,.298,h-f,detail.postColor??ice)
      b.pole('base',d,m,f+plinth/2,.306,plinth,detail.base??0x373336)
    }else{
      b.box('paint',d,m,(f+h)/2,.24,h-f,.28,ice)
      b.box('cement',d,m,f+.26,.41,.52,.43,0xa8acac)
      b.box('paint',d,m,f+.62,.25,.2,.29,navy)
    }
    for(const s of [-1,1]){
      b.rod('base',b.coord(d,m,f+2.52),b.coord(d,m+s*w*.38,h-.055),.071,detail.beam??ice,.131)
      b.rod('steel',b.coord(d,m,h+.14),b.coord(d,m+s*w*.49,h-.09),.072,detail.beam??metal,.115)
      b.face(labels.pole,d,m+s*(round?.304:.125),f+1.62,.36,.49,s*HALF)
    }
    if(j%3===0){
      b.box('base',d+dir*3,m,f+2.47,.12,.69,3.22,0x555e64)
      for(const s of [-1,1])b.face(labels.nameFor(s===1),d+dir*3,m+s*.066,f+2.47,3.14,.65,s*HALF)
      for(const k of [-1,1])b.box('steel',d+dir*3+k,m,(f+2.81+h)/2,.04,h-f-2.81,.043,metal)
    }else if(!third&&j%3===1){
      b.box('rubber',d+dir*4,m,f+2.64,2.39,.71,.16,0x181e24)
      for(const s of [-1,1]){
        b.face(labels.led,d+dir*4-s*.083,m,f+2.64,2.29,.63,s>0?0:PI)
        b.box('steel',d+dir*4,m+s*.72,h-.45,.045,.94,.04,metal)
      }
    }else if(!third){
      for(const s of [-1,1])bench(d+dir*4,m-s*.39,s)
    }
  }
}

// Low street-facing buildings, OSM 1161626606 and 231020897. The exit
// is to the east of the island with a level path behind the first buffer.
function concourse(b:Batch,g:ReturnType<typeof layout>,f:number,labels:Labels){
  const {x,at}=g,dir=b.course.dir
  const face=dir>0?0:PI
  const tan=0xddd9cd,stone=0xb3ada0
  const building=(a:number,z:number,left:number,right:number,h:number)=>{
    const d=at((a+z)/2),m=x((left+right)/2),length=z-a,w=right-left
    b.box('base',d,m,f+h/2-.45,w,h+.9,length,tan)
    b.box('base',d,m,f+h+.08,w+.35,.28,length+.34,stone)
    b.box('paint',d,m,f+h+.27,w+.36,.11,length+.36,ice)
    b.box('cement',d,m,.17,w+.08,2.08,length+.08,0x797970)
    b.box('base',d,x(right+.06),f+3.4,.16,.14,length,stone)
    b.box('paint',d,x(right+.1),f+3.3,.11,.08,length,navy)
    for(let q=left+1.35;q<right-1;q+=2.3){
      if(q> -3.6&&a===133)continue
      b.box('steel',at(a-.067),x(q),f+4.34,1.72,1.66,.13,metal)
      for(const k of [-1,1])b.box('glass',at(a-.14),x(q+k*.4),f+4.34,.742,1.51,.05,0x506375)
    }
    for(let u=a+1.45;u<z-1;u+=2.5){
      b.box('base',at(u),x(right+.07),f+2.74,.17,5.48,.22,0xe7e2d6)
      b.box('rubber',at(u-1.23),x(right+.02),f+4.41,.04,1.6,1.9,0x454e52)
      for(const side of [-1,1])b.box('glass',at(u-1.23+side*.45),x(right+.058),f+4.4,.054,1.44,.83,0xb0ccd5)
      b.box('base',at(u-1.23),x(right+.2),f+3.21,.43,.083,2.29,ice)
      b.box('lamp',at(u-1.23),x(right+.24),f+3.158,.106,.031,1.32,0xfff6d5)
    }
  }
  building(94,133,-17,-3.5,5.75)
  building(133,191,-11,1.18,6.1)
  for(const u of [98,109,119]){
    b.box('steel',at(u),x(-3.39),f+1.66,.104,1.13,3.18,metal)
    for(let i=-1;i<=1;i++)b.box('glass',at(u+i),x(-3.32),f+1.66,.05,1.04,.95,0x658593)
    b.box('cement',at(u),x(-3.28),f+1.03,.44,.084,3.29,0xb4b4ad)
  }
  for(const u of [138,153,171,185]){
    b.box('steel',at(u),x(1.24),f+1.45,.163,2.9,4.33,metal)
    for(let j=0;j<4;j++){
      const d=at(u+1.5625-j*1.042)
      b.box('glass',d,x(1.341),f+1.52,.038,2.6,.965,0x88a3a9)
      b.box('paint',d,x(1.364),f+1.13,.016,.082,.965,navy)
    }
    b.face(labels.exit,at(u),x(1.363),f+2.56,2.46,.62,dir*HALF)
  }
  for(const u of [101,113,125]){
    b.box('base',at(u),x(-12.4),f+6.41,3.6,.64,3.8,metal)
    for(let i=-4;i<=4;i++)b.box('steel',at(u+i*.39),x(-12.4),f+6.751,3.2,.052,.119,0x343a3b)
  }
  for(let j=0;j<5;j++){
    const q=-2.98+j*.91
    b.box('rubber',at(132.94),x(q),f+1.41,.83,2.83,.09,0x26353d)
    b.box('glass',at(132.87),x(q),f+1.5,.734,2.46,.04,0x819da3)
    b.box('steel',at(132.84),x(q),f+1.05,.78,.068,.057,metal)
  }
  b.box('base',at(131.15),x(-.98),f+3.17,5.45,.24,3.84,stone)
  b.box('lamp',at(130),x(-.98),f+3.02,3.01,.047,.17,0xfff5e1)
  b.face(labels.exit,at(130.88),x(-.98),f+2.676,2.5,.621,face)
  const name=panel(b,0)
  b.face(name,at(93.91),x(-8),f+2.11,6.63,1.244,face)
  b.face(name,at(132.81),x(-1.1),f+4.61,4.5,.844,face)
  b.face(name,at(162),x(-11.06),f+4.52,8.2,1.54,-dir*HALF)
  for(const u of [145,162,179]){
    b.box('base',at(u),x(1.28),f+1.71,.15,2.14,3.45,metal)
    b.face(u===162?labels.map:labels.exit,at(u),x(1.37),f+1.71,3.31,u===162?1.94:.812,dir*HALF)
  }
  // Overhead monorail station at the end of the concourse, ways
  // 863219616/7. Model just the glazed envelope adjoining the forecourt.
  b.box('cement',at(204),x(6.5),7.39,9,15.83,12,0xb1b5b3)
  b.box('base',at(214.5),x(25),8.73,46,9.97,19,0x71838e)
  b.box('paint',at(214.5),x(25),13.88,46.46,.34,19.38,ice)
  for(let j=0;j<23;j++){
    const q=x(3+j*2)
    b.box('glass',at(204.96),q,9.67,1.89,5.92,.071,0x83a6b3)
    b.box('steel',at(204.88),q,9.71,.086,6.12,.084,metal)
    if(j%4===2)b.pole('cement',at(210),q,1.43,.51,5.32,0xbebfb9)
  }
}

export function incheonTerminal(b:Batch,st:Platform,labels:Labels,f:number,gap:number,leaves:[Batch,Batch],bench:Bench,steps:Batch){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const c=b.course,t=c.line.train,dir=c.dir,e=st.edge
  const g=layout(c,st,gap),{x,at,roads}=g
  const side=gap+4.32+e
  const slab=(u:number,v:number,l:number,r:number)=>{
    const a=Math.min(at(u),at(v)),z=Math.max(at(u),at(v))
    const left=Math.min(x(l),x(r)),right=Math.max(x(l),x(r))
    b.sweep('cement',a,z,[[left,-.56,.32],[left,f-.13,.64],[right,f-.13,.64],[right,-.56,.32]],0x9c9a91,1.5)
    b.sweep('paving-open',a,z,[[left,f-.15],[left,f],[right,f],[right,f-.15]],survey.floor??0xf4f4ee,2.1)
    for(const d of [a,z])b.box('cement',d,(left+right)/2,(f-.56)*.5,right-left,f+.56,.022,0xabab9e)
  }
  // Island ways 231020827 + 625094674 and side platform 625094675.
  slab(-105,196.3,e,gap-e)
  slab(-41,196.3,side,side+6.41)
  slab(191.7,196.3,gap-e,side)
  slab(121,133,-3.49,e)
  slab(133,191,1.18,e)
  // Tactile connecting route behind both buffer frames.
  const guide=(u:number,v:number,q:number)=>{
    b.sweep('ribs',Math.min(at(u),at(v)),Math.max(at(u),at(v)),[[x(q)-.15,f+.014],[x(q)+.15,f+.014]],0xffdb84,.3)
  }
  guide(87,194,4.06)
  guide(124,132,-1.04)
  guide(110,194,side+1.36)
  for(const [u,l,r] of [[124,-1.04,4.06],[194,4.06,side+1.36]]){
    b.box('ribs',at(u),x((l+r)/2),f+.014,r-l,.018,.304,0xffdb84)
    for(const q of [l,r])b.box('bumps',at(u),x(q),f+.025,.45,.012,.45,0xffdf85)
  }
  for(const [u,l,r] of [[-105,e,gap-e],[-41,side,side+6.41],[196.2,e,side+6.41]]){
    const count=Math.ceil((r-l)/1.7)
    for(let i=0;i<=count;i++)b.pole('steel',at(u),x(l+(r-l)*i/count),f+.64,.034,1.28,metal)
    for(const h of [.34,.72,1.26])b.box('steel',at(u),x((l+r)/2),f+h,r-l,.055,.058,metal)
  }
  for(const [i,road] of roads.entries()){
    const s=(i===1?-1:1)*dir
    const edge=road.x+s*e,half=c.halfTrain
    const a=road.centre-half-4.5,z=road.centre+half+4.5
    const positions:number[]=[],active=st.platform===String(i+1)
    for(let j=0;j<t.count;j++){
      const centre=road.centre+half-(j+.5)*t.length
      for(const dz of t.doors){
        const d=centre-dz
        positions.push(d)
        if(!active)continue
        const sill=c.bodyEdge(centre,dz,1)
        if(e-sill>.112){
          steps.box('steel',d,sill+.745,f-.014,t.doorWidth+.14,.035,.46,0xb7b6af,HALF)
          steps.box('paint',d,sill+.541,f+.007,t.doorWidth+.136,.012,.044,0xf8bb43,HALF)
        }
      }
    }
    // Silver gates and blue trim, youtube.com/watch?v=204wq0NDGyU.
    // Track 3 is a stabling road. Its gates stay closed.
    stationDoors(b,labels,positions.sort((u,v)=>u-v),edge,s,f,Math.max(1.96,t.doorWidth+.44),navy,a,z,active?leaves:undefined)
    const strip=edge+s*.73
    b.sweep('bumps',a,z,[[strip-.147,f+.015],[strip+.147,f+.015]],0xffffff,.295)
    b.sweep('paint',a,z,[[edge+s*.35-.021,f+.009],[edge+s*.35+.021,f+.009]],0xf4d97c)
    const key=panel(b,i+1)
    for(const v of [-95,-49,0,49,95]){
      const d=road.centre+v,q=edge+s*.36
      b.box('base',d,q,f+2.58,.08,.57,.58,ice)
      b.face(key,d,q-s*.046,f+2.58,.54,.54,-s*HALF)
    }
    for(const j of [-1,1]){
      const start=road.centre+j*(half+4.5)
      const end=j===dir?road.face+j*2.82:at(i===2?-41:-105)
      const count=Math.ceil(Math.abs(end-start)/2.22),q=edge+s*.19
      for(let k=0;k<=count;k++)b.pole('steel',start+(end-start)*k/count,q,f+.64,.03,1.28,metal)
      for(const h of [.3,.68,1.24])b.pipe('steel',start,end,q,f+h,.03,metal)
    }
    const d=road.face+dir*2.57
    if(i!==1){
      const centre=i===0?x(-.86):x(gap+2.16)
      const span=i===0?e+2.78:side-(gap-e)
      for(let k=-2;k<=2;k++)b.pole('steel',d,centre+span*k/4,f*.46,.05,f+2.06,metal)
      for(const h of [f+.44,f+.84,f+1.05])b.box('steel',d,centre,h,span,.058,.08,metal)
    }
  }
  const roof=(u:number,v:number,q:number,w:number,third:boolean)=>
    canopy(b,Math.min(at(u),at(v)),Math.max(at(u),at(v)),x(q),w,f,labels,bench,third,
      third?{}:platformDetails(c.line.code,st.stop.code,0))
  roof(-29,192,gap/2,gap-e*2+.5,false)
  roof(143,192,side+3.1,5.98,true)
  const fence=x(side+6.22)
  for(let u=-40;u<196;u+=3)b.pole('steel',at(u),fence,f+.69,.036,1.38,metal)
  for(const y of [.35,.77,1.36])for(let u=-40;u<196;u+=6)b.pipe('steel',at(u),at(Math.min(196,u+6)),fence,f+y,.033,metal)
  for(let u=-32;u<=130;u+=18){
    const q=x(side+5)
    b.pole('steel',at(u),q,f+2.37,.071,4.74,metal)
    b.box('steel',at(u),q-dir*.64,f+4.7,1.34,.077,.11,metal)
    b.box('lamp',at(u),q-dir*1.08,f+4.61,.68,.12,.28,0xffedcd)
  }
  concourse(b,g,f,labels)
}
