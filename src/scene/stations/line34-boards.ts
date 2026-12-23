import type {Line,Stop} from '../../lines.ts'
import {stationFont} from '../koreanSigns.ts'

// Boards over the platforms of the Korail ends of Lines 3 and 4. Each one names
// fixed hubs, whatever the service, and points at the train.
// Read at Madu to Samsong and Seonbawi to Oido, docs/seoul-line34-platforms.md.
type Hubs=readonly string[]
export type HubBoard={stops:Stop[],number?:string,lit:boolean}

/** Hub names from the nearest to the farthest. */
function hubs(route:string,code:number,dir:number):Hubs{
  // Towards Daehwa and Oido no board has been photographed. The section end is
  // an estimate.
  if(route==='K3')return dir<0?['대화']:
    code===319?['구파발','교대','오금']:
    code===317?['불광','종로3가','교대','수서','오금']:['불광','종로3가','교대','오금']
  if(dir>0)return code<449?['안산','오이도']:['오이도']
  return code===456?['정왕','왕십리','불암산']:
    code>=453?['초지','왕십리','불암산']:['사당','서울역','불암산']
}

/** Geumjeong has boards of its own, see geumjeong-signs.ts. */
export function hubBoard(line:Line,code:string,dir:number,number:string):HubBoard|undefined{
  const route=line.code.slice(0,2),n=+code
  if(!(route==='K3'&&n>=309&&n<=319||route==='K4'&&n>=435&&n!==443))return
  const here=line.stops.findIndex(s=>s.code===code)
  const stops=hubs(route,n,dir).map(name=>({name,i:line.stops.findIndex(s=>s.name===name)}))
    // A hub already passed, or the station itself, is left out.
    .filter(({name,i})=>name==='왕십리'||i>=0&&(i-here)*dir>0)
    .map(({i})=>line.stops[i]??{name:'왕십리',en:'Wangsimni',code:''} as Stop)
  if(!stops.length)return
  // Line 3 leaves the track number out. Photographs give 3 towards Seoul at the
  // surface stations with four tracks.
  const four=route==='K4'&&[444,448,456].includes(n)
  return {stops,number:route==='K3'?undefined:four&&dir<0?'3':number,lit:n===319}
}

type Ctx=CanvasRenderingContext2D
/** 1280 × 256. `to` is the side of the train as the reader sees it. */
export function paintHubBoard(p:Ctx,{stops,number,lit}:HubBoard,to:number){
  const hue=lit?'#1d2126':'#fafaf7'
  const text=(t:string,x:number,y:number,size:number,w:number,weight=700)=>{
    p.font=weight+' '+size+'px '+stationFont(!lit,t)
    p.fillStyle=hue;p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
  }
  if(lit){
    p.fillStyle='#2b2d31';p.fillRect(0,0,1280,256)
    p.fillStyle='#f3f3ef';p.fillRect(14,14,1252,228)
    p.fillStyle='#ee7a2d';p.beginPath();p.arc(150,128,84,0,Math.PI*2);p.fill()
    text('3',150,132,120,120)
  }else{
    p.fillStyle='#1c4ea0';p.fillRect(0,0,1280,256)
    // The arrow is at the outer end with the track number inside it.
    const x=640+to*544
    p.strokeStyle=hue;p.lineWidth=17;p.beginPath()
    p.moveTo(x-to*62,128);p.lineTo(x+to*58,128)
    p.moveTo(x+to*8,76);p.lineTo(x+to*62,128);p.lineTo(x+to*8,180);p.stroke()
    if(number){
      const q=640+to*386
      p.lineWidth=6;p.beginPath();p.roundRect(q-62,62,124,132,20);p.stroke()
      text(number,q,132,112,96)
    }
  }
  const from=lit?290:to<0?number?350:200:50,end=lit?1230:to<0?1230:number?930:1080
  const row=!lit&&to>0?[...stops].reverse():stops,w=(end-from)/row.length
  row.forEach((stop,i)=>{
    const x=from+w*(i+.5)
    if(i)text('·',from+w*i,100,62,30)
    text(stop.name,x,100,82,w-36)
    text(stop.en,x,182,36,w-30,500)
  })
}
