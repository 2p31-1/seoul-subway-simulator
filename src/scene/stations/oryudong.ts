import type {Platform} from '../../course.ts'
import type {Apron} from '../openStation.ts'
import type {Batch} from '../geometry.ts'
import {HALF,random} from '../geometry.ts'
import {tree} from '../seoul-facades.ts'
import {gapAt,sidingAt} from '../way.ts'
import {middle,oryuDeck,slab} from './gyeongin-halls.ts'
import {shell} from './gyeongin.ts'

// Oryu-dong park deck and passages. Aerial photographs of January 2020 and
// platform views of the white clad piers (docs/seoul-line1-surface-stations.md).
// The pier pitch, the deck height and the planting are estimates.
export function oryuDong(b:Batch,st:Platform,aprons:Apron[],f:number):[number,number]{
  const c=b.course,axis=(d:number)=>middle(c,d),at=(u:number)=>st.d+c.dir*u
  const {from,to,left,right,soffit,top}=oryuDeck
  const a=Math.min(at(from),at(to)),z=Math.max(at(from),at(to))
  const l=c.dir>0?left:-right,r=c.dir>0?right:-left
  shell(b,a,z,l,r,soffit+.55,top,0xa9a69e,axis,'cement')
  // Precast girders run across the tracks between the lines of piers.
  for(let d=a+1.2;d<z;d+=2.4)b.box('cement',d,axis(d)+(l+r)/2,soffit+.28,r-l-.6,.56,.62,0x817e78)
  const lines=5,bay=(z-a)/lines
  for(let i=0;i<=lines;i++){
    const d=a+Math.min(z-a-1.1,Math.max(1.1,i*bay))
    b.box('cement',d,axis(d)+(l+r)/2,soffit-.24,r-l-.6,.5,1.7,0x96938b)
    const half=gapAt(c,d)/2,outer=[half+9.6,half+19.4]
    for(const x of [...outer,...outer.map(q=>-q)])b.box('cement',d,axis(d)+x,(soffit-1.9)/2,1.1,soffit+.9,1.3,0xaaa79e)
    // The platforms end 105 m out. The piers stand on their centre lines.
    for(const p of aprons){
      const x=(p.left+p.right)/2,on=Math.abs(d-st.d)<st.half-1
      const low=on?f:-.6
      // The four roads draw together beyond the platforms.
      const gap=gapAt(c,d),siding=sidingAt(c,d)
      if(!on&&[0,gap,siding,gap-siding].some(q=>Math.abs(q-x)<2.6))continue
      // About 1.7 m thick against the railing in #29197.
      const thick=on?.84:.68
      b.pole('base',d,x,(low+soffit-.4)/2,thick,soffit-.4-low,0xe9ebeb)
      for(let y=low+1.1;y<soffit-.5;y+=1.24)b.pole('base',d,x,y,thick+.004,.022,0x8d9394)
      b.pole('base',d,x,low+.09,thick+.01,.18,0x2c2f31)
      if(on)b.face('shadow',d,x,f+.034,2.9,2.9,0,0xffffff,-HALF)
    }
  }
  const start=Math.max(a,st.d-st.half),end=Math.min(z,st.d+st.half)
  for(const p of aprons)for(const s of [-1,1]){
    const x=(p.left+p.right)/2+s*((p.right-p.left)/2-1.2)
    for(let d=start+2;d<end-1;d+=4.8){
      b.box('lamp',d,x,soffit-1.5,.2,.08,.62,0xdce8f9)
      b.box('steel',d,x,soffit-.75,.035,1.5,.035,0x7d8384)
    }
  }
  // A closed wall with art panels follows the car park. On the other side
  // the lawn slopes down to the station square.
  const street=c.dir>0?l:r,park=c.dir>0?r:l,out=c.dir
  b.sweep('cement',a,z,[[street,-2.6,.8],[street,top]],0xb9b5ab,2.4,8,axis)
  b.sweep('base',a,z,[[park,top+.01],[park+out*7,top-.4],[park+out*31,-2.2]],0x7d8650,1,8,axis)
  for(const d of [a+2.6,z-2.6]){
    b.box('base',d,axis(d)+street-out*2.6,top/2+.4,5.2,top+5.6,5.4,0xb79f8f)
    b.box('steel',d,axis(d)+street-out*2.6,top/2+.6,5.3,top+1.4,2.7,0x3f6a64)
  }
  // Fascia, handrail and the coloured panels on the street side.
  for(const [x,s] of [[l,-1],[r,1]]){
    b.sweep('base',a,z,[[x,top-.02],[x,top+.62],[x-s*.3,top+.62],[x-s*.3,top]],0xc9c6bd,2,8,axis)
    b.sweep('steel',a,z,[[x-s*.15,top+1.16],[x-s*.15,top+1.22]],0xa9afae,1,8,axis)
    if(s*c.dir>0)continue
    for(let d=a+6;d<z-5;d+=11.5)b.box('base',d,axis(d)+x+s*.06,3.9,.12,3.6,7.6,0xc98d62)
  }
  for(const d of [a,z])b.box('base',d,axis(d)+(l+r)/2,top+.3,r-l,.64,.3,0xc9c6bd)
  // Paved square near the station, lawn and pines farther along.
  const lawn=(u:number,v:number,p:number,q:number,color:number,y=.05)=>{
    const x=[c.dir*p,c.dir*q].sort((i,j)=>i-j),d=[at(u),at(v)].sort((i,j)=>i-j)
    b.sweep('base',d[0],d[1],[[x[0],top+y],[x[1],top+y]],color,1,8,axis)
  }
  lawn(to-3,to-44,-30,36,0xb6b3a9)
  lawn(to-45,from+4,-40,44,0x8f8d58)
  lawn(to-3,to-44,-44,-31,0x7d8650)
  lawn(to-3,to-44,37,49,0x7d8650)
  lawn(to-46,from+5,-7,-3,0xc5beb0,.16)
  if(b.kit.has('Seoul foliage')){
    const rng=random(144)
    for(let i=0;i<26;i++){
      const edge=i%2===0,u=to-6-rng()*(to-from-12)
      const v=edge?(i%4?-1:1)*(35+rng()*8):-24+rng()*50
      if(!edge&&u>to-46)continue
      const d=at(u),p=b.coord(d,axis(d)+c.dir*v,top)
      tree(b,p.x,p.y,p.z,3.4+rng()*2.6,rng,3.2)
    }
  }
  // Passages from the ticket hall to both streets, with tiled lean-to roofs.
  const u=45
  for(const [p,q] of [[-43.6,-14.2],[14.2,47.6]]){
    const x=[c.dir*p,c.dir*q].sort((i,j)=>i-j),d=at(u),m=axis(d)
    const across=(y:number,h:number,w:number,color:number,key='base')=>
      b.box(key,d,m+(x[0]+x[1])/2,y,x[1]-x[0],h,w,color)
    across(slab+.5,1,5.2,0x8b8984,'cement')
    across(slab+1.75,1.5,5,0xc08f86)
    across(slab+3.15,1.3,4.9,0x3f6a64,'steel')
    across(slab+4,.4,5,0xc08f86)
    for(const s of [-1,1])b.rod('base',b.coord(d+s*1.5,m+x[0],slab+4.75),b.coord(d+s*1.5,m+x[1],slab+4.75),.09,0x7c3f35,3.4)
    for(const t of [.22,.62,.98]){
      const k=p<0?p+(q-p)*(1-t):p+(q-p)*t,post=c.dir*k
      if(Math.abs(post)>gapAt(c,d)/2+3)b.box('cement',d,m+post,(slab-2.4)/2,.8,slab+2.4,.8,0xb1aea6)
    }
  }
  return [a,z]
}
