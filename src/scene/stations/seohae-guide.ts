import type {Platform} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'

// Stations the boards of the Seohae Line name between the next stop and the
// end of the line (4448, 4450, 4446).
const hubs=['김포공항','대곡','초지']
/** The next stop, the hubs beyond it and the end of the line, or none at the end. */
export function ahead(stations:readonly Platform[],st:Platform,near:boolean){
  const i=stations.indexOf(st),way=near?stations.slice(i+1):stations.slice(0,i).reverse()
  return way.filter((s,n)=>!n||n===way.length-1||hubs.includes(s.stop.name)).map(s=>s.stop)
}
/** Navy hanger with an arrow towards the doors, the line roundel beside it and
 * the stops in the order they are reached. */
export function seohaeGuide(b:Batch,st:Platform,near:boolean,right:boolean){
  const c=b.course,key=['Seohae guide',st.stop.code,c.dir,near,right].join(' ')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1280,246,(p,w,h)=>{
    const from=(u:number)=>right?w-u:u,k=right?1:-1
    p.fillStyle='#1c2550';p.fillRect(0,0,w,h)
    p.fillStyle='#ffffff';p.textAlign='center';p.textBaseline='middle'
    const stops=ahead(c.stations,st,near)
    if(!stops.length){
      p.font='700 104px Seoul,sans-serif';p.fillText('내리는 곳',w/2,98)
      p.font='500 46px Seoul,sans-serif';p.fillText('Arrivals',w/2,190);return
    }
    p.strokeStyle='#ffffff';p.lineWidth=17
    const x=from(94);p.beginPath();p.moveTo(x-k*58,h/2);p.lineTo(x+k*56,h/2)
    p.moveTo(x+k*2,h/2-56);p.lineTo(x+k*58,h/2);p.lineTo(x+k*2,h/2+56);p.stroke()
    p.fillStyle='#8cc63f';p.beginPath();p.arc(from(258),h/2,82,0,Math.PI*2);p.fill()
    p.fillStyle='#ffffff';p.font='700 48px Seoul,sans-serif';p.fillText('서해선',from(258),h/2-6,150)
    p.font='500 19px Seoul,sans-serif';p.fillText('Seohae Line',from(258),h/2+34,130)
    // Longer names take a wider share.
    const share=stops.map(s=>Math.max(2.3,s.name.length)+.5),unit=Math.min(112,900/share.reduce((a,v)=>a+v,0))
    let left=360
    stops.forEach((s,i)=>{
      const room=share[i]*unit,at=from(left+room/2);left+=room
      p.font='700 '+Math.min(96,unit*.94)+'px Seoul,sans-serif';p.fillText(s.name,at,98,room-10)
      p.font='500 '+Math.min(44,unit*.45)+'px Seoul,sans-serif';p.fillText(s.en??'',at,186,room-12)
    })
  }))
  b.ownSign(key)
  return key
}

const plainExit=new Set(['S17','S18','S19','S20','S22','S23','S24','S25','S27','S28'])
/** Yellow exit board of the stations without a transfer. Far from the stairs
 * it is long and points ahead (390, 955), beside them short and points to the
 * flight along the wall (19295, 513). */
export function seohaeExit(b:Batch,st:Platform,way:'ahead'|'left'|'right'){
  if(!plainExit.has(st.stop.code))return
  const long=way==='ahead',key='Seohae exit '+way
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(long?1200:760,204,(p,w,h)=>{
    p.fillStyle='#f3bd12';p.fillRect(0,0,w,h)
    const x=way==='left'?104:w-104,to=way==='left'?-1:1
    p.strokeStyle=p.fillStyle='#26241f';p.lineWidth=17;p.beginPath()
    if(long){p.moveTo(x,164);p.lineTo(x,44);p.moveTo(x-48,92);p.lineTo(x,42);p.lineTo(x+48,92)}
    else{p.moveTo(x-to*62,h/2);p.lineTo(x+to*56,h/2);p.moveTo(x+to*8,h/2-50);p.lineTo(x+to*58,h/2);p.lineTo(x+to*8,h/2+50)}
    p.stroke()
    const c=long?w/2:w/2-to*78
    p.textAlign='center';p.textBaseline='middle'
    p.font='700 84px Seoul,sans-serif';p.fillText('나가는 곳',c,78,440)
    p.font='500 42px Seoul,sans-serif';p.fillText('Way out  出口',c,156,440)
  }))
  b.ownSign(key)
  return key
}

const teal='#77c4a3',lime='#8cc63f'
const disc=(p:CanvasRenderingContext2D,x:number,y:number,r:number,color:string,ink:string,lines:readonly string[])=>{
  p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
  p.fillStyle=ink;p.textAlign='center'
  p.font='700 '+r*(lines.length>1?.5:.56)+'px Seoul,sans-serif'
  lines.forEach((t,i)=>p.fillText(t,x,y+(i-(lines.length-1)/2)*r*.56,r*1.75))
}
/** Navy board across an island at Daegok: each half points to the line on its
 * own edge (43381). The photograph shows the southbound island; the names for
 * the other direction follow the ends of both lines. `right`: the Seohae Line
 * runs on the reader's right. */
export function daegokBoard(b:Batch,st:Platform,near:boolean,right:boolean){
  const c=b.course,end=(near?c.stations.at(-1):c.stations[0])!.stop,south=end.code>st.stop.code
  const key=['Daegok board',c.dir,near,right].join(' ')
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1792,268,(p,w,h)=>{
    p.fillStyle='#232b63';p.fillRect(0,0,w,h);p.textBaseline='middle'
    const half=(left:boolean,color:string,ink:string,roundel:readonly string[],names:readonly (readonly [string,string])[])=>{
      const x=(u:number)=>left?u:w-u,k=left?-1:1
      p.strokeStyle='#ffffff';p.lineWidth=17
      p.beginPath();p.moveTo(x(262),h/2);p.lineTo(x(80),h/2)
      p.moveTo(x(80)-k*62,h/2-62);p.lineTo(x(80),h/2);p.lineTo(x(80)-k*62,h/2+62);p.stroke()
      disc(p,x(388),h/2,88,color,ink,roundel)
      p.fillStyle='#ffffff'
      const room=360/names.length
      names.forEach(([name,en],i)=>{
        const at=x(505+room*(i+.5))
        p.font='700 86px Seoul,sans-serif';p.fillText(name,at,h*.41,room-14)
        p.font='500 40px Seoul,sans-serif';p.fillText(en,at,h*.72,room-14)
      })
    }
    half(!right,lime,'#ffffff',['서해선'],[[end.name,end.en??'']])
    half(right,teal,'#1f3d38',['경의','중앙선'],south?[['용문','Yongmun'],['서울역','Seoul Stn.']]:[['문산','Munsan']])
    p.fillStyle='#ffffff';p.fillRect(w/2-2,h*.2,4,h*.6)
  }))
  b.ownSign(key)
  return key
}
/** Slate and yellow board before the stairs at Neunggok (43070). The transfer
 * stands on the outer half, to the reader's left or right. */
export function neunggokBoard(b:Batch,right:boolean){
  const key='Neunggok board '+right
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1280,250,(p,w,h)=>{
    const x=(u:number)=>right?w-u:u
    const up=(at:number,ink:string)=>{
      p.strokeStyle=ink;p.lineWidth=17;p.beginPath();p.moveTo(at,h/2+66);p.lineTo(at,h/2-58)
      p.moveTo(at-50,h/2-10);p.lineTo(at,h/2-62);p.lineTo(at+50,h/2-10);p.stroke()
    }
    p.textBaseline='middle'
    p.fillStyle='#46525a';p.fillRect(0,0,w,h)
    p.fillStyle='#f2b91c';p.fillRect(right?0:w*.58,0,w*.42,h)
    up(x(92),'#ffffff');disc(p,x(240),h/2,68,teal,'#1f3d38',['경의','중앙'])
    p.fillStyle='#ffffff';p.font='700 76px Seoul,sans-serif';p.fillText('갈아타는 곳',x(530),h*.4,400)
    p.font='500 36px Seoul,sans-serif';p.fillText('Transfer',x(530),h*.72,400)
    up(x(w-80),'#26282a')
    p.fillStyle='#26282a';p.font='700 76px Seoul,sans-serif';p.fillText('나가는 곳',x(940),h*.4,340)
    p.font='500 36px Seoul,sans-serif';p.fillText('Way out',x(940),h*.72,340)
  }))
  b.ownSign(key)
  return key
}
