import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {across,along,type Shed} from './arex-parts.ts'
import {gyeyangHall} from './arex-hall-gyeyang.ts'

// The headhouse of Gyeyang belongs to both stations. The model of the airport
// railway, laid out on the outlines of OpenStreetMap (94974929, 94974934), is
// set on the course of Incheon Line 1 here. Origin and level of that station:
const origin={x:-21361.93,y:19.5,z:-638.23}

/** Planting keeps off the hall and the paving in front of its doors. */
export const gyeyangPlot=(x:number,z:number)=>x>origin.x-39&&x<origin.x+39&&z>origin.z+36&&z<origin.z+62

export function gyeyangFront(b:Batch,st:Platform,aprons:Apron[],labels:ReturnType<typeof signs>,f:number,gap:number,a:number,z:number){
  const c=b.course,p=c.frame(st.d),turn=p.dx*c.layoutSign(st.d)
  const s:Shed={b,st,aprons,labels,a,z,gap,f:f+origin.y-p.y,seat:{
    d:st.d+(origin.x-p.x)*p.dx+(origin.z-p.z)*p.dz,run:p.dx>0?-1:1,x:(origin.z-p.z)/turn,turn:turn>0?-1:1}}
  gyeyangHall(s)
  const key='Gyeyang station front'
  if(!b.kit.has(key)){
    // Blue cut-out letters in three rows (25925, 41304, 47003).
    b.kit.sign(key,canvasMap(1024,440,(q,w,h)=>{
      q.clearRect(0,0,w,h);q.fillStyle=q.strokeStyle='#3f76b4';q.lineJoin='round';q.textAlign='center';q.textBaseline='middle'
      q.font='800 196px Seoul,sans-serif';q.lineWidth=9
      ;[...'계양역'].forEach((t,i)=>{q.strokeText(t,w/2+(i-1)*234,106);q.fillText(t,w/2+(i-1)*234,106)})
      q.font='700 104px Seoul,sans-serif';q.lineWidth=4;q.strokeText('Gyeyang Station',w/2,264,980);q.fillText('Gyeyang Station',w/2,264,980)
      q.font='700 84px Seoul,sans-serif';[...'桂陽驛'].forEach((t,i)=>{q.strokeText(t,w/2+(i-1)*112,384);q.fillText(t,w/2+(i-1)*112,384)})
    }))
    b.kit.material(key).alphaTest=.48
  }
  b.ownSign(key)
  // The fascia is 5.2 m high at its middle, 1.7 m before the glass.
  b.face(key,along(s,0),across(s,-45.8),s.f+6.7,9.2,3.95,-s.seat!.turn*HALF)
}
