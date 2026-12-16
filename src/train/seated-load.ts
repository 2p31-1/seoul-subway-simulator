import {random} from '../scene/geometry.ts'
import {seatKind} from './saloon-profile.ts'

type Stock={code:string,number:string}

// Game estimates, not measured ridership. Interpolate the hourly profile
// in service time, including services that run after 24:00.
const hourly=[
  .15,.09,.07,.07,.10,.20,.38,.66,.84,.65,.47,.43,
  .51,.48,.46,.49,.56,.70,.84,.75,.61,.51,.39,.26
]
const centres=new Set(('서울역 시청 종각 종로3가 종로5가 광화문 을지로입구 을지로3가 을지로4가 명동 충무로 동대문 동대문역사문화공원 '+
  '용산 여의도 여의나루 영등포 영등포구청 당산 신도림 구로 구로디지털단지 가산디지털단지 신촌 홍대입구 합정 공덕 디지털미디어시티 '+
  '왕십리 성수 건대입구 잠실 잠실새내 강남 역삼 선릉 삼성 삼성중앙 신논현 교대 고속터미널 사당 양재 수서 판교 수원 부평').split(' '))
const outer=new Set('연천 전곡 청산 소요산 도봉산 장암 신창 봉명 배방 온양온천 용문 지평 원덕 양평 대성리 청평 가평 강촌 백양리 굴봉산 김유정'.split(' '))
export function seatDensity(hour:number,name='',transferCount=0){
  const h=((hour%24)+24)%24,i=Math.floor(h)
  const base=hourly[i]+(hourly[(i+1)%24]-hourly[i])*(h-i)
  const area=centres.has(name)?.16:outer.has(name)?-.16:0
  const interchange=Math.min(3,Math.max(0,transferCount))*.057
  // A late-night connection should increase demand less than a peak transfer.
  return Math.min(.98,base+(area+interchange)*Math.min(1,base*1.7))
}

type Person={style:number,height:number}
type Layout={rank:number[],people:Person[],capacity:number}
const layouts=new Map<string,Layout>()

// Rank seats once per car. Start a new bank at either usable end. With
// every bank started, pick the place furthest from its nearest neighbour.
// Stable random tie breaks keep a rider in place when the load increases.
function layout(car:number,count:number,banks:number,spec?:Stock,priority=false){
  const key=[car,count,banks,spec?.code,spec?.number,priority].join('/')
  const old=layouts.get(key)
  if(old)return old
  const rng=random(341+car*169+(priority?5719:0))
  const people:Person[]=[],rank:number[]=[],distance:number[]=[],tie:number[]=[]
  const perSide=banks/2
  let capacity=0
  for(let bank=0;bank<banks;bank++){
    const side=bank<perSide?-1:1
    // seatKind uses only centre / fore / aft, as on the actual bench.
    const mid=(bank%perSide-(perSide-1)/2)*5
    const start=bank*count
    let first=-1,last=-1
    for(let k=0;k<count;k++){
      const index=start+k
      rank[index]=Infinity
      people[index]={style:Math.floor(8*rng()),height:.977+rng()*.055}
      tie[index]=rng()
      distance[index]=-1
      if(spec&&seatKind(spec,side,mid,k)!==(priority?'priority':'regular'))continue
      if(first<0)first=index
      last=index
      distance[index]=count
      capacity++
    }
    if(first>=0)distance[first]=distance[last]=count+1
  }
  for(let order=0;order<capacity;order++){
    let chosen=-1,best=-1
    for(let i=0;i<distance.length;i++){
      const score=distance[i]+tie[i]
      if(distance[i]>0&&score>best){best=score;chosen=i}
    }
    rank[chosen]=order
    const start=chosen-chosen%count
    for(let i=start;i<start+count;i++)distance[i]=Math.min(distance[i],Math.abs(chosen-i))
  }
  const result={rank,people,capacity}
  layouts.set(key,result)
  return result
}

function load(car:number,density:number,capacity:number){
  const d=Math.max(0,Math.min(1,density))
  // A consistent bias per coach, tapering at both empty and full load.
  const bias=Math.sin((car+1)*2.39)*.115
  return Math.round(capacity*(d+bias*4*d*(1-d)))
}

function iterator(car:number,density:number,plan:Layout){
  const n=load(car,density,plan.capacity)
  let i=0
  return (available=true)=>{
    const seat=i++
    if(available&&plan.rank[seat]<n)return plan.people[seat]
  }
}

// Iterate in side, door interval, then increasing local z order. Clipping
// or hiding one seat must not move the other riders, or alter the LCD.
export function seatPlan(car:number,density:number,count=7,banks=6,spec?:Stock){
  return iterator(car,density,layout(car,count,banks,spec))
}

// Without a stock profile the entire short bank is protected. On mixed
// long banks only the designated places contribute to priority capacity.
export function priorityPlan(car:number,density:number,count=3,banks=4,spec?:Stock){
  return iterator(car,density*.53,layout(car,count,banks,spec,true))
}

export function occupiedSeats(car:number,density:number,seats:number,spec?:Stock,count=seats%7===0?7:6){
  const capacity=spec?layout(car,count,seats/count,spec).capacity:seats
  return load(car,density,capacity)
}

// Use the same denominator and cutoffs for the station and coach displays.
// Reserved places and priority banks are outside the regular seating plan.
export function seatTier(car:number,density:number,count:number,banks:number,spec:Stock){
  const {capacity}=layout(car,count,banks,spec)
  const riders=load(car,density,capacity)
  return riders>capacity*.75?2:riders>capacity*.5?1:0
}
