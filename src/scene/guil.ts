import {platformDetails} from './platform-details.ts'
import * as T from 'three'
import type {Course,Platform} from '../course.ts'
import {stationSurvey} from './station-survey.ts'
import {smoothstep} from '../lines.ts'
import {Batch,HALF,random} from './geometry.ts'
import type {signs} from './signs.ts'
import {gapAt,sidingAt} from './way.ts'
import {stationDoors} from './openStation.ts'
import {canvasMap} from './materials.ts'

// OSM ways 311725617, 311725621, 311725620, 311725670, south to north.
// Indices 0..3 correspond to platforms 4..1, independently of direction.
// The Incheon local crosses over the express pair on the Guro approach.
const centres=[0,5.1,15.6,20.4]
const approach=[0,-7.5,-2.5,9.4]
const index=(c:Course,st:Platform)=>st.side===1?(c.dir===1?1:2):(c.dir===1?0:3)
export function guilLimits(c:Course){
  if(c.line.code!=='K1')return
  const st=c.stations.find(p=>p.stop.code==='142'),guro=c.stations.find(p=>p.stop.code==='141')
  if(!st||!guro)return
  const entry=guro.d+c.dir*1100,exit=st.d+c.dir*855
  return {a:Math.min(entry,exit),b:Math.max(entry,exit),st,entry,active:index(c,st)}
}
type Guil=NonNullable<ReturnType<typeof guilLimits>>

export function guilAxis(c:Course,g:Guil,d:number,i:number){
  const t=(d-g.st.d)*c.dir
  const fade=smoothstep(105,Math.abs(g.st.d-g.entry),-t)
  const level=8.8*(1-smoothstep(500,855,t))
  const centre=(j:number)=>centres[j]+fade*(approach[j]-centres[j])
  let x=c.dir*(centre(i)-centre(g.active))
  if(t>160){
    const gap=gapAt(c,d),s=sidingAt(c,d)
    const other=c.dir===1?i:3-i
    const target=g.active===0||g.active===3?[0,s,gap-s,gap]:[s,0,gap,gap-s]
    x+=(target[other]-x)*smoothstep(160,705,t)
  }
  return {x,y:((i===0?1:0)-(g.active===0?1:0))*level}
}

// Orient a rectangular cross-section to both the grade and the local
// tangent. The other three roads can have a different grade from the cab.
const beamShape=new T.BoxGeometry()
function beam(b:Batch,key:string,a:T.Vector3,z:T.Vector3,width:number,height:number,color:number){
  const axis=z.clone().sub(a),length=axis.length()
  axis.normalize()
  const across=new T.Vector3(axis.z,0,-axis.x).normalize()
  const basis=new T.Matrix4().makeBasis(across,new T.Vector3().crossVectors(axis,across),axis)
  basis.scale(new T.Vector3(width,height,length+.02)).setPosition(a.clone().lerp(z,.5))
  b.add(beamShape,key,basis,color)
}

export function guilTrack(b:Batch,a:number,z:number,g:Guil){
  const c=b.course,n=Math.ceil((z-a)/5)
  for(let i=0;i<4;i++){
    const at=(d:number,x:number,y:number)=>{
      const q=guilAxis(c,g,d,i)
      return b.coord(d,q.x+x,q.y+y)
    }
    const elevated=i===0
    for(let j=0;j<n;j++){
      const s=a+(z-a)*j/n,t=a+(z-a)*(j+1)/n
      const slab=(key:string,x:number,y:number,w:number,h:number,color:number)=>
        beam(b,key,at(s,x,y),at(t,x,y),w,h,color)
      slab('cement',0,-.85,4.08,1.02,0x92918e)
      slab('paint',0,-1.56,3.6,.47,elevated?0x729394:0x6d7379)
      if(i===g.active)continue
      slab('stone',0,-.37,3.38,.19,0x817971)
      for(const side of [-1,1]){
        const x=side*(c.line.train.gauge+.067)*.5
        slab('grime',x,-.095,.079,.135,0x6c4531)
        slab('chrome',x,-.02,.067,.04,0xdadada)
      }
      for(const y of [5.2,6.02])slab('steel',0,y,.024,.028,0x57585a)
    }
    if(i===0||i===3){
      const x=(d:number)=>guilAxis(c,g,d,i).x+c.dir*(i===0?-2.03:2.03)
      const y=(d:number)=>guilAxis(c,g,d,i).y
      for(const sign of [-1,1]){
        const s=Math.max(a,g.st.d+(sign>0?g.st.half:-Infinity))
        const t=Math.min(z,g.st.d+(sign<0?-g.st.half:Infinity))
        if(t<=s)continue
        const upperWall=i===0&&(s-g.st.d)*c.dir<0
        const offset=(d:number,h:number)=>b.coord(d,x(d),y(d)+h)
        const steps=Math.ceil((t-s)/4)
        for(let k=0;k<steps;k++){
          const p=s+(t-s)*k/steps,r=s+(t-s)*(k+1)/steps
          beam(b,'cement',offset(p,-.45),offset(r,-.45),.19,1.26,0xb1afa5)
          beam(b,'steel',offset(p,1.16),offset(r,1.16),.073,.066,0xa3b3b1)
          if(!upperWall)beam(b,'paint',offset(p,.63),offset(r,.63),.096,1.01,0x7da29b)
          for(let m=0;m<(upperWall?8:2);m++){
            const u=p+(r-p)*m/(upperWall?8:2)
            b.box('steel',u,x(u),y(u)+.64,.046,1.11,.053,0x91a197)
          }
        }
      }
    }
    if(i!==g.active)for(let d=Math.ceil(a/.625)*.625;d<z;d+=.625){
      const q=guilAxis(c,g,d,i)
      b.box('sleeper',d,q.x,q.y-.21,2.45,.126,.236,0x998f80)
    }
  }
  // East abutment, Kakao Roadview 1212851820 (2026-07). Chamfered
  // openings face the highway on the south side. Span the crossing
  // wherever an express track is too close for another column.
  for(let d=g.st.d+Math.ceil((a-g.st.d)/8)*8;d<z;d+=8){
    const t=(d-g.st.d)*c.dir
    if(t> -112)continue
    const top=guilAxis(c,g,d,0)
    const loc=top.x-1.42*c.dir
    if([1,2,3].some(i=>Math.abs(guilAxis(c,g,d,i).x-loc)<3.45))continue
    b.box('cement',d,loc,top.y-9.21,1.91,1.59,8.45,0xadaba4)
    b.box('cement',d,loc,top.y-4.92,1.21,7.42,2.03,0xc1b59e)
    for(const sign of [-1,1])b.box('cement',d+sign*1.1,loc,top.y-1.74,1.21,1.64,1.64,0xc1b59e,0,Math.PI/4)
  }
  // Columns on the upper road straddle the express crossover. Never put
  // a pier under the upper centre line while a lower track passes below.
  for(let d=g.st.d+Math.ceil((a-g.st.d-15)/30)*30+15;d<z;d+=30){
    const t=(d-g.st.d)*c.dir
    const tracks=[0,1,2,3].map(i=>guilAxis(c,g,d,i))
    const lower=tracks[1].y,upper=tracks[0].y
    const bed=(Math.abs(t)<118?6.2:Math.min(c.surfaceLevel(d)-1,c.frame(d).y+lower-3.5))-c.frame(d).y
    const pier=(x:number,y:number,w:number)=>{
      const h=y-1.92-bed
      if(h<=0)return
      b.box('cement',d,x,y-2.1,w+.95,.74,2.46,0xb4b2a8)
      b.box('column',d,x,bed+h/2,w,h,1.7,0xa9a9a0)
      if(Math.abs(t)<118)b.box('cement',d,x,bed+2.96,w+.75,1.15,2.43,0x6c706b)
    }
    for(const q of tracks.slice(1))pier(q.x,lower,1.91)
    if(Math.abs(t)<=105){
      for(const [i,drift] of [[0,-4.05],[1,5.25],[3,4.05]]){
        const q=tracks[i],x=q.x+drift*c.dir
        pier(x,q.y,1.58)
        b.box('cement',d,x,q.y-1.16,5.65,1.29,1.72,0xaba9a1)
      }
    }
    const suspended=upper-lower>7
    if(suspended&&t< -105){
      const lo=Math.min(...tracks.map(q=>q.x))-3.85,hi=Math.max(...tracks.map(q=>q.x))+3.85
      for(const x of [lo,hi])pier(x,upper,1.36)
      b.box('cement',d,(lo+hi)/2,upper-2.04,hi-lo+.9,.71,1.88,0xb3b1a9)
    }else pier(tracks[0].x,upper,1.82)
    for(const [i,q] of tracks.entries()){
      const sign=i===0||i===1?-c.dir:c.dir
      const near=Math.abs(t)<=105
      if(i===1||i===2){
        const x=(tracks[1].x+tracks[2].x)/2
        if(i===1)b.pole('steel',d,x,lower+3.56,.14,7.24,0x5f7278)
        b.box('steel',d,(q.x+x)/2,lower+6.33,Math.abs(q.x-x)+.24,.12,.17,0x53646a)
      }else{
        const x=q.x+sign*(near?4.13:2.46)
        b.pole('steel',d,x,q.y+3.46,.14,7.16,0x65757a)
        b.box('steel',d,(q.x+x)/2,q.y+6.4,Math.abs(q.x-x)+.3,.12,.15,0x6c7777)
        b.rod('steel',b.coord(d,x,q.y+5.1),b.coord(d,q.x+sign*.64,q.y+6.36),.056,0x6d7c80)
      }
      b.pole('steel',d,q.x,q.y+5.77,.036,1.18,0x535553)
    }
  }
}

// WorldCover 16 m water cells either side of the bridge.
export const anyangX=(z:number)=>-9579+Math.max(0,7540-z)*.36+Math.max(0,z-7750)*.23

// The land-cover mask records the station footprint across the stream.
// Match the cut in SeoulLand and carry both towpaths under the bridge.
const channel:T.BufferGeometry[]=[]
function anyangcheon(b:Batch){
  const matrix=new T.Matrix4()
  let index=0
  function ribbon(side:number,profile:number[][],key:string,color:number){
    let geo=channel[index++]
    if(!geo){
      const pos:number[]=[],uv:number[]=[],tri:number[]=[]
      const seed=random(142+side),n=profile.length
      for(let j=0;j<=150;j++){
        const z=7450+j*4,x=anyangX(z)
        const r=.86*Math.sin(z*.15)+.88*Math.sin(z*.05)+seed()*.41
        for(let i=0;i<n;i++){
          const [u,h,drift=0]=profile[i],k=j*n+i
          pos.push(x+side*(u+r*drift),h,z)
          uv.push(u/3,z/3)
          if(i>0&&j>0){
            if(side>0)tri.push(k-n-1,k-1,k,k-n-1,k,k-n)
            else tri.push(k-n-1,k,k-1,k-n-1,k-n,k)
          }
        }
      }
      geo=channel[index-1]=new T.BufferGeometry()
      geo.setAttribute('position',new T.Float32BufferAttribute(pos,3))
      geo.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
      geo.setIndex(tri)
      geo.computeVertexNormals()
    }
    b.add(geo,key,matrix,color)
  }
  ribbon(1,[[-36,9.33],[36,9.33]],'paint',0x466373)
  for(const side of [-1,1]){
    ribbon(side,[[30,9.1,1],[33,9.68,1],[35,9.84,.7],[39,10],[46,10],[67,7.4]],'stone',0x8baa67)
    ribbon(side,[[39,10.03],[43.4,10.03]],'rubber',0x758682)
    for(const u of [39.1,43.2])ribbon(side,[[u,10.05],[u+.12,10.05]],'paint',0xd2ccba)
  }
}

// Western glass footbridge, connecting the end of all three platforms.
function westExit(b:Batch,g:Guil,f:number){
  const dir=b.course.dir,d=g.st.d+dir*95
  const origin=guilAxis(b.course,g,g.st.d,0)
  const x=(u:number)=>origin.x+u*dir
  const floor=origin.y+7.9
  const white=0xe0dfd9,frame=0x929fa4
  b.box('cement',d,x(10.5),floor-.31,34.4,.62,6.4,white)
  b.box('paint',d,x(10.5),floor+3.47,35.2,.33,7,white)
  for(const side of [-1,1]){
    const u=d+3.08*side
    b.box('paint',u,x(10.5),floor+.54,34.4,1.08,.23,white)
    b.box('glass',u,x(10.5),floor+2.19,34.4,2.22,.19,0xb4d7df)
    b.box('paint',u,x(10.5),floor+.95,34.4,.26,.32,0x285187)
    b.box('steel',u,x(10.5),floor+2.84,34.4,.092,.25,frame)
    for(let j=0;j<25;j++){
      const post=-6.55+j*1.42
      b.box('steel',u,x(post),floor+2.2,.09,2.35,.24,frame)
      // One pair of diagonal braces per four glazing bays, outside the glass.
      if(j%4===2)for(const k of [-1,1]){
        b.box('steel',u+side*.17,x(post+k*1.42),floor+2.19,
          Math.hypot(2.84,2.22),.15,.12,white,0,0,k*dir*Math.atan2(2.22,2.84))
      }
    }
  }
  for(const [u,h] of [[-4.62,0],[10.35,-8.8],[24.9,-8.8]]){
    const y=origin.y+f+h,height=floor-y
    b.box('base',d,x(u),y+height/2,2.73,height,4.33,white)
    for(const s of [-1,1]){
      b.box('paint',d+2.19*s,x(u),y+height/2,2.42,height,.11,0x729098)
      for(const k of [-1,1])b.box('steel',d+2.23*s,x(u+k*1.16),y+height/2,.11,height,.11,frame)
      for(let j=0;j<height;j+=1.3)b.box('steel',d+2.23*s,x(u),y+j,2.43,.065,.13,frame)
    }
    b.box('paint',d,x(u),floor+3.83,3.78,.63,4.84,white)
  }
}

function placard(b:Batch,n:number){
  const key='Guil platform '+n
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(768,160,(p,w,h)=>{
    p.fillStyle='#143878';p.fillRect(0,0,w,h)
    p.fillStyle='#f9f8f2';p.fillRect(12,14,118,132)
    p.fillStyle='#142d5c';p.textAlign='center';p.font='bold 103px sans-serif';p.fillText(String(n),71,119)
    const text=['','구로 · 서울역 방면','구로 · 용산 방면','부평 · 동인천 방면','개봉 · 인천 방면']
    p.fillStyle='white';p.font='bold 51px sans-serif';p.fillText(text[n],448,77)
    p.fillStyle=n===2||n===3?'#ffdc77':'#d9e8ff';p.font='bold 28px sans-serif'
    p.fillText(n===2||n===3?'급행 통과선  ·  Express bypass':n===4?'Gaebong  ·  Incheon':'Guro  ·  Seoul Station',448,129)
  }))
  b.ownSign(key)
  return key
}

// 16R3CetB4Sg, 00:12, 00:37 and 05:18. The outer faces have screen
// doors. The middle island has open steel barriers with boarding gaps.
export function guilStation(b:Batch,st:Platform,labels:ReturnType<typeof signs>,f:number){
  const detail=platformDetails(b.course.line.code,st.stop.code,0)
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const c=b.course,g=guilLimits(c)
  if(!g)return
  anyangcheon(b)
  westExit(b,g,f)
  const a=st.d-st.half,z=st.d+st.half
  const train=c.line.train
  const positions=Array.from({length:train.count},(_,j)=>train.doors.map(d=>st.d+c.halfTrain-(j+.5)*train.length-d)).flat().sort((x,y)=>x-y)
  for(const i of [0,1,3]){
    // The upper deck has its own outer cladding. Inside it shares the mint
    // steel and the blue deck of the lower one (Commons: Korail_guil_station_platform_2nd_floor.jpg).
    const upper=i===0
    const lower:typeof survey=upper?{floor:0xcdc9c0,beam:0x8fa8a1,postColor:0x86aaa3}:survey
    // Blue sheets cover all three platforms: the island under its two-way name
    // board, platform 1 and the upper deck were each photographed.
    const lining=platformDetails(c.line.code,st.stop.code,-1)
    const q=guilAxis(c,g,st.d,i)
    const s=i===0?-c.dir:c.dir
    const edge=i===g.active?st.edge:1.69
    const width=i===1?centres[2]-centres[1]-edge-(g.active===2?st.edge:1.69):4.75
    const near=q.x+s*edge,centre=near+s*width/2,y=f+q.y
    const l=centre-width/2,r=centre+width/2
    b.sweep('cement',a,z,[[l,q.y-.6],[l,y-.12],[r,y-.12],[r,q.y-.6],[l,q.y-.6]],0xaaa598)
    b.sweep('granite',a,z,[[l,y-.13],[l,y],[r,y],[r,y-.13]],lower.floor??0xdad8ce)
    for(const side of i===1?[-1,1]:[-s]){
      const x=centre+side*(width/2-.63)
      b.sweep('bumps',a,z,[[x-.155,y+.012],[x+.155,y+.012]],0xffffff,.31)
      // End posts follow their own platform elevation, even when the
      // player is on the opposite level.
      const pole=x+side*.27
      for(const d of [a+.5,z-.5]){
        b.pole('base',d,pole,y+1.32,.054,2.62,0x777875)
        for(let j=0;j<5;j++)b.pole('paint',d,pole,y+.5+j*.34,.061,.16,0xffb535)
      }
    }
    if(i!==1&&g.active!==i){
      stationDoors(b,labels,positions,near,s,y,Math.max(1.96,train.doorWidth+.44),0x285187,a,z)
    }
    const island=i===1,back=centre+s*width/2,roof=y+4.03
    const accent=upper?0x86aaa3:island?0x3b65a6:0x65b3bb
    const outer=upper?0xc3c9cd:lower.fascia??0xabb2c2
    const boards=(island?[3,2]:[4-i]).map(n=>placard(b,n))
    const edgeRoof=width/2+.32
    b.sweep('paint',a,z,[[centre-edgeRoof,roof-.19],[centre,roof+.17],[centre+edgeRoof,roof-.19]],lining.ceiling??outer)
    b.sweep('paint',a,z,[[centre+edgeRoof,roof-.19],[centre+edgeRoof,roof],[centre,roof+.36],
      [centre-edgeRoof,roof],[centre-edgeRoof,roof-.19]],outer)
    // Return the coloured fascia across the ends, below a pale pitched cap.
    for(const d of [a,z]){
      b.box('paint',d,centre,roof-.29,edgeRoof*2,.2,.18,accent)
      for(const k of [-1,1]){
        b.box('paint',d,centre+k*edgeRoof/2,roof+.08,
          Math.hypot(edgeRoof,.36),.26,.14,0xe4e1d4,0,0,-k*Math.atan2(.36,edgeRoof))
      }
    }
    for(const sign of [-1,1]){
      const x=centre+sign*edgeRoof
      b.sweep('paint',a,z,[[x,roof-.39],[x,roof+.025],[x+.05,roof+.025],[x+.05,roof-.39]],upper?0xc6ccd0:accent)
      // The orange line along the eaves of the upper roof.
      if(upper)b.sweep('paint',a,z,[[x-.01,roof-.39],[x-.01,roof-.29],[x+.06,roof-.29],[x+.06,roof-.39]],0xc9673f)
      if(island){
        const edge=centre+sign*(width/2-.41)
        // Guro short workings use the island. Centre each fixed railing
        // between doors, including the wider gap across the car ends.
        for(let j=0;j<=positions.length;j++){
          const d=j===0?positions[0]-3:j===positions.length?positions[j-1]+3:(positions[j-1]+positions[j])/2
          for(const h of [.13,1.06])b.box('steel',d,edge,y+h,.049,.055,2.42,0xb2b5ae)
          for(let k=-4;k<=4;k++)b.box('steel',d+k*.295,edge,y+.54,.034,1.05,.037,0xa6aca9)
          if(j%4===0)b.box('paint',d,edge,y+.49,.045,.64,2.29,0x466cad)
        }
      }
    }
    if(!island){
      b.sweep('tile',a,z,[[back,q.y-.72],[back,y+1.03],[back+s*.14,y+1.03],[back+s*.14,q.y-.72]],lower.tile??0xd4d1c6,2)
      for(const [h,w] of [[q.y-.13,.17],[y+.77,.27],[y+3.12,.11]]){
        b.sweep('paint',a,z,[[back+s*.15,h],[back+s*.15,h+w]],accent)
      }
      b.sweep('glass',a,z,[[back,y+1],[back,y+3.68]],0x83a8b1)
      b.sweep('paint',a,z,[[back,y+3.04],[back,y+4.04]],0xe4e1d4)
      for(let u=a;u<z;u+=1.56)b.box('steel',u,back,y+2,.09,2.12,.062,upper?0x86aaa3:0x777e80)
      for(const h of [1.03,2.88,3.61])b.sweep('steel',a,z,[[back-s*.04,y+h],[back-s*.04,y+h+.067]],0x90999b)
      for(const offset of [-64,0,64]){
        const d=st.d+offset
        b.box('paint',d,back,y+2.4,.31,1.17,7.36,0xd7ddd8)
        b.face(labels.exterior,d,back+s*.17,y+2.4,7.1,.88,s*HALF)
        b.face(labels.nameFor(i!==g.active),d,back-s*.17,y+2.4,5.03,.94,-s*HALF)
      }
    }
    for(let j=0;j<34;j++){
      const d=a+(j+.5)*(z-a)/34
      const col=island?centre:back-s*.19
      b.box('paint',d,col,y+1.95,.24,4.02,.27,lower.postColor??(island?0x8c989b:accent))
      b.box('steel',d,centre,roof-.31,width+.36,.21,.17,lining.beam??lower.beam??0x858b87)
      if(!island)b.rod('steel',b.coord(d,col,roof-1.56),b.coord(d,centre,roof-.31),.071,lining.beam??lower.beam??0xabc1be,.12)
      for(const sign of island?[-1,1]:[-s]){
        const x=centre+sign*(width/2-1.28)
        b.box('base',d,x,roof-.48,.26,.094,2.96,0x96978e)
        b.box('strip',d,x,roof-.54,.18,.035,2.87,0xfff3d2)
        if(j%7===2){
          const board=boards[island&&sign===c.dir?1:0]
          const at=x-sign*.51
          b.box('paint',d,at,y+2.98,2.6,.64,.135,0x303f59)
          for(const k of [-1,1])b.face(board,d+k*.075,at,y+2.98,2.52,.54,k<0?0:Math.PI)
        }
      }
      // Four individual green seats behind a column on the lower island.
      // Centre the row between structural bays, facing the windowed side.
      const bay=c.dir>0?j:33-j
      if(bay%5===3&&bay<33){
        if(island&&detail.bench!==undefined){
          const at=d+c.dir*(z-a)/68,x=centre+c.dir*.44
          b.box('steel',at,x,y+.366,.188,.09,1.97,0x757f81)
          for(const k of [-.8,.8])b.box('steel',at+k,x,y+.169,.23,.336,.068,0x757f81)
          for(const k of [-.75,-.25,.25,.75]){
            b.box('paint',at+k,x,y+.433,.444,.063,.453,detail.bench)
            b.box('paint',at+k,x-c.dir*.211,y+.628,.067,.415,.453,detail.bench,0,0,c.dir*.146)
          }
          continue
        }
        b.box('paint',d,col-(island?0:s*.53),y+.46,.52,.11,2.54,0x4779a7)
        for(const k of [-.91,.91])b.box('steel',d+k,col-(island?0:s*.53),y+.24,.26,.43,.12,0x777e7e)
      }
    }
  }
}
