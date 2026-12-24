import {PI,type Batch} from '../geometry.ts'
import type {signs} from '../signs.ts'
import {gapAt} from '../way.ts'

// Gwanggyo (D19), the open terminus of the Shinbundang line. Shapes follow the
// cab video te6Zs1Dt26g 42:06-42:30 and the platform photographs linked in
// docs/seoul-shinbundang-platforms.md. Heights are estimated from the doors.
type Signs=ReturnType<typeof signs>

// Ratios of the way from Gwanggyo Jungang, from the mouth of the tunnel to the
// station yard (te6Zs1Dt26g 2496 to 2513 s).
const hoops=[.664,.845]
/** Steel hoops on a low kerb between the two roads of the cutting. */
export function gwanggyoHoops(b:Batch,a:number,z:number){
  const c=b.course
  if(c.line.code!=='Kg')return
  const at=(code:string)=>c.stations.find(s=>s.stop.code===code)!.d
  const from=at('D18'),span=at('D19')-from,ends=hoops.map(r=>from+span*r).sort((p,q)=>p-q)
  const u=Math.max(a,ends[0]),v=Math.min(z,ends[1])
  if(v-u<.1)return
  const mid=(d:number)=>gapAt(c,d)/2,tone=0xb9ae9f
  b.sweep('cement',u,v,[[-.42,-.5],[-.42,-.12],[.42,-.12],[.42,-.5]],0xb0a99b,2,2,mid)
  for(let d=Math.ceil(u/4.5)*4.5;d<v;d+=4.5){
    const x=mid(d)
    for(const s of [-1,1])b.pole('steel',d,x+s*.24,.4,.034,1.04,tone)
    b.box('steel',d,x,.93,.55,.066,.066,tone)
    b.box('steel',d,x,.36,.46,.05,.05,tone)
  }
}

/** Full-height windows behind two handrails, between square white posts. */
export function gwanggyoWalls(b:Batch,a:number,z:number,lo:number,hi:number,f:number,steel:number){
  const n=Math.ceil((z-a)/1.54),pitch=(z-a)/n
  for(const x of [lo,hi]){
    const s=x===lo?-1:1,frame=0xd5d8d8
    b.sweep('cement',a,z,[[x,.9],[x,f+.2],[x-s*.14,f+.2],[x-s*.14,f]],0xb4b2ac,2)
    b.sweep('glass',a,z,[[x,f+.2],[x,5.95]],0xb9d2d6)
    for(const h of [f+.2,f+1.12,f+2.62,5.88])b.sweep('paint',a,z,[[x-s*.06,h],[x-s*.06,h+.07],[x+s*.05,h+.07]],frame)
    for(let i=0;i<=n;i++)b.box('paint',a+i*pitch,x,(f+5.95)/2,i%4?.09:.2,5.95-f,i%4?.07:.18,i%4?frame:steel)
    for(const h of [.62,.92])b.pipe('steel',a,z,x-s*.2,f+h,.026,0xc3c7c8)
    for(let i=0;i<n;i+=2)b.rod('steel',b.coord(a+i*pitch,x,f+.92),b.coord(a+i*pitch,x-s*.2,f+.92),.018,0xa9adae)
  }
}

/** Steel rib that stands against the windows and bends over into the roof
 * (photographs 46508 and 40747), with hangers for the light trunking. */
export function gwanggyoRib(b:Batch,d:number,lo:number,hi:number,side:number,f:number,trays:number[],color:number){
  const wall=side<0?lo:hi,at=(u:number)=>wall-side*u
  const roof=(x:number)=>{const t=2*(x-lo)/(hi-lo)-1;return 5.95+2.68*(1-t*t)}
  const line=[[.3,f],[.3,4.7],[.38,5.3],[.62,5.85],[1.05,6.28],...[1.75,2.75].map(u=>[u,roof(at(u))-.14])]
  for(let i=1;i<line.length;i++){
    const [u,h]=line[i-1],[v,k]=line[i],dx=at(v)-at(u),dy=k-h
    b.box('paint',d,(at(u)+at(v))/2,(h+k)/2,.32,Math.hypot(dx,dy)+(i>1?.05:0),.2,color,0,0,-Math.atan2(dx,dy))
  }
  b.box('steel',d,at(.3),f+.1,.42,.2,.32,0xa9adae)
  for(const x of trays)b.box('steel',d,x,(5.34+roof(x)-.1)/2,.03,roof(x)-5.44,.03,0x9a9ea0)
}

/** White panelled ticket hall over both tracks, with a row of small windows. */
export function gwanggyoHouse(b:Batch,d:number,lo:number,hi:number,labels:Signs){
  const l=lo-1.6,r=hi+6.4,x=(l+r)/2,w=r-l,bottom=6.46,top=13.4,long=14
  const wall=0xe9e8e3,seam=0xbfbeb9
  b.box('cement',d,x,bottom+.29,w,.58,long,0x6f6e6b)
  b.box('base',d,x,(bottom+.58+top)/2,w-.1,top-bottom-.58,long-.1,wall)
  b.box('base',d,x,top+.12,w+.3,.24,long+.3,0xc9c8c3)
  for(let j=-3;j<=3;j++)b.box('base',d+j*2.1,x,bottom-.1,w,.24,.2,0x5f6062)
  for(const s of [-1,1]){
    const face=d+s*long/2
    for(let y=bottom+1.55;y<top;y+=1.02)b.box('base',face,x,y,w,.02,.012,seam)
    for(let q=l+1.5;q<r-.2;q+=1.5)b.box('base',face,q,(bottom+.58+top)/2,.02,top-bottom-.6,.012,seam)
    // Narrow casements in pairs above the slab.
    for(let q=l+2.1;q<r-1;q+=3.4)for(const h of [bottom+1.5,bottom+2.1]){
      b.box('glass',face+s*.012,q,h,.62,.5,.02,0x5b6d74)
      b.box('paint',face+s*.016,q,h-.27,.7,.05,.04,0xd9dad7)
    }
    if(labels.exterior)b.face(labels.exterior,face+s*.03,r-5.6,top-2.2,6.4,1.28,s>0?PI:0)
  }
  for(const q of [l,r]){
    const s=q===l?-1:1
    b.sweep('steel',d-long/2+1.4,d+long/2-1.4,[[q+s*.012,bottom+2.6],[q+s*.012,bottom+3.9]],0x6d8087)
    for(let j=-3;j<=3;j++)b.box('paint',d+j*1.7,q+s*.02,bottom+3.25,.05,1.3,.07,0xd9dad7)
  }
  // Round steel columns between and beyond the tracks, on concrete feet.
  for(const q of [lo-1,(lo+hi)/2,hi+1,r-1])for(const t of [-5.6,0,5.6]){
    b.pole('paint',d+t,q,(bottom-.4)/2,.16,bottom+.4,0xd2d5d4)
    b.box('cement',d+t,q,-.1,.5,.8,.62,0xb4b2ac)
  }
}
