import * as T from 'three'
import type {Train} from '../train/index.ts'
import type {Pose,Wreck} from './derailment.ts'
import {Crumple,wreckGeometry,type Part} from './wreck-body.ts'

type Body={car:number;at:number;parts:T.Group[]}

/** The damaged cars. Each takes the place of the intact one when it is hit.
 * They are made one at a time in the frames before that. */
export class WreckedTrain {
  readonly group=new T.Group()
  private train:Train
  private wreck:Wreck
  private bodies=new Map<number,Body>()
  private queue:{car:number;at:number}[]
  private pose:Pose={position:new T.Vector3(),rotation:new T.Quaternion()}
  constructor(train:Train,wreck:Wreck){
    this.train=train;this.wreck=wreck
    const when=(car:number)=>car===wreck.broken?wreck.breaks:
      wreck.impacts.find(k=>k.car===car&&k.kind==='crash')?.at??wreck.impacts.find(k=>k.car===car&&k.at>.2)?.at??.4
    this.queue=wreck.damage.map((_,car)=>({car,at:when(car)}))
      .filter(({car})=>wreck.damage[car].force>.16||car===wreck.broken).sort((a,b)=>a.at-b.at)
  }
  private build(car:number,at:number){
    const {train,wreck}=this,torn=car===wreck.broken,parts:Part[]=torn?['front','rear']:['whole']
    const crumple=new Crumple(train,wreck.damage[car],car,torn)
    const body:Body={car,at,parts:parts.map(part=>{
      const group=new T.Group()
      for(const {node,turned} of train.fixtures(car)){
        const shell=new T.Group()
        shell.rotation.y=turned?Math.PI:0
        for(const child of node.children){
          if(!(child instanceof T.Mesh))continue
          const shape=wreckGeometry(child.geometry,crumple,train,part,turned,child.name.endsWith('/ glass'))
          if(!shape)continue
          const mesh=new T.Mesh(shape,child.material)
          mesh.customDepthMaterial=child.customDepthMaterial
          mesh.castShadow=child.castShadow;mesh.receiveShadow=child.receiveShadow
          shell.add(mesh)
        }
        group.add(shell)
      }
      group.visible=false
      this.group.add(group)
      return group
    })}
    this.bodies.set(car,body)
  }
  /** `inside`: the car whose intact interior the viewer is in, or -1. */
  update(t:number,inside:number){
    const late=this.queue[0]
    if(late){
      this.queue.shift()
      this.build(late.car,late.at)
      while(this.queue[0]&&this.queue[0].at<=t){const next=this.queue.shift()!;this.build(next.car,next.at)}
    }
    const {cars,width}=this.train
    for(const [car,body] of this.bodies){
      const shown=t>=body.at&&car!==inside
      cars[car].visible=!shown
      body.parts.forEach((group,i)=>{
        group.visible=shown
        if(!shown)return
        this.wreck.pose(i?cars.length:car,t,width,this.pose)
        group.position.copy(this.pose.position);group.quaternion.copy(this.pose.rotation)
      })
    }
  }
  dispose(){
    this.group.removeFromParent()
    for(const car of this.bodies.keys())this.train.cars[car].visible=true
    this.group.traverse(o=>{if(o instanceof T.Mesh)o.geometry.dispose()})
  }
}
