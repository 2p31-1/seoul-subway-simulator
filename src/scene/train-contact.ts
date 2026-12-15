import {Vector3,type Group,type Material,type Mesh,type Object3D} from 'three'
import {OBB} from 'three/addons/math/OBB.js'
import type {Train} from '../train/index.ts'
import type {Traffic} from './traffic.ts'
import type {IntercityTraffic} from './intercity.ts'

type Contact={car:number,side:-1|1}
const playerBox=new OBB(),otherBox=new OBB()
const right=new Vector3(),delta=new Vector3()

function solid(m:Material){
  return m.visible&&!m.transparent&&m.opacity>0&&m.colorWrite&&
    (!m.name.startsWith('Rolling stock / ')||m.name==='Rolling stock / body')
}

function root(node:Object3D){
  while(node.parent)node=node.parent
  return node
}

// Metro anchors may contain a collector, plates and a replaceable interior.
// Intercity anchors have one packed mesh, sometimes facing backwards.
// Use the cached shell bounds, never a world AABB spanning a whole train.
function shell(node:Object3D,length:number):Mesh|undefined{
  if(!node.visible||!node.layers.mask||!node.scale.x||!node.scale.y||!node.scale.z)return
  const mesh=node as Mesh
  if(mesh.isMesh){
    const m=mesh.material
    if(!(Array.isArray(m)?m.some(solid):solid(m)))return
    const g=mesh.geometry
    if(!g.drawRange.count)return
    if(!g.boundingBox)g.computeBoundingBox()
    const {min,max}=g.boundingBox!
    if(max.z-min.z>length*.65&&max.x-min.x>1.5&&max.y-min.y>1.5)return mesh
  }
  for(const child of node.children){
    const body=shell(child,length)
    if(body)return body
  }
}

function volume(box:OBB,car:Group,length:number,spec?:Train){
  for(let p=car.parent;p;p=p.parent)if(!p.visible)return false
  const body=shell(car,length)
  if(!body)return false
  const {min,max}=body.geometry.boundingBox!
  // Stay inside the rigid body. Leave the bottom gear, roof equipment,
  // projecting trim and the space between coupled cars out of contact.
  const floor=Math.max(min.y,.82),roof=Math.min(max.y,spec?.height??3.72)-.2
  const width=Math.min(max.x,-min.x,(spec?.width??3.2)/2)-.16
  const end=Math.min(length/2,max.z,-min.z)-.28
  if(!(width>0&&end>0&&roof>floor))return false
  // Called before renderer.render, when matrixWorld can still be one frame old.
  body.updateWorldMatrix(true,false)
  box.rotation.identity()
  box.halfSize.set(width,(roof-floor)/2,end)
  box.center.set(0,0,0)
  box.applyMatrix4(body.matrixWorld)
  box.center.set(0,(roof+floor)/2,0).applyMatrix4(body.matrixWorld)
  return Number.isFinite(box.center.lengthSq())&&box.halfSize.x>0&&box.halfSize.y>0&&box.halfSize.z>0
}

function check(player:Train,cars:readonly Group[],lengths?:readonly number[]):Contact|undefined{
  for(let j=0;j<cars.length;j++){
    const other=cars[j]
    if(!other.visible||player.cars.includes(other))continue
    const length=lengths?.[j]??player.length
    const reach=(length+player.length)*.5+3
    let ready=false
    for(let i=0;i<player.cars.length;i++){
      const car=player.cars[i]
      if(!car.visible)continue
      // In the world all car anchors are siblings at rail height.
      if(car.parent===other.parent){
        if(car.position.distanceToSquared(other.position)>reach*reach)continue
      }else if(root(car)!==root(other))continue
      if(!ready){
        if(!volume(otherBox,other,length,lengths?undefined:player))break
        ready=true
      }
      if(!volume(playerBox,car,player.length,player))continue
      // A chord across a tight bend can put the tip of a counter-service
      // coach inside the adjacent car's corner. Require the body centres
      // to share a lateral corridor as well as intersecting in 3D.
      // The trailing cab mesh is reversed. Use the anchor's right axis.
      right.setFromMatrixColumn(car.matrixWorld,0).normalize()
      delta.subVectors(otherBox.center,playerBox.center)
      const x=right.dot(delta)
      if(Math.abs(x)>=playerBox.halfSize.x+otherBox.halfSize.x||!playerBox.intersectsOBB(otherBox))continue
      return {car:i,side:x<-1e-6?-1:1}
    }
  }
}

/** Contact with another rendered train, in the player's consist order. */
export function trainContact(player:Train,traffic:Traffic|undefined,intercity:IntercityTraffic|undefined):Contact|undefined{
  if(traffic){
    const contact=check(player,traffic.cars)??(traffic.passingCars&&check(player,traffic.passingCars))
    if(contact)return contact
  }
  if(intercity)for(const train of intercity.activeTrains){
    const contact=check(player,train.cars,train.lengths)
    if(contact)return contact
  }
}
