import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import {roadBody,fleetMaterial,type RoadVehicle} from './road-models.ts'

export type RoadSpan={
  x:number;z:number;dx:number;dz:number;length:number;a:number;b:number
  width:number;forward:number;back:number;freeway:boolean;salt:number;offset:number
  entry:number;exit:number
}
export type TrafficLane=RoadSpan & {q:number;sign:number;speed:number;spacing:number;phase:number;bus:boolean;lane:number}

// The map is east (+X), south (+Z). Turn clockwise to get the driver's
// right vector (-dz,dx). A one-way road uses its full paved width.
export function lanes(span:RoadSpan):TrafficLane[]{
  const result:TrafficLane[]=[]
  const {forward,back,width,salt,freeway}=span
  const pitch=(width-.62)/(forward+back)
  if(pitch<2.44)return result
  for(const sign of [1,-1])for(let i=0;i<(sign>0?forward:back);i++){
    const q=sign*((width-.62)*.5-(i+.5)*pitch)
    const spacing=freeway?56:width>=10?42:62
    const speed=(freeway?18:width>=10?10:7)+i*1.7+(salt%7)*.26
    const phase=((salt*17+31*i+73*sign)%127)/127*spacing
    result.push({...span,q,sign,speed,spacing,phase,lane:i,bus:i===0&&!freeway&&width>=7})
  }
  return result
}

// Use the cumulative chainage instead of spawning a car per short OSM edge.
// A half-open interval assigns every vehicle to exactly one segment.
export function eachVehicle(lane:TrafficLane,time:number,visit:(k:number,t:number)=>void){
  const origin=lane.phase+lane.sign*lane.speed*time-lane.offset
  if(!Number.isFinite(origin))return
  for(let k=Math.ceil(-origin/lane.spacing);;k++){
    const t=k*lane.spacing+origin
    if(t>=lane.length)return
    visit(k|0,t/lane.length)
  }
}
export function lanePosition(lane:TrafficLane,t:number,out:T.Vector3){
  const {entry,exit,q,length,dx,dz,x,z,a,b}=lane
  const d=length*t+q*((1-t)*Math.tan(entry*.5)-t*Math.tan(exit*.5))
  return out.set(x+dx*d-dz*q,a+(b-a)*t,z+dz*d+dx*q)
}

type Footprint={x:number,y:number,z:number,dx:number,dz:number,w:number,l:number,next?:Footprint}

// Unconnected OSM lane chains can independently place two vehicles in
// one junction. Test oriented body boxes, including their height above
// the DEM, before adding an instance. Preserve traffic on flyovers.
export class VehicleGrid{
  private bins=new Map<number,Footprint>()
  private pool:Footprint[]=[]
  private count=0
  clear(){this.count=0;this.bins.clear()}
  claim(p:T.Vector3,m:T.Matrix4,bus:boolean){
    const i=Math.floor(p.x/14),j=Math.floor(p.z/14),index=i*65536+j
    const dx=m.elements[8],dz=m.elements[10],w=bus?1.36:1.02,l=bus?5.72:2.69
    for(let u=i-1;u<=i+1;u++)for(let v=j-1;v<=j+1;v++){
      for(let q=this.bins.get(u*65536+v);q;q=q.next){
        if(Math.abs(p.y-q.y)>3.46)continue
        const x=p.x-q.x,z=p.z-q.z
        const c=Math.abs(dx*q.dx+dz*q.dz),s=Math.abs(dx*q.dz-dz*q.dx)
        if(Math.abs(x*dx+z*dz)<l+q.l*c+q.w*s&&Math.abs(x*dz-z*dx)<w+q.w*c+q.l*s&&
          Math.abs(x*q.dx+z*q.dz)<q.l+l*c+w*s&&Math.abs(x*q.dz-z*q.dx)<q.w+w*c+l*s)return false
      }
    }
    const item=this.pool[this.count]??={x:0,y:0,z:0,dx,dz,w,l}
    item.x=p.x;item.z=p.z;item.y=p.y;item.dx=dx;item.dz=dz;item.w=w;item.l=l
    item.next=this.bins.get(index)
    this.bins.set(index,item)
    this.count++
    return true
  }
}

const palette=[0xeceeea,0xc7cbcd,0x283339,0x303237,0x838992,0xdee2e3,0x364354,0xbdbbb5,0x1c1d23,0x772624]
const kinds:RoadVehicle[]=['sedan','suv','taxi','blue','green']
const capacity=660
export class RoadTraffic{
  group=new T.Group()
  private occupied=new VehicleGrid()
  private models=new Map<RoadVehicle,T.InstancedMesh>()
  private distant=new Map<RoadVehicle,T.InstancedMesh>()
  private contact:T.InstancedMesh
  private extent=new T.Vector3()
  private lastTime=-1
  private orientation=new T.Euler(0,0,0,'YXZ')
  private matrix=new T.Matrix4()
  private point=new T.Vector3()
  private shade=new T.Color()
  constructor(scene:T.Scene,kit:Surfaces){
    this.group.name='Seoul road traffic'
    const material=fleetMaterial(kit)
    for(const far of [false,true])for(const kind of kinds){
      const mesh=new T.InstancedMesh(roadBody(kind,far),material,far?capacity:180)
      mesh.name=far?'far '+kind:kind
      mesh.count=0;mesh.frustumCulled=false
      mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
      mesh.setColorAt(0,this.shade)
      this.group.add(mesh)
      const models=far?this.distant:this.models
      models.set(kind,mesh)
    }
    const contact=this.contact=new T.InstancedMesh(new T.PlaneGeometry(1,1).rotateX(-Math.PI/2),kit.material('shadow'),440)
    contact.count=0;contact.frustumCulled=false
    contact.name='Vehicle contact'
    this.group.add(contact)
    scene.add(this.group)
  }
  park(batch:Batch,x:number,y:number,z:number,yaw:number,color:number,suv:boolean){
    const mesh=this.models.get(suv?'suv':'sedan')!
    this.matrix.makeRotationY(yaw).setPosition(x,y,z)
    batch.add(mesh.geometry,'Seoul road vehicles',this.matrix,color)
  }
  update(x:number,z:number,time:number,visible:boolean,lanes:Iterable<TrafficLane[]>,force:boolean){
    const changed=this.group.visible!==visible
    this.group.visible=visible
    if(!visible||!changed&&!force&&time===this.lastTime)return
    this.lastTime=time
    this.occupied.clear()
    for(const mesh of this.models.values())mesh.count=0
    for(const mesh of this.distant.values())mesh.count=0
    this.contact.count=0
    for(const rows of lanes)for(const lane of rows){
      if((lane.x-x)**2+(lane.z-z)**2>535**2)continue
      eachVehicle(lane,time,(k,t)=>{
        lanePosition(lane,t,this.point)
        const near=(this.point.x-x)**2+(this.point.z-z)**2<168**2
        let seed=Math.imul(lane.salt+lane.lane*2131+Math.imul(k,34123)+lane.sign*163,0x45d9f3b)
        seed=Math.imul(seed^(seed>>>16),0x45d9f3b)>>>0
        const r=seed%100
        const kind=lane.bus&&r<9?(r<6?'blue':'green'):r>=94?'taxi':r>=62?'suv':'sedan'
        const mesh=(near?this.models:this.distant).get(kind)!
        if(mesh.count>=mesh.instanceMatrix.count)return
        const {dx,dz,sign,entry,exit,length,a,b}=lane
        const turn=entry*Math.max(0,.5-t*length/10)-exit*Math.max(0,.5-(1-t)*length/10)
        this.orientation.set(-Math.atan2((b-a)*sign,length),Math.atan2(dx*sign,dz*sign)+turn,0)
        this.matrix.makeRotationFromEuler(this.orientation)
        const bus=kind==='blue'||kind==='green'
        if(!this.occupied.claim(this.point,this.matrix,bus))return
        this.matrix.setPosition(this.point)
        mesh.setMatrixAt(mesh.count,this.matrix)
        mesh.setColorAt(mesh.count++,this.shade.setHex(kind==='taxi'?0xf17522:palette[(seed>>>10)%palette.length]))
        if(near&&this.contact.count<this.contact.instanceMatrix.count){
          this.point.y+=.045
          this.matrix.setPosition(this.point).scale(this.extent.set(bus?3.7:3.05,1,bus?14:6.8))
          this.contact.setMatrixAt(this.contact.count++,this.matrix)
        }
      })
    }
    this.contact.instanceMatrix.needsUpdate=true
    for(const models of [this.models,this.distant])for(const mesh of models.values()){
      mesh.visible=mesh.count>0
      if(!mesh.count)continue
      mesh.instanceMatrix.needsUpdate=true
      mesh.instanceColor!.needsUpdate=true
    }
  }
  dispose(){
    this.group.removeFromParent()
    this.contact.geometry.dispose();this.contact.dispose()
    for(const models of [this.models,this.distant]){
      for(const mesh of models.values()){mesh.geometry.dispose();mesh.dispose()}
      models.clear()
    }
  }
}
