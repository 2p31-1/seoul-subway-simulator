// train-contact.ts: 두 편성의 상대 자세를 난수로 바꾸며 닿은 차량과 방향을 기록한다.
import {BoxGeometry,Group,Mesh,MeshBasicMaterial,Scene} from 'three'
import {trainContact} from '../../../../src/scene/train-contact.ts'
import {random} from '../../../../src/scene/geometry.ts'

function coach(length,width,height){
  const car=new Group()
  car.add(new Mesh(new BoxGeometry(width,height,length).translate(0,height/2,0),new MeshBasicMaterial()))
  return car
}
const run=()=>{
  const r=random(719),input=[],output=[]
  for(let n=0;n<4000;n++){
    const scene=new Scene(),lengths=[20,24.5]
    const cars=[coach(20,3.1,3.8),coach(20,3.1,3.8)],others=lengths.map(l=>coach(l,3,3.9))
    cars.concat(others).forEach((car,i)=>{
      const p=[(r()-.5)*9,(r()-.5)*(n%5?.4:7),(i%2)*20+(r()-.5)*22,(r()-.5)*.08,(r()-.5)*(n%3?.3:7),(r()-.5)*.1]
      car.position.set(p[0],p[1],p[2]);car.rotation.set(p[3],p[4],p[5],'YXZ')
      scene.add(car)
    })
    const hidden=n%7===0;if(hidden)others[0].visible=false
    scene.updateMatrixWorld()
    const player={cars,length:20,width:3.1,height:3.8}
    const far=n%2===1
    const hit=far?trainContact(player,undefined,{activeTrains:[{cars:others,lengths}]}):trainContact(player,{cars:others})
    const box=c=>c.children[0].geometry.boundingBox??(c.children[0].geometry.computeBoundingBox(),c.children[0].geometry.boundingBox)
    input.push({far,cars:cars.concat(others).map(c=>({visible:c.visible,world:c.matrixWorld,min:box(c).min,max:box(c).max}))})
    output.push(hit?[hit.car,hit.side]:null)
  }
  return {input,output}
}
// 차체로 보는 크기의 문턱과, 차체보다 넓거나 높은 부품.
const shells=()=>{
  const input=[],output=[],lengths=[20,24.5]
  const sizes=[.62,.648,.652,.7,1].flatMap(part=>[[3,3.9],[1.49,3.9],[1.51,3.9],[3,1.49],[3,1.51],[3.9,4.4]].map(([w,h])=>[part,w,h]))
  for(const far of [false,true])for(const [part,width,height] of sizes)for(let x=.4;x<3.6;x+=.077)for(const y of [0,3.6]){
    const scene=new Scene(),cars=[coach(20,3.1,3.8),coach(20,3.1,3.8)],others=lengths.map(l=>coach((far?l:20)*part,width,height))
    cars.concat(others).forEach((car,i)=>{car.position.set(i>1?x*(i%2?1:-1):0,i>1?y:0,i%2*20.4);scene.add(car)})
    scene.updateMatrixWorld()
    const player={cars,length:20,width:3.1,height:3.8}
    const hit=far?trainContact(player,undefined,{activeTrains:[{cars:others,lengths}]}):trainContact(player,{cars:others})
    const box=c=>{const g=c.children[0].geometry;if(!g.boundingBox)g.computeBoundingBox();return g.boundingBox}
    input.push({far,cars:cars.concat(others).map(c=>({visible:true,world:c.matrixWorld,min:box(c).min,max:box(c).max}))})
    output.push(hit?[hit.car,hit.side]:null)
  }
  const hits=output.filter(Boolean).length
  if(hits<500||hits>output.length-500)throw Error('한쪽으로 치우친 사례 '+hits+'/'+output.length)
  return {input,output}
}
export default {pairs:run,shells}
