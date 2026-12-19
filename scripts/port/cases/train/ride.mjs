// 세계는 승객이 탄 편성의 부품마다 그림자를 켠다(world.ts의 buildTrain, passengerChoice, switchTo).
import {makeTrain} from '../../../../src/train/index.ts'
import {look,stop} from './index.mjs'
const light=car=>car.traverse(o=>{if(o.isMesh){o.castShadow=!o.material.transparent;o.receiveShadow=true}})
const cases={}
// 마지막 값은 좌석을 골라 옮겼는지, 시점만 바꿔 옮겼는지다.
for(const [code,first,...moves] of [['K2',0,[3,true]],['K3',0,[4,false],[5,true],[9,true],[0,true]],['K3',4,[0,false],[0,true]],['Kl',0,[1,true]],['Kb',1,[0,true]]])
  cases[[code,first,...moves.flat()].join(' ')]=()=>{
    const train=makeTrain(code,'다','1234',[stop('가','10'),stop('다','12')],{})
    train.setInteriorCar(first)
    train.cars.forEach(light)
    const seen=[look(train).cars]
    for(const [car,choose] of moves){
      train.setInteriorCar(car)
      if(choose)light(train.cars[car])
      seen.push(look(train).cars)
    }
    return {input:{code,first,steps:moves.map(([car,choose])=>({car,choose}))},output:seen}
  }
export default cases
