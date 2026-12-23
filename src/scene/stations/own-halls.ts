import {HALF,PI,type Batch} from '../geometry.ts'
import {disc} from './nine-ceiling.ts'

// What the ticket halls of the Gimpo Goldline and of the airport railway below
// ground have of their own: ceilings, heads of the columns and works of art on
// the wall. Sizes are estimates from doors, gates and columns in photographs.
// The reliefs only keep the colours, the materials and the run of the shapes.
// See docs/seoul-goldline.md and docs/seoul-arex-underground.md.

type Room={left:number,right:number,a:number,z:number,gate:number,y:number,top:number}
type Skip=(d:number,x:number)=>boolean
/** A column: distance, side, radius and height. */
export type Post=[d:number,x:number,r:number,h:number]

// The first draws of neighbouring seeds hardly differ, so mix the bits first.
const chance=(seed:number)=>{
  let n=Math.imul(seed+1,0x9e3779b1);n=Math.imul(n^n>>>15,0x85ebca6b)
  return ((n^n>>>13)>>>0)/4294967296
}
const wood=0xb98a5c,bright=0xf3f7fb

/** Shaft that changes its radius, given as [height, radius] from the bottom. */
function turnedShaft(b:Batch,key:string,d:number,x:number,line:[number,number][],color:number,n=20){
  const p=([h,r]:[number,number],i:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let k=1;k<line.length;k++)for(let i=0;i<n;i++)
    b.quad(key,p(line[k-1],i),p(line[k-1],i+1),p(line[k],i+1),p(line[k],i),color)
}
/** Dark ring let into the floor. */
function floorRing(b:Batch,d:number,x:number,h:number,inner:number,outer:number,color:number,n=28){
  const p=(i:number,r:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let i=0;i<n;i++)b.quad('paint',p(i,inner),p(i,outer),p(i+1,outer),p(i+1,inner),color)
}
/** Ribbon under the ceiling whose middle swings to and fro along the hall. */
function ribbon(b:Batch,key:string,from:number,to:number,h:number,width:number,middle:(d:number)=>number,color:number,step=.7){
  const n=Math.max(2,Math.ceil((to-from)/step))
  for(let i=0;i<n;i++){
    const u=from+(to-from)*i/n,v=from+(to-from)*(i+1)/n,[p,q]=[middle(u),middle(v)]
    b.quad(key,b.coord(u,p-width/2,h),b.coord(v,q-width/2,h),b.coord(v,q+width/2,h),b.coord(u,p+width/2,h),color)
  }
}

/** Small round lamps scattered over the whole ceiling, except where `taken`. */
function downlights(b:Batch,{left,right,a,z,top}:Room,taken:Skip){
  const wide=right-left,n=Math.round(wide/2),m=Math.round((z-a)/2.1)
  for(let i=0;i<m;i++)for(let k=0;k<n;k++){
    const d=a+(z-a)*(i+.5)/m,x=left+wide*(k+.5+(i%2?.22:-.22))/n
    if(!taken(d,x))disc(b,'lamp',d,x,top-.012,.1,0xf6f8ff)
  }
}
/** Ceilings. Returns where the ordinary lamps are left out. */
export function ownCeiling(b:Batch,id:string,{left,right,a,z,gate,top}:Room):Skip|undefined{
  const mid=(left+right)/2,wide=right-left
  if(id==='G102'){
    // Masan: a curved trough of light runs along the hall. 35405 and 32860.
    const middle=(d:number)=>mid+wide*.13*Math.sin((d-gate)*PI/9.5)
    ribbon(b,'light',a+.6,z-.5,top-.012,2.5,middle,0xb9bcbc)
    ribbon(b,'strip',a+.6,z-.5,top-.02,.5,d=>middle(d)-1.2,bright);ribbon(b,'strip',a+.6,z-.5,top-.02,.5,d=>middle(d)+1.2,bright)
    return (d,x)=>Math.abs(x-middle(d))<1.9
  }
  if(id==='G103'){
    // Janggi: folded white sheets with sharp ridges outside the gates. 35409, 30566.
    const n=Math.max(4,Math.round((wide-.4)/1.7)),pitch=(wide-.4)/n
    for(let i=0,d=gate+2.6;d+1.5<z-.3;d+=1.5,i++)for(let k=0;k<n;k++){
      const x=left+.2+k*pitch,low=top-.1-.3*((i*2+k)%3)/2,p=(o:number,v:number,h:number)=>b.coord(d+o,x+v*pitch,h)
      const ridge=[p(.2,.5,low),p(1.45,.5,low+.05)]
      b.quad('light',p(0,0,top-.01),ridge[0],ridge[1],p(1.5,0,top-.01),0xf1f2f0)
      b.quad('light',ridge[0],p(0,1,top-.01),p(1.5,1,top-.01),ridge[1],0xc3c7ca)
      b.quad('light',p(0,0,top-.01),p(0,.5,top-.01),p(0,1,top-.01),ridge[0],0xdadddd)
    }
    return undefined
  }
  if(id==='G104'){
    // Unyang: waves of timber ribs between white shores. 30569, 32868.
    const middle=(d:number)=>mid+wide*.2*Math.sin((d-gate+3)*PI/8)
    for(let d=a+.5;d<z-.4;d+=.32){
      const x=middle(d)
      b.box('paint',d,x,top-.11,2.3+.5*Math.sin(d*.5),.17,.075,wood)
    }
    for(const s of [-1,1])ribbon(b,'strip',a+.5,z-.4,top-.03,.28,d=>middle(d)+s*1.75,bright)
    return (d,x)=>Math.abs(x-middle(d))<2.2
  }
  if(id==='G106'){
    // Sau: square lamps between the unbroken rows. 30577, 30578.
    const n=Math.max(3,Math.round(wide/3.4))
    for(let d=a+1.4,i=0;d<z-.8;d+=2.6,i++)for(let k=0;k<n-1;k++){
      const x=left+wide*(k+1)/n
      b.sweep('steel',d-.34,d+.34,[[x-.34,top-.006],[x+.34,top-.006]],0xc6c9c8)
      b.sweep('strip',d-.29,d+.29,[[x-.29,top-.012],[x+.29,top-.012]],bright)
    }
    return undefined
  }
  if(id==='G105'){
    // Geolpo Bukbyeon: glass panes in slanting bays between pale beams. 43628.
    const p=gate-2.5,q=Math.min(z-1.2,gate+9),half=Math.min(3.9,wide*.32)
    for(let i=0;i<4;i++){
      const l=mid-half+i*half/2+.14,r=l+half/2-.28
      b.sweep('light',p,q,[[l,top-.012],[r,top-.012]],0x9fc2ba,1)
      b.sweep('strip',p,q,[[l+.12,top-.02],[l+.4,top-.02]],0xe9fbf6)
      for(let d=p+1.4;d<q;d+=1.4)b.box('steel',d,(l+r)/2,top-.03,r-l,.03,.04,0x8a9895)
    }
    for(let i=0;i<5;i++)b.sweep('light',p,q,[[mid-half+i*half/2-.13,top],[mid-half+i*half/2-.13,top-.24],[mid-half+i*half/2+.13,top-.24],[mid-half+i*half/2+.13,top]],0xd9dcda)
    return (d,x)=>d>p-.6&&d<q+.6&&Math.abs(x-mid)<half+.5
  }
  if(id==='A11'){
    // Terminal 2: a field of dark timber slats with thin lights. 27372.
    const p=gate+1.5,q=z-1.5,r=mid-.4
    for(let x=left+.25;x<r;x+=.27)b.sweep('light',p,q,[[x,top-.004,.5],[x,top-.14],[x+.09,top-.14],[x+.09,top-.004,.5]],0x7d6750)
    for(let x=left+1.6;x<r;x+=2.16)b.sweep('strip',p,q,[[x+.11,top-.05],[x+.24,top-.05]],0xfff4e2)
    b.sweep('light',p,q,[[left,top-.002],[r,top-.002]],0x4d443b)
    downlights(b,{left,right,a,z,gate,y:0,top},(d,x)=>d>p-.4&&d<q+.4&&x<r+.4)
    return ()=>true
  }
  if(id==='A09'){
    // The cargo terminal: round lamps all over, and two rows of long ones
    // over the middle. 24881, 24889.
    const near=(x:number)=>[-1,1].some(s=>Math.abs(x-mid-s*1.5)<.45)
    downlights(b,{left,right,a,z,gate,y:0,top},(_,x)=>near(x))
    for(const s of [-1,1])for(let d=a+1.2;d<z-1.4;d+=1.9)b.sweep('strip',d,d+1.3,[[mid+s*1.5-.09,top-.015],[mid+s*1.5+.09,top-.015]],bright)
    return ()=>true
  }
  if(id==='A042'){
    // Magongnaru: a lit cove follows the wall. 43722, 43724.
    for(const [x,s] of [[left,1],[right,-1]] as const){
      b.sweep('light',a,z,[[x+s*1.1,top],[x+s*1.1,top-.2],[x,top-.2]],0xe3e2de)
      b.sweep('strip',a,z,[[x+s*1.13,top-.02],[x+s*1.45,top-.02]],bright)
    }
    return (_,x)=>x<left+1.8||x>right-1.8
  }
  return undefined
}

/** Shafts, reliefs and counters. True where the wall on the right is taken,
 * so that no advertisements hang there. */
export function ownHall(b:Batch,id:string,{left,right,z,gate,y,top}:Room,posts:readonly Post[],tall=0):boolean{
  const u=gate+4.5,v=z-5.1,mid=(u+v)/2,long=v-u,face=right-.03
  const slab=(key:string,low:number,high:number,out:number,color:number,from=u,to=v)=>
    b.sweep(key,from,to,[[right,y+high],[right-out,y+high],[right-out,y+low],[right,y+low]],color)
  /** Diamond, disc or tile on the wall, tipped by `turn`. */
  const chip=(d:number,h:number,w:number,tall:number,color:number,out=.05,turn=0,key='paint')=>b.box(key,d,face-out/2,y+h,out,tall,w,color,0,turn)

  if(id==='G102'){
    // Folded metal sheet with orange moons over a long timber bench. The wall
    // bends round like that of a drum. 35405.
    const deep=1.9,n=14,bend=(d:number)=>right-.03-deep*(2*(d-u)/long-1)**2,lean=(d:number)=>Math.atan(4*deep*(2*(d-u)/long-1)/long)
    const round=(key:string,low:number,high:number,out:number,color:number,lid=false)=>{
      for(let i=0;i<n;i++){
        const d=u+long*i/n,e=u+long*(i+1)/n,[p,q]=[bend(d)-out,bend(e)-out]
        b.quad(key,b.coord(d,p,y+low),b.coord(d,p,y+high),b.coord(e,q,y+high),b.coord(e,q,y+low),color)
        if(lid)b.quad(key,b.coord(d,p,y+high),b.coord(d,p+.5,y+high),b.coord(e,q+.5,y+high),b.coord(e,q,y+high),color)
      }
    }
    const high=top-y
    round('steel',.92,high-.3,0,0x85898c);round('base',high-.3,high,.03,0xecebe7)
    for(let d=u+.06;d<v;d+=.12)b.box('steel',d,bend(d)-.02,y+.92+(high-1.22)/2,.04,high-1.24,.05,0x6c7174,lean(d))
    for(const [t,h,r,s] of [[.17,1.75,.36,1],[.5,1.5,.32,-1],[.83,1.95,.42,1]] as const)for(let i=0;i<9;i++){
      const d=u+long*t,q=PI*(i+.5)/9,c=Math.cos(q)*r
      b.box('paint',d+c,bend(d+c)-.05,y+h-s*Math.sin(q)*r*.75,.05,r*(.25+.5*Math.sin(q)),.12,0xc96a35,lean(d+c))
    }
    round('paint',0,.46,.62,0x5a2f22,true);round('paint',.46,.92,.16,0x6a3828,true)
    // White returns close the drum against the straight wall.
    for(const d of [u,v]){
      const x=bend(d)-.62
      b.quad('base',b.coord(d,x,y),b.coord(d,x,y+.92),b.coord(d,right,y+.92),b.coord(d,right,y),0xe4e3df)
      b.quad('base',b.coord(d,bend(d)-.05,y+.92),b.coord(d,bend(d)-.05,top),b.coord(d,right,top),b.coord(d,right,y+.92),0xe4e3df)
    }
    return true
  }
  if(id==='G105'){
    // Two great birds of small steel blocks over a silver ground. 43626.
    slab('wall-square',.14,2.5,.03,0xa5a8a6)
    const bird=['...........00...','............000.','.000.......00...','00000.....000...','0000000..0000...','.000000000000...','..00000000000...',
      '...0000000000...','....00000000....','.....000000.....','......0..0......','......0..0......','.....00.00......']
    for(const [t,s] of [[.31,1],[.69,-1]] as const)bird.forEach((row,j)=>[...row].forEach((c,i)=>{
      if(c==='0')chip(u+long*t+s*(i-7.5)*.15,2.36-j*.145,.125,.115,(i+j)%3?0x6f6a60:0x8f897b,.09,.2*s,'steel')
    }))
    for(let i=0;i<Math.floor(long/.16);i++)for(let j=0;j<3;j++)
      if(chance(i*7+j)>.25)chip(u+.08+i*.16,.24+j*.13,.12,.1,j%2?0x9b9689:0x7c776c,.06,0,'steel')
    // Gilded uprights glow in the stone of the columns. 43622, 43628.
    for(const [d,x,r,h] of posts){
      const half=r*.8
      for(const s of [-1,1])for(const o of [-.5,0,.5]){
        b.box('lamp',d+s*(half+.008),x+o*half,y+h/2,.035,h-.5,.012,0xffd79a)
        b.box('lamp',d+o*half,x+s*(half+.008),y+h/2,.012,h-.5,.035,0xffd79a)
      }
    }
    return true
  }
  if(id==='G107'){
    // Dark timber with a golden stream, a globe and pale discs, high on the
    // wall that ends the open storey. 44573, 30581.
    const low=2.78,high=top-y+tall-.42,half=Math.min(5.7,(right-left)/2-1.2),mx=(left+right)/2,tier=high-low
    b.sweep('paint',z-.09,z,[[mx-half,y+low],[mx-half,y+high],[mx+half,y+high],[mx+half,y+low]],0x3c2a22)
    b.quad('paint',b.coord(z-.09,mx-half,y+low),b.coord(z-.09,mx-half,y+high),b.coord(z-.09,mx+half,y+high),b.coord(z-.09,mx+half,y+low),0x3c2a22)
    const flow=(t:number)=>low+tier*(.5-.17*Math.cos(t*4.4+.5)),spot=(x:number,h:number,r:number,color:number)=>{
      for(let i=1;i<5;i++){
        const p=(k:number)=>b.coord(z-.125,x+Math.cos(k*PI/3)*r,y+h+Math.sin(k*PI/3)*r)
        b.quad('paint',p(0),p(i),p(i+1),p(i+1),color)
      }
    }
    for(let i=0;i<64;i++){
      const t=(i+.5)/64,x=mx+half*(2*t-1),ends=Math.abs(t-.42)
      b.box('paint',z-.11,x,y+flow(t),2*half/64+.01,tier*(.1+.1*Math.sin(t*PI)),.04,i%3?0xd8a531:0xe9c65a)
      // Discs crowd towards both ends.
      for(let k=0;k<5;k++){
        if(ends<.1||chance(i*9+k)>.25+ends*1.5)continue
        const r=.05+chance(i+k*31)*.09,h=flow(t)+(k%2?-1:1)*(.24+chance(i*5+k)*tier*(.16+ends*.6))
        if(h-r>low+.06&&h+r<high-.06)spot(x+(chance(i+k*7)-.5)*.2,h,r,[0xe9ebe8,0x58a9b0,0xcfd6d4][(i+k)%3])
      }
    }
    const ball=(i:number,j:number)=>{
      const e=PI*j/8,t=PI*i/8,r=.62
      return b.coord(z-.1-Math.sin(e)*Math.sin(t)*r*.6,mx-half*.16-Math.sin(e)*Math.cos(t)*r,y+low+tier*.52-Math.cos(e)*r)
    }
    for(let i=0;i<8;i++)for(let j=0;j<8;j++)b.quad('paint',ball(i,j),ball(i+1,j),ball(i+1,j+1),ball(i,j+1),j===2||j===5?0x3c2a22:0xe2ab2c)
    // Wide dark arcs in the floor of the open storey, and bell lamps.
    for(const r of [2.6,4.3,6])for(let i=0;i<16;i++){
      const p=(k:number,e:number)=>b.coord(z-.4-Math.sin(k*PI/16)*e,mx+Math.cos(k*PI/16)*e,y+.007)
      b.quad('paint',p(i,r),p(i,r+.62),p(i+1,r+.62),p(i+1,r),0x55585c)
    }
    if(tall)for(const d of [z-3.2,z-7.4])for(const s of [-1,1]){
      const x=mx+s*1.9,h=top+tall
      b.box('steel',d,x,h-.3,.03,.6,.03,0xb9bdbe);turnedShaft(b,'steel',d,x,[[h-.85,.26],[h-.68,.2],[h-.55,.06]],0xc6c9ca,12);disc(b,'lamp',d,x,h-.84,.2,0xfff2d6)
    }
    // The columns open like dishes below the ceiling.
    for(const [d,x,r,h] of posts){
      turnedShaft(b,'base',d,x,[[y+h-.95,r+.01],[y+h-.62,r+.1],[y+h-.42,r+.34],[y+h-.3,r+.62],[y+h-.16,r+.62]],0xe9eae7)
      floorRing(b,d,x,y+h-.16,r,r+.62,0xd9dbd8,20)
    }
    return true
  }
  if(id==='G108'){
    const hole=(d:number,h:number,r:number)=>b.box('paint',d,left+.185,y+h,.006,r*2,r*1.5,0x2b2a5e)
    // Raised diamonds in six colours, crowding along a pale board. 43649.
    slab('paint',.95,2.45,.05,0xe9eae7)
    const shades=[0xd8a62a,0xb23a2c,0x4a78bd,0x6ca046,0xd6742b,0xf0f0ec,0x3c4f96,0xf0f0ec]
    for(let i=0,d=u+.4;d<v-.35;d+=.31,i++)for(let j=0;j<3;j++){
      if(chance(i*13+j*5)<.24)continue
      const h=1.24+j*.4+(i%2)*.2,size=.34+chance(i+j*17)*.09
      if(h+size*.71<2.44)chip(d,h,size,size,shades[Math.floor(chance(i*3+j*29)*8)],.08+.05*((i+j)%3),PI/4)
    }
    // Rainbow planks with round holes beside frames set into each other. 43661.
    const hues=[0xe3c62f,0xeceae4,0x5da83c,0x6fb4dc,0x8a5aa8,0xd8702c,0x3b3f96],p=gate+12.5,q=Math.min(p+4.2,z-.6),x0=left+.06
    b.box('steel',(p+q)/2,left+.03,y+1.68,.06,1.72,q-p+.12,0xa6a9ab)
    b.box('paint',(p+q)/2,left+.062,y+1.68,.01,1.6,q-p,0x2b2a5e)
    const cell=(q-p)/14
    for(let i=0;i<14;i++){
      if(i>5&&i<9)continue
      const d=p+cell*(i+.5),tall=1.6-(i<6?.04*(5-i):.03*(13-i)),c=i<6?hues[i]:[0xe3c62f,0x6fb4dc,0xe59ab8,0xeceae4,0xc23a2e][i-9]
      b.box('paint',d,x0+.07,y+.88+tall/2,.1,tall,cell*.72,c)
      for(let k=0;k<2;k++)hole(d,1.15+chance(i*7+k)*.4+k*.5,cell*.24)
    }
    for(const [k,c] of [0xc23a2e,0xd8702c,0xe3c62f,0x5da83c,0x6fb4dc,0x3b3f96].entries())
      b.box('paint',p+cell*7.5,x0+.11-k*.008,y+1.68,.02,1.6-k*.25,cell*(3-k*.46),c)
    for(const [d,x,r] of posts)floorRing(b,d,x,y+.012,r+.5,r+.95,0x5e6062)
    return true
  }
  if(id==='G109'){
    // Timber boards with a hedge between them, benches in front, and columns
    // that grow into the ceiling like trees. 41331, 41471.
    slab('paint',.14,2.8,.04,wood)
    for(let d=u+.3;d<v;d+=.3)b.box('base',d,right-.043,y+1.47,.008,2.66,.012,0x8a6440)
    slab('base',1.05,1.85,.1,0x2f4a2a)
    for(let i=0;i<Math.floor(long*11);i++){
      const s=.09+chance(i*3)*.09
      b.box('base',u+chance(i)*long,right-.12,y+1.07+chance(i+90)*.76,.05,s,s,[0x3d6432,0x4b7a3b,0x2c5128][i%3],chance(i+7)*2,chance(i+4)*3)
    }
    slab('paint',0,.45,.55,0xdcd9d0)
    clockwork(b,left,gate+12.1,z-.5,y)
    // Rust-coloured flagstones cover the middle of the open floor. 41471.
    for(let i=0,d=gate+2.2;d+.9<z-3.4;d+=.9,i++)for(let x=left+2.3,j=0;x<right-2.3;j++){
      const e=Math.min(right-2.3,x+.7+chance(i*37+j)*.9)
      b.sweep('paving',d,d+.9,[[x,y+.005],[e,y+.005]],[0xb0603c,0xa8573a,0xbf7148,0x9f5238][Math.floor(chance(i*11+j*5)*4)],1.2)
      x=e
    }
    for(const [d,x,r,h] of posts){
      turnedShaft(b,'paint',d,x,[[y+.45,r+.03],[y+1.3,r+.04],[y+h-1.05,r+.14],[y+h-.6,r+.42],[y+h-.28,r+1],[y+h-.1,r+1.75]],wood,22)
      for(let i=0;i<22;i+=2){
        const t=i*2*PI/22,p=(k:number,e:number)=>b.coord(d+Math.cos(t)*e,x+Math.sin(t)*e,y+k)
        b.rod('base',p(.5,r+.05),p(h-1.05,r+.16),.012,0x8a6440)
        b.rod('base',p(h-.6,r+.44),p(h-.1,r+1.76),.014,0x8a6440)
      }
      // A stone seat goes round the foot.
      b.pole('base',d,x,y+.22,r+.42,.44,0xd8d5cb)
    }
    return true
  }
  if(id==='G104'){
    // The timber fans out from the tiled shafts. Charcoal ribs stand in the
    // wall. 30569, 32868.
    for(const [d,x,r,h] of posts)for(let i=0;i<24;i++){
      const t=i*2*PI/24,p=(k:number,e:number)=>b.coord(d+Math.cos(t)*e,x+Math.sin(t)*e,y+k)
      const line=[p(1.75,r+.03),p(h-.72,r+.12),p(h-.36,r+.5),p(h-.1,r+1.15)]
      for(let k=1;k<line.length;k++)b.rod('paint',line[k-1],line[k],.02,wood,.07)
    }
    for(const [x,s] of [[left,1],[right,-1]] as const)for(const d of [gate-5.6,gate+13.4])if(d<z-3.6||s>0)for(let i=0;i<7;i++)
      b.box('paint',d+(i-3)*.13,x+s*.035,y+1.85,.05,1.5,.06,0x2f3236)
    return false
  }
  if(id==='G103'){
    // Lime shafts under a white collar, with a yellow line winding up. 35409, 30566.
    for(const [d,x,r,h] of posts){
      b.pole('paint',d,x,y+(h-.3)/2+.07,r+.012,h-.44,0x8fae22)
      const n=40,p=(i:number)=>{const t=i*2*PI*1.6/n;return b.coord(d+Math.cos(t)*(r+.02),x+Math.sin(t)*(r+.02),y+.2+(h-.6)*i/n)}
      for(let i=0;i<n;i++)b.rod('paint',p(i),p(i+1),.02,0xe3b52c)
    }
    return false
  }
  if(id==='G106'){
    // Pale yellow lights stand on the corners of the square columns, and dark
    // boards with an arrow point to the platforms. 35416, 30578.
    for(const [d,x,r,h] of posts){
      const half=r*.8
      for(const s of [-1,1])for(const o of [-1,1])b.box('lamp',d+s*(half-.03),x+o*(half+.006),y+h/2+.2,.012,h-1.1,.05,0xffd27a)
      for(const s of [-1,1]){
        const f=d+s*(half+.012),p=(o:number,k:number)=>b.coord(f+s*.014,x+o,y+k)
        b.box('paint',f,x,y+1.02,half*1.86,1.96,.02,0x1d1f21)
        for(const o of [-1,1]){
          const c=o*half*.46,q=(k:number,e:number)=>p(c+o*k,e)
          b.rod('paint',q(-.09,1.74),q(.09,1.74),.012,0xf2f2ee);b.rod('paint',q(.09,1.74),q(.03,1.8),.012,0xf2f2ee);b.rod('paint',q(.09,1.74),q(.03,1.68),.012,0xf2f2ee)
          b.box('paint',f+s*.012,x+c,y+1.28,.16,.07,.004,0xf2f2ee)
        }
      }
    }
    return false
  }
  if(/^A0[1-4]$/.test(id)){
    // Fluted pale metal shafts without level joints. 18627, 24863, 43077.
    for(const [d,x,r,h] of posts)for(let i=0;i<24;i++){
      const at=(t:number,v:number)=>b.coord(d+Math.cos(t)*(r+.004),x+Math.sin(t)*(r+.004),y+v),t=i*PI/12
      b.quad('paint',at(t,.14),at(t+.028,.14),at(t+.028,h-.08),at(t,h-.08),0x8f9192)
    }
  }
  if(id==='A02'){
    // Upright strips of dark and pale stone. 24302, 24303.
    for(const [x,s] of [[left,1],[right,-1]] as const)for(let i=0,d=gate-6;d<z-.3;d+=.62,i++)
      if(i%2)b.sweep('granite',d,Math.min(z,d+.62),[[x+s*.01,y+.13],[x+s*.01,top]],0x4b4f53,1.2)
    return false
  }
  if(id==='A042'){
    // White shells widen towards the ceiling over charcoal rings. 43722, 27507.
    for(const [d,x,r,h] of posts){
      turnedShaft(b,'base',d,x,[[y+.14,r+.05],[y+1.2,r+.05],[y+1.9,r+.12],[y+2.4,r+.27],[y+h-.12,r+.52],[y+h,r+.56]],0xe4e4e0,24)
      for(const [k,e] of [[.75,.055],[1.35,.065],[1.95,.165]])b.hoop('steel',d,x,y+k,r+e,.014,0x8f9290)
      floorRing(b,d,x,y+.012,r+.55,r+1.05,0x55585a);floorRing(b,d,x,y+.012,r+1.3,r+1.42,0x55585a)
    }
    // Blue tiles with slender white and green trees on the wall. Photo 43711.
    if(long<4)return false
    const p=u+.2,q=v-.2,cells=Math.round((q-p)/.42),size=(q-p)/cells,low=.42,rows=5
    slab('paint',low-.07,low+rows*size+.07,.03,0x3a3330,p-.07,q+.07)
    for(let i=0;i<cells;i++)for(let j=0;j<rows;j++)chip(p+size*(i+.5),low+size*(j+.5),size-.012,size-.012,[0x4f7fb5,0x5b8abb,0x4676ad,0x6793bf][(i*5+j*7+i*j)%4],.045)
    const h=low+rows*size,tree=(d:number,from:number,e:number,to:number,k:number,c:number)=>b.rod('paint',b.coord(d,face-.052,y+from),b.coord(e,face-.052,y+to),k,c)
    for(let i=0,d=p+.3;d<q-.45;d+=.36,i++){
      const c=i%3===1?0x3d7a3f:0xe3e6dc,lean=.1*Math.sin(i*2.1),mid=low+(h-low)*(.45+.12*Math.sin(i*1.7))
      tree(d,low+.02,d+lean,mid,.022,c)
      for(let k=-1;k<=1;k++)tree(d+lean,mid,d+lean+k*.17,mid+(h-mid)*(k?.68:.85),.013,c)
      for(let k=0;k<20;k++)chip(d+lean+.32*Math.cos(k*2.4)*Math.sqrt(k/20),h-.37+.33*Math.sin(k*2.4)*Math.sqrt(k/20),.09,.035,[0xe9e4ea,0x4c8a49,0xd9b9cf,0x376f3b][(k+i)%4],.056,k*.9)
    }
    return true
  }
  if(id==='A09'){
    // Ribbed collars below the ceiling, and a blue crescent counter. 24881, 40826.
    for(const [d,x,r] of posts)for(let i=0;i<5;i++)b.pole('steel',d,x,y+2.14+i*.075,r+.02,.04,0x9a9d9e)
    counter(b,mid,right-.15,y,1.5,0x2c62a8,0xe5e7e6)
    b.box('paint',mid,right-.1,y+2.32,.12,.42,3.4,0x2456a6)
    return true
  }
  if(id==='A11'){
    // An information desk below a floating oval that glows from beneath. 42752, 47035.
    const x=right-3.1,c=(k:number,i:number,h:number)=>{const t=i*2*PI/32;return b.coord(mid+Math.cos(t)*3*k,x+Math.sin(t)*1.75*k,h)}
    if(long<6.5||posts.some(([d,q,r])=>Math.abs(d-mid)<3+r&&Math.abs(q-x)<1.3+r))counter(b,mid,right-.15,y,1.5,0x2456a6,0xf0f1f0)
    else{
      for(let i=0;i<32;i++){
        b.quad('paint',c(.62,i,y),c(.62,i+1,y),c(.66,i+1,y+1.02),c(.66,i,y+1.02),0xf0f1f0)
        b.quad('paint',c(.66,i,y+1.02),c(.66,i+1,y+1.02),c(.5,i+1,y+1.02),c(.5,i,y+1.02),0xdfe2e4)
        b.quad('paint',c(.64,i,y+.48),c(.64,i+1,y+.48),c(.652,i+1,y+.78),c(.652,i,y+.78),0x2456a6)
      }
    }
    for(let i=0;i<32;i++){
      b.quad('light',c(1,i,top-.42),c(1,i+1,top-.42),c(1.04,i+1,top-.1),c(1.04,i,top-.1),0xf4f5f4)
      b.quad('strip',c(1,i,top-.42),c(1,i+1,top-.42),c(.84,i+1,top-.4),c(.84,i,top-.4),0xfff3df)
      b.quad('light',c(.84,i,top-.4),c(.84,i+1,top-.4),c(0,i+1,top-.36),c(0,i,top-.36),0x9a9b9b)
    }
    return true
  }
  return false
}

/** Toothed wheels, a clock and two travellers on the wall to the left.
 * Photo 43643. Only the idea is taken over, the arrangement is new. */
function clockwork(b:Batch,x:number,from:number,to:number,y:number){
  const long=to-from
  const disc=(d:number,h:number,r:number,out:number,color:number,key='paint',n=20)=>{
    const p=(i:number,k:number)=>b.coord(d+Math.cos(i*2*PI/n)*k,x+out,y+h+Math.sin(i*2*PI/n)*k)
    // Opposite pairs of the rim close the round.
    for(let i=0;i<n/2;i++)b.quad(key,p(i,r),p(i+1,r),p(n-i-1,r),p(n-i,r),color)
  }
  const cog=(d:number,h:number,r:number,out:number,color:number)=>{
    const teeth=Math.max(8,Math.round(r*46))
    disc(d,h,r,out,color,'steel');disc(d,h,r*.62,out+.006,0xdcdddb);disc(d,h,r*.2,out+.012,0x5d5f60)
    for(let i=0;i<teeth;i++){
      const t=i*2*PI/teeth
      b.box('steel',d+Math.cos(t)*r*1.06,x+out-.012,y+h+Math.sin(t)*r*1.06,.024,PI*r/teeth,r*.16,color,0,t)
    }
  }
  // Discs of sea green with pale lines behind the figures.
  for(const [t,h,r] of [[.63,1.35,.55],[.72,1.2,.4]] as const){
    disc(from+long*t,h,r,.014,0x2fa3a8)
    for(let k=-2;k<=2;k++)b.box('paint',from+long*t,x+.018,y+h+k*r*.32,.004,.02,1.8*r*Math.sqrt(1-(k*.32)**2),0xe6eceb)
  }
  // The train of wheels falls from the left and climbs again to the clock.
  for(let i=0;i<13;i++){
    const t=.05+i*.037,r=.065+.075*chance(i*11+3)
    cog(from+long*t,2.28-1.05*Math.sin(t*3.1)**2+.08*Math.sin(i*2.3),r,.03+.012*(i%3),i%4===1?0x7a7c7d:0xa9abaa)
  }
  for(let i=0;i<7;i++)disc(from+long*(.42+i*.02),1.72+.12*Math.sin(i*1.7),.035,.03,i===3?0xc2425a:0x8d9091,'steel',12)
  const face=from+long*.88,h=1.62
  cog(face,h,.52,.05,0x8f9292)
  disc(face,h,.45,.064,0xe9eae7,'paint',24)
  for(let i=0;i<12;i++){const t=i*PI/6;b.box('paint',face+Math.cos(t)*.38,x+.067,y+h+Math.sin(t)*.38,.004,.018,i%3?.05:.09,0x3a3d40,0,t)}
  for(const [t,l] of [[.9,.2],[2.4,.3]] as const)b.box('paint',face+Math.cos(t)*l/2,x+.071,y+h+Math.sin(t)*l/2,.004,.022,l,0x24282b,0,t)
  cog(from+long*.97,.85,.17,.035,0x8a7fa8)
  // Travellers with cases as flat blue-grey plates.
  for(const [t,k,low] of [[.6,1,.4],[.75,-1,.95]] as const){
    const d=from+long*t,c=0x55758c,plate=(o:number,v:number,l:number,tall:number,turn=0)=>b.box('paint',d+k*o,x+.03,y+low+v,.02,tall,l,c,0,k*turn)
    disc(d,low+1,.075,.041,c,'paint',14)
    plate(0,.72,.2,.4);plate(-.07,.3,.075,.52,-.28);plate(.07,.3,.075,.52,.28)
    plate(.16,.62,.055,.36,.7);plate(.34,.3,.24,.34);plate(.29,.49,.03,.1)
  }
}
/** Half round counter against the wall on the right. */
function counter(b:Batch,d:number,x:number,y:number,r:number,color:number,top:number){
  const n=14,p=(i:number,k:number,h:number)=>{const t=PI*i/n;return b.coord(d-Math.cos(t)*k*1.3,x-Math.sin(t)*k,y+h)}
  for(let i=0;i<n;i++){
    b.quad('paint',p(i,r-.08,0),p(i+1,r-.08,0),p(i+1,r,1),p(i,r,1),color)
    b.quad('paint',p(i,r+.05,1),p(i+1,r+.05,1),p(i+1,r-.45,1),p(i,r-.45,1),top)
    b.quad('paint',p(i,r+.05,.93),p(i+1,r+.05,.93),p(i+1,r+.05,1),p(i,r+.05,1),top)
  }
  b.face('shadow',d,x-r/2,y+.016,r*2.6,r*3,0,0xffffff,-HALF)
}
