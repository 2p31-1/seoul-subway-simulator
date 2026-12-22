import type {Line,Stop} from '../../lines.ts'
import type {Platform} from '../../course.ts'
import {arrow,ink,pill,text,white,type Ctx,type Panel} from '../station-plaques.ts'
import {readings} from '../signReadings.ts'

// Name sheets on the columns of Lines 5 and 6. Commons and trip photographs
// of 527, 531, 534 and 543 show a white sheet in a violet frame, those of
// 623, 629, 630 and 635 an orange one in a black frame. The names of 610 and
// 628 changed later, and both have white sheets with a dotted line.
const spaced=(s:string)=>s.length===2?s.split('').join('  '):s

function violet(stop:Stop):Panel{
  const hue='#4b2e83',grey='#77747c'
  return {width:.6,height:.5,px:614,py:512,round:true,paint(p,side,prev,next){
    p.fillStyle=hue;p.fillRect(0,0,614,512);p.fillStyle='#f6f5f3';p.fillRect(13,13,588,486)
    const long=stop.name.length>4,x=long?345:332
    pill(p,54,92,86,86,43,hue);text(p,stop.code,97,136,stop.code.length>3?30:40,72,white)
    text(p,spaced(stop.name),x,134,86,long?410:330)
    text(p,stop.en,x,212,40,410);text(p,readings[stop.name]??'',x,262,31,410,ink,500)
    p.fillStyle=hue;p.fillRect(13,326,588,3)
    for(const [s,o] of [[prev,-side],[next,side]] as const){
      if(!s)continue
      const c=s===next?ink:grey,at=307+o*182
      text(p,s.name,at,376,50,212,c);text(p,s.en,at,422,28,206,c);text(p,readings[s.name]??'',at,458,20,200,c,500)
    }
    if(next)arrow(p,307,396,side,74,ink)
  }}
}

function orange(stop:Stop):Panel{
  const dim='#f0cf9d'
  return {width:.5,height:.68,px:384,py:522,round:true,paint(p,side,prev,next){
    p.fillStyle='#22201f';p.fillRect(0,0,384,522);p.fillStyle='#c9731d';p.fillRect(8,14,368,494)
    const ring=(value:string,x:number,y:number,r:number,c:string)=>{
      p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.strokeStyle=c;p.lineWidth=2.4;p.stroke()
      text(p,value,x,y+1,r*.94,r*1.7,c)
    }
    ring(stop.code,192,68,43,white)
    text(p,spaced(stop.name),192,164,stop.name.length>5?50:72,346,white)
    text(p,stop.en,192,226,38,340,white);text(p,readings[stop.name]??'',192,276,30,330,white,500)
    p.fillStyle='#22201f';p.fillRect(8,308,368,4);p.fillRect(190,308,4,200)
    for(const [s,o] of [[prev,-side],[next,side]] as const){
      if(!s)continue
      const c=s===next?white:dim,x=192+o*92
      ring(s.code,x,346,25,c);text(p,spaced(s.name),x,404,42,168,c)
      text(p,s.en,x,445,25,166,c);text(p,readings[s.name]??'',x,480,20,162,c,500)
    }
    if(next)arrow(p,192+side*152,346,side,38,white)
  }}
}

function dotted(p:Ctx,stop:Stop,side:number,prev?:Stop,next?:Stop){
  p.fillStyle='#22201f';p.fillRect(0,0,400,560);p.fillStyle=white;p.fillRect(6,14,388,532)
  pill(p,34,66,62,62,31,'#d0632b');text(p,stop.code,65,98,29,54,white)
  text(p,'응  암',206,96,70,190);text(p,'(서울기독대학교)',206,160,35,276)
  text(p,'Eungam',206,216,34,260);text(p,'(Seoul Christian Univ.)',206,250,22,260,ink,500)
  text(p,readings[stop.name]??'',206,284,24,260,ink,500)
  p.strokeStyle='#6a6568';p.lineWidth=2;p.setLineDash([4,4]);p.beginPath();p.moveTo(44,390);p.lineTo(356,390);p.stroke();p.setLineDash([])
  pill(p,188,378,24,24,12,'#6a6568');pill(p,191,381,18,18,9,white)
  // Trains enter the loop from Saejeol, which is not the stop before in the list.
  const from=prev??{name:'새절',en:'Saejeol'}
  for(const [s,o] of [[from,-side],[next,side]] as const){
    if(!s)continue
    const c=s===next?ink:'#6a6568',x=200+o*104
    pill(p,x-5,385,10,10,5,c);text(p,s.name,x,432,36,130,c)
    text(p,s.en,x,466,20,130,c,500);text(p,readings[s.name]??'',x,490,14,130,c,500)
  }
  if(next)arrow(p,200+side*160,390,side,30,ink)
}

export function metroPillar(line:Line,st:Platform):Panel|undefined{
  const {stop}=st
  if(line.code==='K6'&&stop.code==='610')return {width:.5,height:.7,px:400,py:560,round:true,paint:(p,side,prev,next)=>dotted(p,stop,side,prev,next)}
  // Sinnae has its own boards, and the Hanam extension no such sheet.
  if(line.code==='K6'&&stop.code!=='648')return orange(stop)
  if(line.code.startsWith('K5')&&!(+stop.code>553))return violet(stop)
}
