import {smoothstep} from '../../lines.ts'
import {bankSurface} from '../rail-ground.ts'
import {gapAt} from '../way.ts'
import {platformAccess} from '../turnout.ts'
import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'

// Yeoju has one island. A siding runs beside the northern road and a second
// one 10 m further out, both on the same broad bank. Offsets in metres from
// the northern road follow the surface tracks of OSM, measured across the
// line from the middle of the platform. Positive chainage points past the terminus.
const near=[[-404,0],[-324,2.9],[-274,4.9],[-224,4.7],[-174,4.2],[256,4.1],[356,3.2],[456,0]]
const far=[[-304,9.9],[-274,12],[-224,14.9],[-174,15.5],[-124,14.5],[-74,13.7],[126,14],[176,12.1],[226,9.3]]
// Mapped distance between the two main roads. The simulator closes them up
// sooner beyond the platform, so trains from Yeoju see the northern road
// nearer than the mapped yard behind it.
const pair=[[-374,5],[-274,9.6],[-224,10.4],[-174,11.2],[-124,12],[-74,12.8],[26,13]]
const read=(rows:number[][],t:number)=>{
  if(t<=rows[0][0])return rows[0][1]
  for(let i=1;i<rows.length;i++){
    const [q,y]=rows[i],[p,x]=rows[i-1]
    if(t<=q)return x+(y-x)*smoothstep(p,q,t)
  }
  return rows.at(-1)![1]
}
// The two directions stop at opposite ends, 51 m apart, so chainage counts
// from the stairs in the middle.
const middle=(c:Course)=>{
  const st=c.line.code==='Kh'?c.stations.find(s=>s.stop.code==='K420'):undefined
  return st&&platformAccess(c,st)
}

/** Extra width of the bank beside one road. */
export function yeojuSide(c:Course,d:number,side:number){
  const m=middle(c)
  return m!==undefined&&side*c.dir<0?read(near,(d-m)*c.dir):0
}
/** Axis of the siding, for signs and masts that must stand clear of it. */
export function yeojuRoads(c:Course,d:number){
  const w=yeojuSide(c,d,-c.dir)
  return w>0?[c.dir>0?-w:gapAt(c,d)+w]:[]
}
/** The mapped copy of the siding, which the model above replaces. */
export function yeojuMapped(c:Course,x:number,z:number){
  const m=middle(c)
  if(m===undefined)return false
  let d=m
  for(let i=0;i<3;i++){
    const p=c.frame(d),along=(x-p.x)*p.dx+(z-p.z)*p.dz
    if(!i&&Math.abs(along)>460)return false
    d+=along
  }
  const p=c.frame(d),side=-c.dir,q=((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(d)
  const w=yeojuSide(c,d,side),t=(d-m)*c.dir
  if(side<0)return w>0&&Math.abs(q+w)<1.9
  // From Yeoju, drop the mapped northern road as well.
  const road=read(pair,t)
  return w>0&&(Math.abs(q-road)<1.9||Math.abs(q-road-w)<1.9||Math.abs(q-gapAt(c,d)-w)<1.9)
}

export function yeojuYard(b:Batch,a:number,z:number){
  const c=b.course,mid=middle(c)
  if(mid===undefined)return
  const at=(t:number)=>mid+c.dir*t,side=-c.dir
  const clip=(p:number,q:number)=>[Math.max(a,Math.min(at(p),at(q))),Math.min(z,Math.max(at(p),at(q)))]
  const road=(d:number)=>side<0?0:gapAt(c,d)
  const axis=(d:number)=>road(d)+side*yeojuSide(c,d,side)
  const [u,v]=clip(near[0][0],near.at(-1)![0])
  if(v-u>.1){
    b.sweep('stone',u,v,[[-1.98,-.56],[-1.49,-.254],[1.49,-.254],[1.98,-.56]],0xada192,1.6,2.5,axis)
    for(const s of [-1,1]){
      const q=s*.751
      b.sweep('steel',u,v,[[q-.044,-.18],[q-.033,-.014],[q+.033,-.014],[q+.044,-.18]],0x77503a,1,2.5,axis)
      b.sweep('chrome',u,v,[[q-.034,-.014],[q-.034,0],[q+.034,0],[q+.034,-.014]],0xa89c8c,1,2.5,axis)
    }
    for(let d=Math.ceil(u/.625)*.625;d<v;d+=.625){
      const shift=yeojuSide(c,d,side)
      if(shift<.18)continue
      const width=Math.min(2.46,shift)
      b.box('sleeper',d,axis(d)+side*(2.46-width)/2,-.216,width,.122,.23,0x948e83)
    }
  }
  // Level grass between the two sidings (cab view 8629).
  const [m,n]=clip(-300,200)
  if(n-m<.1)return
  const strip=(d:number)=>{
    const t=(d-mid)*c.dir
    return read(far,t)+(side<0?0:read(pair,t)-gapAt(c,d))-yeojuSide(c,d,side)-4.6
  }
  const profile:[number,number][]=side<0?[[-1,-.72],[-.5,-.62],[0,-.7]]:[[0,-.7],[.5,-.62],[1,-.72]]
  b.sweep(bankSurface(b),m,n,profile,0xffffff,5,5,d=>axis(d)+side*2.5,undefined,false,strip)
}
