import * as T from 'three'
import type {Course,Frame} from '../course.ts'
import type {Surfaces} from './materials.ts'
export const PI=Math.PI, HALF=PI/2
export type Shade=string|number|T.Color
export type ProfilePoint=[x:number,y:number,brightness?:number]
export type Instance=[T.Matrix4,T.Color]
/** A light fitting seen from below: its middle, its underside and its outline. */
export type Lamp={d:number,x:number,y:number,w:number,l:number}
const luminous=(key:string,c:Shade)=>{
  if(key!=='lamp'&&key!=='strip')return false
  // Dark casings share the unlit finish of the lamps.
  const {r,g,b}=new T.Color(c)
  return r+g+b>1.5
}
type Buffer={p:number[],uv:number[],c:number[],i:number[]}
type Collection={shape:T.BufferGeometry;material:T.Material;instances:Instance[]}
const white=new T.Color(0xffffff)
const yAxis=new T.Vector3(0,1,0)
const unitBox=new T.BoxGeometry()
const unitTube=new T.CylinderGeometry(.5,.5,1,10,1)
// Bands and joints on a pillar. The caps would only touch the shaft.
const unitHoop=new T.CylinderGeometry(.5,.5,1,28,1,true)
const unitPillar=new T.CylinderGeometry(.5,.5,1,28,1)
// Eight flat sides, two of them square to the track. The radius of the
// inscribed circle is .5.
const unitOctagon=(()=>{
  const g=new T.CylinderGeometry(.5/Math.cos(Math.PI/8),.5/Math.cos(Math.PI/8),1,8,1).rotateY(Math.PI/8).toNonIndexed()
  g.computeVertexNormals()
  return g
})()
const unitPlane=new T.PlaneGeometry()
// A sheet bent round a column, 1.7 rad wide and centred on +z.
export const wrapAngle=1.7
const unitWrap=new T.CylinderGeometry(.5,.5,1,14,1,true,-wrapAngle/2,wrapAngle)
const tmp=new T.Object3D(),quat=new T.Quaternion(),axis=new T.Vector3(),tmpVec=new T.Vector3(),tmpScale=new T.Vector3()
export function random(seed:number){
  let n=seed|0
  return ()=>((n=(Math.imul(n,1664525)+1013904223)|0)>>>0)/4294967296
}
export const tint=(s:Shade,b:number)=>new T.Color(s).multiplyScalar(b)
export function coord(p:Frame,x:number,y:number){
  return new T.Vector3(p.x-p.dz*x,p.y+y,p.z+p.dx*x)
}
export class Batch{
  course:Course
  kit:Surfaces
  group=new T.Group()
  /** Lights placed so far, where a floor is going to mirror them. */
  lamps?:Lamp[]
  private frames=new Map<number,Frame>()
  private lift?:(d:number)=>number
  private collections=new Map<string,Collection>()
  private meshes=new Map<string,Buffer>()
  private ownGeometry:T.BufferGeometry[]=[]
  private instances:T.InstancedMesh[]=[]
  private translation=0
  /** How far `slide` has moved the leaves. */
  get shift(){return this.translation}
  private signs?:Set<string>
  ownSign(key:string){
    this.signs??=new Set()
    if(!this.signs.has(key)){this.signs.add(key);this.kit.ownSign(key)}
  }
  constructor(course:Course,kit:Surfaces,name=''){
    this.course=course;this.kit=kit;this.group.name=name
  }
  frame(d:number){
    let p=this.frames.get(d)
    if(!p){
      p=this.course.frame(d)
      if(this.lift){p.y+=this.lift(d);p.roll=0}
      this.frames.set(d,p)
    }
    return p
  }
  /** Draw something that lies level at its own height beside the track. */
  raised(lift:(d:number)=>number,draw:()=>void){
    const {frames}=this
    this.frames=new Map();this.lift=lift
    draw()
    this.frames=frames;this.lift=undefined
  }
  /** Whether the draw calls now belong to something raised. */
  get above(){return !!this.lift}
  coord(d:number,x:number,y:number){return coord(this.frame(d),x*this.course.layoutSign(d),y)}
  /** d = distance along track, x = right, y = railhead height. */
  place(shape:T.BufferGeometry,material:string,d:number,x:number,y:number,w:number,h:number,length:number,color:Shade=white,ry=0,rx=0,rz=0){
    const p=this.frame(d)
    const side=this.course.layoutSign(d)
    x*=side;ry*=side;rz*=side
    tmp.position.set(p.x-p.dz*x,p.y+y,p.z+p.dx*x)
    tmp.scale.set(w,h,length)
    tmp.rotation.set(rx,p.yaw+ry,rz,'YXZ')
    tmp.updateMatrix()
    this.add(shape,material,tmp.matrix,color)
  }
  add(shape:T.BufferGeometry,key:string,matrix:T.Matrix4,color:Shade){
    // Narrow tunnel columns and fence posts share the original finish.
    // Split the pier batch before looking up the instanced mesh.
    if(key==='column'&&this.course.line.code.startsWith('K')){
      const e=matrix.elements
      if(Math.hypot(e[0],e[1],e[2])>=.8)key='seoul-pier'
    }
    const hash=shape.id+'-'+key
    let col=this.collections.get(hash)
    if(!col){
      col={shape,material:this.kit.material(key),instances:[]}
      this.collections.set(hash,col)
    }
    col.instances.push([matrix.clone(),new T.Color(color)])
  }
  box(key:string,d:number,x:number,y:number,w:number,h:number,l:number,c:Shade=white,ry=0,rx=0,rz=0){
    // One picture of studs would be stretched over a wide pad. Lay whole
    // plates of about .3 m instead, level with the strips along the edge.
    if(key==='bumps'&&h<.05&&!ry&&!rx&&!rz){
      const plate=w/Math.max(1,Math.round(w/.3)),half=plate*Math.max(1,Math.round(l/.3))/2
      this.sweep(key,d-half,d+half,[[x-w/2,y],[x+w/2,y]],c,plate,3.2,undefined,undefined,false,undefined,d-half)
      return
    }
    this.place(unitBox,key,d,x,y,w,h,l,c,ry,rx,rz)
    if(this.lamps&&h<.16&&!ry&&!rx&&!rz&&luminous(key,c))this.lamps.push({d,x,y:y-h/2,w,l})
  }
  block(key:string,x:number,y:number,z:number,w:number,h:number,l:number,c:Shade=white,yaw=0){
    tmp.position.set(x,y,z);tmp.scale.set(w,h,l);tmp.rotation.set(0,yaw,0)
    tmp.updateMatrix();this.add(unitBox,key,tmp.matrix,c)
  }
  solid(shape:T.BufferGeometry,key:string,x:number,y:number,z:number,w:number,h:number,l:number,c:Shade=white,yaw=0){
    tmp.position.set(x,y,z);tmp.scale.set(w,h,l);tmp.rotation.set(0,yaw,0)
    tmp.updateMatrix();this.add(shape,key,tmp.matrix,c)
  }
  pole(key:string,d:number,x:number,y:number,r:number,h:number,c:Shade=white){
    this.place(r>.16?unitPillar:unitTube,key,d,x,y,r*2,h,r*2,c)
    if(this.lamps&&h<.16&&luminous(key,c))this.lamps.push({d,x,y:y-h/2,w:r*1.8,l:r*1.8})
  }
  octagon(key:string,d:number,x:number,y:number,r:number,h:number,c:Shade=white){
    this.place(unitOctagon,key,d,x,y,r*2,h,r*2,c)
  }
  hoop(key:string,d:number,x:number,y:number,r:number,h:number,c:Shade=white){
    this.place(unitHoop,key,d,x,y,r*2,h,r*2,c)
  }
  face(key:string,d:number,x:number,y:number,w:number,h:number,yaw:number,c:Shade=white,rx=0){
    this.place(unitPlane,key,d,x,y,w,h,1,c,yaw,rx)
  }
  /** Face mounted on an object at d, raised along its own normal. Offsetting
   *  d instead sinks the face into its board on the inside of a curve. */
  plate(key:string,d:number,x:number,y:number,w:number,h:number,yaw:number,out:number,c:Shade=white){
    const p=this.frame(d),side=this.course.layoutSign(d),turn=p.yaw+yaw*side
    tmp.position.set(p.x-p.dz*x*side+Math.sin(turn)*out,p.y+y,p.z+p.dx*x*side+Math.cos(turn)*out)
    tmp.scale.set(w,h,1);tmp.rotation.set(0,turn,0,'YXZ')
    tmp.updateMatrix();this.add(unitPlane,key,tmp.matrix,c)
  }
  /** Print bent round a column of radius r. The arc is r × wrapAngle long. */
  wrap(key:string,d:number,x:number,y:number,r:number,h:number,yaw:number,c:Shade=white){
    this.place(unitWrap,key,d,x,y,r*2,h,r*2,c,yaw)
  }
  rod(key:string,a:T.Vector3,b:T.Vector3,r:number,color:Shade=white,width=0){
    axis.subVectors(b,a);const len=axis.length()
    if(len<.00001)return
    quat.setFromUnitVectors(yAxis,axis.normalize())
    tmpVec.addVectors(a,b).multiplyScalar(.5)
    tmpScale.set(width||2*r,len,2*r)
    this.add(width?unitBox:unitTube,key,new T.Matrix4().compose(tmpVec,quat,tmpScale),color)
  }
  pipe(key:string,start:number,end:number,x:number,y:number,r:number,color:Shade=white){
    this.rod(key,this.coord(start,x,y),this.coord(end,x,y),r,color)
  }
  private meshBuffer(key:string){
    let buf=this.meshes.get(key)
    if(!buf){buf={p:[],uv:[],c:[],i:[]};this.meshes.set(key,buf)}
    return buf
  }
  /** World-space corners in perimeter order, with U along AB and V along AD. */
  quad(key:string,a:T.Vector3,b:T.Vector3,c:T.Vector3,d:T.Vector3,color:Shade,tile=1){
    const buf=this.meshBuffer(key),i=buf.p.length/3,rgb=new T.Color(color)
    const u=a.distanceTo(b)/tile,v=a.distanceTo(d)/tile
    buf.p.push(a.x,a.y,a.z,b.x,b.y,b.z,c.x,c.y,c.z,d.x,d.y,d.z)
    buf.uv.push(0,0,u,0,u,v,0,v)
    for(let j=0;j<4;j++)buf.c.push(rgb.r,rgb.g,rgb.b)
    buf.i.push(i,i+1,i+2,i,i+2,i+3)
  }
  /** Sweep a profile through a curve. UVs in metres keep texture detail constant. */
  sweep(key:string,a:number,b:number,points:ProfilePoint[],color:Shade=white,tile=1,step=3.2,shift?:((d:number)=>number),lum?:((d:number,x:number,y:number)=>number),banked=false,stretch?:((d:number)=>number),uvOrigin=0,height?:(d:number,x:number,y:number)=>number){
    if(b<=a+.0001)return
    if(this.lamps&&!shift&&!stretch&&!height&&luminous(key,color)){
      const xs=points.map(p=>p[0]),l=Math.min(...xs),r=Math.max(...xs),low=Math.min(...points.map(p=>p[1]))
      if(Math.max(...points.map(p=>p[1]))-low<.16)this.lamps.push({d:(a+b)/2,x:(l+r)/2,y:low,w:r-l,l:b-a})
    }
    const buf=this.meshBuffer(key)
    const rgb=new T.Color(color),parts=Math.ceil((b-a)/step),span=points.length
    const diffs=[0]
    for(let j=1;j<span;j++)diffs[j]=diffs[j-1]+Math.hypot(points[j][0]-points[j-1][0],points[j][1]-points[j-1][1])
    for(let i=0;i<=parts;i++){
      const d=a+(b-a)*i/parts,p=this.frame(d)
      const offset=shift?shift(d):0,width=stretch?stretch(d):1
      const sine=banked?Math.sin(p.roll):0,cosine=banked?Math.cos(p.roll):1
      for(let j=0;j<span;j++){
        const [xx,h,k]=points[j]
        const y=height?height(d,xx,h):h
        const x=(xx*width*cosine+offset)*this.course.layoutSign(d)-y*sine
        const index=buf.p.length/3
        const brightness=(k??1)*(lum?lum(d,x,y):1)
        buf.p.push(p.x-p.dz*x,p.y+y*cosine+xx*this.course.layoutSign(d)*sine,p.z+p.dx*x)
        buf.c.push(rgb.r*brightness,rgb.g*brightness,rgb.b*brightness)
        buf.uv.push(diffs[j]/tile,(d-uvOrigin)/tile)
        // Vertical winding also works for the inside of arches with DoubleSide.
        if(i&&j)buf.i.push(index-span-1,index-span,index,index-span-1,index,index-1)
      }
    }
  }
  finish(){
    for(const {shape,material,instances} of this.collections.values()){
      const mesh=new T.InstancedMesh(shape,material,instances.length)
      mesh.receiveShadow=material instanceof T.MeshStandardMaterial
      mesh.castShadow=mesh.receiveShadow&&!material.transparent
      instances.forEach(([m,c],idx)=>{mesh.setMatrixAt(idx,m);mesh.setColorAt(idx,c)})
      mesh.computeBoundingSphere()
      this.instances.push(mesh)
      this.group.add(mesh)
    }
    this.collections.clear()
    for(const [key,b] of this.meshes){
      const geom=new T.BufferGeometry()
      geom.setAttribute('position',new T.Float32BufferAttribute(b.p,3))
      geom.setAttribute('uv',new T.Float32BufferAttribute(b.uv,2))
      geom.setAttribute('color',new T.Float32BufferAttribute(b.c,3))
      geom.setIndex(b.i)
      geom.computeVertexNormals();geom.computeBoundingSphere()
      const mesh=new T.Mesh(geom,this.kit.material(key,true))
      mesh.receiveShadow=true
      this.ownGeometry.push(geom)
      this.group.add(mesh)
    }
    this.meshes.clear();this.frames.clear()
    return this
  }
  /** Translate all of a gate's leaves along their local Z axes. */
  slide(distance:number){
    const delta=distance-this.translation
    if(Math.abs(delta)<.00001)return
    this.translation=distance
    for(const mesh of this.instances){
      const values=mesh.instanceMatrix.array
      for(let j=0;j<values.length;j+=16){
        const k=delta/Math.hypot(values[j+8],values[j+10])
        values[j+12]-=k*values[j+8];values[j+14]-=k*values[j+10]
      }
      mesh.instanceMatrix.needsUpdate=true
    }
  }
  dispose(){
    this.group.removeFromParent()
    this.signs?.forEach(key=>this.kit.dropSign(key));this.signs?.clear()
    this.instances.forEach(m=>m.dispose())
    this.ownGeometry.forEach(g=>g.dispose())
    this.group.clear()
  }
}
