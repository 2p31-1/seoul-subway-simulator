import {PI,type Batch} from '../geometry.ts'

type Room={left:number,right:number,a:number,z:number,gate:number,y:number,top:number}
type Skip=(d:number,x:number)=>boolean

/** Flat ring or disc round (d,x) at height h. */
function annulus(b:Batch,key:string,d:number,x:number,h:number,inner:number,outer:number,color:number,n=32){
  const p=(i:number,r:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let i=0;i<n;i++)b.quad(key,p(i,inner),p(i,outer),p(i+1,outer),p(i+1,inner),color)
}
/** Upright band round (d,x). */
function hoop(b:Batch,key:string,d:number,x:number,low:number,high:number,r:number,color:number,n=32){
  const p=(i:number,h:number)=>b.coord(d+Math.cos(i*2*PI/n)*r,x+Math.sin(i*2*PI/n)*r,h)
  for(let i=0;i<n;i++)b.quad(key,p(i,low),p(i+1,low),p(i+1,high),p(i,high),color)
}

// Ticket halls of Line 9 with a ceiling of their own. Sizes and places are
// estimated from the columns. Returns where the ordinary lamps are left out.
export function nineCeiling(b:Batch,id:string,{left,right,a,z,gate,y,top}:Room):Skip|undefined{
  const mid=(left+right)/2,wide=right-left
  if(id==='928'){
    // Samseong Jungang: bright bars cross each other in a long tray between
    // two pale beams. Photos 18715, 32338 and 33800.
    const half=Math.min(2.6,wide*.26),p=a+1,q=z-1
    for(const s of [-1,1])b.sweep('base',p,q,[[mid+s*half,top],[mid+s*half,top-.16],[mid+s*(half+.34),top-.16],[mid+s*(half+.34),top]],0xe9e9e5)
    for(let i=0,d=p+.9;d<q-1.2;d+=1.25,i++){
      const slant=(i%2?-1:1)*(.55+.35*(i%3)/2),len=Math.hypot(half*2-.1,slant*2)
      b.box('lamp',d,mid,top-.05-.012*(i%2),len,.03,.16,0xf0f5ff,Math.atan2(slant,half))
      if(i%4===1)b.box('lamp',d+.5,mid,top-.075,half*2,.03,.07,0xf0f5ff)
    }
    return (_,x)=>Math.abs(x-mid)<half+.5
  }
  if(id==='929'||id==='934'){
    // Bongeunsa and Songpanaru: a wide ring of light over a dark ring in the
    // floor. Photos 19279, 28159 and 39197, and 19276 and 30180.
    const r=Math.min(4.1,wide/2-.5,(z-gate)/2-.6),d=(gate+z)/2+.4,temple=id==='929'
    if(r<1.6)return undefined
    const h=top-.2,belt=temple?.75:.5
    annulus(b,'strip',d,mid,h,r-belt,r-.08,0xf3f7fb)
    hoop(b,'light',d,mid,h-.02,top,r,0xdfe0dc);hoop(b,'light',d,mid,h-.02,top,r-belt-.06,0xc9cac7)
    annulus(b,'light',d,mid,h-.02,r-.08,r,0xe6e7e3);annulus(b,'light',d,mid,h-.02,r-belt-.06,r-belt,0xe6e7e3)
    // The ring is divided into short panes, and a smaller light sits inside it.
    for(let i=0;i<48;i++){
      const t=i*2*PI/48,e=(k:number)=>b.coord(d+Math.cos(t)*k,mid+Math.sin(t)*k,h-.006)
      b.rod('base',e(r-belt),e(r-.08),.008,0x9a9d9e)
    }
    annulus(b,'strip',d,mid,top-.02,0,r*.36,0xeef3f8,24);hoop(b,'light',d,mid,top-.1,top,r*.36,0xd9dad6,24)
    const floor=y+.012
    annulus(b,'paint',d,mid,floor,r-.25,r+.3,temple?0x34373b:0x3f4246)
    if(temple)for(const s of [-1,1])b.box('paint',d+s*(r*.62),mid,floor-.004,.34,.008,r*.72,0x34373b)
    else annulus(b,'paint',d,mid,floor-.002,0,r-.25,0x74645a)
    return (u,x)=>Math.hypot(u-d,x-mid)<r+.5
  }
  if(id==='937'){
    // Dunchon Oryun: pale sheets hang in waves across the hall under a dark
    // soffit with bare tubes. Photos 23957, 30176 and 32299.
    const n=Math.max(8,Math.round(wide/1.1))
    for(let i=0,d=a+.5;d<z-.3;d+=.85,i++){
      const at=(k:number)=>{
        const x=left+.05+(wide-.1)*k/n,t=x*.95+i*.55
        return {x,d:d+.16*Math.sin(x*.7+i*.3),low:top-.36-.13*Math.sin(t)}
      }
      for(let k=0;k<n;k++){
        const p=at(k),q=at(k+1)
        b.quad('light',b.coord(p.d,p.x,p.low),b.coord(q.d,q.x,q.low),b.coord(q.d+.1,q.x,top-.07),b.coord(p.d+.1,p.x,top-.07),i%2?0xe9e9e4:0xdddeda)
      }
    }
  }
  return undefined
}
