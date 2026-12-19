// 차량 인쇄물과 운전실·객실 화면. 편성마다 한 벌을 만들고 화면을 여러 번 갱신한다.
import {transfers} from '../fixture.mjs'
import {getTrainSpec} from '../../../src/train/fleet.ts'
import {airportPlacard,placard,printing,screen} from '../../../src/train/printing.ts'
import {BrakeBlend} from '../../../src/seoul/brake-blend.ts'
import {random} from '../../../src/scene/geometry.ts'

// 편성 번호에 따라 인쇄물이 달라지는 차량.
const numbers={K1:['312025','311047','5111','312014'],K2:['2045','2545','2017','214'],K5:['5101','5001'],Ke:['2823'],K9:['9017','9523']}
export default async({capture,give})=>{
  const net=await transfers(),lines=[],sets=[]
  for(const [code,l] of Object.entries(net))lines.push({code,color:l.color,
    stops:l.stops.map(({name,en,code,d,x,y,transfers})=>({name,en,code,d,x,y,transfers}))})
  give('network',lines);give('placard',{placard,airportPlacard,screen})
  const rng=random(815),pick=n=>Math.floor(rng()*n),one=list=>list[pick(list.length)]
  for(const [code,line] of Object.entries(net))for(const number of numbers[code]??[undefined])for(const low of [false,true]){
    const spec=number?{...getTrainSpec(code,number),number}:getTrainSpec(code)
    const back=rng()<.5,stops=line.stops.slice();if(back)stops.reverse()
    const to=rng()<.5?stops.length:Math.ceil(stops.length*.7),calls=rng()<.2?undefined:stops.slice(0,to)
    const v={code,spec,back,to:calls?to:0,destination:(calls??stops).at(-1).name,service:one([spec.number,'K1913','A2075','3021','S4012','일반']),
      type:one([undefined,'급행','일반','특급']),low,clock:rng()<.5?pick(90000):undefined,steps:[]}
    const name='set.'+sets.length
    capture(name,()=>{
      const p=printing(spec,v.destination,v.service,stops,{network:net,calls,type:v.type,lowDetail:low,clock:v.clock===undefined?undefined:()=>v.clock},code)
      const brakes=new BrakeBlend(spec)
      let time=0
      const start=p.display.image.getContext('2d').recorder?.log.length
      for(let n=0;n<(low?1:7);n++){
        if(n%3===1){const car=pick(spec.count);p.setCar(car);v.steps.push({car})}
        time+=pick(9)+rng()
        const open=rng()<.4?rng():0,i=pick(stops.length),u={speed:pick(100)+rng()*.9,notch:pick(15)-9,left:rng()<.5?open:0,right:rng()<.5?open:0,
          next:stops[i].name,atStation:rng()<.3,limit:one([0,45,80,100]),time,side:pick(3)-1,remaining:one([Infinity,900,200,12]),brakes:rng()<.6,
          dispatch:rng()<.6?{stations:[],position:0,dir:1,others:[],calls:[],number:'K777',now:pick(90000),ato:rng()<.5,stopped:false,
            ...(rng()<.5?{callIndex:pick((calls??stops).length)}:{})}:undefined,
          force:[rng(),pick(90),rng()<.2,rng()<.9]}
        for(let k=0;k<5;k++)brakes.update(.4,...u.force)
        p.update(u.speed,u.notch,u.left,u.right,u.next,u.atStation,u.limit,u.time,u.side,u.remaining,u.dispatch,undefined,u.brakes?brakes:undefined)
        v.steps.push(u)
      }
    })
    sets.push(v)
  }
  give('sets',sets)
}
