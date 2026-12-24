import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'

// Gajeong and Gajeong Jungang Market also name Geomam (40669, 6867).
const viaGeomam=new Set(['I211','I212'])
/** The end of the line and the next stop, as the boards name them from the
 * arrow inwards. There is none at the last station. */
export function bound(stations:readonly Platform[],st:Platform,near:boolean){
  const i=stations.indexOf(st),way=near?stations.slice(i+1):stations.slice(0,i).reverse()
  const mid=viaGeomam.has(st.stop.code)?way.find((s,n)=>n&&s.stop.code==='I207'):undefined
  return [...new Set([way.at(-1),mid,way[0]])].flatMap(s=>s?[s.stop]:[])
}
/** Slim dark hanger: an arrow and the stations on the side of the doors, the
 * lift on the other (4316, 40699, 4556, 40624, 40606, 46222, 611, 40655). */
export function incheon2Guide(b:Batch,st:Platform,near:boolean,right:boolean){
  const c=b.course,key=['Incheon 2 guide',st.stop.code,c.dir,near,right].join(' ')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1536,200,(p,w,h)=>{
    const from=(u:number)=>right?w-u:u,k=right?1:-1
    p.fillStyle='#292a2c';p.fillRect(0,0,w,h)
    p.fillStyle=p.strokeStyle='#ffffff';p.textBaseline='middle'
    const arrow=(x:number,to:number)=>{
      p.lineWidth=11;p.beginPath();p.moveTo(x-to*42,h/2);p.lineTo(x+to*42,h/2)
      p.moveTo(x+to*6,h/2-38);p.lineTo(x+to*43,h/2);p.lineTo(x+to*6,h/2+38);p.stroke()
    }
    const stops=bound(c.stations,st,near)
    p.textAlign=right?'right':'left'
    if(stops.length){
      arrow(from(84),k)
      const share=stops.map(s=>s.name.length+.7),unit=Math.min(70,680/share.reduce((a,v)=>a+v,0))
      let left=170
      stops.forEach((s,i)=>{
        const room=share[i]*unit
        p.font='700 '+unit*.94+'px Seoul,sans-serif';p.fillText(s.name,from(left),76,room-14)
        p.font='500 25px Seoul,sans-serif';p.fillText(s.en??'',from(left),138,room-14)
        left+=room
      })
    }else{
      p.font='700 66px Seoul,sans-serif';p.fillText('내리는 곳',from(84),76)
      p.font='500 27px Seoul,sans-serif';p.fillText('Arrivals',from(84),138)
    }
    p.fillRect(from(898)-2,34,4,h-68)
    // The lift, with its sign next to the arrow.
    arrow(from(w-84),-k)
    p.lineWidth=5
    const x=from(w-222);p.strokeRect(x-48,h/2-48,96,96);p.strokeRect(x-30,h/2-22,60,54)
    p.beginPath();p.moveTo(x-14,h/2-30);p.lineTo(x-14,h/2-41);p.moveTo(x+14,h/2-41);p.lineTo(x+14,h/2-30);p.stroke()
    for(const o of [-15,0,15]){p.beginPath();p.arc(x+o,h/2-9,5,0,Math.PI*2);p.fill();p.fillRect(x+o-5,h/2-2,10,26)}
    p.textAlign=right?'left':'right'
    p.font='700 64px Seoul,sans-serif';p.fillText('엘리베이터',from(w-292),76,320)
    p.font='500 26px Seoul,sans-serif';p.fillText('Elevator',from(w-292),138)
  }))
  b.ownSign(key)
  return key
}
const below=new Set(['I201','I202'])
/** Line met at the interchanges: number and colour. */
const other:Record<string,[string,string]>={I207:['공항','#0090d2'],I213:['7','#747f00'],I218:['1','#0052a4'],I221:['1','#759cce']}
/** Long yellow board ahead of the escalators. The arrow at one end points to
 * them, the words stand beside it and small pictograms at the other
 * end (23128, 1977, 7272, 23132, 6480, 20479). `above` marks the elevated
 * stations: a deeper yellow (6144, 423), with an arrow straight down at
 * Wanggil (19364) and, by likeness, at Geomdan Oryu. No photograph shows the board of an
 * interchange: the dark field with the other line is an estimate. */
export function incheon2Exit(b:Batch,st:Platform,right:boolean,above=false){
  const link=other[st.stop.code],key=['Incheon 2 exit',link?.join(' '),right,above,above&&below.has(st.stop.code)].join(' ')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1536,200,(p,w,h)=>{
    const from=(u:number)=>right?w-u:u,k=right?1:-1
    p.fillStyle=above?'#f7b11b':'#f5d800';p.fillRect(0,0,w,h)
    p.strokeStyle='#1e1f21';p.lineWidth=12;p.beginPath()
    if(above&&below.has(st.stop.code)){
      const x=from(106);p.moveTo(x,52);p.lineTo(x,148);p.moveTo(x-40,110);p.lineTo(x,150);p.lineTo(x+40,110)
    }else{
      p.moveTo(from(150),h/2);p.lineTo(from(62),h/2)
      p.moveTo(from(62)-k*38,h/2-42);p.lineTo(from(62),h/2);p.lineTo(from(62)-k*38,h/2+42)
    }
    p.stroke()
    p.fillStyle='#1e1f21';p.textBaseline='middle'
    p.textAlign=right?'right':'left'
    p.font='600 38px Seoul,sans-serif';p.fillText('Exit',from(right?200:660),h/2-30)
    p.font='500 34px Seoul,sans-serif';p.fillText('出口',from(right?200:660),h/2+32)
    p.font='700 104px Seoul,sans-serif';p.fillText('나가는 곳',from(right?326:200),h/2+4,430)
    p.fillStyle='#1e1f21';p.fillRect(from(right?298:646)-1.5,56,3,h-112)
    if(!link){
      // Toilets, lift and nursing room.
      p.strokeStyle='#1e1f21';p.lineWidth=3
      for(let i=0;i<3;i++){
        const x=from(w-300+i*100),y=88;p.strokeRect(x-29,y-29,58,58)
        for(const o of i===1?[-13,0,13]:[-11,11]){p.beginPath();p.arc(x+o,y-14,5,0,Math.PI*2);p.fill();p.fillRect(x+o-(i?4:6),y-6,i?8:12,24)}
        p.fillRect(x-20,y+42,40,5)
      }
      return
    }
    p.fillStyle='#292a2c';p.fillRect(right?0:w-520,0,520,h)
    p.fillStyle='#ffffff';p.textAlign='left'
    const left=right?40:w-480
    p.font='700 60px Seoul,sans-serif';p.fillText('갈아타는 곳',left,78,290)
    p.font='500 27px Seoul,sans-serif';p.fillText('Transfer',left,138)
    p.fillStyle=link[1];p.beginPath();p.arc(left+385,h/2,50,0,Math.PI*2);p.fill()
    p.fillStyle='#ffffff';p.textAlign='center';p.font=`700 ${link[0].length>1?40:62}px Seoul,sans-serif`;p.fillText(link[0],left+385,h/2+3)
  }))
  b.ownSign(key)
  return key
}
/** Round floor stickers at the foot of the escalators: no entry before the one
 * coming down, an arrow before the one going up (23128, 7272). */
export function incheon2Mark(b:Batch,up:boolean){
  const key='Incheon 2 mark '+up
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(256,256,p=>{
    p.fillStyle='#b9b9b8';p.fillRect(0,0,256,256)
    p.fillStyle=up?'#2f6fb8':'#c8323c';p.beginPath();p.arc(128,128,122,0,Math.PI*2);p.fill()
    p.fillStyle='#e8e8e6';p.beginPath();p.arc(128,128,94,0,Math.PI*2);p.fill()
    p.strokeStyle='#2f6fb8';p.lineWidth=20;p.beginPath()
    p.moveTo(128,186);p.lineTo(128,70);p.moveTo(82,116);p.lineTo(128,70);p.lineTo(174,116);p.stroke()
    if(up)return
    p.strokeStyle='#c8323c';p.beginPath();p.moveTo(60,60);p.lineTo(196,196);p.stroke()
  }),.6)
  b.ownSign(key)
  return key
}
