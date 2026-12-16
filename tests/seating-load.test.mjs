import {test} from 'node:test'
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {seatDensity,seatPlan,priorityPlan,occupiedSeats} from '../src/train/seated-load.ts'
import {seatKind} from '../src/train/saloon-profile.ts'

function take(next,n){
  return Array.from({length:n},()=>next())
}

test('ordinary riders start at the ends and then maximise the gap on each bank',()=>{
  for(const count of [3,6,7,8,15]){
    // Find successive snapshots with exactly one new rider each.
    const old=new Set()
    for(let step=0;step<=100;step++){
      const seats=take(seatPlan(2,step/100,count,1),count)
      for(const i of old)assert.ok(seats[i])
      const j=seats.findIndex((s,k)=>s&&!old.has(k))
      if(j<0)continue
      if(!old.size)assert.ok(j===0||j===count-1)
      else{
        const distance=i=>Math.min(...Array.from(old,k=>Math.abs(k-i)))
        assert.equal(distance(j),Math.max(...seats.map((_,k)=>distance(k))))
      }
      old.add(j)
    }
    assert.equal(old.size,count)
  }
})

test('end preference is distributed across both sides before middle places fill',()=>{
  const seats=take(seatPlan(1,.2,7,6),42)
  assert.ok(seats.some(Boolean))
  seats.forEach((person,i)=>{if(person)assert.ok(i%7===0||i%7===6)})
  assert.notDeepEqual(seats,take(seatPlan(2,.2,7,6),42))
})

test('seat capacity, sequence and LCD agree for six- and seven-seat rows and three-door cars',()=>{
  for(const [code,number,count,banks] of [
    ['K1','312025',7,6],['K2','2045',6,6],['K3','3001',6,6],['K5','5101',6,6],
    ['K7','7062',7,6],['K9','9017',7,6],['Ko','A017',7,4],['Ke','1001',6,6]
  ]){
    const spec={code,number},n=count*banks
    for(let car=0;car<6;car++){
      const full=take(seatPlan(car,1,count,banks,spec),n)
      const low=take(seatPlan(car,.29,count,banks,spec),n)
      assert.equal(full.filter(Boolean).length,n-2,code)
      assert.equal(low.filter(Boolean).length,occupiedSeats(car,.29,n,spec,count),code)
      for(let i=0;i<n;i++){
        const j=Math.floor(i/count),perSide=banks/2
        const mid=(j%perSide-(perSide-1)/2)*5
        assert.equal(!!full[i],seatKind(spec,j<perSide?-1:1,mid,i%count)==='regular')
        if(low[i])assert.deepEqual(low[i],full[i])
      }
    }
  }
})

test('Kg first car matches Metal outfits and empty places at 30% and 100% demand',()=>{
  const spec={code:'Kg',number:'D017'}
  const expected=readFileSync(new URL('./kg-seating.txt',import.meta.url),'utf8').trim().split(/\r?\n/)
  const plans=[.3,1].map(d=>{
    const regular=seatPlan(0,d,7,6,spec),mixed=priorityPlan(0,d,7,6,spec),end=priorityPlan(0,d,3,2)
    return Array.from({length:48},(_,i)=>{
      const person=regular(),senior=i<42?mixed():end()
      return person?(person.style+(i>=21?2:0)+i%7)%8:senior?8+senior.style%2:'-'
    }).join('')
  })
  assert.deepEqual(plans,expected)
})

test('Kg mirrors the priority pair on each long bank, except for the two pink places',()=>{
  const spec={code:'Kg',number:'D017'}
  const regular=take(seatPlan(0,1,7,6,spec),42)
  const priority=take(priorityPlan(0,1,7,6,spec),42)
  for(let i=0;i<42;i++){
    const side=i<21?-1:1,mid=(Math.floor(i/7)%3-1)*5
    const left=side<0?6-i%7:i%7
    const kind=left>=2?'regular':!mid&&!left?'maternity':'priority'
    assert.equal(seatKind(spec,side,mid,i%7),kind)
    assert.equal(!!regular[i],kind==='regular')
    if(priority[i])assert.equal(kind,'priority')
  }
  assert.equal(occupiedSeats(0,1,42,spec),30)
  assert.equal(priority.filter(Boolean).length,6)
  for(const plan of [seatPlan,priorityPlan]){
    const low=take(plan(0,.4,7,6,spec),42)
    const high=take(plan(0,.8,7,6,spec),42)
    assert.ok(low.some(Boolean))
    low.forEach((person,i)=>{if(person)assert.deepEqual(high[i],person)})
  }
})

test('visibility never relocates riders and the short priority banks have a separate plan',()=>{
  const next=seatPlan(0,1),normal=take(seatPlan(0,1),42)
  assert.equal(next(false),undefined)
  assert.deepEqual(take(next,41),normal.slice(1))
  assert.equal(next(),undefined)
  const priority=take(priorityPlan(0,1),12)
  assert.ok(priority.filter(Boolean).length>0&&priority.filter(Boolean).length<12)
  assert.deepEqual(priority,take(priorityPlan(0,1),12))
  assert.equal(take(priorityPlan(0,0),12).filter(Boolean).length,0)
})

test('service time interpolates through midnight and demand rises near busy interchanges',()=>{
  assert.equal(seatDensity(25.5),seatDensity(1.5))
  assert.equal(seatDensity(-.5),seatDensity(23.5))
  assert.ok(Math.abs(seatDensity(23.999)-seatDensity(0))<.001)
  assert.ok(seatDensity(8)>seatDensity(7.5)&&seatDensity(7.5)>seatDensity(7))
  assert.ok(seatDensity(18)>seatDensity(13)&&seatDensity(13)>seatDensity(23))
  assert.ok(seatDensity(12,'여의도',1)>seatDensity(12,'여의도'))
  assert.ok(seatDensity(12,'여의도')>seatDensity(12,'연천'))
  for(let t=0;t<=24;t+=.125){
    for(const place of ['연천','시청','양재','']){
      const d=seatDensity(t,place,3)
      assert.ok(d>=0&&d<=1)
    }
  }
})
