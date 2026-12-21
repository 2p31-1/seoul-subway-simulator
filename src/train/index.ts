import {woojinNumbers} from './woojin'
import type {CabDisplay} from '../seoul/dispatch.ts'
import type {ChangeoverState} from '../seoul/changeover.ts'
import type {BrakeBlend} from '../seoul/brake-blend.ts'
import {lineFiveCollector,lineFiveLead} from './line5.ts'
import {automatedEnd,openEnd} from './automated'
import {RouteMonitor} from './metro-desk.ts'
import {metroDesk} from './metro-display.ts'
import { Group, Mesh, Vector3, type BufferGeometry } from 'three'
import { getTrainSpec } from './fleet'
import { alloy, CoachMesh, clamp } from './geometry'
import { makeCoatings } from './coatings'
import { printing, type StopLabel, type RunLabels } from './printing'
import { carSpace, roof, sidesAndDoors } from './shell'
import { passengerSpace } from './interior'
import { individualEndBay } from './seoul-saloon.ts'
import { nose } from './nose'
import { cabPosition, driverCab, masterHandle, masterPosition, rotaryHandle, rotaryPosition } from './cab'
import { handleAngle, handleLayout } from './handle-layout.ts'
import { equipment, pantograph } from './equipment'

export { getTrainSpec, type TrainSpec } from './fleet'
export { preloadTrainAds } from './printing'
export type { RunLabels, StopLabel } from './printing'

export interface Train {
  /** Independently positioned car centers, in consist order. Forward is -Z. */
  cars:Group[]
  length:number
  width:number
  height:number
  floor:number
  doors:number[]
  /** Lead-car eye positions, looking in the direction of travel. */
  cab:Vector3
  passenger:Vector3
  /** Select the visible passenger interior without moving any axle or parent transform. */
  setInteriorCar:(index:number)=>void
  setLamps:(headlight:boolean,foglight:boolean)=>void
  /** Share of the lights and screens on the mains, and of the battery lamps. */
  setPower:(mains:number,battery:number)=>void
  /** Everything fixed to a car but the detailed interior. `turned`: built
   * facing the back of the car. */
  fixtures:(car:number)=>{node:Group;turned:boolean}[]
  refreshLanguage:()=>void
  update:(speedKmh:number,notch:number,leftDoor:number,rightDoor:number,timeSeconds:number,stationName:string,atStation?:boolean,lineSpeed?:number,doorSide?:number,remaining?:number,display?:CabDisplay,changeover?:ChangeoverState,brakes?:BrakeBlend)=>void
  dispose:()=>void
}

/**
 * An articulated consist, with one detailed interior, shared intermediate
 * geometry and a correctly reversed trailing cab. Each array entry is an
 * independent local rail-level transform, ready to follow the sampled track.
 */
export function makeTrain(code:string,destination:string,service:string,stops:readonly StopLabel[]=[],run?:RunLabels):Train {
  const f=getTrainSpec(code,code.startsWith('K5')?lineFiveLead(stops,run?.calls,destination):run?.vehicle)
  const prints=printing(f,destination,service,stops,run,code)
  // Rotate complete print slots by line and coach. Keep the choice stable
  // across camera changes and the ordinary / photo identity switch.
  const rotation:Record<string,number>={G:1,M:7,Mb:4,H:2,T:6,C:3,Y:4,Z:5,N:2,F:6,A:7,I:1,S:3,E:0}
  const firstCard=rotation[code]??0
  const materials=makeCoatings(f,prints.atlas,prints.display)
  const distant=run?.lowDetail===true
  const geometry=new Set<BufferGeometry>()
  const remember=(group:Group)=>{
    group.traverse(obj=>{
      if(obj instanceof Mesh){
        geometry.add(obj.geometry)
        obj.customDepthMaterial=materials.depth
      }
    })
    return group
  }
  type CarType='lead'|'coach'|'rear'
  function buildCoach(type:CarType,detailed=false) {
    const m=new CoachMesh(detailed,distant,type==='rear')
    const cab=type!=='coach'
    const g=carSpace(f,cab)
    sidesAndDoors(m,f,g,cab,type==='rear')
    roof(m,f,g)
    passengerSpace(m,f,g,cab)
    if(f.code==='Kp'){
      for(const x of [-.92,.92])m.box(alloy,0x44474c,[x,.38,0],[.62,.68,f.length-1.24])
    }else equipment(m,f,g,cab)
    if(cab){
      const drawFace=()=>openEnd(f.code)?automatedEnd(m,f,g,type==='rear'):nose(m,f,g,type==='rear')
      if(type==='lead'&&f.code.startsWith('K'))m.frontLamps(drawFace)
      else drawFace()
      if(f.code==='Kk')automatedEnd(m,f,g,true,true)
    }
    if(cab&&!openEnd(f.code)){
      if(detailed&&type==='lead')driverCab(m,f,g)
      else driverCab(m,f,g,true)
    }
    const model=remember(m.build(materials.coatings,type+' / '+f.series+(detailed?' / saloon':'')))
    if(type==='rear')model.rotation.y=Math.PI
    return model
  }

  const cars:Group[]=[]
  const base:Group[]=[]
  const saloons=new Map<CarType,Group>()
  const middle=buildCoach('coach')
  const role=(index:number):CarType=>index===0?'lead':index===f.count-1?'rear':'coach'
  let routeMonitor:RouteMonitor|undefined
  const seoul=f.code.startsWith('K')
  const layout=handleLayout(f.code,f.number)
  let lever:Group|undefined
  let brakeLever:Group|undefined
  let selected=-1
  let disposed=false
  let collector:Group|undefined
  let lastTime:number|undefined
  let lastSpeed=0
  if(f.wire){
    const p=new CoachMesh(false)
    pantograph(p,f)
    collector=remember(p.build(materials.coatings,'current collector'))
  }
  for(let i=0;i<f.count;i++){
    const anchor=new Group()
    anchor.name=f.series+' / '+(i+1)
    const model=role(i)==='coach'?remember(middle.clone()):buildCoach(role(i))
    base.push(model)
    anchor.add(model)
    if((f.code==='Ko'||f.code==='K3')&&!distant){
      const bay=new CoachMesh(true)
      individualEndBay(bay,f,carSpace(f,role(i)!=='coach'),i)
      const fixtures=remember(bay.build(materials.coatings,f.series+' / end bay'))
      if(role(i)==='rear')fixtures.rotation.y=Math.PI
      anchor.add(fixtures)
    }
    if(f.code==='K5'&&!distant){
      const plates=new CoachMesh(false)
      woojinNumbers(plates,f,i)
      anchor.add(remember(plates.build(materials.coatings,'car number')))
    }
    if(collector&&(f.code==='K5'?lineFiveCollector(f.number,i):i%3===1&&i<f.count-1)){
      const p=collector.clone()
      if(f.code==='K5'&&f.number==='5001')p.rotation.y=Math.PI
      anchor.add(p)
    }
    cars.push(anchor)
  }
  function setInteriorCar(index:number) {
    if(distant||disposed||!Number.isFinite(index))return
    index=clamp(Math.trunc(index),0,cars.length-1)
    if(index===selected)return
    const type=role(index)
    let saloon=saloons.get(type)
    if(!saloon){
      saloon=buildCoach(type,true)
      if(type==='lead'&&!openEnd(f.code)){
        const makeLever=(brake:boolean)=>{
          const mesh=new CoachMesh()
          if(layout==='twin')rotaryHandle(mesh,brake)
          else masterHandle(mesh,seoul,f.code==='K2')
          const grip=remember(mesh.build(materials.coatings,brake?'brake controller':'master controller'))
          grip.position.copy(layout==='twin'?rotaryPosition(f,brake):masterPosition(f))
          if(layout==='twin')grip.rotation.y=handleAngle(layout,0,brake)
          return grip
        }
        lever=makeLever(false)
        saloon.add(lever)
        if(layout==='twin'){
          brakeLever=makeLever(true)
          saloon.add(brakeLever)
        }
        if(metroDesk(f.code))routeMonitor=new RouteMonitor(saloon,cabPosition(f).x,f.floor,-f.length/2,f.code==='K6',f.code==='K2')
      }
      saloons.set(type,saloon)
    }
    if(selected>=0) {
      cars[selected].remove(saloons.get(role(selected))!)
      cars[selected].add(base[selected])
    }
    cars[index].remove(base[index])
    cars[index].add(saloon)
    prints.setCar(index)
    // Seoul coach sheets include fixed livery marks and priority placards.
    materials.motion.w=code.startsWith('K')?0:(firstCard+index)%8
    selected=index
  }
  setInteriorCar(0)
  return {
    cars, length:f.length,width:f.width,height:f.height,floor:f.floor,doors:f.doors,
    // Standing at the last vestibule, just inside the doorway,
    // keeps the near straps and hanging cards at the scale of the real car.
    cab:cabPosition(f),passenger:new Vector3(-.038,f.floor+1.48,f.doors.at(-1)!+.055),
    setInteriorCar,
    setLamps(headlight,foglight){
      if(seoul)materials.headlamps.set(Number(headlight),Number(foglight))
    },
    setPower(mains,battery){
      materials.power.set(mains,battery)
      routeMonitor?.setPower(mains)
    },
    fixtures(car){
      const own=saloons.get(role(car)),nodes=cars[car].children.filter(node=>node!==own&&node!==base[car])
      return [base[car],...nodes].map(node=>({node:node as Group,turned:node.rotation.y!==0}))
    },
    refreshLanguage:prints.refreshLanguage,
    update(speed,notch,left,right,time,next,atStation,lineSpeed,doorSide,remaining,display,changeover,brakes){
      const l=clamp(left),r=clamp(right)
      materials.doors.set(l,r)
      const dt=clamp(time-(lastTime??time),0,.25)
      materials.bays.w=(materials.bays.w+speed*dt/3.6)%240
      const wind=dt>.0001?clamp((speed-lastSpeed)/(3.6*dt),-1.5,1.1):0
      materials.motion.x=time%3600
      materials.motion.y+=(wind*.084-materials.motion.y)*(1-Math.exp(-dt*3.9))
      materials.motion.z=clamp(speed/68)*.015
      lastSpeed=speed
      lastTime=time
      if(lever){
        if(brakeLever){
          lever.rotation.y=handleAngle(layout,notch)
          brakeLever.rotation.y=handleAngle(layout,notch,true)
        }else lever.rotation.x=seoul?handleAngle(layout,notch):-clamp(notch,-9,5)*.069
      }
      if(!distant)prints.update(speed,Math.round(notch),l,r,next,atStation,Math.round(lineSpeed??0),time,doorSide,remaining,display,changeover,brakes)
      if(selected===0&&display)routeMonitor?.update(code,display,next)
    },
    dispose(){
      if(disposed)return
      disposed=true
      for(const car of cars)car.removeFromParent()
      for(const buffer of geometry)buffer.dispose()
      geometry.clear()
      saloons.clear()
      base.length=0
      routeMonitor?.dispose()
      materials.dispose()
    }
  }
}
