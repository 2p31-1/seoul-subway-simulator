import {PlaneGeometry} from 'three'
import type {Platform} from '../course.ts'
import {clamp,smoothstep} from '../lines.ts'
import {HALF,PI,Batch,tint} from './geometry.ts'
import type {Apron} from './openStation.ts'
import {stationSurvey} from './station-survey.ts'
import type {signs} from './signs.ts'
import {carCentres} from './spare-cars.ts'

type Signs=ReturnType<typeof signs>

// Line 9 phase 1, drawing A-501 (KONEPS 20240909598, file 15, p.21).
// The dimension strings give a 165 m platform and a 27.8 m station box.
// Track offsets and stair positions are scaled from the B2 drawing.
const pair=9.45,centreGap=4.6
const steel=0xb8b9b4,slate=0x37424b,glass=0x829daa,coal=0x192229
const islandHalf=(st:Platform)=>st.siding==='inner'?centreGap/2:pair+centreGap/2
const flare=(st:Platform,d:number)=>1-smoothstep(82.5,192.5,Math.abs(d-st.d))

export function gayangSiding(st:Platform,d:number,base:number){
  return (st.siding==='inner'?-1:1)*(base+(pair-4.15)*flare(st,d))
}
export function gayangGap(st:Platform,d:number,base:number,siding:number){
  return base+(centreGap-base)*flare(st,d)+2*Math.max(0,siding)
}
export function gayangAprons(st:Platform,gap:number,siding:number):Apron[]{
  const left=Math.min(0,siding)+st.edge,right=Math.max(0,siding)-st.edge
  return [{left,right,fence:0},{left:gap-right,right:gap-left,fence:0}]
}

// Door leaves use their instance's Z axis for sliding. Rotate the plane
// geometry instead, so the lettering travels with the leaf on either side.
const bands=[new PlaneGeometry().rotateY(-HALF),new PlaneGeometry().rotateY(HALF)]
const passing=new WeakMap<Batch,{arrival:number;departure:number;leaves:[Batch,Batch];distance:number}>()

// Same arrival, departure and two-second stroke as Traffic.overtake.
export function updateGayang(b:Batch,elapsed:number){
  const train=passing.get(b)
  if(!train)return
  const open=clamp(Math.min(elapsed-train.arrival,train.departure-elapsed)/2,0,1)
  train.leaves[0].slide(-open*train.distance)
  train.leaves[1].slide(open*train.distance)
}

// 2025-05-08 express/local header photographs and 2025-07-02 platform
// photograph on Wikimedia Commons. The red strips identify express doors.
// Use each physical face to select its direction, independent of the train.
export function gayangDoors(b:Batch,labels:Signs,positions:number[],edge:number,s:number,f:number,
  width:number,a:number,z:number,leaves?:[Batch,Batch],spare=false){
  const st=b.course.nearest((a+z)/2),mid=islandHalf(st)
  const remote=edge>mid,fast=Math.abs(edge-mid)<pair*.5
  const timetable=b.course.track.service,call=timetable?.times[st.i]
  const arrival=call?.[3],departure=call?.[5]
  const timed=!spare&&fast&&!remote&&!leaves&&timetable&&arrival&&departure&&departure>arrival
  if(timed){
    leaves=[new Batch(b.course,b.kit,'Gayang express A'),new Batch(b.course,b.kit,'Gayang express B')]
    passing.set(b,{arrival:arrival-timetable.start,departure:departure-timetable.start,
      leaves,distance:Math.max(.93,b.course.line.train.doorWidth*.5+.17)})
  }
  const band=fast?0xbb1829:0x53687c
  const text=fast?labels.nineExpressBand:labels.nineLocalBand
  const header=labels[`nine${remote?'Far':''}${fast?'Express':'Local'}Header`]??(remote?labels.farHeader:labels.header)
  const x=edge+s*.165,top=f+2.2
  b.sweep('base',a,z,[[x-s*.11,top],[x-s*.11,top+.55],[x+s*.11,top+.55],[x+s*.11,top]],0x4d5459)
  b.sweep('rubber',a,z,[[x+s*.115,top+.54],[x+s*.115,f+3.14]],coal)
  for(let j=0;j<8;j++){
    const y=top+.56+j*.046
    b.sweep('base',a,z,[[x+s*.122,y],[x+s*.122,y+.012]],slate)
  }
  const fixed=(lo:number,hi:number)=>{
    const n=Math.ceil((hi-lo)/1.48)
    if(n<1)return
    const pitch=(hi-lo)/n
    for(let i=0;i<n;i++){
      const d=lo+(i+.5)*pitch
      b.box('glass',d,x,f+1.1,.036,2.13,pitch-.045,glass)
      b.box('steel',d-pitch/2,x,f+1.1,.12,2.2,.063,steel)
      b.box('base',d,x,f+.074,.114,.146,pitch,slate)
      b.box('paint',d,x,f+1.036,.049,.032,pitch-.05,band)
    }
  }
  let cursor=a
  positions.forEach((d,i)=>{
    fixed(cursor,d-width/2)
    cursor=d+width/2
    for(const side of [-1,1]){
      const leaf=leaves?.[side<0?0:1]??b
      const p=d+side*width/4,q=x+s*.067,len=width/2-.012
      leaf.box('glass',p,q,f+1.12,.031,2.08,len,glass)
      for(const end of [-1,1])leaf.box('base',p+end*(len/2-.014),q,f+1.1,.063,2.2,.029,slate)
      leaf.box('base',p,q,f+.071,.093,.142,len,slate)
      leaf.box('base',p,q,top-.038,.075,.076,len,slate)
      leaf.box('paint',p,q,f+1.036,.046,.121,len-.03,side<0?band:0x515462)
      if(side<0&&text){
        for(const sign of [-1,1]){
          const shape=bands[sign*b.course.layoutSign(p)>0?1:0]
          leaf.place(shape,text,p,q+sign*.026,f+1.036,1,.116,.58)
        }
      }else for(const k of [-1,0,1])leaf.box('light',p+.056*k,q,f+1.036,.048,.042,.024,0xe1e1df)
      b.box('steel',d+side*width/2,x,f+1.1,.187,2.2,.071,steel)
      for(const k of [-1,1])b.box('rubber',d+side*.69+k*.053,edge+s*.59,f+.029,.159,.009,.055,coal,k*s*.79)
    }
    b.box('light',d,x,top+.041,.24,.066,width,0xf7fbff)
    b.box('base',d,x,top+.525,.237,.016,2.48,0x22262c)
    if(header)b.face(header,d,x+s*.116,top+.295,2.48,.413,s*HALF)
    if(i%4===2){
      const at=d-2.27
      b.box('base',at,x+s*.139,top+.386,.118,.667,1.42,coal)
      b.face(labels.ads[(i>>2)%4],at,x+s*.205,top+.386,1.37,.62,s*HALF)
    }
  })
  fixed(cursor,z)
  if(timed&&leaves)for(const leaf of leaves){
    b.group.add(leaf.finish().group)
    leaf.group.addEventListener('removed',()=>leaf.dispose())
  }
}

// See the staircase, central guide path and T-shaped door markers in
// https://platfrom.tistory.com/entry/가양역서울 (2017 platform photos).
function stair(b:Batch,d:number,x:number,dir:number,f:number,labels:Signs){
  const n=29,run=.293,rise=.162,width=1.62
  for(let i=0;i<n;i++){
    const h=rise*(i+1),p=d+dir*(i+.5)*run
    b.box('granite',p,x,f+h/2,width,h,run,tint(0xd2d5d0,1.31))
    b.box('steel',p-dir*.115,x,f+h,width,.012,.049,0xb9bbba)
    if(i%4===0)b.box('light',p-dir*.151,x,f+h-.077,.49,.035,.012,0xcfe7c4)
  }
  for(const s of [-1,1]){
    const q=x+s*.933
    b.box('granite',d+dir*4.13,q,f+.063,.275,.126,9.11,0xabaaa3)
    b.box('paint',d-dir*.32,q,f+.133,.218,.014,.042,0xffbf2a)
    for(let i=0;i<n;i+=3)b.pole('steel',d+dir*i*run,q,f+.49+i*rise,.024,.98,steel)
    for(const h of [.72,1.01]){
      b.rod('steel',b.coord(d,q,f+h),b.coord(d+dir*n*run,q,f+n*rise+h),.032,steel)
      b.rod('steel',b.coord(d-dir*.37,q,f+h),b.coord(d,q,f+h),.032,steel)
    }
    b.box('base',d+dir*5.91,q,f+1.54,.16,3.07,5.19,0xb1b2ac)
    b.box('steel',d+dir*5.91,q,f+.115,.176,.223,5.19,0x797a72)
  }
  b.box('bumps',d-dir*.17,x,f+.025,1.57,.018,.31)
  const sign=d-dir*.97
  b.box('base',sign,x,f+2.64,3.49,.436,.123,slate)
  b.face(labels.exit,sign-dir*.065,x,f+2.64,3.45,.383,dir>0?0:PI)
  for(const s of [-1,1])b.pole('steel',sign,x+s*1.27,f+2.985,.019,.26,steel)
}

function lighting(b:Batch,a:number,z:number,left:number,right:number,f:number,origin:number,dir:number,ceiling:number){
  const h=f+3.12,m=(left+right)/2
  // Leave an opening over the flights to the mezzanine.
  const p=origin+dir*26.6,q=origin+dir*32.6,lo=Math.min(p,q),hi=Math.max(p,q)
  const panels=(d0:number,d1:number,x0:number,x1:number)=>{
    // Shadow the panel edges against the screen headers and stair opening.
    b.sweep('base',d0,d1,[[x0,h,.55],[x0+.22,h],[x1-.22,h],[x1,h,.55]],tint(ceiling,1.43))
    for(const delta of [-2.04,-1.27,-.61,.61,1.27,2.04]){
      const x=m+delta
      if(x>x0&&x<x1)b.sweep('base',d0,d1,[[x-.005,h-.009],[x+.005,h-.009]],0x656668)
    }
  }
  panels(a,lo,left,right)
  panels(lo,hi,left,m-1.02)
  panels(lo,hi,m+1.02,right)
  panels(hi,z,left,right)
  for(let i=-81;i<=81;i++){
    const d=origin+i*dir,open=d>=lo&&d<=hi
    if(!open)b.box('base',d,m,h-.008,right-left,.012,.012,0x7b7b78)
    if(!open&&(i-1)%3===0){
      b.box('base',d-.5,m,h-.023,1.44,.038,.222,0x969894)
      for(const k of [-1,1])b.box('lamp',d-.5+k*.052,m,h-.052,1.35,.034,.041,0xfffeef)
      b.face('reflection',d-.5,m,f+.025,1.37,.206,0,0xdde8e5,-HALF)
    }
    for(const s of [-1,1]){
      if(i%2===0){
        const x=m+s*2.47
        b.box('steel',d+.5,x,h-.018,.179,.032,.37,steel)
        b.box('lamp',d+.5,x,h-.039,.108,.018,.292,0xe0eeff)
      }
      if(i%6===0){
        const x=m+s*1.66
        b.box('base',d+.5,x,h-.015,.478,.023,.489,0x666962)
        for(const u of [.45,.343,.24])b.box('steel',d+.5,x,h-.038+(u-.45)*.075,u,.015,u,steel)
      }
    }
  }
}

function access(b:Batch,st:Platform,labels:Signs,x:number,f:number,other:boolean){
  const dir=b.course.dir,at=(d:number)=>st.d+d*dir
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const local=(other?labels.nineFarLocalName:labels.nineLocalName)??labels.nameFor(other)
  const express=(other?labels.nineFarExpressName:labels.nineExpressName)??local
  for(const u of [-57,-3]){
    const d=at(u)
    b.box('granite',d,x,f+1.56,1.58,3.12,3.64,tint(0xd2d5d0,1.31))
    for(let j=1;j<6;j++)b.box('rubber',d,x,f+j*.52,1.59,.012,3.65,0x555854)
    for(const s of [-1,1]){
      b.box('base',d,x+s*.8,f+1.61,.019,1.005,1.94,slate)
      b.face(s===(other?-1:1)?express:local,d,x+s*.816,f+1.61,1.86,.93,s*HALF)
      b.box('steel',d,x+s*.8,f+.115,.033,.223,3.64,0x797a72)
    }
    b.box('steel',d-dir*1.838,x,f+1.127,1.24,2.254,.052,0x8e918e)
    b.box('rubber',d-dir*1.87,x,f+1.127,.014,2.23,.012,0x33363b)
    b.box('light',d-dir*1.862,x,f+2.47,.42,.156,.041,0x91c096)
  }
  for(const u of [-68,-43,-28,-13,8,43,58,73]){
    const d=at(u)
    b.box('steel',d,x,f+1.56,.64,3.12,.75,survey.postColor??0xbcbab1)
    b.box('steel',d,x,f+.084,.663,.168,.768,survey.base??0x888a85)
    for(let j=1;j<6;j++)b.box('rubber',d,x,f+.52*j,.647,.011,.757,0x4e514d)
    b.box('base',d,x,f+1.955,.659,.282,.769,survey.band??0x325885)
    for(const s of [-1,1])b.face(labels.pole,d+s*.389,x,f+1.565,.336,.448,s<0?0:PI)
    b.box('paint',d-.399,x,f+.87,.15,.15,.052,0xb44a3b)
    b.pole('paint',d-.555,x,f+.294,.119,.508,0xb42029)
    b.box('rubber',d-.555,x,f+.575,.196,.055,.086,coal)
  }
  for(const u of [-38,12,48]){
    const d=at(u)
    for(const s of [-1,1]){
      const q=x+s*1.34,fast=s===(other?-1:1)
      const key=other?(fast?labels.nineFarExpressPlatform:labels.nineFarLocalPlatform):
        (fast?labels.nineExpressPlatform:labels.nineLocalPlatform)
      const led=!other&&u===12&&fast===(st.siding==='inner')
      const w=2.06,h=led?w/3.55:w/5
      const y=f+2.61
      b.box('rubber',d,q,y,w+.082,h+.081,.129,coal)
      for(const k of [-1,1]){
        b.face(led?labels.led:key??labels.platform,d+k*.069,q,y,w,h,k<0?0:PI)
        b.pole('base',d,q+k*.66,f+2.98,.017,.262,0x777b78)
      }
    }
  }
  stair(b,at(24),x,dir,f,labels)
  for(const s of [-1,1])stair(b,at(s*80.8),x,dir*s,f,labels)
}

export function gayangStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,a:number,z:number,
  f:number,y:number,wall:number,farWall:number){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const mid=(wall+farWall)/2,lo=mid-13.9,hi=mid+13.9
  for(const [x,sign] of [[lo,1],[hi,-1]]){
    b.sweep('cement',a,z,[[x,-.41,.44],[x,1.15],[x,y,.6]],0x77797c,2.3)
    for(const h of [.69,.93,1.17,3.74])b.sweep('rubber',a,z,[[x+sign*.068,h],[x+sign*.068,h+.039]],0x292e32)
  }
  b.sweep('cement',a,z,[[lo,y],[hi,y]],0x727476,2)
  for(let i=-16;i<=16;i++)b.box('cement',st.d+5*i,mid,y/2-.2,.45,y+.4,3.58,0x777b7e)
  for(const [index,{left,right}] of aprons.entries()){
    const x=(left+right)/2,s=index?-1:1
    // A longitudinal guide line by the columns, with branches to the
    // doors. Keep the dark floor bands clear of the tactile surface.
    const guide=x+s*1.32
    // Fade the floor under the screens, returning to full light at the bumps.
    const floor=f+.005
    b.sweep('base',a,z,[[left,floor,.42],[left+.48,floor],[x,floor],[right-.48,floor],[right,floor,.42]],
      survey.floor??0xdadbd6,1,1.5,undefined,d=>.86+.11*Math.cos((d-st.d)*2.09))
    b.sweep('ribs',a,z,[[guide-.15,f+.022],[guide+.15,f+.022]],0xffffff,.301)
    for(let i=-81;i<=81;i++){
      const d=st.d+i
      b.box('base',d,x,f+.009,right-left,.005,.008,0x989890)
      if(!(i%10))b.box('base',d,x,f+.013,2.21,.006,.182,0x595d5c)
    }
    for(let k=-4;k<=4;k++){
      const q=x+k*.611
      b.sweep('base',a,z,[[q-.004,f+.01],[q+.004,f+.01]],0xacaca4)
    }
    const t=b.course.line.train
    for(const car of carCentres(b.course,st))for(const dz of t.doors){
      const d=car-dz
      for(const e of [left+.626,right-.626])b.box('bumps',d,e,f+.016,.297,.014,1.82)
      // A single crossing per car keeps the guidance path out of lifts.
      if(dz===t.doors[1]&&Math.abs(d-st.d)>5&&Math.abs((d-st.d)*b.course.dir-29)>6)
        b.box('ribs',d,x,f+.015,.301,.013,right-left-1.55,0xffffff,HALF)
    }
    lighting(b,a,z,left+.19,right-.19,f,st.d,b.course.dir,survey.ceiling??0xe0e5ec)
    access(b,st,labels,x,f,!!index)
    // Close the back of the platform around the two end stairs. The
    // running track remains open past each side of the stair enclosure.
    for(const [end,dir] of [[a,-1],[z,1]]){
      b.box('cement',end,x,(f-.399)/2,right-left,f+.4,.092,0x92948d)
      const width=(right-left)*.5-1.06
      for(const side of [-1,1]){
        const q=x+side*(1.06+width*.5)
        b.box('base',end,q,f+1.56,width,3.12,.15,0xb6b5ad)
        b.box('steel',end-dir*.084,q,f+1.07,.931,2.14,.04,0x777d7e)
        b.box('glass',end-dir*.117,q,f+1.51,.584,.49,.043,glass)
      }
    }
    // Pairs of plain steel boxes between the columns.
    for(const u of [-22,38])for(const k of [-1,1]){
      const d=st.d+u*b.course.dir,q=x+k*.29
      b.box('steel',d,q,f+.215,.46,.43,1.5,0x9b9ea1)
      b.box('base',d,q,f+.435,.48,.02,1.53,0xb4b6b7)
      if(k>0)b.face('shadow',d,x,f+.028,1.7,2.4,0,0xffffff,-HALF)
    }
  }
}
