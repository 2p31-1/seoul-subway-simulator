import * as T from 'three'
import type {Course} from '../course.ts'
import {canvasMap,type Surfaces} from './materials.ts'
import {fleetMaterial,roadBody,roadKit,type Point} from './road-models.ts'
import {junctionPiers} from './seongsu.ts'
import {embankment,type Pose,type Surroundings,type Wreck} from './derailment.ts'

// Fire engines, ambulances and police cars at the scene. The colours and the
// words on them are those usual in Korea. No emblem of any service is shown.
// The engine is a generic model, the others stand on the bodies of the
// ordinary cars in the streets.

export type Responder={kind:Kind;x:number;y:number;z:number;yaw:number}
type Kind='engine'|'ambulance'|'police'
const order:Kind[]=['engine','ambulance','police','ambulance','engine','police','ambulance']
/** Length and width with room to walk around. */
const room:Record<Kind,[number,number]>={engine:[9.6,3.7],ambulance:[6.8,3.2],police:[6.2,3]}
const red=0xc4161c,white=0xf4f5f3,silver=0xaeb4b8

/** Flat ground near `d` without rails, roofs, water or wreckage on it. */
export function responders(c:Course,d:number,wreck:Wreck|undefined,cars:number,width:number,around:Surroundings&{
  onTrack:(x:number,z:number,w:number,l:number,yaw:number)=>boolean;water:(x:number,z:number)=>boolean;overpass:(x:number,z:number)=>boolean;street:(x:number,z:number)=>{yaw:number;y:number}|undefined
}):Responder[]{
  const out:Responder[]=[],debris:T.Vector3[]=[]
  if(wreck&&!wreck.closed)for(let i=0;i<cars+(wreck.broken<0?0:1);i++){
    const p:Pose=wreck.pose(i,99,width,{position:new T.Vector3(),rotation:new T.Quaternion()})
    for(const z of [-8,-3,3,8])debris.push(new T.Vector3(0,0,z).applyQuaternion(p.rotation).add(p.position))
  }
  // Out of a tunnel the crews gather in the street above, further away if need be.
  const closed=!wreck||wreck.closed
  type Place=Responder&{cost:number}
  const places:Place[]=[]
  // A mountain or a river may lie above, or a river under a bridge. Then look
  // further along the line.
  for(const [reach,step] of closed?[[420,14],[1700,34]]:[[66,6],[150,12],[1300,26]]){
  if(places.length>12)break
  const piers=junctionPiers(c,d-reach,d+reach)
  for(let along=-reach;along<=reach;along+=step){
    const p=c.frame(d+along),bank=closed?undefined:embankment(c,d+along)
    for(const side of [-1,1])for(let lateral=closed?0:8;lateral<=(closed||reach<100?40:76);lateral+=closed||reach>200?8:3){
      const x=p.x-p.dz*side*lateral,z=p.z+p.dx*side*lateral,street=around.street(x,z)
      let yaw=p.yaw+(along>0?0:Math.PI)+side*.22
      // On a road along it, facing the train.
      if(street!==undefined)yaw=street.yaw+(Math.cos(street.yaw-yaw)<0?Math.PI:0)
      const land=around.ground(x,z),y=street?.y??land
      if(!Number.isFinite(y))continue
      const sn=Math.sin(yaw),cs=Math.cos(yaw)
      // Not inside the slope below the tracks.
      let flat=street!==undefined||!bank||bank(x,y,z)<y
      for(const [u,v] of [[1.6,4.6],[-1.6,4.6],[1.6,-4.6],[-1.6,-4.6]]){
        const a=x+u*cs+v*sn,b=z-u*sn+v*cs
        if(!street&&Math.abs(around.ground(a,b)-y)>.55||around.roof(a,b)>-Infinity||around.water(a,b)||!street&&bank&&bank(a,y,b)>y+.1){flat=false;break}
      }
      if(!flat||around.roof(x,z)>-Infinity||around.onTrack(x,z,4,10,yaw)||around.overpass(x,z))continue
      // The pier is 0.86 m in radius, and the vehicles are turned a little below.
      if(piers.some(([u,v])=>Math.abs((u-x)*cs-(v-z)*sn)<2.9&&Math.abs((u-x)*sn+(v-z)*cs)<5.9))continue
      if(street===undefined&&around.yard&&[[0,0],[3,6],[-3,6],[3,-6],[-3,-6]].some(([u,v])=>around.yard!(x+u*cs+v*sn,z-u*sn+v*cs)))continue
      if(debris.some(q=>(q.x-x)*(q.x-x)+(q.z-z)*(q.z-z)<64))continue
      // Between walls they would hardly be seen.
      const walls=[[13,0],[-13,0],[0,13],[0,-13]].filter(([u,v])=>around.roof(x+u,z+v)>-Infinity).length
      places.push({kind:'engine',x,y,z,yaw,cost:walls*9+Math.abs(along)*(closed?1:.8)+lateral+(closed?0:Math.abs(y-p.y)*2.5)+(street===undefined?closed?160:14:0)+(street===undefined&&around.woods?.(x,z)?25:0)})
    }
  }
  }
  places.sort((a,b)=>a.cost-b.cost)
  // The rest park near the first.
  const lead=places[0]
  if(lead)for(const p of places)p.cost+=1.1*Math.hypot(p.x-lead.x,p.z-lead.z)
  places.sort((a,b)=>a.cost-b.cost)
  for(const kind of order){
    const place=places.find(p=>out.every(o=>{
      const gap=(room[kind][0]+room[o.kind][0])*.5
      return (o.x-p.x)*(o.x-p.x)+(o.z-p.z)*(o.z-p.z)>gap*gap
    }))
    if(place)out.push({kind,x:place.x,y:place.y,z:place.z,yaw:place.yaw+(out.length%3-1)*.13})
  }
  return out
}

// Rows of 64 pixels in a sheet of 512 by 512.
const words:[string,string,string][]=[
  ['119','#ffffff','#c4161c'],['소 방','#ffffff','#c4161c'],['119 구급','#c4161c','#f4f5f3'],
  ['경 찰','#ffffff','#17408f'],['112','#17408f','#f4f5f3'],['구 급 차','#c4161c','#f4f5f3'],['','#000','#e9d21c'],['','#000','#17408f']
]
function materials(kit:Surfaces){
  if(!kit.has('emergency-signs')){
    const map=kit.keep(canvasMap(512,512,c=>{
      c.textAlign='center'
      words.forEach(([text,ink,paper],i)=>{
        c.fillStyle=paper;c.fillRect(0,i*64,512,64)
        c.fillStyle=ink;c.font='bold 52px Seoul,sans-serif'
        if(text)c.fillText(text,256,i*64+50,480)
      })
    }))
    kit.set('emergency-signs',new T.MeshStandardMaterial({map,roughness:.42,metalness:.08}))
    // Too bright for its colour to be exact, like the lamps themselves.
    kit.set('emergency-beacon',new T.MeshBasicMaterial())
  }
  return fleetMaterial(kit)
}
type Sheet={position:number[];uv:number[];index:number[]}
const sheet=():Sheet=>({position:[],uv:[],index:[]})
function sign(s:Sheet,a:Point,b:Point,c:Point,d:Point,row:number){
  const n=s.position.length/3,v=1-row/8
  s.position.push(...a,...b,...c,...d)
  s.uv.push(.01,v-.123,.99,v-.123,.99,v-.002,.01,v-.002)
  s.index.push(n,n+1,n+2,n,n+2,n+3)
}
/** On both flanks, upright and readable from either. */
function flank(s:Sheet,x:number,z:number,y:number,l:number,h:number,row:number){
  for(const e of [1,-1])sign(s,[e*x,y,z+e*l/2],[e*x,y,z-e*l/2],[e*x,y+h,z-e*l/2],[e*x,y+h,z+e*l/2],row)
}
function face(s:Sheet,z:number,y:number,w:number,h:number,row:number){
  const e=Math.sign(z)
  sign(s,[-e*w/2,y,z],[e*w/2,y,z],[e*w/2,y+h,z],[-e*w/2,y+h,z],row)
}
function build(s:Sheet){
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(s.position,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(s.uv,2))
  g.setIndex(s.index);g.computeVertexNormals()
  return g
}
function engine(){
  const {belt,end,side,wheel,panel,complete,trim,window,rubber}=roadKit()
  const box=(x:number,y:number,z:number,w:number,h:number,l:number,col:number)=>{
    const a=x-w/2,b=x+w/2,c=z-l/2,d=z+l/2,t=y+h
    panel([a,y,d],[b,y,d],[b,t,d],[a,t,d],col);panel([b,y,c],[a,y,c],[a,t,c],[b,t,c],col)
    panel([b,y,d],[b,y,c],[b,t,c],[b,t,d],col);panel([a,y,c],[a,y,d],[a,t,d],[a,t,c],col)
    panel([a,t,d],[b,t,d],[b,t,c],[a,t,c],col)
  }
  // Chassis, then the cab with its band of windows.
  box(0,.42,-.1,2.1,.42,8,rubber)
  belt(red,.55,1.2,1.75,4.12,1.62,1.22,1.7,4.15)
  belt(window,1.62,1.2,1.75,4.12,2.42,1.14,1.8,3.92)
  belt(red,2.42,1.15,1.78,3.94,2.72,1.08,1.85,3.75)
  for(const s of [-1,1]){
    side(s*1.225,2.92,1.6,.12,.84,red)
    end(4.17,s*.86,.82,.34,.26,0xf6f3e4,.9)
    end(-4.2,s*.98,.95,.2,.42,0xb3120e,.7)
    box(s*1.36,1.75,3.86,.1,.42,.2,trim)
  }
  end(4.165,0,.95,1.1,.34,trim)
  end(4.17,0,.62,2.3,.2,silver)
  // Body with roller shutters over the lockers, pump panel and hose bed.
  box(0,.74,-1.28,2.44,2.02,5.8,red)
  for(const s of [-1,1]){
    for(const z of [.72,-.72,-3.12])side(s*1.226,z,1.12,1.28,1.36,silver)
    side(s*1.226,-1.95,1.52,.92,.96,0x3d4246)
    for(let k=0;k<4;k++)side(s*1.23,-2.24+.2*k,1.95,.12,.12,k%2?0xd8dcda:0x9a2a25)
    for(const z of [.72,-.72,-3.12])for(let k=1;k<7;k++)side(s*1.229,z,1.12+k*.19,1.26,.02,0x7f868b)
  }
  end(-4.19,0,1.05,1.5,1.4,silver)
  // Ladder and monitor on the roof.
  for(const x of [-.72,-.24])box(x,2.9,-1.4,.06,.08,5.4,0xd5d8d6)
  for(let k=0;k<14;k++)box(-.48,2.92,-4+k*.4,.46,.04,.05,0xd5d8d6)
  box(.62,2.76,-.2,.5,.34,.6,0x35393d);box(.62,3.02,.3,.14,.14,.8,red)
  for(const z of [2.85,-2.0])for(const s of [-1,1])wheel(s*1.2,z,.5)
  return complete()
}
const lamp=new T.BoxGeometry()
/** Bar of flashing lamps: x, y, z and size of each, blue where `b`. */
const bars:Record<Kind,[number,number,number,number,number,number,boolean][]>={
  engine:[[-.55,2.8,3.3,.62,.17,.3,false],[.55,2.8,3.3,.62,.17,.3,false],[-1,2.86,-4,.2,.18,.2,false],[1,2.86,-4,.2,.18,.2,false]],
  ambulance:[[-.45,2.08,1.05,.6,.15,.28,false],[.45,2.08,1.05,.6,.15,.28,false],[-.5,2.08,-2.2,.3,.12,.2,false],[.5,2.08,-2.2,.3,.12,.2,false]],
  police:[[-.36,1.52,-.15,.56,.13,.3,false],[.36,1.52,-.15,.56,.13,.3,true]]
}

/** One lamp of a beacon at a moment: two quick flashes, then the other side. */
export function flash(t:number,k:number){
  const u=(t*1.45+(k%2)*.5+Math.floor(k/2)*.23)%1
  return u<.12||u>.2&&u<.32?1:.045
}

export class Emergency {
  readonly group=new T.Group()
  readonly places:Responder[]
  private beacon:T.InstancedMesh
  private blue:boolean[]=[]
  private shapes:T.BufferGeometry[]=[]
  constructor(kit:Surfaces,places:Responder[]){
    this.places=places
    const fleet=materials(kit),stand=new T.Object3D(),m=new T.Matrix4()
    this.group.name='Emergency services'
    const lamps:T.Matrix4[]=[]
    for(const kind of ['engine','ambulance','police'] as const){
      const list=places.filter(p=>p.kind===kind)
      if(!list.length)continue
      const s=sheet()
      if(kind==='engine'){
        flank(s,1.232,2.45,.9,1.2,.5,0);flank(s,1.236,-1.28,2.52,2.6,.24,1);flank(s,1.236,-1.28,.8,5.7,.16,6)
        face(s,4.18,1.33,1.3,.26,1);face(s,-4.2,2.48,1.4,.24,0)
      }else if(kind==='ambulance'){
        flank(s,1.012,-.75,.98,2.5,.34,2);flank(s,1.01,-.2,.76,4.2,.13,0);flank(s,1.01,-.2,.64,4.2,.08,6)
        face(s,-2.66,1.02,1.3,.24,5)
      }else{
        flank(s,.945,-.15,.62,1.9,.27,3);flank(s,.944,-.15,.5,3.6,.1,7)
        face(s,-2.47,.98,.7,.17,4)
      }
      const body=kind==='engine'?engine():roadBody(kind==='ambulance'?'van':'sedan')
      for(const [shape,material] of [[body,fleet],[build(s),kit.material('emergency-signs')]] as const){
        this.shapes.push(shape)
        const mesh=new T.InstancedMesh(shape,material,list.length)
        mesh.castShadow=mesh.receiveShadow=true
        list.forEach((p,i)=>{
          stand.position.set(p.x,p.y+.03,p.z);stand.rotation.set(0,p.yaw,0);stand.updateMatrix()
          mesh.setMatrixAt(i,stand.matrix)
          if(material===fleet)mesh.setColorAt(i,new T.Color(white))
        })
        mesh.computeBoundingSphere()
        this.group.add(mesh)
      }
      for(const p of list){
        stand.position.set(p.x,p.y+.03,p.z);stand.rotation.set(0,p.yaw,0);stand.updateMatrix()
        for(const [x,y,z,w,h,l,b] of bars[kind]){
          lamps.push(new T.Matrix4().multiplyMatrices(stand.matrix,m.makeScale(w,h,l).setPosition(x,y,z)))
          this.blue.push(b)
        }
      }
    }
    this.beacon=new T.InstancedMesh(lamp,kit.material('emergency-beacon'),Math.max(1,lamps.length))
    this.beacon.count=lamps.length
    lamps.forEach((p,i)=>this.beacon.setMatrixAt(i,p))
    this.beacon.computeBoundingSphere()
    this.group.add(this.beacon)
    this.update(0)
  }
  update(t:number){
    const c=new T.Color()
    this.blue.forEach((blue,i)=>{
      const on=flash(t+Math.floor(i/4)*.31,i)
      this.beacon.setColorAt(i,blue?c.setRGB(.25*on,.7*on,5.5*on):c.setRGB(5.5*on,.22*on,.12*on))
    })
    if(this.beacon.instanceColor)this.beacon.instanceColor.needsUpdate=true
  }
  /** Up to four lights thrown by the nearest vehicles, brightest lamp first. */
  light(i:number,t:number,out:T.PointLight){
    const p=this.places[i]
    if(!p){out.intensity=0;return}
    const k=Math.floor(t*2.9+i)%2
    out.position.set(p.x+Math.cos(p.yaw)*.5*(k?1:-1),p.y+(p.kind==='police'?2.1:3.2),p.z-Math.sin(p.yaw)*.5*(k?1:-1))
    out.color.setHex(p.kind==='police'&&k?0x2a66ff:0xff2a18)
    out.intensity=46*flash(t+i*.31,k)
  }
  dispose(){
    this.group.removeFromParent()
    for(const s of this.shapes)s.dispose()
    this.group.traverse(o=>{if(o instanceof T.InstancedMesh)o.dispose()})
  }
}
