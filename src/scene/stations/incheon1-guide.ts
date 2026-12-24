import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'

/** Bakchon to Dongmak opened in 1999 and kept their plain grey boxes. */
export const early=(st:Platform)=>st.stop.code>='I112'&&st.stop.code<='I132'
/** The next stop, the hubs some boards add and the end of the line, or none at
 * the last station (4352 at I107, 4302 at I134, 4306 at I138; the others name
 * two stations). */
export function heading(stations:readonly Platform[],st:Platform,near:boolean){
  const i=stations.indexOf(st),way=near?stations.slice(i+1):stations.slice(0,i).reverse()
  const north=way.at(-1)?.stop.code==='I107'
  const hubs=st.stop.code<='I109'&&!north?['I110','I120']:north&&/I13[48]/.test(st.stop.code)?['I120']:[]
  return way.filter((s,n)=>!n||n===way.length-1||hubs.includes(s.stop.code)).map(s=>s.stop)
}
/** 1999: a deep grey box with two names and no arrow (4291, 4294, 4297, 4281,
 * 4287). Later stations: a slim dark hanger whose arrow points to the doors,
 * with a small lift sign at the other end (4302, 4303, 4304, 4306, 6592). The
 * names always read from the next stop to the end of the line. */
export function incheon1Guide(b:Batch,st:Platform,near:boolean,right:boolean){
  const c=b.course,old=early(st),key=['Incheon 1 guide',st.stop.code,c.dir,near,old||right].join(' ')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(old?1024:1536,old?265:191,(p,w,h)=>{
    p.fillStyle=old?'#686a6d':'#2b2b31';p.fillRect(0,0,w,h)
    p.fillStyle=p.strokeStyle='#ffffff';p.textBaseline='middle';p.textAlign='left'
    const stops=heading(c.stations,st,near)
    // The names take the room between `lo` and `hi`, set against the arrow.
    const lay=(lo:number,hi:number,most:number,end:boolean)=>{
      const names=stops.length?stops.map(s=>({name:s.name,en:s.en??''})):[{name:'내리는 곳',en:'Arrivals'}]
      const share=names.map(s=>Math.max(2.4,s.name.length)+.55),all=share.reduce((a,v)=>a+v,0)
      const unit=Math.min(most,(hi-lo)/all);let x=end?hi-all*unit:lo
      names.forEach((s,i)=>{
        const room=share[i]*unit-unit*.35
        p.font='600 '+unit*.94+'px Seoul,sans-serif';p.fillText(s.name,x,h*.4,room)
        p.font='500 '+Math.max(22,unit*.4)+'px Seoul,sans-serif';p.fillText(s.en,x,h*.72,room)
        x+=share[i]*unit
      })
    }
    if(old)return lay(70,w-40,100,false)
    const from=(u:number)=>right?w-u:u,k=right?1:-1
    if(stops.length){
      const x=from(92)
      p.lineWidth=12;p.beginPath();p.moveTo(x-k*44,h/2);p.lineTo(x+k*44,h/2)
      p.moveTo(x+k*6,h/2-39);p.lineTo(x+k*45,h/2);p.lineTo(x+k*6,h/2+39);p.stroke()
    }
    right?lay(230,w-170,72,true):lay(170,w-230,72,false)
    const x=from(w-100)
    p.lineWidth=5;p.strokeRect(x-42,h/2-46,84,84);p.strokeRect(x-26,h/2-22,52,46)
    p.beginPath();p.moveTo(x-12,h/2-28);p.lineTo(x-12,h/2-39);p.moveTo(x+12,h/2-39);p.lineTo(x+12,h/2-28);p.stroke()
    for(const o of [-13,0,13]){p.beginPath();p.arc(x+o,h/2-11,4,0,Math.PI*2);p.fill();p.fillRect(x+o-4,h/2-5,8,22)}
  }))
  b.ownSign(key)
  return key
}
/** Amber exit board of 1999 with its arrow in front (#23123, #18938). The
 * boards at Bupyeong and Bupyeong-gu Office also name the other line and stay
 * with the common one. */
export function incheon1Exit(b:Batch,st:Platform){
  if(!early(st)||['I118','I120'].includes(st.stop.code))return
  const key='Incheon 1 exit'
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(640,208,(p,w,h)=>{
    p.fillStyle='#eea51c';p.fillRect(0,0,w,h)
    p.strokeStyle=p.fillStyle='#25221d';p.lineWidth=24
    p.beginPath();p.moveTo(100,176);p.lineTo(100,48);p.moveTo(48,98);p.lineTo(100,44);p.lineTo(152,98);p.stroke()
    p.textAlign='left';p.textBaseline='middle'
    p.font='700 100px Seoul,sans-serif';p.fillText('나가는 곳',196,76,404)
    p.font='600 48px Seoul,sans-serif';p.fillText('Way Out',200,160,220)
    p.font='500 44px Seoul,sans-serif';p.fillText('出 口',470,160,120)
  }))
  b.ownSign(key)
  return key
}
