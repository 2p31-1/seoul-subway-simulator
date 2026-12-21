import {BufferAttribute,BufferGeometry,Float32BufferAttribute} from 'three'
import type {Damage} from './derailment.ts'
import {smoothstep} from '../lines.ts'

// Bend the sheet metal of a car once, when the blow falls. Long panels are cut
// into smaller ones first, or a crease could not run through them. A broken
// car is also parted at a ragged line. Shape and finish stay those of the
// intact car, so its paint, windows and seats can be recognised in the tear.

export type Shape={length:number;width:number;height:number}
/** The whole car, or the part in front of the tear, or the one behind it. */
export type Part='whole'|'front'|'rear'
type P=[number,number,number]

const mixer=(n:number)=>{
  n=Math.imul(n^n>>>16,0x45d9f3b)
  n=Math.imul(n^n>>>16,0x45d9f3b)
  return ((n^n>>>16)>>>0)/4294967296
}
const unit=(x:number)=>Math.min(1,Math.max(0,x))

/** Where the metal goes: a point of the intact car to one of the wreck. */
export class Crumple {
  readonly tear:number
  private readonly shape:Shape
  private readonly damage:Damage
  private readonly torn:boolean
  private readonly phase:number
  private readonly dents:[z:number,y:number,side:number,depth:number][]=[]
  constructor(shape:Shape,damage:Damage,car:number,torn:boolean){
    this.shape=shape;this.damage=damage;this.torn=torn
    this.phase=mixer(car*97+13)*6.2
    this.tear=(mixer(car*31+5)-.5)*1.1
    const {force,side}=damage
    if(force>.2)for(let i=0;i<4;i++){
      const s=i%2?-side:side
      this.dents.push([(mixer(car*53+i*7)-.5)*shape.length*.82,1.25+1.3*mixer(car*59+i*11),s,(.10+.34*force)*(s===side?1:.45)])
    }
  }
  /** How badly the metal at a point is bent, from 0 to 1. */
  strain(x:number,y:number,z:number){
    const {front,rear,force}=this.damage,half=this.shape.length/2
    let out=front*unit(1-(z+half)/this.reach(front))
    out=Math.max(out,rear*unit(1-(half-z)/this.reach(rear)))
    for(const [at,level,side,depth] of this.dents)if(x*side>0)
      out=Math.max(out,2*depth*Math.exp(-((z-at)*(z-at)/1.9+(y-level)*(y-level)/.9)))
    if(this.torn)out=Math.max(out,(.7+.3*force)*unit(1-Math.abs(z-this.tear)/2.1))
    return out
  }
  private reach(crush:number){return 1.5+2.3*crush}
  /** Leaves `out` at the new place of the point. */
  move(x:number,y:number,z:number,out:P,part:Part){
    const {damage:{front,rear,short,side},shape:{length,width,height},phase}=this
    const half=length/2,skin=smoothstep(.4,1.25,y)
    // Creases run across the panels, not along them.
    const a=Math.sin(4.1*z+1.7*y+phase)*Math.cos(2.9*y-1.3*z+phase*2.1)
    const b=Math.sin(5.3*y+2.2*x+phase*1.7)*Math.cos(3.7*z+phase)
    const c=Math.sin(7.9*z-3.1*y+phase*.6)
    let u=x,v=y,w=z
    for(const [crush,sign] of [[front,1],[rear,-1]] as const){
      if(crush<=.02)continue
      const t=unit(1-(half+sign*z)/this.reach(crush))
      if(!t)continue
      const push=(short*.5+.62*crush)*t*t
      w+=sign*push*(.45+.55*skin)
      const fold=crush*t*(.35+.65*skin)
      u+=fold*(.24*a+.07*c)-side*.2*crush*t*skin*(sign>0?1:-1)
      v+=fold*(.19*b+.05*c)-crush*.26*t*t*skin*(y/height)
      w+=fold*.15*b
    }
    for(const [at,level,s,depth] of this.dents){
      const edge=smoothstep(width/2-.75,width/2-.08,x*s)
      if(!edge)continue
      const near=Math.exp(-((z-at)*(z-at)/1.9+(y-level)*(y-level)/.9))
      u-=s*edge*depth*near*(1+.35*c)
    }
    if(this.torn&&part!=='whole'){
      const q=Math.abs(z-this.tear),t=unit(1-q/1.7)
      if(t){
        const sign=part==='front'?-1:1,sheet=Math.max(smoothstep(width/2-.4,width/2-.05,Math.abs(x)),smoothstep(height-.6,height-.15,y))
        // Ragged edges, with the outer sheets peeled off the frame.
        const rag=.5*Math.sin(6.1*y+3.3*x+phase)+.32*Math.sin(13.7*y-9.1*x+phase*3)
        w+=sign*t*t*(.42+.55*rag)*(.4+.6*skin)
        u+=Math.sign(x)*sheet*t*t*t*(.34+.3*a)
        v+=t*t*(.13*b+.1*sheet*a)-t*t*t*.22*smoothstep(height*.62,height,y)
      }
    }
    out[0]=u;out[1]=v;out[2]=w
  }
}

const cuts=[.32,.68,1.08,1.55,2.1,2.8,3.6]
const levels=[.8,1.25,1.65,2.05,2.45,2.85,3.25,3.6]
const lanes=[-1.1,-.55,0,.55,1.1]

/** `turned`: the geometry faces the back of the car. `glass`: panes shatter.
 * Undefined if nothing of it is on this side of the tear. */
export function wreckGeometry(source:BufferGeometry,crumple:Crumple,shape:Shape,part:Part,turned:boolean,glass:boolean):BufferGeometry|undefined{
  const s=turned?-1:1,half=shape.length/2
  const position=source.attributes.position.array,normal=source.attributes.normal.array,color=source.attributes.color.array
  const finish=source.attributes.railFinish.array,slide=source.attributes.railSlide.array,uv=source.attributes.uv.array
  const from=source.index!.array
  const pos:number[]=[],norm:number[]=[],tint:number[]=[],tex:number[]=[],origin:number[]=[]
  const count=source.attributes.position.count
  // Vertices are taken over when a triangle that stays uses them.
  const used=new Int32Array(count).fill(-1)
  const take=(i:number)=>{
    if(used[i]>=0)return used[i]
    const n=used[i]=origin.length
    origin.push(i)
    pos.push(position[i*3]*s,position[i*3+1],position[i*3+2]*s)
    norm.push(normal[i*3]*s,normal[i*3+1],normal[i*3+2]*s)
    tint.push(color[i*3],color[i*3+1],color[i*3+2])
    tex.push(uv[i*2],uv[i*2+1])
    return n
  }
  const edges=new Map<number,number>()
  const between=(a:number,b:number,t:number)=>{
    // The neighbour comes along the edge from its other end.
    const key=Math.min(a,b)*4194304+Math.max(a,b)
    let n=edges.get(key)
    if(n!==undefined)return n
    n=origin.length
    edges.set(key,n)
    origin.push(origin[a])
    for(let k=0;k<3;k++){
      pos.push(pos[a*3+k]+(pos[b*3+k]-pos[a*3+k])*t)
      norm.push(norm[a*3+k]+(norm[b*3+k]-norm[a*3+k])*t)
      tint.push(tint[a*3+k]+(tint[b*3+k]-tint[a*3+k])*t)
    }
    for(let k=0;k<2;k++)tex.push(tex[a*2+k]+(tex[b*2+k]-tex[a*2+k])*t)
    return n
  }
  let index:number[]=[]
  const planes:number[]=[]
  if(part!=='whole'){
    planes.push(crumple.tear)
    for(const d of [.3,.65,1.1,1.65])planes.push(crumple.tear+(part==='front'?-d:d))
  }
  for(const d of cuts)planes.push(d-half,half-d)
  for(let z=-half+4.6;z<half-4.5;z+=1.3)planes.push(z)
  // Panels are cut as convex polygons and made into triangles at the end.
  // Cutting triangles again and again would multiply them.
  const spread=(axis:number,face:number[])=>{
    let lo=Infinity,hi=-Infinity
    for(const v of face){const u=pos[v*3+axis];lo=Math.min(lo,u);hi=Math.max(hi,u)}
    return hi-lo
  }
  const centre=(axis:number,face:number[])=>{
    let sum=0
    for(const v of face)sum+=pos[v*3+axis]
    return sum/face.length
  }
  const bent=(face:number[])=>crumple.strain(centre(0,face),centre(1,face),centre(2,face))>.1
  const kinds:[axis:number,least:number,planes:number[]][]=[[2,.03,planes],[1,.6,levels],[0,.8,lanes]]
  /** First across the car, then the large panels where the metal is bent. */
  const cut=(face:number[],kind:number,n:number)=>{
    for(;kind<3;kind++,n=0){
      const [axis,least,list]=kinds[kind]
      if(spread(axis,face)<least||kind&&!bent(face))continue
      for(;n<list.length;n++){
        const at=list[n]
        let lo=Infinity,hi=-Infinity
        for(const v of face){const h=pos[v*3+axis]-at;lo=Math.min(lo,h);hi=Math.max(hi,h)}
        if(lo>-.015||hi<.015)continue
        const below:number[]=[],above:number[]=[]
        for(let k=0;k<face.length;k++){
          const a=face[k],b=face[(k+1)%face.length],u=pos[a*3+axis]-at,v=pos[b*3+axis]-at
          if(u>0)above.push(a)
          else below.push(a)
          if(u>0!==v>0){const p=between(a,b,u/(u-v));below.push(p);above.push(p)}
        }
        cut(below,kind,n+1);cut(above,kind,n+1)
        return
      }
    }
    if(part!=='whole'&&(part==='front')===(centre(2,face)>crumple.tear))return
    for(let k=1;k<face.length-1;k++)index.push(face[0],face[k],face[k+1])
  }
  for(let i=0;i<from.length;i+=3){
    const a=from[i],b=from[i+1],c=from[i+2]
    if(part!=='whole'){
      const za=position[a*3+2]*s-crumple.tear,zb=position[b*3+2]*s-crumple.tear,zc=position[c*3+2]*s-crumple.tear
      if(part==='front'?za>=0&&zb>=0&&zc>=0:za<=0&&zb<=0&&zc<=0)continue
    }
    cut([take(a),take(b),take(c)],0,0)
  }
  if(!index.length)return
  if(glass){
    const kept:number[]=[]
    for(let i=0;i<index.length;i+=3){
      const [a,b,c]=[index[i],index[i+1],index[i+2]]
      const x=(pos[a*3]+pos[b*3]+pos[c*3])/3,y=(pos[a*3+1]+pos[b*3+1]+pos[c*3+1])/3,z=(pos[a*3+2]+pos[b*3+2]+pos[c*3+2])/3
      const strain=crumple.strain(x,y,z),pane=Math.round(z/1.4)*31+(x>0?7:0)+(Math.abs(x)<1.2?3:0)+2000
      // A broken pane leaves some shards in its frame.
      if(mixer(pane)<strain*1.6+.12&&mixer(i*7+pane)<.86)continue
      kept.push(a,b,c)
    }
    index=kept
    if(!index.length)return
  }
  // Close the gaps in the numbering left by the parts that went.
  const place=new Int32Array(origin.length).fill(-1),order:number[]=[]
  for(let i=0;i<index.length;i++){
    if(place[index[i]]<0){place[index[i]]=order.length;order.push(index[i])}
    index[i]=place[index[i]]
  }
  const n=order.length
  const P=new Float32Array(n*3),N=new Int16Array(n*3),C=new Uint8Array(n*3),F=new Uint8Array(n*4),S=new Int16Array(n*2),U=new Float32Array(n*2)
  const o:P=[0,0,0],q:P=[0,0,0],step=.02
  for(let i=0;i<n;i++){
    const j=order[i],k=origin[j]
    const x=pos[j*3],y=pos[j*3+1],z=pos[j*3+2]
    crumple.move(x,y,z,o,part)
    P[i*3]=o[0]*s;P[i*3+1]=o[1];P[i*3+2]=o[2]*s
    let nx=norm[j*3],ny=norm[j*3+1],nz=norm[j*3+2]
    const strain=crumple.strain(x,y,z)
    if(strain>.01){
      // Columns of the derivative. Normals follow its cofactors.
      crumple.move(x+step,y,z,q,part)
      const ax=(q[0]-o[0])/step,ay=(q[1]-o[1])/step,az=(q[2]-o[2])/step
      crumple.move(x,y+step,z,q,part)
      const bx=(q[0]-o[0])/step,by=(q[1]-o[1])/step,bz=(q[2]-o[2])/step
      crumple.move(x,y,z+step,q,part)
      const cx=(q[0]-o[0])/step,cy=(q[1]-o[1])/step,cz=(q[2]-o[2])/step
      const X=nx*(by*cz-bz*cy)+ny*(cy*az-cz*ay)+nz*(ay*bz-az*by)
      const Y=nx*(bz*cx-bx*cz)+ny*(cz*ax-cx*az)+nz*(az*bx-ax*bz)
      const Z=nx*(bx*cy-by*cx)+ny*(cx*ay-cy*ax)+nz*(ax*by-ay*bx)
      const size=Math.sqrt(X*X+Y*Y+Z*Z)
      if(size>0){nx=X/size*32767;ny=Y/size*32767;nz=Z/size*32767}
    }
    N[i*3]=Math.round(nx*s);N[i*3+1]=Math.round(ny);N[i*3+2]=Math.round(nz*s)
    // Scraped paint and ballast dust.
    const grime=glass?1:1-.5*unit(strain)*(.45+.55*mixer(j*3+1))
    for(let a=0;a<3;a++)C[i*3+a]=Math.round(tint[j*3+a]*grime)
    for(let a=0;a<4;a++)F[i*4+a]=finish[k*4+a]
    S[i*2]=slide[k*2];S[i*2+1]=slide[k*2+1]
    U[i*2]=tex[j*2];U[i*2+1]=tex[j*2+1]
  }
  const g=new BufferGeometry()
  g.setAttribute('position',new BufferAttribute(P,3))
  g.setAttribute('normal',new BufferAttribute(N,3,true))
  g.setAttribute('color',new BufferAttribute(C,3,true))
  g.setAttribute('railFinish',new BufferAttribute(F,4,false))
  g.setAttribute('railSlide',new BufferAttribute(S,2,true))
  g.setAttribute('uv',new Float32BufferAttribute(U,2))
  g.setIndex(index)
  g.computeBoundingSphere()
  return g
}
