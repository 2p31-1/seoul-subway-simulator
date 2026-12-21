import * as T from 'three'
import {RoadCrossings} from './road-crossing.ts'
import {roadLightMaterial} from './street-finish.ts'
import {RoadFlow,vehicleHalf,type Crossing} from './road-flow.ts'
import type {Batch} from './geometry.ts'
import type {Surfaces} from './materials.ts'
import {roadBody,fleetMaterial,type RoadVehicle} from './road-models.ts'

export type RoadSpan={
  x:number;z:number;dx:number;dz:number;length:number;a:number;b:number
  width:number;forward:number;back:number;freeway:boolean;salt:number;offset:number
  entry:number;exit:number;crossing?:Crossing;stop?:number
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
  claim(p:T.Vector3,m:T.Matrix4,vehicle:RoadVehicle|boolean){
    const i=Math.floor(p.x/14),j=Math.floor(p.z/14),index=i*65536+j
    const kind=typeof vehicle==='boolean'?(vehicle?'blue':'sedan'):vehicle
    const dx=m.elements[8],dz=m.elements[10],w=fleet[kind].width,l=vehicleHalf[kind]+.18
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
const vans=[0x25262b,0x373d44,0x222327,0xa7adb2,0xc3c8cc,0xe9eceb,0xf4f3ee,0x414b58]
const trucks=[0xf2f2eb,0xe8ebe9,0xf4f4f2,0x224984,0x2b4b78,0x173a70,0xb2b9bc]
// Width includes mirror clearance. Tail lamp centres and sizes follow each
// body in road-models and road-commercial, in local metres (+Z forward).
type Body={width:number;paint:number[];lamp:[x:number,y:number,z:number,w:number,h:number]}
const saloon:Body={width:1.07,paint:palette,lamp:[.644,.621,-2.383,.455,.051]}
const bus:Body={width:1.42,paint:palette,lamp:[1.08,.89,-5.466,.13,.49]}
const fleet:Record<RoadVehicle,Body>={
  sedan:saloon,suv:{...saloon,lamp:[.65,.62,-2.39,.46,.095]},
  taxi:{...saloon,paint:[0xf17522]},blue:bus,green:bus,
  kia:{width:1.06,paint:palette,lamp:[.705,.727,-2.465,.31,.055]},
  truck:{width:1.01,paint:trucks,lamp:[.63,.603,-2.593,.26,.105]},
  van:{width:1.13,paint:vans,lamp:[.876,1.105,-2.646,.096,.42]}
}
const kinds=Object.keys(fleet) as RoadVehicle[]
const capacity=660
export class RoadTraffic{
  group=new T.Group()
  private flow=new RoadFlow()
  private rows?:TrafficLane[][]
  private crossings:RoadCrossings
  private occupied=new VehicleGrid()
  private models=new Map<string,T.InstancedMesh>()
  private distant=new Map<string,T.InstancedMesh>()
  private material:T.Material
  private braking=new T.InstancedMesh(new T.BoxGeometry(),new T.MeshBasicMaterial({color:new T.Color(4,.065,.024)}),480)
  private contact:T.InstancedMesh
  private beams:T.InstancedMesh<T.BufferGeometry,T.Material>
  private lowBeam=new T.Color(.65,.81,1.08)
  private redGlow=new T.Color(.65,.023,.008)
  private extent=new T.Vector3()
  private lastTime=-1
  private lampsOn=false
  private orientation=new T.Euler(0,0,0,'YXZ')
  private matrix=new T.Matrix4()
  private lamp=new T.Matrix4()
  private point=new T.Vector3()
  private shade=new T.Color()
  constructor(scene:T.Scene,kit:Surfaces){
    this.crossings=new RoadCrossings(scene)
    this.group.name='Seoul road traffic'
    this.material=fleetMaterial(kit)
    for(const far of [false,true])for(const kind of kinds)this.createModel(kind,far)
    const contact=this.contact=new T.InstancedMesh(new T.PlaneGeometry(1,1).rotateX(-Math.PI/2),kit.material('shadow'),440)
    contact.count=0;contact.frustumCulled=false
    contact.name='Vehicle contact'
    this.group.add(contact)
    const beams=this.beams=new T.InstancedMesh(contact.geometry,roadLightMaterial(kit),750)
    beams.name='Road lamp reflections'
    beams.count=0;beams.frustumCulled=false
    beams.instanceMatrix.setUsage(T.DynamicDrawUsage)
    this.group.add(beams)
    this.braking.name='Vehicle brake lamps'
    this.braking.count=0;this.braking.frustumCulled=false
    this.braking.instanceMatrix.setUsage(T.DynamicDrawUsage)
    this.group.add(this.braking)
    scene.add(this.group)
  }
  private createModel(kind:RoadVehicle,far:boolean,route?:string){
    const mesh=new T.InstancedMesh(roadBody(kind,far,route),this.material,far?capacity:route?32:180)
    mesh.name=(far?'far ':'')+kind+(route?' '+route:'')
    mesh.count=0;mesh.frustumCulled=false
    mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
    mesh.setColorAt(0,this.shade)
    this.group.add(mesh)
    const models=far?this.distant:this.models
    models.set(route??kind,mesh)
    return mesh
  }
  park(batch:Batch,x:number,y:number,z:number,yaw:number,color:number,suv:boolean){
    const mesh=this.models.get(suv?'suv':'sedan')!
    this.matrix.makeRotationY(yaw).setPosition(x,y,z)
    batch.add(mesh.geometry,'Seoul road vehicles',this.matrix,color)
  }
  /** Vehicles that stand still. Nothing drives through them. */
  private standing:{point:T.Vector3;matrix:T.Matrix4}[]=[]
  close(places:readonly {x:number;y:number;z:number;yaw:number}[]){
    this.standing=places.map(p=>({point:new T.Vector3(p.x,p.y,p.z),matrix:new T.Matrix4().makeRotationY(p.yaw)}))
    this.lastTime=NaN
  }
  update(x:number,z:number,time:number,visible:boolean,lanes:Iterable<TrafficLane[]>,force:boolean){
    const changed=this.group.visible!==visible
    this.group.visible=visible
    if(force||!this.rows){
      this.rows=Array.from(lanes)
      this.crossings.index(this.rows)
    }
    this.crossings.update(x,z,time)
    const lampsOn=this.beams.material.visible
    if(!visible||!changed&&!force&&time===this.lastTime&&lampsOn===this.lampsOn)return
    this.lampsOn=lampsOn
    this.flow.update(this.rows,time,changed||force)
    this.lastTime=time
    this.occupied.clear()
    for(const {point,matrix} of this.standing)this.occupied.claim(point,matrix,'blue')
    for(const mesh of this.models.values())mesh.count=0
    for(const mesh of this.distant.values())mesh.count=0
    this.contact.count=0
    this.beams.count=0
    this.braking.count=0
    this.flow.each((lane,t,kind,seed,slow,route)=>{
      lanePosition(lane,t,this.point)
      const distance=(this.point.x-x)**2+(this.point.z-z)**2
      if(distance>535**2)return
      const near=distance<168**2
      const mesh=near?this.models.get(route??kind)??this.createModel(kind,false,route):this.distant.get(kind)!
      if(mesh.count>=mesh.instanceMatrix.count)return
      const {dx,dz,sign,entry,exit,length,a,b}=lane
      const turn=entry*Math.max(0,.5-t*length/10)-exit*Math.max(0,.5-(1-t)*length/10)
      this.orientation.set(-Math.atan2((b-a)*sign,length),Math.atan2(dx*sign,dz*sign)+turn,0)
      this.matrix.makeRotationFromEuler(this.orientation)
      const bus=kind==='blue'||kind==='green'
      if(!this.occupied.claim(this.point,this.matrix,kind))return
      this.matrix.setPosition(this.point)
      mesh.setMatrixAt(mesh.count,this.matrix)
      const {paint,lamp}=fleet[kind]
      const half=vehicleHalf[kind]
      mesh.setColorAt(mesh.count++,this.shade.setHex(paint[(seed>>>10)%paint.length]))
      if(distance<240**2&&slow&&this.braking.count+2<=this.braking.instanceMatrix.count){
        const [x,y,z,w,h]=lamp
        for(const side of [-1,1]){
          const p=this.extent.set(side*x,y,z).applyMatrix4(this.matrix)
          const stop=this.lamp.copy(this.matrix).setPosition(p)
          stop.scale(this.extent.set(w,h,.036))
          this.braking.setMatrixAt(this.braking.count++,stop)
        }
      }
      // Project short, paired pools onto the graded local pavement.
      // Avoid per-car point lights and their shader recompilations.
      if(lampsOn&&distance<225**2&&this.beams.count+3<=this.beams.instanceMatrix.count){
        for(const side of [-1,1]){
          const p=this.extent.set(side*(bus?.91:.68),.093,half+2.66).applyMatrix4(this.matrix)
          this.lamp.copy(this.matrix).setPosition(p).scale(this.extent.set(2.77,1,7.92))
          this.beams.setMatrixAt(this.beams.count,this.lamp)
          this.beams.setColorAt(this.beams.count++,this.lowBeam)
        }
        if(slow){
          const p=this.extent.set(0,.087,-half-.42).applyMatrix4(this.matrix)
          this.lamp.copy(this.matrix).setPosition(p).scale(this.extent.set(bus?3.4:2.7,1,2.25))
          this.beams.setMatrixAt(this.beams.count,this.lamp)
          this.beams.setColorAt(this.beams.count++,this.redGlow)
        }
      }
      if(near&&this.contact.count<this.contact.instanceMatrix.count){
        this.point.y+=.045
        this.matrix.setPosition(this.point).scale(this.extent.set(fleet[kind].width+2,1,half*2+1.95))
        this.contact.setMatrixAt(this.contact.count++,this.matrix)
      }
    })
    // Release obsolete route blinds with the street tiles. The two low
    // detail bodies cover all routes beyond the near-view threshold.
    if(force)for(const [key,mesh] of this.models){
      if(mesh.count||Object.hasOwn(fleet,key))continue
      mesh.removeFromParent();mesh.geometry.dispose();mesh.dispose()
      this.models.delete(key)
    }
    for(const mesh of [this.braking,this.contact,this.beams])upload(mesh)
    for(const mesh of this.models.values())upload(mesh)
    for(const mesh of this.distant.values())upload(mesh)
  }
  dispose(){
    this.crossings.dispose()
    this.beams.dispose()
    this.braking.geometry.dispose();this.braking.material.dispose();this.braking.dispose()
    this.group.removeFromParent()
    this.contact.geometry.dispose();this.contact.dispose()
    for(const models of [this.models,this.distant]){
      for(const mesh of models.values()){mesh.geometry.dispose();mesh.dispose()}
      models.clear()
    }
  }
}

function upload(mesh:T.InstancedMesh){
  mesh.visible=mesh.count>0
  if(!mesh.count)return
  mesh.instanceMatrix.clearUpdateRanges()
  mesh.instanceMatrix.addUpdateRange(0,mesh.count*16)
  mesh.instanceMatrix.needsUpdate=true
  if(mesh.instanceColor){
    mesh.instanceColor.clearUpdateRanges()
    mesh.instanceColor.addUpdateRange(0,mesh.count*3)
    mesh.instanceColor.needsUpdate=true
  }
}
