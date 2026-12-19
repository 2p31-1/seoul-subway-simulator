// 객실 화면. 모든 계통에서 역, 쪽, 문 방향, 접근 상태를 섞어 고른다.
import {transfers} from '../fixture.mjs'
import {passenger,passengerPage,korailLed,gangwayBoard,gangwayLed,campaign} from '../../../src/train/lcd.ts'
import {random} from '../../../src/scene/geometry.ts'

const services=['','일반','급행','특급','서울 급행','직통','일반·급행선'],vehicles=['','2045','214','519','245','UL07']
export default async({draw,give})=>{
  const net=await transfers(),lines=[]
  for(const [code,l] of Object.entries(net))lines.push({code,color:l.color,stops:l.stops.map(({name,en,code,d,transfers})=>({name,en,code,d,transfers}))})
  give('network',lines)
  const rng=random(20261219),pick=n=>Math.floor(rng()*n),one=list=>list[pick(list.length)]
  for(let i=0;i<8;i++)draw('campaign.'+i,640,360,(p,w,h)=>campaign(p,i,w,h),{variant:i})
  for(const [code,line] of Object.entries(net)){
    const all=line.stops
    for(let n=0;n<48;n++){
      const back=rng()<.5,from=rng()<.6?0:pick(all.length-1),to=rng()<.6?all.length:Math.min(all.length,from+2+pick(all.length))
      const stops=all.slice(from,to);if(back)stops.reverse()
      const i=rng()<.05?-1:pick(stops.length),next=stops[i]?.name??'',destination=stops.at(-1).name
      const v={code,from,to,back,next,destination,side:pick(3)-1,stopped:rng()<.4,near:rng()<.4,page:pick(24),i,
        now:rng()<.8?pick(90000):undefined,ad:rng()<.6?pick(5):undefined,car:rng()<.7?String(1+pick(10)):'',opened:pick(3)-1,
        vehicle:one(vehicles),service:one(services),speed:pick(110)+rng(),remaining:rng()<.8?pick(1500):Infinity,
        network:rng()<.9}
      draw('view.'+code+'.'+n,1280,360,p=>passenger(p,code,stops,v.network?net:undefined,next,destination,v.side,v.stopped,v.near,
        v.page,i,v.now,v.ad,v.car,v.opened,v.vehicle,v.service,v.speed,v.remaining),v)
    }
  }
  // 환승역마다 양방향으로 환승 쪽을 모두 본다.
  for(const [code,line] of Object.entries(net))for(const back of [false,true]){
    const stops=line.stops.slice();if(back)stops.reverse()
    stops.forEach((s,i)=>{if(s.transfers?.length)for(const [page,stopped] of [[2,false],[4,false],[5,false],[6,false],[7,false],[4,true],[6,true]]){
      const v={code,from:0,to:stops.length,back,next:s.name,destination:stops.at(-1).name,side:0,stopped,near:false,page,i,
        now:page%2||stopped?30000:undefined,car:String(1+i%6),opened:0,vehicle:'',service:'일반',speed:40,remaining:700,network:true,ad:undefined}
      draw('view.'+code+'.t'+back+i+'.'+page+stopped,1280,360,p=>passenger(p,code,stops,net,v.next,v.destination,0,stopped,false,page,i,v.now,undefined,v.car,0,'','일반',40,700),v)
    }})
  }
  give('pages',Object.keys(net).flatMap(code=>Array.from({length:60},()=>{
    const t=rng()*200-5,arriving=rng()<.5
    return [code,t,arriving,passengerPage(code,t,arriving)]
  })))
  give('led',Object.keys(net).flatMap(code=>vehicles.map(v=>[code,v,gangwayLed(code,v)])))
  for(let n=0;n<60;n++){
    const line=one(Object.values(net)),s=one(line.stops),v={code:line.code,next:rng()<.9?s.name:'',en:rng()<.9?s.en:'',side:pick(3)-1,
      arriving:rng()<.5,english:rng()<.5,page:pick(8),destination:line.stops.at(-1).name}
    draw('korail.'+n,1024,172,(p,w,h)=>korailLed(p,w,h,v.next,v.en,v.arriving,v.side,v.page,v.destination),v)
    draw('gangway.'+n,640,80,p=>gangwayBoard(p,v.code,v.next,v.en,v.side,v.arriving,v.english),v)
  }
}
