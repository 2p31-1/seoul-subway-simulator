import type {Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {finishPitch} from '../platform-finish.ts'
import type {Post} from './own-halls.ts'
import {flightWalls} from './line34-flights.ts'

// Features that only one ticket hall of Lines 3 and 4 has, read from
// photographs taken at the gates. Links are in docs/seoul-concourse.md.
// Sizes are estimates, and so are the places along the hall.

type Room={left:number,right:number,a:number,z:number,gate:number,y:number,top:number,
  /** Columns, and the flights to the street behind the far wall. */
  posts?:readonly Post[],ways?:readonly {l:number,r:number,z:number,end:number,top:number}[]}
type Feature=(b:Batch,r:Room)=>void
const walls=({left,right}:Room)=>[[left,1],[right,-1]] as const
/** Tiles of another colour along both walls, `at` above the floor. */
const lines=(rows:readonly (readonly [at:number,deep:number])[],color:number):Feature=>(b,r)=>{
  for(const [x,s] of walls(r))for(const [at,deep] of rows)
    b.sweep('paint',r.a,r.z,[[x+s*.007,r.y+at-deep/2],[x+s*.007,r.y+at+deep/2]],color)
}
/** A strip of the ceiling between two distances and two offsets, seen from below. */
const strip=(b:Batch,h:number,[u,l0,r0]:readonly number[],[v,l1,r1]:readonly number[],color:number)=>
  b.quad('paint',b.coord(u,l0,h),b.coord(u,r0,h),b.coord(v,r1,h),b.coord(v,l1,h),color)

/** Pyeongchon: concrete ribs in a deep grid. Every other bay holds a lamp. */
const waffle=(color=0xb9ab86):Feature=>(b,{left,right,a,z,gate,top})=>{
  const n=2*Math.max(3,Math.round((right-left)/3.4)),w=(right-left)/n,h=top-.17
  for(let i=0;i<n;i++){
    // A lamp hangs in the middle of every other bay.
    const c=left+(i+.5)*w
    b.sweep('base',a,z,[[c-.15,top],[c-.08,h],[c+.08,h],[c+.15,top]],color,1,6.4)
  }
  for(let d=gate+.75-Math.floor((gate+.75-a)/1.5)*1.5;d<z-.1;d+=1.5)if(d>a+.1)b.box('base',d,(left+right)/2,(top+h)/2+.004,right-left,.162,.17,color)
}
/** Mia: open grids of reddish brown blades over the gates. */
const blades:Feature=(b,{left,right,a,z,gate,top})=>
  b.sweep('panel-louver',Math.max(a+.2,gate-7),Math.min(z-.2,gate+9),[[left+.1,top-.014],[right-.1,top-.014]],0xa5492e,1.2,4.2)
/** Beomgye: green panels cross the ceiling over the gates. */
const green:Feature=(b,{left,right,gate,top})=>
  b.sweep('paint',gate-2.6,gate+2.6,[[left,top-.005],[right,top-.005]],0x74a78c)
/** Indeogwon: one more blue-green strip runs askew between the straight ones. */
const askew:Feature=(b,{left,right,gate,top})=>{
  const m=(left+right)/2,w=(right-left)*.27
  strip(b,top-.008,[gate+4.2,m-w-.24,m-w+.24],[gate+10.6,m+w-.24,m+w+.24],0x3f7f7c)
}
/** Maebong: two round ducts under the ceiling. */
const ducts:Feature=(b,{left,right,a,z,gate,top})=>{
  const r=.3
  for(const [x,s] of [[left,1],[right,-1]] as const){
    const c=x+s*(r+.42),u=Math.max(a+.6,gate-14),v=z-3.4
    b.pipe('base',u,v,c,top-r-.06,r,0xc6b594)
    for(let d=u+1.2;d<v-.2;d+=1.6)b.pipe('base',d-.03,d+.03,c,top-r-.06,r+.02,0xa89a7e)
  }
}
/** Ssangmun: glass drum with a brown foot and head in front of the gates. */
const drum:Feature=(b,{left,right,gate,y,top})=>{
  const d=gate+7.4,x=(left+right)/2,h=top-y
  b.pole('paint',d,x,y+.29,.62,.58,0x4b3a33);b.pole('steel',d,x,y+.62,.63,.08,0xb7b9b9)
  b.pole('paint',d,x,y+(.66+h-.5)/2,.3,h-1.16,0x34364a)
  b.pole('glass',d,x,y+(.66+h-.5)/2,.58,h-1.16,0xa9bccb)
  b.pole('steel',d,x,y+h-.47,.63,.07,0xb7b9b9);b.pole('paint',d,x,y+h-.22,.66,.44,0x4b3a33)
  b.face('shadow',d,x,y+.016,2.1,2.1,0,0xffffff,-Math.PI/2)
}
/** Dongdaemun History and Culture Park: brown brick with two blind arches. */
const arches:Feature=(b,{right,gate,y,top})=>{
  const x=right,u=gate-1.9,v=gate+4.6
  b.sweep('wall-brick',u,v,[[x-.06,y+.02],[x-.06,top]],0x6b4034,finishPitch['wall-brick'])
  for(const d of [u,v])b.box('paint',d,x-.045,(y+top)/2,.08,top-y,.08,0x4d2f27)
  for(const d of [gate-.2,gate+2.9]){
    b.box('paint',d,x-.066,y+1.2,.012,1.16,1.16,0x2c201d)
    for(let i=0;i<6;i++)b.box('paint',d,x-.066,y+1.78+.0967*(i+.5),.012,.0967,1.16*Math.sqrt(1-((i+.5)/6)**2),0x2c201d)
    // Bricks on edge follow the arch.
    for(let i=0;i<=12;i++){
      const t=Math.PI*i/12
      b.box('paint',d+Math.cos(t)*.68,x-.07,y+1.78+Math.sin(t)*.68,.02,.09,.09,0x8a5644)
    }
  }
}
/** Sinyongsan: blue tiles step down along the wall beside the gates. */
const cascade:Feature=(b,r)=>{
  const steps=[[2.18,2.5],[2.18,2.5],[2.06,2.5],[2.06,2.42],[1.9,2.42],[1.9,2.34],[1.98,2.5],[1.82,2.5],[1.82,2.42],[1.74,2.34],[1.74,2.26],[1.9,2.26],[1.74,2.18],[1.58,2.02],[1.5,1.94],[1.42,1.86],[1.34,1.7],[1.26,1.62]]
  for(const [x,s] of walls(r))steps.forEach(([lo,hi],i)=>{
    const d=s>0?r.gate-2.5+(i+.5)*.27:r.gate+4.5-(i+.5)*.27
    b.box('paint',d,x+s*.008,r.y+(lo+hi)/2,.012,hi-lo,.27,0x3d8fae)
  })
}
/** Sookmyung Women's University: brown lines in pairs, crossed by threes. */
const plaid:Feature=(b,r)=>{
  lines([[.95,.1],[1.2,.1],[2.1,.1],[2.35,.1]],0xa48872)(b,r)
  for(const [x,s] of walls(r))for(let d=r.gate-Math.floor((r.gate-r.a-1)/6.4)*6.4+3.2;d<r.z-1;d+=6.4)
    for(const o of [-.32,0,.32])b.box('paint',d+o,x+s*.008,(r.y+r.top)/2,.008,r.top-r.y,.1,0xa48872)
}
/** Byeollae-byeolgaram: a wall of coloured glass beside the gates. */
const stained:Feature=(b,{right,gate,y})=>{
  const colors=[0x5d3a86,0x2f8a4e,0xd9a92c,0x2d6aa8,0xb8475f,0x7fae3c,0x2a2f55],u=gate-1.8,n=12,m=5,w=6.2/n,h=2.2/m
  b.box('steel',u+3.1,right-.03,y+1.5,.05,2.3,6.3,0x3b3f43)
  for(let i=0;i<n;i++)for(let j=0;j<m;j++)
    b.box('paint',u+(i+.5)*w,right-.06,y+.4+(j+.5)*h,.012,h-.02,w-.02,colors[(i*3+j*5+(i*j)%4)%7])
}
/** Prints of the walls and columns, drawn once for every hall. */
const prints:Readonly<Record<string,readonly [w:number,h:number,light:number,draw:(p:CanvasRenderingContext2D,w:number,h:number)=>void]>>={
  // Red brick with lighter bars that hook into each other at 45 degrees.
  // The woven figure of the real wall is simplified.
  'hall-meander':[768,768,.74,(p,w,h)=>{
    p.fillStyle='#5a2f27';p.fillRect(0,0,w,h)
    p.translate(w/2,h/2);p.rotate(Math.PI/4)
    const c=30,n=20
    for(let i=-n;i<n;i++)for(let j=-n;j<n;j++){
      // Squares of three bars, joined at the ends and turned about in turn.
      const flat=(Math.floor(i/6)+Math.floor(j/6))%2===0,u=((flat?i:j)%6+6)%6,v=((flat?j:i)%6+6)%6
      const light=u<5&&(v%2===0||v===1&&u===4||v===3&&u===0)
      p.fillStyle=light?(i*5+j*3)%4?'#a2845a':'#94764f':(i*7+j*3)%5?'#7a3d32':'#6e352b'
      // Long bricks of two cells, with a joint between them.
      const end=((flat?i:j)&1)===0?1.5:0
      p.fillRect(i*c+(flat?end:0),j*c+(flat?1.5:end),c-(flat?end:1.5)+.3,c-(flat?1.5:end)+.3)
    }
  }],
  // White oblong tiles laid askew in short runs.
  'hall-askew':[768,768,.8,(p,w,h)=>{
    p.fillStyle='#8b8d8c';p.fillRect(0,0,w,h)
    p.translate(w/2,h/2);p.rotate(-Math.PI/4)
    const u=58
    for(let i=-12;i<12;i++)for(let j=-12;j<12;j++){
      // Two tiles make a square, and the squares turn about in rows.
      const x=i*2*u+(j%2)*u,y=j*2*u,shade=['#eceeec','#e4e6e4','#f1f2f0'][((i*2+j)%3+3)%3]
      p.fillStyle=shade
      if((i+j)%2)for(const o of [0,u])p.fillRect(x+2,y+o+2,2*u-4,u-4)
      else for(const o of [0,u])p.fillRect(x+o+2,y+2,u-4,2*u-4)
    }
  }],
  // Cream tiles with upright brown bricks of two lengths.
  'hall-bars':[256,128,.72,(p,w,h)=>{
    p.fillStyle='#ded3b6';p.fillRect(0,0,w,h)
    for(let i=0;i<8;i++){
      const high=i%2?.92:.6
      p.fillStyle=i%2?'#7a5545':'#8d6a55';p.fillRect(i*32+3,h*(1-high)/2,26,h*high)
    }
  }],
  // Two views of a forest: a fall between rocks, and trees in autumn.
  'hall-fall':[1024,406,.74,(p,w,h)=>wood(p,w,h,['#2f5a34','#4a7d3c','#6fa04a','#244a34'],true)],
  'hall-autumn':[1024,640,.74,(p,w,h)=>wood(p,w,h,['#b5482a','#d98a2f','#e3b545','#8a3a26'],false)]
}
function wood(p:CanvasRenderingContext2D,w:number,h:number,leaves:readonly string[],fall:boolean){
  const sky=p.createLinearGradient(0,0,0,h)
  sky.addColorStop(0,fall?'#a9c7b8':'#cfd8dc');sky.addColorStop(.6,leaves[3]);sky.addColorStop(1,fall?'#3d4d4c':'#5a4632')
  p.fillStyle=sky;p.fillRect(0,0,w,h)
  p.fillStyle='#4a3a2e'
  for(let i=0;i<17;i++)p.fillRect((i*w/17+(i*37%23))|0,h*.1,6+i*5%9,h*.75)
  const blob=(i:number,low:number,span:number,r:number)=>{
    p.beginPath();p.arc((i*197.3)%w,h*(low+(i*0.6180339%1)*span),r*(.6+(i*13%19)/16),0,Math.PI*2);p.fill()
  }
  const crowns=(n:number,from:number,span:number,r:number)=>{for(let i=0;i<n;i++){p.fillStyle=leaves[(i*7+(i>>3))%4];p.globalAlpha=.7;blob(i+from,0,span,r)}}
  crowns(900,0,.72,8)
  if(fall){
    p.globalAlpha=1
    p.fillStyle='#4c5553';for(let i=0;i<90;i++){p.beginPath();p.arc(w*(.43+(i*.6180339%1)*.17),h*(.14+(i*.7548776%1)*.62),9+i%9,0,Math.PI*2);p.fill()}
    // Thin veils of water, broken by the rocks.
    for(let i=0;i<70;i++){
      const y=.13+(i*.7548776%1)*.45,x=.47+(i*.6180339%1)*.07+(y-.13)*(i%2?.05:-.03)
      p.fillStyle=i%3?'#dfe9ea':'#b9cfd2';p.globalAlpha=.85;p.fillRect(w*x,h*y,2+i%4,h*(.1+i%5*.03))
    }
    p.globalAlpha=1
    p.fillStyle='#6f9296';p.fillRect(0,h*.78,w,h*.22)
    p.fillStyle='#d5e2e2';for(let i=0;i<70;i++)p.fillRect((i*83)%w,h*(.79+(i*7%20)/100),18+i*11%40,2)
    p.fillStyle='#565d5b';for(let i=0;i<70;i++)blob(i,.74,.24,11)
    p.fillStyle='#717a77';for(let i=0;i<70;i++)blob(i,.73,.24,6)
  }else{p.globalAlpha=1;p.fillStyle='#8a5a34';p.fillRect(0,h*.84,w,h*.16);for(let i=0;i<420;i++){p.fillStyle=leaves[i%3];blob(i,.8,.2,3)}}
  crowns(700,3,fall?.7:.82,4)
  p.globalAlpha=1
}
const print=(b:Batch,key:string)=>{
  const [w,h,light,draw]=prints[key]
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(w,h,draw),light)
  b.ownSign(key)
  return key
}
/** One print repeated along both walls, and up the flights to the street. */
const papered=(key:string):Feature=>(b,r)=>{
  print(b,key)
  const run=(x:number,s:number,u:number,v:number,low:number,high:number)=>{
    const n=Math.max(1,Math.round((v-u)/(high-low))),w=(v-u)/n
    for(let i=0;i<n;i++)b.face(key,u+(i+.5)*w,x+s*.006,(low+high)/2,w,high-low,s*Math.PI/2)
  }
  for(const [x,s] of walls(r))run(x,s,r.a,r.z,r.y+.13,r.top)
  for(const e of r.ways??[])for(const [x,s] of [[e.l,1],[e.r,-1]] as const)run(x,s,e.z,e.end,r.y,e.top)
}
/** Myeongdong keeps the askew tiles, Seoul Station the woven brick. */
const askewTiles=papered('hall-askew'),meander=papered('hall-meander')
/** Dongdaemun: bare steel sheets line the flights to the street. */
const sheets:Feature=(b,{ways,y})=>{
  for(const e of ways??[])for(const [x,s] of [[e.l,1],[e.r,-1]] as const){
    b.sweep('steel',e.z,e.end,[[x+s*.006,y+.02],[x+s*.006,e.top]],0xc6cbce)
    for(let d=e.z+1.2;d<e.end-.1;d+=1.2)b.box('base',d,x+s*.008,(y+e.top)/2,.004,e.top-y,.012,0x7d8386)
  }
}
/** Hansung University: dark rings with blades like a fan round the columns. */
const fans:Feature=(b,{posts,top})=>{
  for(const [d,x,r] of posts??[]){
    const n=36,in0=r+.12,out=1.5,h=top-.034
    b.pole('paint',d,x,top-.014,out+.06,.026,0x241f1a)
    for(let i=0;i<n;i++){
      const t=Math.PI*2*i/n,w=Math.PI/n*.5
      const at=(q:number,o:number)=>b.coord(d+Math.cos(t+o)*q,x+Math.sin(t+o)*q,h)
      b.quad('paint',at(in0,-w),at(in0,w),at(out,w),at(out,-w),0x9b907e)
    }
  }
}
/** Gireum: rows of upright brown bricks round the square columns. */
const bars:Feature=(b,{posts,y})=>{
  print(b,'hall-bars')
  for(const [d,x,r] of posts??[])for(const at of [.56,1.94]){
    const o=r*.8+.008,w=r*1.6
    for(const s of [-1,1]){
      b.face('hall-bars',d+s*o,x,y+at,w,.42,s>0?Math.PI:0)
      b.face('hall-bars',d,x+s*o,y+at,w,.42,-s*Math.PI/2)
    }
  }
}
/** Hoehyeon: forest views on the walls of the open area. */
const forests:Feature=(b,{left,right,gate,y})=>{
  for(const [key,x,s,u,v,low,high] of [['hall-fall',right,-1,4.6,10.9,.2,2.7],['hall-autumn',left,1,12.3,16.3,.2,2.7]] as const){
    b.box('steel',gate+(u+v)/2,x+s*.04,y+(low+high)/2,.08,high-low+.06,v-u+.06,0xb9bdbe)
    b.face(print(b,key),gate+(u+v)/2,x+s*.083,y+(low+high)/2,v-u,high-low,s*Math.PI/2)
  }
}
/** Jamwon: red stone squares with a metal star, let into the floor. */
const stars:Feature=(b,{left,right,gate,y})=>{
  const down=-Math.PI/2
  for(const t of [.36,.64]){
    const d=gate+7.4,x=left+(right-left)*t
    b.face('base',d,x,y+.0055,1.8,1.8,0,0x8c4a40,down)
    b.pole('steel',d,x,y+.004,.42,.008,0x8f8878)
    for(let k=0;k<4;k++)b.box('steel',d,x,y+.009,.045,.003,.78,0xc9a95a,k*Math.PI/4)
  }
}
/** Mia: broad dark stripes cross the open floor askew. */
const askewFloor:Feature=(b,{left,right,gate,z,y})=>{
  const h=y+.0045,slant=2.6,wide=1.5
  for(let d=gate+1.6;d+wide+slant<z-.6;d+=2*wide)
    b.quad('paving-gloss',b.coord(d+wide,left+.42,h),b.coord(d+slant+wide,right-.42,h),b.coord(d+slant,right-.42,h),b.coord(d,left+.42,h),0x7d8082,2.4)
}
/** White posts from the foot to the head of the round booth, with a glazed
 *  door between two of them. `band` crosses the door. */
const jambs=(band?:number):Feature=>(b,{right,gate,y})=>{
  const x=right-2.15,r=1.37
  for(let k=0;k<6;k++){
    const t=Math.PI*(k+.5)/3
    b.box('paint',gate+Math.cos(t)*r,x+Math.sin(t)*r,y+1.15,.2,2.06,.07,0xf0f0ec,-t)
  }
  // The bent door faces the open area.
  for(const t of [-Math.PI/9,0,Math.PI/9]){
    const at=(q:number,m:string,h:number,tall:number,c:number)=>b.box(m,gate+Math.cos(t)*q,x+Math.sin(t)*q,h,.487,tall,.02,c,-t)
    at(r+.012,'paint',y+1.13,2.02,0xb4c2c5)
    if(band!==undefined)at(r+.018,'paint',y+1.3,.16,band)
  }
  b.box('steel',gate+Math.cos(.4)*(r+.06),x+Math.sin(.4)*(r+.06),y+1.1,.03,.5,.03,0x9aa0a2)
}
/** Nokbeon: tan and orange tiles on edge up the square columns (#39461). */
const stripes:Feature=(b,{posts,y})=>{
  for(const [d,x,r,tall] of posts??[]){
    const o=r*.8+.006,h=tall-.34
    for(const [at,wide,color] of [[-.2,.1,0xc99a66],[.02,.1,0xcf8f58],[.24,.06,0xc99a66]] as const)for(const s of [-1,1]){
      b.face('paint',d+s*o,x+at,y+.34+h/2,wide,h,s>0?Math.PI:0,color)
      b.face('paint',d+at,x+s*o,y+.34+h/2,wide,h,-s*Math.PI/2,color)
    }
  }
}
const halls:Readonly<Record<string,readonly Feature[]>>={
  'K3/320':[jambs(0xe8792b)],'K3/324':[lines([[.95,.24],[2.05,.24]],0x8a5b41)],'K3/323':[stripes],'K3/325':[lines([[.98,.07],[1.14,.07],[2.02,.07],[2.18,.07]],0xf1f0ea)],'K3/327':[waffle(0x55544d)],'K3/338':[stars],'K3/343':[ducts,jambs()],
  'K4/408':[stained],'K4/413':[drum],'K4/415':[blades,askewFloor,jambs()],'K4/417':[bars,jambs()],'K4/419':[fans],
  'K4/421':[sheets],'K4/422':[arches],'K4/424':[askewTiles],'K4/425':[forests],'K4/426':[meander],
  'K4/427':[plaid],'K4/429':[cascade],
  'K4/435':[lines([[.44,.6]],0xb5703f),lines([[.96,.1],[2.08,.1],[2.34,.1]],0x5f8262)],
  'K4/438':[lines([[.9,.1],[1.86,.1]],0xc9905c),lines([[1.14,.1],[2.12,.1]],0xb8968a)],
  'K4/440':[askew],'K4/441':[waffle()],'K4/442':[green]
}
export const lineHallKeys=Object.keys(halls)
export function lineHall(b:Batch,station:string,room:Room){
  for(const f of halls[station]??[])f(b,room)
  flightWalls(b,station,room)
}
