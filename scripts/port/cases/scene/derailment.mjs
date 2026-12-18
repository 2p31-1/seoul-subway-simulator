// derailment.ts: 사고 종류·속도·방향·시각마다 10량의 자세를 기록한다.
import {Object3D} from 'three'
import {derailCar} from '../../../../src/scene/derailment.ts'

const run=()=>{
  const input=[],output=[]
  for(const cause of ['overspeed','collision','buffer'])for(const side of [-1,1])for(const tunnel of [false,true])
    for(const [speed,limit,first,length] of [[110,65,0,19.5],[28,65,4,19.5],[71.3,40,9,17.7]])
      for(const elapsed of [0,.2,.731,1.4,2.2,3.6,10]){
        const incident={cause,side,speed,limit,position:200,elapsed,duration:3.6,car:first}
        const rail=[],cars=[]
        for(let i=0;i<10;i++){
          const car=new Object3D(),angle=i*length/165
          car.position.set(side*165*(1-Math.cos(angle)),11+i*.02,165*Math.sin(angle))
          car.rotation.set(.012,side*angle,-.03,'YXZ')
          rail.push([car.position.clone(),car.quaternion.clone()])
          derailCar(car,i,length,incident,tunnel,cars[i-1])
          cars.push(car)
        }
        input.push({...incident,tunnel,length,rail})
        output.push(cars.map(c=>[c.position,c.quaternion]))
      }
  return {input,output}
}
export default {sweep:run}
