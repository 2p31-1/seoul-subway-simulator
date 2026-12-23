import * as T from 'three'
import type {Stop} from '../../lines.ts'
import {type Batch,HALF} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'

const disc=new T.CircleGeometry(.5,40)

// Round name plates on the piers between the tracks of Line 2, read from
// the car window. A 5 s frame of Nakseongdae shows a white disc in a broad
// green ring, the station number in a green badge, the name and English
// below. Yeoksam and Mullae share the layout.
function plate(b:Batch,stop:Stop){
  const key='pier-name-'+stop.code
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(512,512,p=>{
    p.fillStyle='#2f8f46';p.fillRect(0,0,512,512)
    p.fillStyle='#f3f4f1';p.beginPath();p.arc(256,256,206,0,Math.PI*2);p.fill()
    p.fillStyle='#2f8f46';p.beginPath();p.arc(256,136,62,0,Math.PI*2);p.fill()
    p.textAlign='center';p.textBaseline='middle'
    const text=(s:string,y:number,size:number,w:number,color:string)=>{
      p.fillStyle=color;p.font='600 '+size+'px '+stationFont(false,s);p.fillText(s,256,y,w)
    }
    const {name,en,code}=stop
    text(code,139,62,100,'#f3f4f1')
    text(name.length<4?name.split('').join(' '):name,268,name.length<4?104:78,372,'#1c2025')
    text(en,356,36,290,'#1c2025')
  }),.62)
  b.ownSign(key)
  return key
}

/** One plate on each face of the pier at `d`. */
export function pierPlates(b:Batch,stop:Stop,d:number,x:number,half:number,y:number,size:number){
  const key=plate(b,stop)
  for(const s of [-1,1])b.place(disc,key,d,x+s*(half+.006),y,size,size,1,0xffffff,s*HALF)
}
