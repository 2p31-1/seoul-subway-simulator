import {CylinderGeometry} from 'three'
import {terminalSystem} from '../seoul/terminal.ts'
import {HALF,type Batch} from './geometry.ts'
import {canvasMap,latin} from './materials.ts'
import {receiver} from './wayside.ts'

const disc=new CylinderGeometry(.5,.5,1,32)

// SR 도시철도 시스템 일반, fig. 6-11(f), table 8-14. A 250 mm white
// disc with a black cross marks the limit, distinct from the stopping point.
function stopLimit(b:Batch,d:number,x:number){
  const base=b.course.tunnel(d)?.27:-.18
  b.box('cement',d,x,(base-.39)/2,.32,base+.39,.32,0x90918d)
  b.box('steel',d,x,base+.025,.23,.05,.23,0x656769)
  b.pole('steel',d,x,1+base/2,.033,2-base,0x919a9e)
  for(const y of [.12,.34,.56])b.pole('paint',d,x,base+y,.034,.11,0xe7b433)
  b.place(disc,'steel',d-.048,x,2,.262,.027,.262,0x333537,0,HALF)
  b.place(disc,'paint',d-.063,x,2,.25,.006,.25,0xfffef5,0,HALF)
  b.box('paint',d-.067,x,2,.05,.246,.002,0x101218)
  b.box('paint',d-.067,x,2,.246,.05,.002,0x101218)
}

// KORAIL centre-of-track car count plate, between the existing two
// illuminated stopping lines (table 8-14, 선로 중앙 설치용).
function carCount(b:Batch,d:number){
  const n=b.course.line.train.count,key='terminal-cars-'+n
  if(!b.kit.has(key)){
    const texture=canvasMap(512,96,(p,w,h)=>{
      p.fillStyle='#fffef5';p.fillRect(0,0,w,h)
      p.fillStyle='#c1161c';p.textAlign='center';p.textBaseline='middle'
      p.font='800 91px '+latin
      p.fillText(String(n),w/2,h*.45)
    })
    b.kit.sign(key,texture,.83)
  }
  b.ownSign(key)
  for(const x of [-.37,.37])b.box('steel',d,x,-.079,.06,.185,.07,0x595d5d)
  b.box('steel',d,0,.028,1.016,.2,.021,0x777a76,0,-HALF/2)
  b.face(key,d-.009,0,.037,1,.189,0,0xffffff,-HALF/2)
}

// Seoul Line 7 signalling design (CODIL CIGCSP510255 §5.1). The platform
// TWC loop sits ahead of the ATO stopping coils already in waysidePlan.
function platformLoop(b:Batch,d:number){
  for(const side of [-1,1]){
    b.box('rubber',d,side*.37,-.076,.048,.048,3.24,0x282a29)
    b.box('paint',d,side*.37,-.047,.026,.013,3.24,0xd6ac59)
    b.box('rubber',d+side*1.62,0,-.076,.788,.048,.048,0x282a29)
    b.box('paint',d+side*1.62,0,-.047,.766,.013,.026,0xd6ac59)
  }
  for(let i=-2;i<=2;i++){
    b.box('steel',d+i*.65,0,-.126,.92,.056,.065,0x868783)
    for(const s of [-1,1])b.box('steel',d+i*.65,s*.37,-.066,.082,.069,.036,0xaaa99e)
  }
}

// Model offsets from the train nose, not surveyed device locations.
// Keep each item in one streamed chunk, including on the mirrored road.
export function terminalMarkers(b:Batch,a:number,z:number){
  const c=b.course,system=terminalSystem(c)
  if(!system)return
  const front=c.stations.at(-1)!.d+c.halfTrain
  const owns=(d:number)=>a<=d&&d<z
  const limit=front+7.8
  if(owns(limit))stopLimit(b,limit,-2.12*c.layoutSign(limit))
  if(system==='ATS'){
    if(owns(front))carCount(b,front)
    const d=limit-20
    if(owns(d))receiver(b,{kind:'ats',d,reverse:false})
  }else if(owns(front-2.7))platformLoop(b,front-2.7)
}
