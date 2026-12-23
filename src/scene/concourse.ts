import * as T from 'three'
import type {Course,Platform} from '../course.ts'
import {daylight} from './airport-stations.ts'
import {Batch,HALF,PI,type ProfilePoint,type Shade} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {stationFont} from './koreanSigns.ts'
import {globe} from './stations/globe-lamp.ts'
import {slats,slatShaft} from './stations/slat-tile.ts'
import {hallGarden,type Garden} from './stations/hall-garden.ts'
import {finishPitch,tactileTint,tileShaft,type Finish} from './platform-finish.ts'
import {entrances} from './subway-entrances.ts'
import type {signs} from './signs.ts'
import rows from '../seoul/concourse.json' with {type:'json'}

// The ticket hall above a Seoul underground platform. One plan for every
// station: stairs, paid area, gates, open area and two exits. The kit of
// parts is read off photographs. The plan and the sizes are estimates.
// It is only built for a person on foot. See docs/seoul-concourse.md.

const riser=.157,tread=.292
/** Clear height of the hall. */
const room=2.95
/** Behind the stairs, from the stairs to the gates, and on to the exits. */
const back=5,paid=8.6,free=17.5
export const mouthWidth=2.8

export type Flight={
  /** Middle of the first tread, and of the stairs across the track. */
  d:number,x:number,width:number
  /** Treads up to the ceiling of the platform, and up to the hall. */
  low:number,count:number}
export type Hall={
  /** Rail-relative height of its floor. */
  y:number,a:number,gate:number,z:number,left:number,right:number
  flights:Flight[]
  /** The opening above the stairs. */
  well:[number,number]
  /** A second opening behind the landing, over escalators that come up from
   * the other side. */
  moving?:[number,number]
  mouths:number[]
  /** The ceiling of the platform at height `under` is left out this far from
   * both walls, not just over the stairs. The way up crosses at `middle`. */
  open?:{reach:number,middle:number,under:number}
  /** Treads of the exits, as many as fit under the street. Unknown until
   * the land has been asked, and -1 where the hall would break through it. */
  climb?:number}

const halls=new WeakMap<Platform,Hall>()
/** Sides of the openings in the floor, in order. */
export const hallHoles=({left,right,open,flights}:Hall)=>!open?
  flights.map(({x,width})=>[x-width/2-.11,x+width/2+.11] as const).sort((p,q)=>p[0]-q[0]):
  [[left,left+open.reach],[right-open.reach,right]] as const
export const keepHall=(st:Platform,hall:Hall)=>{halls.set(st,hall);return hall}
export const stationHall=(st:Platform)=>halls.get(st)

/** Treads from the platform to its ceiling, and to the hall above that. */
export function flight(d:number,x:number,width:number,rise:number):Flight{
  const low=Math.ceil(rise/riser)
  return {d,x,width,low,count:low+3}
}
export function planHall(st:Platform,f:number,ceiling:number,left:number,right:number,flights:Flight[],bank?:{from:number,moving:[number,number]}):Hall{
  const {d,count}=flights[0],moving=bank?.moving,end=d+(count-.5)*tread
  // Keep two metres and more over the lower treads.
  const start=bank?.from??d+Math.max(0,(ceiling-f-2.9)/riser)*tread
  const gate=(moving?.[1]??end)+paid,off=Math.min(4.1,(right-left)*.24)
  const mid=(left+right)/2
  const hall:Hall={y:f+count*riser,a:start-back,gate,z:gate+free,left,right,flights,
    well:[start,end],mouths:[mid-off,mid+off],...moving&&{moving}}
  halls.set(st,hall)
  return hall
}
/** Whether the hall lies under the street all along. */
export function buried(c:Course,hall:Hall,ground:(x:number,z:number)=>number){
  if(hall.climb===undefined){
    const cover=(d:number,x:number)=>{
      const p=c.place(d,x*c.layoutSign(d),hall.y)
      return ground(p.x,p.z)-p.y
    }
    let least=Infinity,exits=Infinity
    for(let i=0;i<=6;i++)for(const x of [hall.left,(hall.left+hall.right)/2,hall.right])
      least=Math.min(least,cover(hall.a+(hall.z-hall.a)*i/6,x))
    for(const x of hall.mouths)exits=Math.min(exits,cover(hall.z+5,x))
    hall.climb=least<room+.45||!(exits>room+.45)?-1:Math.min(13,Math.floor((exits-2.95)/riser))
  }
  return hall.climb>=0
}
/** Length of the stairs of an exit, with the landing behind them. */
export const mouthRun=(hall:Hall)=>.6+(hall.climb??0)*.3+1.1

/** Cross bands, bands both ways, a chequerboard, short dark dashes,
 * broad bands that wind across each other, or one line along the hall. */
type Pattern='cross'|'grid'|'check'|'dash'|'curve'|'line'|'strew'
const shades=['wall','floor','inlay','post','mate','stripe','ceiling','booth','door','dado','guide','counter','board','way','lid','foot','crown','screen','over','rail','machine','wave','far'] as const
type Row={route:string,ids:string[],pattern?:Pattern,lights?:string,polish?:boolean,band?:string,reach?:[number,number],rise?:number,bars?:number,stout?:number,atrium?:number,turn?:boolean,eight?:boolean,lanes?:number,garden?:string,clad?:string,spot?:number,globe?:boolean}&Partial<Record<typeof shades[number],string>>
type Paint={pattern?:Pattern,open?:boolean,panel?:boolean,polish?:boolean,bare?:boolean,strip?:boolean,reach?:[number,number],rise?:number,bars?:number,stout?:number,atrium?:number,turn?:boolean,eight?:boolean,lanes?:number,garden?:Garden,clad?:string,spot?:number,globe?:boolean}&Partial<Record<typeof shades[number],number>>
const paints=new Map<string,Paint>()
for(const row of rows as Row[]){
  const paint:Paint={pattern:row.pattern,open:row.booth==='none',panel:row.lights==='panel',polish:row.polish,bare:row.band==='none',
    strip:row.lights==='strip',reach:row.reach,rise:row.rise,bars:row.bars,stout:row.stout,atrium:row.atrium,turn:row.turn,eight:row.eight,lanes:row.lanes,clad:row.clad,spot:row.spot,globe:row.globe,garden:row.garden==='basin'?'basin':row.garden?'curb':undefined}
  for(const key of shades){const v=row[key];if(v?.startsWith('#'))paint[key]=parseInt(v.slice(1),16)}
  for(const id of row.ids)paints.set(row.route+'/'+id,paint)
}

/** Ceilings are lit by the floor, which turns them brown. Photographs show
 * them nearly as pale as the walls. */
const pale=(color:number)=>{
  const c=new T.Color(color),g=(c.r+c.g+c.b)/3
  return c.lerp(new T.Color(g,g,g),.35).multiply(new T.Color(.92,.98,1.12))
}

export type Dress={finish:Finish,wall:number,post:number,ceiling:number,floor:number,line:number,round:boolean}
type Labels=ReturnType<typeof signs>

const box=(p:CanvasRenderingContext2D,color:string,x:number,y:number,w:number,h:number)=>{p.fillStyle=color;p.fillRect(x,y,w,h)}
const write=(p:CanvasRenderingContext2D,text:string,x:number,y:number,size:number,width:number,color:string,weight=700)=>{
  p.fillStyle=color;p.textAlign='center';p.textBaseline='middle'
  p.font=weight+' '+size+'px '+stationFont(false,text)
  p.fillText(text,x,y,width)
}
const arrow=(p:CanvasRenderingContext2D,x:number,y:number,r:number,turn:number,color:string)=>{
  p.save();p.translate(x,y);p.rotate(turn)
  p.strokeStyle=color;p.lineWidth=r*.3;p.lineCap='butt'
  p.beginPath();p.moveTo(0,r);p.lineTo(0,-r*.8)
  p.moveTo(-r*.72,-r*.12);p.lineTo(0,-r*.86);p.lineTo(r*.72,-r*.12);p.stroke();p.restore()
}
/** Exits of a station, in the order of their numbers. */
export function exitNumbers(c:Course,st:Platform){
  const p=c.frame(st.d)
  return entrances.filter(e=>e.station===st.stop.name&&(e.x-p.x)**2+(e.z-p.z)**2<250000&&/^\d/.test(e.exit??''))
    .map(e=>e.exit as string).filter((e,i,all)=>all.indexOf(e)===i).sort((a,b)=>parseFloat(a)-parseFloat(b)).slice(0,12)
}
const css=(c:number)=>'#'+c.toString(16).padStart(6,'0')
function hallSigns(b:Batch,st:Platform,tint?:number,board?:number,way=0xf6c21c,over?:number,kiosk=0x2456a6){
  const {kit,course:c}=b,id='Hall '+c.line.code+' '+st.stop.code+' '+c.dir,color=c.line.color
  const number=/^K([1-9])/.exec(c.line.code)?.[1]??''
  const sign=(key:string,w:number,h:number,draw:(p:CanvasRenderingContext2D)=>void)=>{
    if(!kit.has(key))kit.sign(key,canvasMap(w,h,draw),1.05)
    b.ownSign(key)
    return key
  }
  const ends=[c.line.stops[0].name,c.line.stops[c.line.stops.length-1].name]
  const track=(key:string,ground?:number)=>sign(id+key,1536,96,p=>{
    if(ground!==undefined){
      // White print on a dark ground, as on the Incheon and Seohae lines.
      box(p,css(ground),0,0,1536,96)
      write(p,'타는 곳',690,50,62,240,'#fff');box(p,'#fff',815,24,3,48)
      write(p,'Tracks',905,50,34,150,'#fff',500)
      for(const [i,x] of [300,1236].entries()){
        write(p,ends[i],x,50,48,300,'#fff');arrow(p,x+(i?1:-1)*230,48,30,PI,'#fff')
      }
      return
    }
    box(p,color,0,0,1536,96);box(p,'#f7f7f3',560,0,416,96)
    write(p,'타는 곳',700,48,62,240,'#1c2024');write(p,'Tracks',898,48,34,130,'#1c2024',500)
    for(const [i,x] of [270,1266].entries()){
      write(p,ends[i],x,48,50,300,'#fff')
      const s=i?1:-1,o=x+s*(-215)
      p.fillStyle='#fff';p.beginPath();p.arc(o,48,36,0,PI*2);p.fill()
      write(p,number||c.line.name.slice(0,2),o,50,number?54:26,58,color)
      arrow(p,x+s*215,48,30,PI,'#fff')
    }
  })
  const tracks=track(' tracks',board)
  // The sign over the gates of Incheon Line 2 is orange (19325, 27396, 33046).
  const gateway=over===undefined?tracks:track(' gateway',over)
  const list=exitNumbers(c,st)
  const out=sign(id+' out',1024,96,p=>{
    if(board!==undefined)box(p,css(way),0,0,1024,96)
    else{box(p,'#ffc91c',0,0,430,96);box(p,'#f7f7f3',430,0,594,96)}
    write(p,'나가는 곳',150,48,58,240,'#1c2024');write(p,'Way Out',342,48,34,140,'#1c2024',500)
    const pitch=Math.min(72,470/Math.max(1,list.length))
    for(const [i,e] of list.entries()){
      const x=476+pitch*i
      if(board!==undefined)box(p,'#1c2024',x-pitch*.41,18,pitch*.82,60)
      else{p.strokeStyle='#1c2024';p.lineWidth=3;p.strokeRect(x-pitch*.41,18,pitch*.82,60)}
      write(p,e,x,50,pitch*.66,pitch*.74,board!==undefined?css(way):'#1c2024')
    }
    arrow(p,984,48,30,0,'#1c2024')
  })
  const booth=sign(id+' booth',512,64,p=>{
    box(p,'#f4f4f1',0,0,512,64)
    p.fillStyle='#2b4f9e';p.beginPath();p.arc(120,32,24,0,PI*2);p.fill()
    write(p,'i',120,33,38,20,'#fff');write(p,st.stop.name+'  안내',290,33,38,280,'#23303c')
  })
  // Printed once for each colour.
  const machine=sign('Hall ticket machine'+(kiosk===0x2456a6?'':' '+css(kiosk)),256,512,p=>{
    box(p,'#c9cdcf',0,0,256,512);box(p,css(kiosk),0,0,256,64)
    write(p,'교통카드 발매·충전',128,33,25,236,'#fff')
    box(p,'#10202c',28,86,200,140);box(p,'#3f8fd0',36,94,184,124)
    for(let i=0;i<6;i++)box(p,i%3===1?'#f2c94a':'#eef4f8',44+i%3*58,104+Math.floor(i/3)*56,50,46)
    box(p,'#5b6469',30,250,92,16);box(p,'#5b6469',30,284,92,16)
    box(p,'#d9443a',150,246,74,58);box(p,'#22282c',158,254,58,42)
    box(p,'#6d767b',28,340,200,72);box(p,'#2a3135',40,352,176,48);box(p,'#a4abaf',0,440,256,72)
  })
  const office=over!==undefined?sign('Hall office dark',256,64,p=>{
    box(p,'#2c2a2b',0,0,256,64)
    p.strokeStyle='#ef8a22';p.lineWidth=5;p.beginPath();p.arc(28,32,16,0,PI*2);p.stroke()
    write(p,'i',28,33,24,14,'#ef8a22');write(p,'고객안내센터',112,33,24,122,'#fff')
    box(p,'#ef8a22',180,16,2,32);write(p,'Information',218,25,12,66,'#fff',500);write(p,'Center',218,41,12,66,'#fff',500)
  }):sign('Hall office',256,64,p=>{
    box(p,'#7d868b',0,0,256,64)
    p.fillStyle='#23303c';p.beginPath();p.arc(38,32,20,0,PI*2);p.fill()
    write(p,'i',38,33,30,16,'#fff');write(p,'고객안전실',156,33,34,170,'#fff')
  })
  // Tall panel beside the way down, as on Incheon Line 2 (33071, 33068, 33041).
  const guide=tint===undefined?undefined:sign('Hall guide '+c.line.code+' '+c.dir,256,1024,p=>{
    box(p,css(tint),0,0,256,1024)
    arrow(p,72,92,44,PI*1.25,'#fff')
    p.fillStyle='#fff';p.beginPath();p.moveTo(136,132)
    for(let i=0;i<4;i++){p.lineTo(136+i*22,132-i*21);p.lineTo(136+i*22,111-i*21)}
    p.lineTo(224,48);p.lineTo(224,132);p.fill()
    write(p,'타는 곳',128,214,62,214,'#fff');write(p,'Tracks',128,274,36,200,'#fff',500)
    box(p,'#fff',28,330,200,4)
    for(const [i,e] of ends.entries())write(p,e,128,392+i*66,42,206,'#fff')
  })
  return {tracks,gateway,out,booth,machine,office,guide}
}

/** Fare gates, 1.25 m long. Old lines turn three arms, newer ones have
 * flaps that stand open. Nobody has to pay, so arms do not block the way. */
function gates(b:Batch,hall:Hall,arms:boolean,line:number,closed=false,lid?:number,rail=0xa9d3cd,turn=false,ways?:number){
  // Line 6 has orange end panels with a grab rail that rises from them
  // (photographs 27386, 24850), lines 5 and 7 red panels on plain steel (23435, 25212).
  const code=b.course.line.code.slice(0,2),orange=code==='K6',red=/K[578]/.test(code),lime=code==='Kl',shell=0xd98a35
  const {y,gate:g,left,right}=hall,steel=0xb4b9ba
  const pitch=.92,wide=1.36,from=left+1.5,to=right-4.6
  // The wide gate counts as one of the ways seen in photographs.
  const lanes=Math.min(ways?ways-1:9,Math.max(2,Math.floor((to-from-wide)/pitch)))
  const total=lanes*pitch+wide,x0=(from+to)/2-total/2
  const posts=Array.from({length:lanes+1},(_,i)=>x0+i*pitch);posts.push(x0+total)
  for(const [i,x] of posts.entries()){
    for(const s of [-1,1]){
      b.box('steel',g+s*.46,x,y+.49,.27,.98,.32,steel)
      b.box('rubber',g+s*.622,x,y+.8,.15,.25,.012,0x15191b)
      // Green arrow for the way through, red for the other.
      const open=i===posts.length-1||(i%3===0?s<0:s>0)
      b.box(open?'light':'red',g+s*.631,x,y+.81,.075,.075,.008,open?0x35e070:0xffffff)
      b.box('steel',g+s*.36,x,y+.12,.275,.24,.5,0x90979a)
      if(orange){
        for(const o of [-1,1])b.box('paint',g+s*.605,x+o*.105,y+.57,.062,.78,.06,shell)
        b.box('paint',g+s*.615,x,y+1.0,.28,.05,.12,shell)
        b.box('paint',g+s*.615,x,y+.2,.285,.09,.06,shell)
        // The rail starts at one side of the housing and leans inwards.
        b.rod('paint',b.coord(g+s*.6,x-.1,y+1),b.coord(g+s*.5,x-.1,y+1.33),.024,shell)
      }
      // Lime end panels under dark rounded tops on the Ui line (23931, 32956).
      if(lime){b.box('paint',g+s*.6,x,y+.5,.05,.98,.325,0xa3c62f);b.box('rubber',g+s*.42,x,y+1.01,.4,.06,.3,0x2a2d2f)}
      // Red ends under a dark bent rail on Incheon Line 1 (19380, 25035, 27908).
      if(turn){
        b.box('paint',g+s*.6,x,y+.68,.285,.34,.07,0xa8322c)
        b.rod('rubber',b.coord(g+s*.52,x-.1,y+1.02),b.coord(g+s*.3,x-.1,y+1.3),.024,0x2a2d2f)
      }
      if(red)for(const o of [-1,1])b.box('paint',g+s*.42,x+o*.139,y+.72,.008,.2,.26,0x8f2f2c)
    }
    if(turn)b.rod('rubber',b.coord(g-.3,x-.1,y+1.3),b.coord(g+.3,x-.1,y+1.3),.024,0x2a2d2f)
    if(orange)b.box('paint',g,x-.1,y+1.33,.05,.035,1.02,shell)
    b.box('steel',g,x,y+.72,.25,.42,.68,steel)
    b.box(lid===undefined?'steel':'paint',g,x,y+1.0,.29,.055,1.27,lid??0xd4d7d6)
    b.box('rubber',g+.3,x,y+1.031,.2,.012,.3,0x20262a)
    if(i===posts.length-1)continue
    const last=i===lanes,gap=last?wide:pitch
    if(last||!arms){
      // Low flaps folded back against the housings.
      for(const o of [.17,gap-.17])b.box('gate-arm',g,x+o,y+.74,.022,.44,.3,last?0x2f6fb0:0x31383c)
      continue
    }
    const hub=b.coord(g+.05,x+.15,y+.78)
    for(const [dx,dy] of [[.52,.02],[.2,-.36],[.16,-.3]] as const)
      b.rod('gate-arm',hub,b.coord(g+.05+(dx===.16?.3:dx===.2?-.26:0),x+.15+dx,y+.78+dy),.02,line)
  }
  // Bent tube barriers with glass close the rest of the line.
  const fence=(u:number,v:number)=>{
    if(v-u<.35)return
    const n=Math.max(1,Math.round((v-u)/1.35)),l=(v-u)/n
    for(let i=0;i<n;i++){
      const m=u+(i+.5)*l,w=l-.09
      for(const s of [-1,1])b.pole('steel',g,m+s*w/2,y+.54,.024,1.08,0xc3c8c9)
      b.box('steel',g,m,y+1.08,w,.045,.045,0xc3c8c9)
      b.box('steel',g,m,y+.2,w,.035,.035,0xc3c8c9)
      b.box('glass',g,m,y+.62,w-.14,.7,.014,rail)
    }
  }
  fence(left+.06,posts[0]-.17);fence(posts[posts.length-1]+.17,closed?right-.06:right-3.62)
  if(!closed)fence(right-.72,right-.06)
  return {x0,x1:x0+total}
}
/** Round glass booth on a brown base, beside the gates. */
function booth(b:Batch,hall:Hall,color:number,print:string){
  const {y,gate:d,right}=hall,x=right-2.15,r=1.36
  b.pole('paint',d,x,y+.06,r+.12,.12,0xf0f0ec)
  b.pole('paint',d,x,y+.56,r,.9,color)
  b.pole('paint',d,x,y+1.03,r+.05,.06,0xf0f0ec)
  b.pole('glass',d,x,y+1.62,r-.03,1.12,0xbfd9da)
  b.pole('paint',d,x,y+2.3,r+.1,.28,0xf0f0ec)
  for(let i=0;i<8;i++){
    const t=PI*(i+.5)/4
    b.pole('steel',d+Math.cos(t)*r,x+Math.sin(t)*r,y+1.62,.022,1.12,0xbfc5c6)
  }
  for(const s of [-1,1])b.wrap(print,d,x,y+2.3,r+.108,.27,s>0?0:PI)
  b.box('paint',d,x,y+1.1,1.4,.05,.6,0x9a8068)
  b.face('shadow',d,x,y+.03,4,4,0,0xffffff,-HALF)
}

/** Ticket office beside the gates: white ribbed steel, a coloured sill and
 * windows to all sides. Read off photographs 25040, 23688 and 30712. */
function office(b:Batch,hall:Hall,color:number,print:string){
  const {y,gate,right}=hall,a=gate-1.9,z=gate+2.2,l=right-3.45,r=right-.02,top=y+room,mid=(l+r)/2
  const sill=y+.94,low=y+1.12,high=y+2.08,white=new T.Color(0xe9e9e4).multiplyScalar(1.22),groove=0x83868a
  const across=(k:string,d:number,u:number,v:number,c:Shade)=>
    b.quad(k,b.coord(d,l,u),b.coord(d,l,v),b.coord(d,r,v),b.coord(d,r,u),c)
  // White boards lapped like weatherboarding, 10 cm each (18891, 19324).
  for(const [u,v] of [[y+.13,sill],[high,top]]){
    b.sweep('base',a,z,[[l,u],[l,v]],white)
    for(const d of [a,z])across('base',d,u,v,white)
    for(let h=u+.1;h<v-.02;h+=.1){
      b.sweep('base',a-.004,z+.004,[[l-.004,h],[l-.004,h+.022]],groove)
      for(const d of [a-.004,z+.004])across('base',d,h,h+.022,groove)
    }
  }
  b.box('base',gate+.15,mid,y+.065,r-l+.02,.13,z-a+.02,0x2a2829)
  b.box('paint',gate+.15,mid,(sill+low)/2,r-l+.06,low-sill,z-a+.06,color)
  // Behind the glass a lit room with a counter.
  b.box('paint',gate+.15,mid+.5,(low+high)/2,r-l-1.1,high-low,z-a-1,0xd9dad6)
  b.sweep('glass',a,z,[[l,low],[l,high]],0xb9cdd2)
  for(const d of [a,z])across('glass',d,low,high,0xb9cdd2)
  for(const d of [a+.03,gate+.15,z-.03])b.box('steel',d,l+.02,(low+high)/2,.06,high-low,.06,0xc3c8c9)
  for(const d of [a+.02,z-.02])for(const x of [mid,r-.03])b.box('steel',d,x,(low+high)/2,.06,high-low,.06,0xc3c8c9)
  b.face(print,z+.012,mid,y+2.36,1.7,.36,PI)
  b.face(print,a-.012,mid,y+2.36,1.7,.36,0)
  b.face(print,gate+.15,l-.012,y+2.36,1.7,.36,-HALF)
}

/** Height of the vault over the paid side, a segment of a circle. */
const vaultAt=({y,left,right}:Hall,rise:number)=>{
  const half=(right-left)/2,mid=(left+right)/2,r=(half*half+rise*rise)/2/rise
  return (x:number)=>y+room+Math.sqrt(Math.max(0,r*r-(x-mid)**2))-r+rise
}
/** Vault with ribs, ducts and a row of spotlights. The suspended ceiling
 * outside the gates ends at `z` in a lattice girder (photographs 31906, 19324, 33046). */
function vault(b:Batch,hall:Hall,z:number,rise:number,wall:Shade,key:string,pitch:number,screen?:number,bars=0){
  const {y,a,left,right}=hall,top=y+room,mid=(left+right)/2,at=vaultAt(hall,rise),n=12
  const xs=Array.from({length:n+1},(_,i)=>left+(right-left)*i/n)
  if(rise<2){
    // A shallow one of white slats with dark joints and a few downlights
    // (Galsan, photograph 23939).
    b.sweep('base',a,z,xs.map((x):ProfilePoint=>[x,at(x),1.7]),0xdfe2dd,1,3.2)
    for(let d=a+.5;d<z-.2;d+=.9)b.sweep('base',d,d+.03,xs.map((x):ProfilePoint=>[x,at(x)-.008]),0x34383a)
    for(let d=a+2.75;d<z-1;d+=2.7)for(const u of [-.55,-.2,.2,.55]){
      const x=mid+u*(right-mid);b.box('lamp',d,x,at(x)-.03,.2,.03,.2,0xf4f6ff)
    }
    for(const d of [a,z])for(let i=0;i<n;i++)
      b.quad(key,b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),wall,pitch)
    return
  }
  b.sweep('base',a,z,xs.map((x):ProfilePoint=>[x,at(x),1.5+.35*Math.abs(x-mid)/(right-mid)]),0xb4b8b3,1,3.2)
  const bay=(z-a)/Math.round((z-a)/2.4)
  for(let d=a+bay/2;d<z-.2;d+=bay){
    const u=d-.09,v=d+.09,low=xs.map((x):ProfilePoint=>[x,at(x)-.2,1.55])
    b.sweep('base',u,v,low,0xc3c7c1)
    for(let i=0;i<n;i++)for(const e of [u,v])
      b.quad('base',b.coord(e,xs[i],at(xs[i])-.2),b.coord(e,xs[i],at(xs[i])),b.coord(e,xs[i+1],at(xs[i+1])),b.coord(e,xs[i+1],at(xs[i+1])-.2),0xa3a7a2)
    // Braces lean from the ribs to the duct along the crown.
    if(d+bay<z)for(const s of [-1,1]){
      const x=mid+s*(right-left)*.24
      b.rod('base',b.coord(d,x,at(x)-.2),b.coord(d+bay/2,mid+s*.5,at(mid)-.3),.05,0xc3c7c1)
      b.rod('base',b.coord(d+bay,x,at(x)-.2),b.coord(d+bay/2,mid+s*.5,at(mid)-.3),.05,0xc3c7c1)
    }
  }
  const h=at(mid)
  b.sweep('base',a,z,[[mid-.5,h],[mid-.4,h-.42,1.5],[mid+.4,h-.42,1.5],[mid+.5,h]],0xc9ccc7)
  for(const s of [-1,1]){
    const x=mid+s*(right-left)*.37,c=at(x)-.5
    b.sweep('base',a,z,Array.from({length:9},(_,i):ProfilePoint=>{
      const t=i*PI/4;return [x+Math.cos(t)*.32,c+Math.sin(t)*.32,1.25-.3*Math.sin(t)]
    }),0xc3c7c2)
  }
  for(let d=a+.8;d<z-.4;d+=1.25)b.box('lamp',d,mid,h-.43,.24,.03,.24,0xf4f6ff)
  // Dark gable behind the end wall, panels over the edge of the low ceiling.
  for(const [d,k,c,t] of [[a,'base',0x6a6d6c,1],[z,key,wall,pitch]] as const)for(let i=0;i<n;i++)
    b.quad(k,b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),c,t)
  for(const g of [.02,.28])b.box('steel',z-.05,mid,top-g,right-left,.05,.06,0x8b9092)
  const parts=Math.round((right-left)/.5)
  for(let i=0;i<parts;i++){
    const l=left+(right-left)*i/parts,r=left+(right-left)*(i+1)/parts
    b.rod('steel',b.coord(z-.05,l,top-(i%2?.04:.27)),b.coord(z-.05,r,top-(i%2?.27:.04)),.018,0x8b9092)
  }
  b.box('paint',z-.6,mid,top+.06,right-left,.24,.2,0xe9ebe8)
  if(screen!==undefined){
    b.box('paint',a+.05,mid,y+.13+(room-.23)/2,5.4,room-.23,.08,screen)
    for(let i=1;i<6;i++)b.box('rubber',a+.093,mid-2.7+i*.9,y+.13+(room-.23)/2,.02,room-.23,.006,0x6d6a62)
    for(let i=0;i<bars;i++)b.box('lamp',a+.12,mid+(i-(bars-1)/2)*.72,y+1.5,.12,2.4,.05,0xf4f6ff)
  }
}

/** The way out under a glazed vault: high white walls, beams across and a
 * grid of green steel (Incheon Bus Terminal, photographs 23972, 23987, 29106). */
function atrium(b:Batch,hall:Hall,a:number,tall:number){
  const {y,z,left,right}=hall,top=y+room,high=y+tall,mid=(left+right)/2,n=12,teal=0x86aca3,white=0xecedea
  if(!b.kit.has(daylight))b.kit.set(daylight,new T.MeshBasicMaterial({color:0xc5e7ff}))
  const lift=high-top,arc=vaultAt(hall,3),at=(x:number)=>arc(x)+lift
  const xs=Array.from({length:n+1},(_,i)=>left+(right-left)*i/n)
  for(const x of [left,right])b.sweep('paving',a,z,[[x,top,1.1],[x,high,1.25]],white,finishPitch.paving)
  b.sweep(daylight,a,z,xs.map((x):ProfilePoint=>[x,at(x)]),0xfff6ea)
  for(const x of xs.slice(1,-1))b.sweep('base',a,z,[[x-.045,at(x)-.02],[x-.045,at(x)-.15],[x+.045,at(x)-.15],[x+.045,at(x)-.02]],teal)
  const bays=Math.round((z-a)/1.05)
  for(let i=0;i<=bays;i++){
    const d=a+(z-a)*i/bays,w=i%4?.045:.1
    b.sweep('base',Math.max(a,d-w),Math.min(z,d+w),xs.map((x):ProfilePoint=>[x,at(x)-(i%4?.14:.24),1.15]),teal)
  }
  for(const d of [a,z])for(let i=0;i<n;i++)
    b.quad(d===a?'paving':'base',b.coord(d,xs[i],top),b.coord(d,xs[i],at(xs[i])),b.coord(d,xs[i+1],at(xs[i+1])),b.coord(d,xs[i+1],top),d===a?white:0xc9d2cf,finishPitch.paving)
  // Beams bow slightly and run from wall to wall under the glass.
  const across=Math.max(1,Math.round((z-a)/5.4)),bow=(x:number)=>high-.75+.35*(1-((x-mid)/(right-mid))**2)
  for(let i=0;i<across;i++){
    const d=a+(z-a)*(i+.6)/across
    for(const [h,k] of [[0,.85],[.78,1.1]] as const)b.sweep('base',d-.45,d+.45,xs.map((x):ProfilePoint=>[x,bow(x)+h,k]),teal)
    for(const e of [d-.45,d+.45])for(let j=0;j<n;j++)
      b.quad('base',b.coord(e,xs[j],bow(xs[j])),b.coord(e,xs[j],bow(xs[j])+.78),b.coord(e,xs[j+1],bow(xs[j+1])+.78),b.coord(e,xs[j+1],bow(xs[j+1])),teal)
  }
  // Round floodlights along both walls.
  for(let d=a+1.5;d<z-1;d+=3)for(const [x,s] of [[left,1],[right,-1]] as const){
    b.box('steel',d,x+s*.1,top+.45,.2,.2,.2,0xc3c8c9);b.box('lamp',d,x+s*.21,top+.45,.02,.15,.15,0xf4f6ff)
  }
}

/** Platform walls that go on through the ceiling to the floor of the hall. */
function openWalls(b:Batch,{open,left,right,well:[w0,w1],y}:Hall,wall:Shade,key:string,pitch:number){
  if(open)for(const x of [left,right])b.sweep(key,w0,w1,[[x,open.under-.02],[x,y,.8]],wall,pitch)
}

const seated=['삼산체육관','아라','수원시청']
/** Everything above the platform ceiling, apart from the stairs. */
export function buildHall(b:Batch,st:Platform,hall:Hall,dress:Dress,labels:Labels){
  const {y,a,z,gate,left,right,well:[w0,w1],flights,mouths,moving}=hall
  const paint=paints.get(b.course.line.code.slice(0,2)+'/'+st.stop.code)??{},finish=paint.clad?{...dress.finish,clad:'tile' as const}:dress.finish
  // Pale walls without a stripe come out greyer than photographed.
  const plain=paint.wall??dress.wall,wall:Shade=paint.bare?new T.Color(plain).multiplyScalar(1.24):plain,tint=paint.post??dress.post,slab=paint.floor??dress.floor
  const top=y+room,key='wall-'+finish.wall,pitch=finishPitch[key as keyof typeof finishPitch]
  const print=hallSigns(b,st,paint.guide,paint.board,paint.way,paint.over,paint.machine),stone=paint.polish?'paving-gloss':'paving'
  const holes=hallHoles(hall),{open}=hall
  // Light falls off slightly between the rows of tubes and towards the walls.
  const lit=(d:number)=>1.02+.1*Math.cos((d-gate)*PI/1.5)
  const floor=(u:number,v:number,l:number,r:number)=>
    b.sweep(stone,u,v,[[l,y],[r,y]],slab,finishPitch.paving,3.2,undefined,lit)
  floor(a,w0,left,right);floor(moving?.[1]??w1,z,left,right)
  let from=left
  const wells=moving?[[w0,w1],moving]:[[w0,w1]]
  for(const [u,v] of wells){
    from=left
    for(const [l,r] of [...holes,[right,right] as const]){if(l>from+.01)floor(u,v,from,l);from=r}
  }
  // The landing between the two openings lies just over that of the stairs.
  if(moving)b.sweep(stone,w1,moving[0],[[left,y+.003],[right,y+.003]],slab,finishPitch.paving,3.2,undefined,lit)
  // A darker border and bands across the open area.
  const inlay=paint.inlay??0x77756f
  const band=(u:number,v:number,l:number,r:number)=>b.sweep(stone,u,v,[[l,y+.004],[r,y+.004]],inlay,finishPitch.paving)
  for(const [l,r] of [[left,left+.42],[right-.42,right]])for(const [u,v] of !open?[[a,z]]:[[a,w0],[w1,z]])band(u,v,l,r)
  const pattern=paint.pattern??'cross',l0=left+.42,r0=right-.42
  // Whole squares on both sides of the gates, clear of the stairs.
  const fields:[number,number][]=[[(moving?.[1]??w1)+(pattern==='strew'||pattern==='curve'||paint.spot!==undefined?.7:3.2),gate-1.4],[gate+1.4,z-.8]]
  if(paint.spot===undefined&&(pattern==='cross'||pattern==='grid'))for(let d=gate+3.2;d<z-1;d+=4.8)band(d,d+.6,l0,r0)
  // Dark bands run on inside the gates too (29474, 29136, 26010).
  if(paint.spot===undefined&&(pattern==='cross'||pattern==='grid')&&paint.board!==undefined&&paint.inlay!==undefined)for(let d=gate-2.4;d-.6>(moving?.[1]??w1)+.3;d-=4.8)band(d-.6,d,l0,r0)
  // Single dark stones scattered over the paving, or small ones at its corners
  // (23939, 25421, 19380, 29092). Their order is an estimate.
  if(paint.spot!==undefined)for(const [u,v] of fields)for(let i=0,d=u+.6;d<v-.4;i++,d+=1.6)
    for(let x=l0+.6+(i*5%4)*.8;x<r0-.4;x+=3.2)b.face('base',d,x,y+.005,paint.spot,paint.spot,0,inlay,-HALF)
  // A single dark line along the hall (30704).
  // It passes the opening of the stairs and runs on under the gates.
  if(pattern==='line'){
    let x=l0+(r0-l0)*.36
    for(const [l,r] of holes)if(x+.3>l-.3&&x<r+.3)x=r+.55
    if(x+.4<r0)band(a+.6,z-.8,x,x+.3)
  }
  if(pattern==='grid'&&paint.board!==undefined)for(const x of [left+(right-left)*.36,left+(right-left)*.64])band(fields[0][0],gate-1.4,x-.2,x+.2)
  if(pattern==='grid')for(const x of [left+(right-left)*.36,left+(right-left)*.64])band(gate+1.4,z-.8,x-.2,x+.2)
  if(pattern==='check')for(const [u,v] of fields)for(let i=0,d=u;d+.8<=v;i++,d+=.8)
    for(let x=l0+(i%2)*.8;x+.8<=r0;x+=1.6)band(d,d+.8,x,x+.8)
  if(pattern==='dash')for(const [u,v] of fields)for(let i=0,d=u;d+.6<=v;i++,d+=.6)
    for(let x=l0+.3+(i%2)*.6;x+.5<r0;x+=1.2)b.face('base',d,x+.25,y+.005,.5,.09,0,inlay,-HALF)
  // Longer ones far apart (19322, 30697).
  if(pattern==='strew')for(const [u,v] of fields)for(let i=0,d=u+.3;d+.1<=v;i++,d+=1.2)
    for(let x=l0+.5+(i%2)*1.2;x+.8<r0;x+=2.4)b.face('base',d,x+.4,y+.005,.8,.15,0,inlay,-HALF)
  // Arcs of one width that cross each other, with a few straight ties
  // (30688, 30685, 30673). Their centres are estimates.
  if(pattern==='curve'){
    const w=r0-l0,h=.17
    const inside=(d:number,x:number)=>x>l0-.12&&x<r0+.12&&fields.some(([u,v])=>d>u&&d<v)
    const strip=(at:(t:number,o:number)=>[number,number],n:number,lift:number)=>{
      const p=(t:number,o:number)=>{const [d,x]=at(t/n,o);return b.coord(d,x,y+lift)}
      for(let i=0;i<n;i++)if(inside(...at((i+.5)/n,0)))
        b.quad(stone,p(i,-h),p(i,h),p(i+1,h),p(i+1,-h),inlay,finishPitch.paving)
    }
    const from=fields[0][0],n=Math.ceil((z-from)/5)
    for(let i=0;i<=n;i++){
      const d=from+i*5,left=i%2===0,x=left?l0+w*.12:r0-w*.12,r=w*(i%3===0?.68:.5),side=left?1:-1
      strip((t,o)=>{const q=(t-.5)*PI*1.1;return [d+Math.sin(q)*(r+o),x+side*Math.cos(q)*(r+o)]},26,.004+i%3*.0008)
      // A tie leans from this arc to the far wall.
      strip((t,o)=>[d+2.1+t*1.5+o*.96,x+side*w*(.3+t*.46)-side*o*.28],8,.0068)
    }
  }
  // Tactile path from the stairs through the wide gate to both exits.
  const guide=(u:number,v:number,l:number,r:number,dots=false)=>
    b.sweep(dots?'bumps':'ribs',u,v,[[l,y+.012],[r,y+.012]],tactileTint,.3)
  const row=gates(b,hall,paint.turn||/^K[1-4]/.test(b.course.line.code),paint.turn?0xa8322c:dress.line,paint.open&&paint.counter===undefined,paint.lid,paint.rail,paint.turn,paint.lanes)
  const lane=row.x1-.68
  if(open){
    const {middle,reach}=open
    // From the tops of both short flights to the middle, then on to the gates.
    const x=(left+right)/2
    guide(middle-.15,middle+.15,left+reach+.3,right-reach-.3)
    for(const o of [-1,1])guide(middle-1,middle+1,x+o*((right-left)/2-reach-.17)-.15,x+o*((right-left)/2-reach-.17)+.15,true)
    guide(middle+.15,w1+2.4,x-.15,x+.15)
    if(Math.abs(x-lane)>.3)guide(w1+2.4,w1+2.7,Math.min(x,lane)-.15,Math.max(x,lane)+.15)
  }else for(const {x,width} of flights){
    guide(w1+.3,w1+.6,x-width/2,x+width/2,true)
    if(moving){guide(w1+.8,w1+1.1,Math.min(x,lane)-.15,Math.max(x,lane)+.15);continue}
    guide(w1+.6,w1+2.4,x-.15,x+.15)
    if(Math.abs(x-lane)>.3)guide(w1+2.4,w1+2.7,Math.min(x,lane)-.15,Math.max(x,lane)+.15)
  }
  guide(moving?w1+1.1:w1+2.7,gate-.9,lane-.15,lane+.15);guide(gate+.9,z-3.3,lane-.15,lane+.15)
  guide(z-3.3,z-3,Math.min(lane,mouths[0])-.15,Math.max(lane,mouths[1])+.15)
  for(const x of mouths){
    guide(z-3,z-.7,x-.15,x+.15);guide(z-.6,z-.3,x-mouthWidth/2,x+mouthWidth/2,true)
  }
  // Walls with a black skirting and a stripe of the line colour.
  const profile=(x:number):ProfilePoint[]=>[[x,y,.82],[x,y+1.2],[x,top,.92]]
  for(const [x,s] of [[left,1],[right,-1]] as const){
    b.sweep(key,a,z,profile(x),wall,pitch)
    b.sweep('base',a,z,[[x+s*.012,y],[x+s*.012,y+.13]],0x2a2829)
    if(!paint.bare)b.sweep('paint',a,z,[[x+s*.012,top-.4],[x+s*.012,top-.28]],dress.line)
  }
  openWalls(b,hall,wall,key,pitch)
  const sheet=(k:string,d:number,l:number,r:number,low:number,high:number,color:Shade,tile=1)=>
    b.quad(k,b.coord(d,l,low),b.coord(d,l,high),b.coord(d,r,high),b.coord(d,r,low),color,tile)
  // Some halls have stone along the foot of the walls and columns.
  const {dado}=paint
  if(dado!==undefined){
    for(const [x,s] of [[left,1],[right,-1]] as const)
      b.sweep('paving',a,z,[[x+s*.008,y+.13],[x+s*.008,y+1.2]],dado,finishPitch.paving)
    sheet('paving',a+.008,left,right,y+.13,y+1.2,dado,finishPitch.paving)
  }
  sheet(key,a,left,right,y,top,wall,pitch);sheet('base',a+.012,left,right,y,y+.13,0x2a2829)
  from=left
  const head=y+2.48
  for(const x of [...mouths,right+mouthWidth/2]){
    const l=x-mouthWidth/2
    sheet(key,z,from,l,y,top,wall,pitch);sheet('base',z-.012,from,l,y,y+.13,0x2a2829)
    if(dado!==undefined&&l-from>.01)sheet('paving',z-.008,from,l,y+.13,y+1.2,dado,finishPitch.paving)
    if(l<right)sheet(key,z,l,l+mouthWidth,head,top,wall,pitch)
    from=l+mouthWidth
  }
  // Under a vault the suspended ceiling begins outside the gates.
  const rise=paint.rise??0,edge=rise?gate+2.25:a,arc=rise?vaultAt(hall,rise):()=>top
  const sky=paint.atrium?gate+3.2:z
  const roof=(d:number,x:number)=>rise&&d<edge?arc(x):d>sky?y+(paint.atrium??room)-.4:top
  if(paint.atrium)atrium(b,hall,sky,paint.atrium)
  if(rise)vault(b,hall,edge,rise,wall,key,pitch,paint.screen,paint.bars)
  // Suspended panels, cross tubes in rows.
  b.sweep('ceiling-panel',edge,sky,[[left,top],[right,top]],pale(paint.ceiling??dress.ceiling),finishPitch['ceiling-panel'],1.5,undefined,
    d=>2.2+.12*Math.cos((d-gate)*PI/1.5))
  const bright=new T.Color(0xffffff).multiplyScalar(4)
  const tubes=Math.max(3,Math.round((right-left)/3.4))
  for(let d=gate-Math.floor((gate-a-1)/3)*3;d<z-.8;d+=3)for(let i=0;i<tubes;i++){
    if(rise&&d<edge+.5||d>sky-.4)continue
    const x=left+(right-left)*(i+.5)/tubes
    // Swept, as a box would drop a shadow on the floor below.
    const [w,l]=paint.panel?[.33,.33]:paint.strip?[(right-left)/tubes/2-.12,.12]:[.66,.15]
    b.sweep('steel',d-l,d+l,[[x-w,top],[x-w,top-.045],[x+w,top-.045],[x+w,top]],0xc6c9c8)
    b.box('lamp',d,x,top-.052,w*2-.1,.02,l*2-.1,0xe8f0ff)
    // No reflection hangs over the open stairs.
    if(d<w0-1||d>(moving?.[1]??w1)+1||!flights.some(f=>Math.abs(x-f.x)<f.width/2+Math.max(1.7,w*1.25+.1))){
      if(paint.polish)b.face('reflection',d,x,y+.021,w*2.5,l*1.8,0,bright,-HALF)
      else b.face('glint',d,x,y+.02,3.2,1.9,0,0xe8f0ff,-HALF)
    }
  }
  // Two rows of columns clear of the stairs, the gates and the way out.
  // Stout ones keep off the tactile path to the wide gate.
  const island=flights.length===1,even=(right-left)*(island?.27:.34),beam=paint.stout??finish.radius*.95
  const off=paint.stout?Math.min(even,right-lane-beam-.4):even
  for(let k=0;k<8;k++)for(const s of [-1,1]){
    const d=gate+s*3.9+s*k*7
    if(d<a+1.2||d>z-2.4||rise&&d<edge+1||paint.atrium&&d>sky-1)continue
    for(const x of [left+off,right-off]){
      // Out by the exits the shafts may be of stone with eight sides (29110).
      const far=paint.far!==undefined&&s>0&&k>0,eight=paint.eight||far
      const h=room,r=beam,post=far?paint.far!:paint.mate!==undefined&&k%2?paint.mate:tint
      // None stands in the way of the stairs, where islands lie off the middle.
      if(d>w0-r-.2&&d<(moving?.[1]??w1)+1.5&&flights.some(f=>Math.abs(x-f.x)<f.width/2+r+.3))continue
      const part=(m:string,at:number,tall:number,grow:number,c:number)=>eight?b.octagon(m,d,x,at,r+grow,tall,c):dress.round?b.pole(m,d,x,at,r+grow,tall,c)
        :b.box(m,d,x,at,(r+grow)*1.6,tall,(r+grow)*1.6,c)
      if(finish.clad==='tile'&&!eight){
        const q=dress.round?r:r*.8
        if(paint.clad==='slat')b.place(slatShaft(q,h),slats(b),d,x,y+h/2,q*2,h,q*2,post)
        else b.place(tileShaft(q,h,dress.round),dress.round?'post-tile':'post-tile-flat',d,x,y+h/2,q*2,h,q*2,post)
      }else part(finish.clad==='steel'?'steel':'base',y+h/2,h,0,post)
      // Slabs of stone round eight sides, with dark joints (29173, 29175).
      if(eight)for(const at of [.8,1.45,2.1,2.75])part('base',y+at,.012,.003,0x6f6963)
      if(paint.foot===undefined||far)part('base',y+.07,.14,.012,0x2a2829)
      else{
        // Large panels over a metal foot, with open joints between them.
        part('steel',y+.075,.15,.012,paint.foot)
        if(finish.clad!=='tile')for(const at of [.95,1.75,2.55])dress.round?b.hoop('base',d,x,y+at,r+.004,.014,0x8c8f90):part('base',y+at,.014,.004,0x8c8f90)
      }
      part('steel',top-.04,.08,.02,0x9a9c9d)
      if(paint.crown!==undefined){
        const [u,v]=paint.reach??[2.2,2.55]
        part('base',y+(u+v)/2,v-u,.006,paint.crown)
        for(const at of [u,v])part('steel',y+Math.min(at,room-.1),.05,.014,0xc3c5c2)
      }
      // A pale drum and lamps on brackets over the stone shaft (29097).
      if(paint.globe||far){
        if(!far)b.pole('base',d,x,y+(2.3+h)/2,r+.03,h-2.3,0xd9dcdd)
        for(const k of [-1,1]){
          b.box('rubber',d+k*(r+.1),x,y+2.12,.05,.05,.24,0x2c2e30)
          globe(b,d+k*(r+.2),x,y+2.3,.155)
        }
      }
      // A zigzag of tiles low on the shaft (29127).
      // Short chords, held off the tiles so that none dips into the shaft.
      if(paint.wave!==undefined)for(let i=0;i<24;i++){
        const o=(r+.008)/Math.cos(PI/24),p=(j:number,k:number)=>b.coord(d+Math.cos(PI*j/12)*o,x+Math.sin(PI*j/12)*o,y+k)
        const at=(j:number)=>1.15-.2*Math.abs(j%8-4),lo=at(i),hi=at(i+1)
        b.quad('base',p(i,lo),p(i+1,hi),p(i+1,hi+.16),p(i,lo+.16),paint.wave)
      }
      if(paint.stripe!==undefined)for(const at of [.62,2.24])part('paint',y+at,.2,.006,paint.stripe)
      if(dado!==undefined)part('base',y+.67,1.06,.004,dado)
      b.face('shadow',d,x,y+.016,2,2,0,0xffffff,-HALF)
      // A round bench hugs the second pair of columns outside the gates where one is photographed.
      if(s>0&&k===1&&dress.round&&seated.includes(st.stop.name)){
        b.pole('steel',d,x,y+.2,r+.24,.4,0x8d9294);b.pole('paint',d,x,y+.425,r+.46,.05,0x9a6f45)
      }
    }
  }
  // Tiled parapets round the stairs, with a rail on top.
  // Halls open to the platform have glass round the opening (ui-atrium.ts).
  if(!hall.open)for(const [i,[u,v]] of wells.entries())for(const [l,r] of holes){
    // People come out at `open`, where the parapet ends.
    const [shut,open,out]=i?[v,u,1]:[u,v,-1]
    for(const x of [l,r]){
      const s=x===l?-1:1
      b.sweep(key,u,v,[[x,y-.55],[x,y+1.02],[x+s*.12,y+1.02],[x+s*.12,y]],wall,pitch)
      b.sweep('steel',u,v,[[x+s*.03,y+1.02],[x+s*.03,y+1.07],[x+s*.09,y+1.07],[x+s*.09,y+1.02]],0xc3c8c9)
      sheet(key,open,Math.min(x,x+s*.12),Math.max(x,x+s*.12),y,y+1.02,wall,pitch)
    }
    sheet(key,shut,l-.12,r+.12,y-.55,y+1.02,wall,pitch);sheet(key,shut+out*.12,l-.12,r+.12,y,y+1.02,wall,pitch)
    b.box('steel',shut+out*.06,(l+r)/2,y+1.045,r-l+.24,.05,.14,0xc3c8c9)
  }
  if(print.guide)for(const {x} of flights){
    const s=x-left<right-x?1:-1
    b.face(print.guide,w1+.62,(s>0?left:right)+s*.02,y+1.4,.63,2.52,s*HALF)
  }
  if(paint.counter!==undefined)office(b,hall,paint.counter,print.office)
  if(!paint.open)booth(b,hall,paint.booth??0x8f7e70,print.booth)
  // Suspended signs over the gates. Each side reads its own.
  const hang=(d:number,x:number,h:number,w:number,tall:number,front?:string,rear?:string)=>{
    b.box('rubber',d,x,h,w+.06,tall+.06,.12,0x24282b)
    if(front)b.face(front,d-.064,x,h,w,tall,0)
    if(rear)b.face(rear,d+.064,x,h,w,tall,PI)
    for(const o of [-.42,.42]){
      const up=roof(d,x+o*w)
      b.box('steel',d,x+o*w,(h+tall/2+up)/2,.035,up-h-tall/2,.035,0x7f888b)
    }
  }
  const span=Math.min(8.8,row.x1-row.x0+.8),centre=(row.x0+row.x1)/2
  hang(gate+1.1,centre,y+2.42,span,span/16,undefined,print.gateway)
  hang(gate-1.1,centre,y+2.42,span*.72,span*.72*96/1024,print.out)
  for(const x of !open?flights.map(f=>f.x):[centre]){
    hang(w1+.5,x,y+2.45,3.2,.3,print.out);b.face(print.tracks,w1+.566,x,y+2.45,3.2,.2,PI)
  }
  for(const x of mouths)hang(z-1.6,x,y+2.5,2.7,.253,print.out)
  if(labels.led){
    b.box('rubber',gate+2.7,centre,y+2.44,2.46,.75,.17,0x131719)
    b.face(labels.led,gate+2.79,centre,y+2.44,2.38,.67,PI)
    for(const o of [-.8,.8])b.box('steel',gate+2.7,centre+o,(y+2.8+top)/2,.035,top-y-2.8,.035,0x7f888b)
  }
  // Ticket machines, prints and the network map along the walls.
  for(let i=0;i<4;i++){
    const d=gate+3+i*.94
    b.box('paint',d,left+.36,y+.95,.68,1.9,.9,paint.machine??0x24406f)
    b.face(print.machine,d,left+.704,y+.97,.84,1.68,HALF)
  }
  const board=(d:number,s:number,k:string,w:number,h:number,at=1.55)=>{
    const x=s>0?left:right
    b.box('steel',d,x+s*.03,y+at,.06,h+.1,w+.1,0x5e666b);b.face(k,d,x+s*.066,y+at,w,h,s*HALF)
  }
  if(labels.map){if(paint.garden!=='basin')board(gate+9.6,1,labels.map,4.4,1.1);board(gate-4.4,-1,labels.map,4.4,1.1)}
  for(let i=0;i<4;i++)board(gate+5.6+i*2.1,-1,labels.ads[i]??'ad'+i,1.5,1.5)
  for(let i=0;i<2;i++)board(gate-3.4-i*2.1,1,labels.ads[i+1]??'ad'+(i+1),1.5,1.5)
  if(paint.garden)hallGarden(b,hall,paint.garden,Number(st.stop.code.slice(1))||1)
  // Staff room, extinguishers and a hydrant.
  const door=z-2.6
  b.box('steel',door,right-.03,y+1.12,.06,2.24,1.86,0x8a9296)
  for(const o of [-.45,.45])b.box('paint',door+o,right-.065,y+1.05,.05,2.08,.86,paint.door??0x6d777c)
  b.face(print.office,door,right-.1,y+2.36,1.5,.34,-HALF)
  b.box('paint',door-1.9,right-.09,y+.75,.18,1.3,.72,0xc9cccb);b.box('red',door-1.9,right-.19,y+1.52,.05,.11,.11,0xffffff)
  for(const d of [paint.garden?gate+15.2:gate+7.6,gate-6.6])b.pole('paint',d,left+.2,y+.3,.085,.5,0xb0231c)
  exits(b,hall,wall,key,pitch,sheet)
}
/** Two flights up to the street. The way out goes on from their landing. */
function exits(b:Batch,hall:Hall,wall:Shade,key:string,pitch:number,
  sheet:(k:string,d:number,l:number,r:number,low:number,high:number,color:Shade,tile?:number)=>void){
  const {y,z,mouths}=hall,n=hall.climb??0,run=mouthRun(hall),up=y+n*riser,head=2.48
  for(const x of mouths){
    const l=x-mouthWidth/2,r=x+mouthWidth/2,rise:ProfilePoint[]=[[l,y],[r,y]]
    b.sweep('paving',z,z+.6,rise,0xc9c7c2,finishPitch.paving)
    for(let i=0;i<n;i++){
      const d=z+.75+i*.3
      b.box('granite',d,x,y+(i+.5)*riser,mouthWidth,riser,.3,0xb9b6b0)
      b.box('steel',d-.13,x,y+(i+1)*riser+.002,mouthWidth-.06,.008,.04,0xd9ad48)
    }
    // Solid below the treads, so nobody sees through the flight.
    b.sweep('paving',z+.6+n*.3,z+run,[[l,up],[r,up]],0xc9c7c2,finishPitch.paving)
    for(const [side,s] of [[l,1],[r,-1]] as const){
      b.sweep(key,z,z+run,[[side,y],[side,up+head]],wall,pitch)
      b.rod('steel',b.coord(z+.5,side+s*.09,y+.86),b.coord(z+.6+n*.3,side+s*.09,up+.86),.022,0xc3c8c9)
    }
    // The ceiling climbs with the stairs.
    const low=(d:number)=>head-.02+(up-y)*Math.min(1,Math.max(0,(d-z-.6)/Math.max(.3,n*.3)))
    b.sweep('ceiling-panel',z,z+run,[[l,y],[r,y]],0xdedcd6,finishPitch['ceiling-panel'],.6,undefined,undefined,false,undefined,0,d=>y+low(d))
    sheet(key,z+run,l,r,up,up+head,wall,pitch)
    b.box('lamp',z+run-.5,x,up+head-.06,1.22,.03,.2,0xe8f0ff)
    b.box('lamp',z+run-.02,x,up+2,.9,.3,.02,0x9fe8b4)
  }
}
/** Lining of the stairs as far as it can be seen from the platform, for as
 * long as there is no hall. */
export function buildShaft(b:Batch,hall:Hall,wall:number,finish:Finish,ceiling:number){
  const [w0,w1]=hall.well,end=hall.moving?.[1]??w1+2.4,top=hall.y+2.7,key='wall-'+finish.wall
  const pitch=finishPitch[key as keyof typeof finishPitch]
  openWalls(b,hall,wall,key,pitch)
  if(hall.open){
    // The part of the hall that is seen from the platform and the trains.
    const {y,left,right,open:{reach}}=hall,a=w0-3,z=w1+3,high=y+room
    for(const x of [left,right])b.sweep(key,a,z,[[x,y],[x,high,.8]],wall,pitch)
    for(const d of [a,z])b.quad(key,b.coord(d,left,y),b.coord(d,left,high),b.coord(d,right,high),b.coord(d,right,y),wall,pitch)
    for(const [u,v,l,r] of [[a,w0,left,right],[w1,z,left,right],[w0,w1,left+reach,right-reach]])b.sweep('paving',u,v,[[l,y],[r,y]],0xd8d8d4,finishPitch.paving)
    b.sweep('ceiling-panel',a,z,[[left,high],[right,high]],pale(ceiling),finishPitch['ceiling-panel'],1.5,undefined,()=>2)
    for(let d=a+1.5;d<z;d+=3)for(const x of [left+1.6,left+4.4,(left+right)/2,right-4.4,right-1.6])b.box('lamp',d,x,high-.02,.6,.02,.6,0xe8f0ff)
    return
  }
  for(const {x,width} of hall.flights){
    const l=x-width/2-.11,r=x+width/2+.11,low=hall.y-.52
    for(const side of [l,r])b.sweep(key,w0,end,[[side,low],[side,top,.8]],wall,pitch)
    for(const d of [w0,end])b.quad(key,b.coord(d,l,low),b.coord(d,l,top),b.coord(d,r,top),b.coord(d,r,low),wall,pitch)
    b.sweep('ceiling-panel',w0,end,[[l,top],[r,top]],ceiling,finishPitch['ceiling-panel'])
    for(let d=w0+1.5;d<end;d+=2.6)b.box('lamp',d,x,top-.03,1.2,.03,.2,0xe8f0ff)
  }
}
