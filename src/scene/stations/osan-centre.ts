import {HALF,type Batch} from '../geometry.ts'
import type {Platform} from '../../course.ts'
import {gapAt} from '../way.ts'

// Osan transfer centre, which spans the tracks on the Seoul side of the
// station (#24558). The limits are its OSM footprint, way 837774952, in the
// frame of the station halls. Heights, the slope of the roof and the place of
// the windows are estimates; both long sides repeat the one in the photo.
export const osanCentre={from:-188.4,to:-111.8,left:-30.5,right:18.2,soffit:6.46}
/** Columns in the three gaps between the mapped tracks. */
export const osanColumns=[-26.4,-14.2,12.6]

export function drawOsanCentre(b:Batch,st:Platform){
  const c=b.course,k=c.dir,{from,to,soffit}=osanCentre
  const l=k>0?osanCentre.left:-osanCentre.right,r=k>0?osanCentre.right:-osanCentre.left
  const n=8,len=(to-from)/n,white=0xe6e3da,roof=0xa3a59d,edge=0x8d9089
  // u runs away from Seoul; the roof is highest at the station end.
  const d=(u:number)=>st.d+k*u,axis=(u:number)=>gapAt(c,d(u))/2
  const at=(u:number,x:number,y:number)=>b.coord(d(u),axis(u)+x,y)
  const top=(u:number)=>u<from+22?13+(u-from)*.13:15.86+(u-from-22)*.045
  for(let i=0;i<n;i++){
    const u=from+i*len,v=u+len,p=d(u),q=d(v),lo=Math.min(p,q),hi=Math.max(p,q)
    b.sweep('cement',lo,hi,[[l,soffit+1.1,1],[l,soffit,2.4],[r,soffit,2.4],[r,soffit+1.1,1]],0x8f8d87,2.4,8,e=>gapAt(c,e)/2)
    for(const [x,s] of [[l+.4,-1],[r-.4,1]] as const){
      b.quad('front-panel',at(u,x,soffit+1),at(v,x,soffit+1),at(v,x,top(v)),at(u,x,top(u)),white,2.4)
      // Tall and short window strips take turns towards the low end.
      const m=(u+v)/2,y=top(m)-1.7,h=i>4?5.2:i>1?2.2:0
      if(h)for(const o of [-2.4,2.4]){
        const g=x+s*.05,w=.7
        b.quad('steel',at(m+o-w,g,y-h),at(m+o+w,g,y-h),at(m+o+w,g,y),at(m+o-w,g,y),0x3c4850)
        for(let j=1;j<h/.74;j++)b.box('base',d(m+o),axis(m+o)+x+s*.07,y-h+j*.74,.05,.05,1.4,0xb9bcb6)
      }
      // The roof folds down over the wall in a deep grey band.
      const o=x+s*1.9
      b.quad('base',at(u,o,top(u)+.5),at(v,o,top(v)+.5),at(v,o,top(v)+1.5),at(u,o,top(u)+1.5),roof)
      b.quad('base',at(u,x,top(u)-.5),at(v,x,top(v)-.5),at(v,o,top(v)+.5),at(u,o,top(u)+.5),edge)
    }
    b.quad('base',at(u,l-1.5,top(u)+1.5),at(v,l-1.5,top(v)+1.5),at(v,r+1.5,top(v)+1.5),at(u,r+1.5,top(u)+1.5),roof)
    b.box('cement',d(u+len/2),axis(u+len/2)+(l+r)/2,soffit-.17,r-l-.4,.34,.6,0x6f6e6a)
    for(const x of osanColumns)b.box('cement',d(u+len/2),axis(u+len/2)+k*x,(soffit-3.4)/2,.9,soffit+3.4,.9,0xb1aea6)
  }
  for(const [u,s] of [[from,-1],[to,1]] as const){
    b.quad('front-panel',at(u,l+.4,soffit),at(u,r-.4,soffit),at(u,r-.4,top(u)),at(u,l+.4,top(u)),white,2.4)
    const o=u+s*3.4
    b.quad('base',at(u,l-1.5,top(u)-.5),at(u,r+1.5,top(u)-.5),at(o,r+1.5,top(u)+1.1),at(o,l-1.5,top(u)+1.1),edge)
    b.quad('base',at(o,l-1.5,top(u)+1.1),at(o,r+1.5,top(u)+1.1),at(u,r+1.5,top(u)+1.5),at(u,l-1.5,top(u)+1.5),roof)
  }
}

/** Exit 1 (#26997, #31585): a tiled shaft leaning back over the stairs and
 *  the escalators, with the name board behind its head and a teal glass lift
 *  room on a striped round column. The flyover to the right in the photo puts
 *  it on the east side. `k` points away from Seoul along the running
 *  direction; the sizes are estimates. */
export function osanFront(b:Batch,d:number,x:number,s:number,k:number,axis:(d:number)=>number,name?:string,band?:string){
  const low=-1.7,half=4.9,deep=9.5,tile=0xdedfda,stone=0xc9c8c1
  const at=(u:number,o:number,y:number)=>b.coord(d+k*u,axis(d+k*u)+x+s*o,y)
  const quad=(key:string,p:readonly number[][],color:number,scale?:number)=>b.quad(key,at(p[0][0],p[0][1],p[0][2]),at(p[1][0],p[1][1],p[1][2]),at(p[2][0],p[2][1],p[2][2]),at(p[3][0],p[3][1],p[3][2]),color,scale)
  const lintel=low+3.5,brow=low+4.7,head=low+12.2
  // Leaning face, narrower at the head, and its two cheeks.
  quad('front-panel',[[-half+.3,deep-.6,brow],[half-.3,deep-.6,brow],[half-1.6,1.6,head],[-half+1.6,1.6,head]],tile,1.6)
  for(const e of [-1,1]){
    quad('front-panel',[[e*(half-.3),deep-.6,brow],[e*(half-.3),0,brow],[e*(half-1.6),0,head],[e*(half-1.6),1.6,head]],tile,1.6)
    quad('front-panel',[[e*(half-.2),deep-.6,low],[e*(half-.2),0,low],[e*(half-.2),0,brow],[e*(half-.2),deep-.6,brow]],stone,1.6)
    b.box('front-panel',d+k*e*(half-.35),axis(d)+x+s*(deep-.4),(low+lintel)/2,.8,lintel-low,.8,stone)
  }
  quad('base',[[-half+1.6,1.6,head],[half-1.6,1.6,head],[half-1.6,0,head],[-half+1.6,0,head]],0xb6b7b2)
  // Porch slab with the blue name band.
  b.box('front-panel',d,axis(d)+x+s*(deep+.2),(lintel+brow)/2,2.4,brow-lintel,half*2+1.1,tile)
  if(band){
    b.box('paint',d,axis(d)+x+s*(deep+1.46),(lintel+brow)/2,.12,.94,7.4,0xb9bebf)
    b.face(band,d,axis(d)+x+s*(deep+1.53),(lintel+brow)/2,7.26,.85,s*HALF)
  }
  for(const o of [-2.2,2.2])b.box('lamp',d+o,axis(d)+x+s*(deep+.2),lintel-.03,.7,.05,1.1,0xfff4dd)
  // Stairs on the lift side, escalators on the other, in a dark shaft.
  quad('base',[[-half+.3,deep-6.2,low],[half-.3,deep-6.2,low],[half-.3,deep-6.2,lintel+.3],[-half+.3,deep-6.2,lintel+.3]],0x35373a)
  const steps=17
  for(let i=0;i<steps;i++){
    const o=deep-1-i*.3,y=low+.165*(i+1)
    b.box('granite',d+k*2,axis(d)+x+s*o,(low+y)/2,.32,y-low,4.6,0x7f7e7a)
    b.box('steel',d-k*2.4,axis(d)+x+s*o,(low+y)/2,.32,y-low,3.2,0x55595c)
  }
  for(const u of [-4,-2.45,-.9])b.rod('base',at(u,deep-.7,low+1),at(u,deep-5.8,low+3.7),.05,0x26292b)
  for(const u of [-.4,4.2])b.rod('steel',at(u,deep-.9,low+.95),at(u,deep-5.8,low+3.6),.03,0xc7ccce)
  // Lift room in teal glass.
  const e=half+3.4,from=low+7.4,to=head+3.4,o=3.4
  b.pole('front-panel',d+k*(e-.4),axis(d+k*e)+x+s*o,(low+from)/2,1.25,from-low,stone)
  for(let y=low+2.1;y<from;y+=1.9)b.pole('base',d+k*(e-.4),axis(d+k*e)+x+s*o,y,1.28,.16,0xb98f80)
  b.box('steel',d+k*e,axis(d+k*e)+x+s*o,(from+to)/2,6.4,to-from,6.4,0x4f8486)
  for(let j=0;j<=4;j++){
    const y=from+(to-from)*j/4,u=(j/4-.5)*6.4
    b.box('steel',d+k*e,axis(d+k*e)+x+s*o,y,6.5,.09,6.5,0x9fbcba)
    for(const q of [-1,1]){
      b.box('steel',d+k*e+u,axis(d+k*e)+x+s*o+q*3.22,(from+to)/2,.06,to-from,.08,0x9fbcba)
      b.box('steel',d+k*e+q*3.22,axis(d+k*e)+x+s*o+u,(from+to)/2,.08,to-from,.06,0x9fbcba)
    }
  }
  b.pole('front-panel',d+k*e,axis(d+k*e)+x+s*o,to+.5,1.3,1,0xcdb9ab)
  if(!name)return
  const y=head+1.7,q=axis(d)+x+s*.9
  b.box('paint',d,q,y,.4,2.3,6,0xc9cdcd)
  b.face(name,d,q+s*.23,y,5.8,2.175,s*HALF)
}
