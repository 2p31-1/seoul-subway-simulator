import type {Batch} from '../geometry.ts'
import {finishPitch} from '../platform-finish.ts'

// Features that only one ticket hall of Lines 3 and 4 has, read from
// photographs taken at the gates. Links are in docs/seoul-concourse.md.
// Sizes are estimates, and so are the places along the hall.

type Room={left:number,right:number,a:number,z:number,gate:number,y:number,top:number}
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
const waffle:Feature=(b,{left,right,a,z,gate,top})=>{
  const n=2*Math.max(3,Math.round((right-left)/3.4)),w=(right-left)/n,h=top-.17,color=0xb9ab86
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
const halls:Readonly<Record<string,readonly Feature[]>>={
  'K3/324':[lines([[.95,.24],[2.05,.24]],0x8a5b41)],'K3/343':[ducts],
  'K4/408':[stained],'K4/413':[drum],'K4/415':[blades],'K4/422':[arches],'K4/427':[plaid],'K4/429':[cascade],
  'K4/440':[askew],'K4/441':[waffle],'K4/442':[green]
}
export const lineHallKeys=Object.keys(halls)
export function lineHall(b:Batch,station:string,room:Room){for(const f of halls[station]??[])f(b,room)}
