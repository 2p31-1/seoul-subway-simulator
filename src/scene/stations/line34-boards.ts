import type {Line,Stop} from '../../lines.ts'
import {stationFont} from '../koreanSigns.ts'
import entries from '../../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import board from '../../../native/metal/src/port/data/hub-boards.json' with {type:'json'}

// Boards over the platforms of Lines 3 and 4. Each one names fixed hubs,
// whatever the service, and marks the side of the train with an arrow or the
// number of the line. Sources in docs/seoul-line34-platforms.md.
type Style='blue'|'lit'|'dark'
export type HubBoard={stops:Stop[],number?:string,style:Style,mark:string,
  /** Blue board with the line in a disc and the words for the tracks (#4390). */
  tracks?:boolean
  /** The lit board of Chang-dong is dark with pale names (#4280). */
  night?:boolean}

/** Hubs of the boards that have not been photographed, nearest first. */
const hubs:Readonly<Record<string,readonly string[]>>={
  'K3+':['종로3가','충무로','고속터미널','교대','수서','오금'],
  'K3-':['교대','고속터미널','충무로','종로3가','불광','구파발','대화'],
  'K4+':['노원','동대문','서울역','사당','금정','안산','오이도'],
  'K4-':['사당','서울역','동대문','노원','진접'],
  'blue+':['불광','종로3가','교대','오금'],'blue-':['사당','서울역','불암산']
}
const wangsimni={name:'왕십리',en:'Wangsimni',code:''} as Stop

/** Geumjeong has boards of its own, see geumjeong-signs.ts. */
export function hubBoard(line:Line,code:string,dir:number,number:string):HubBoard|undefined{
  const route=line.code.slice(0,2),n=+code,mark=dir>0?'+':'-'
  if(route!=='K3'&&route!=='K4'||code==='443')return
  const style:Style=route==='K3'?n<319?'blue':'lit':n>=435?'blue':n<=408?'dark':'lit'
  // Towards Daehwa and Oido no blue board has been photographed. The end of
  // the section is an estimate.
  const plain=style==='blue'?route==='K3'?dir<0?['대화']:hubs['blue+']:dir>0?['안산','오이도']:hubs['blue-']:
    style==='dark'&&dir>0?['노원','오이도']:hubs[route+mark]
  const here=line.stops.findIndex(s=>s.code===code)
  const photo=(board.names as Record<string,string[]>)[route+'/'+code+mark]
  let stops=(photo??plain).map(name=>({name,i:line.stops.findIndex(s=>s.name===name)}))
    // A hub already passed, or the station itself, is left out.
    .filter(({name,i})=>name===wangsimni.name||i>=0&&(i-here)*dir>0).map(({i})=>line.stops[i]??wangsimni)
  if(!photo&&stops.length>5)stops=[...stops.slice(0,2),...stops.slice(-3)]
  if(!stops.length)return
  // Line 3 leaves the track number out. Photographs give 3 towards Seoul at the
  // surface stations with four tracks.
  const four=[444,448,456].includes(n)&&dir<0
  return {stops,style,mark:route[1],...route+code+mark==='K3316+'?{tracks:true}:{},...route+code==='K4412'?{night:true}:{},number:style!=='blue'||route==='K3'?undefined:four?'3':number}
}

const roundel:Readonly<Record<string,string>>={3:'#ee7a2d',4:'#2f86c6'}
type Ctx=CanvasRenderingContext2D
/** 1280 × 256. `to` is the side of the train as the reader sees it. */
export function paintHubBoard(p:Ctx,{stops,number,style,mark,tracks,night}:HubBoard,to:number){
  const lit=style==='lit',hue=lit&&!night?'#1d2126':'#fafaf7',rail=style==='blue'
  const text=(t:string,x:number,y:number,size:number,w:number,color=hue,weight=700)=>{
    p.font=weight+' '+size+'px '+stationFont(rail,t)
    p.fillStyle=color;p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
  }
  const arrow=(x:number)=>{
    p.strokeStyle=hue;p.lineWidth=17;p.beginPath()
    p.moveTo(x-to*62,128);p.lineTo(x+to*58,128)
    p.moveTo(x+to*8,76);p.lineTo(x+to*62,128);p.lineTo(x+to*8,180);p.stroke()
  }
  const disc=(x:number,r:number)=>{
    p.fillStyle=roundel[mark];p.beginPath();p.arc(x,128,r,0,Math.PI*2);p.fill()
    text(mark,x,133,r*1.45,r*1.4,lit&&mark==='3'?'#1d2126':'#fafaf7')
  }
  p.fillStyle=rail?tracks?'#23356d':'#1c4ea0':lit?'#26282c':'#202225';p.fillRect(0,0,1280,256)
  // The names keep clear of `near` on the side of the train and `far` opposite.
  let near=200,far=50
  if(lit){
    p.fillStyle=night?'#2a2d30':'#f3f3ef';p.fillRect(16,16,1248,224)
    disc(640+to*518,86)
    p.fillStyle='#8f9193';p.fillRect(640+to*412-1.5,16,3,224)
    near=246;far=36
  }else{
    arrow(640+to*544)
    if(rail){
      if(tracks){
        disc(640+to*390,62);near=340;far=330
        text('타는 곳',640-to*470,104,84,260);text('Platform',640-to*470,184,38,260,hue,500)
      }else if(number){
        const q=640+to*386
        p.lineWidth=6;p.beginPath();p.roundRect(q-62,62,124,132,20);p.stroke()
        text(number,q,132,112,96);near=350
      }
    }else{
      disc(640+to*392,66)
      text('타는 곳',640-to*220,128,104,330);text('Tracks',640-to*480,92,48,170,hue,500)
      text('乘车  のりば',640-to*480,160,30,170,hue,500)
      near=330;far=610
    }
  }
  const from=to<0?near:far,end=1280-(to<0?far:near)
  // White boards read from the nearest stop on either face, the others from the arrow.
  const row=(!lit||night)&&to>0?[...stops].reverse():stops
  const size=row.length>5?66:row.length>4?72:style==='dark'?70:82
  const space=lit&&row.length<6?46:lit?26:36,sum=row.reduce((s,stop)=>s+Math.max(2.4,stop.name.length),0)
  const em=Math.min(size,(end-from-space*row.length)/sum)
  // Spread what is left over evenly between the names.
  const pad=(end-from-em*sum)/row.length
  let x=from
  row.forEach((stop,i)=>{
    const w=Math.max(2.4,stop.name.length)*em+pad
    if(i&&style!=='dark')text('·',x,100,em*.75,30)
    text(stop.name,x+w/2,100,em,w-space*.6)
    text(stop.en,x+w/2,182,em*.44,w-18,hue,500)
    x+=w
  })
}

/** Way out boards of the older metro sections: white with the exit numbers,
 *  yellow with the words. Suyu (#20119, #24612). */
export const wayOut=(line:Line,code:string)=>{
  const n=+code
  return line.code==='K3'&&n>=320&&n<=349||line.code==='K4'&&n>=413&&n<=434
}
export const exitNumbers=(name:string)=>[...new Set(entries.filter(e=>e.station===name&&/^\d+$/.test(e.exit)).map(e=>+e.exit))].sort((a,b)=>a-b)
/** 1024 × 256. `down` turns the arrow over a hall below the tracks. */
export function paintWayOut(p:Ctx,name:string,down:boolean){
  const list=exitNumbers(name).slice(0,16),ink='#1d2023'
  const text=(t:string,x:number,y:number,size:number,w:number,weight=700)=>{
    p.font=weight+' '+size+'px '+stationFont(false,t)
    p.fillStyle=ink;p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
  }
  p.fillStyle='#26282c';p.fillRect(0,0,1024,256)
  p.fillStyle='#f3f3ef';p.fillRect(14,14,530,228)
  p.fillStyle='#f4c81f';p.fillRect(544,14,466,228)
  const k=down?-1:1
  p.strokeStyle=ink;p.lineWidth=20;p.beginPath()
  p.moveTo(92,128+66*k);p.lineTo(92,128-60*k)
  p.moveTo(42,128-12*k);p.lineTo(92,128-62*k);p.lineTo(142,128-12*k);p.stroke()
  // Up to three numbers stand in one row, more of them in two. The words
  // take the right end of the last row.
  const rows=list.length>3?2:1,per=Math.ceil((list.length+(rows>1?1.6:0))/rows)
  const wide=rows>1?348:214,step=Math.min(rows>1?84:92,wide/Math.max(1,per)),r=Math.min(rows>1?38:42,step*.46)
  list.forEach((n,i)=>{
    const row=Math.floor(i/per),x=184+step*(i%per+.5),y=rows>1?82+row*92:128
    p.strokeStyle=ink;p.lineWidth=4;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.stroke()
    text(''+n,x,y+2,r*1.2,r*1.5)
  })
  const from=list.length?184+step*(list.length%per||(rows>1?0:per))+8:184,room=Math.min(rows>1?150:134,536-from)
  text(list.length?'번 출구':'출구',from+room/2,rows>1?174:128,rows>1?46:50,room)
  text('나가는 곳',777,96,98,420);text('Way Out',700,190,48,220,600);text('出口',900,190,46,120,600)
}
