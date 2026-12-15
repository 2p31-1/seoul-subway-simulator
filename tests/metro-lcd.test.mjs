import {test} from 'node:test'
import assert from 'node:assert/strict'
import {passenger} from '../src/train/lcd.ts'

function screen(code,calls,i,page,{side=1,near=true,stopped=false,ad=0}={}){
  const stack=[],left=[],right=[]
  let offset=0
  const p=new Proxy({
    save(){stack.push(offset)},
    restore(){offset=stack.pop()},
    translate(x){offset+=x},
    fillText(s,x){(x+offset<640?left:right).push(s)},
    createLinearGradient:()=>({addColorStop(){}})
  },{get:(obj,k)=>obj[k]??(()=>{})})
  passenger(p,code,calls,undefined,calls[i].name,calls.at(-1).name,side,stopped,near,page,i,0,ad)
  assert.equal(offset,0)
  assert.equal(stack.length,0)
  return {left,right}
}

test('Line 1 keeps destination, calls and transfers on the right, independent of ads',()=>{
  const calls=[
    {name:'노량진',en:'Noryangjin',code:'136'},
    {name:'용산',en:'Yongsan',code:'135',transfers:['Kc']},
    {name:'남영',en:'Namyeong',code:'134'},
    {name:'서울역',en:'Seoul Station',code:'133'}
  ]
  const run=screen('K1',calls,1,0,{near:false})
  assert.ok(run.right.includes('서울역행')&&run.right.includes('For Seoul Station'))
  assert.ok(!run.right.includes('용산'))
  const ko=screen('K1',calls,1,0,{side:-1})
  assert.deepEqual(ko.left,run.left)
  for(const s of ['용산','Yongsan','내리실 문은 왼쪽입니다','경의중앙선','135'])assert.ok(ko.right.includes(s))
  const en=screen('K1',calls,1,1,{side:-1,ad:1})
  assert.notDeepEqual(en.left,ko.left)
  assert.ok(en.right.includes('Doors open on the left')&&en.right.includes('Gyeongui–Jungang'))
})

test('Line 2 alternates station, door and transfer pages beside a continuous ad',()=>{
  const calls=[
    {name:'서초',en:'Seocho',code:'224'},
    {name:'교대',en:'Seoul Nat’l Univ. of Education',code:'223'},
    {name:'강남',en:'Gangnam',code:'222',transfers:['Kg']},
    {name:'역삼',en:'Yeoksam',code:'221'},
    {name:'선릉',en:'Seolleung',code:'220'}
  ]
  const [ko,en,door,transfer]=[0,1,2,3].map(page=>screen('K2',calls,2,page))
  for(const s of ['이번역','강남','Gangnam','선릉행','서초','역삼'])assert.ok(ko.left.includes(s))
  assert.ok(!ko.left.includes('선릉'))
  assert.ok(en.left.includes('This stop')&&en.left.includes('Seolleung'))
  assert.ok(door.left.includes('오른쪽')&&door.left.includes('Doors open on the right'))
  assert.ok(transfer.left.includes('신분당선')&&transfer.left.includes('Shinbundang'))
  for(const frame of [en,door,transfer])assert.deepEqual(frame.right,ko.right)
  assert.ok(!screen('K2',calls,2,2,{side:0}).left.includes('오른쪽'))
})

test('Line 2 uses the actual visit and direction at the 243 / 201 wrap and treats branches separately',()=>{
  const calls=[
    {name:'충정로',en:'Chungjeongno',code:'243'},
    {name:'시청',en:'City Hall',code:'201'},
    {name:'을지로입구',en:'Euljiro 1-ga',code:'202'},
    {name:'이대',en:'Ewha Womans Univ.',code:'241'},
    {name:'아현',en:'Ahyeon',code:'242'},
    {name:'충정로',en:'Chungjeongno',code:'243'}
  ]
  const start=screen('K2',calls,0,0).left,end=screen('K2',calls,5,0).left
  assert.ok(start.includes('내선순환')&&start.includes('시청')&&!start.includes('아현'))
  assert.ok(end.includes('아현')&&!end.includes('시청'))
  const outer=[calls[1],calls[0],calls[4],calls[3],calls[2],calls[1]]
  assert.ok(screen('K2',outer,1,1).left.includes('Outer Circle'))
  const branch=[{name:'용답',code:'211-1',en:'Yongdap'},{name:'성수',code:'211',en:'Seongsu'}]
  assert.ok(screen('K2S',branch,1,0).left.includes('성수행'))
  assert.ok(screen('K2S',branch,1,1,{near:false}).left.includes('Next stop'))
})

test('Line 3 and 4 alternate station, interchange and door notices on the left panel',()=>{
  const suseo=[{name:'수서',en:'Suseo',code:'349',transfers:['Kd','Ko']},{name:'가락시장',en:'Garak Market',code:'350'}]
  const dongjak=[{name:'동작',en:'Dongjak',code:'431',transfers:['K9']},{name:'이촌',en:'Ichon',code:'430'}]
  for(const [line,calls,phase,names] of [['K3',suseo,3,['수인분당선','GTX-A']],['K4',dongjak,1,['9호선','Line 9']]]){
    const station=screen(line,calls,0,0),transfer=screen(line,calls,0,phase)
    for(const s of [calls[0].name,calls[0].code,calls[0].en,calls[1].name+'행'])assert.ok(station.left.includes(s))
    for(const name of names)assert.ok(transfer.left.includes(name))
    assert.ok(screen(line,calls,0,2,{side:-1}).left.includes('왼쪽'))
    assert.deepEqual(station.right,transfer.right)
  }
})

test('Line 7 replaces its diagram with a door message while preserving the vertical strip',()=>{
  const calls=['수락산','마들','노원','중계','하계','공릉'].map((name,i)=>({
    name,en:name==='노원'?'Nowon':name,code:String(711+i),transfers:i===2?['K4']:[]
  }))
  const run=screen('K7',calls,2,0,{near:false}),approach=screen('K7',calls,2,0,{side:-1})
  assert.ok(run.left.includes('수락산')&&run.left.includes('공릉'))
  assert.ok(!approach.left.includes('수락산')&&!approach.left.includes('공릉'))
  for(const word of ['713','Nowon','마들','중계','하계','Doors are on your LEFT'])assert.ok(approach.left.includes(word))
  assert.ok(screen('K7',calls,2,2).left.includes('TRANSFER'))
})

test('Line 8 displays the actual destination and station with the pink strip',()=>{
  const calls=[{name:'천호',en:'Cheonho',code:'810',transfers:['K5']},{name:'암사',en:'Amsa',code:'809'}]
  const ko=screen('K8',calls,0,0),en=screen('K8',calls,0,1)
  assert.ok(ko.left.includes('암사 행')&&ko.left.includes('천호'))
  for(const word of ['To Amsa','Cheonho','DOOR','RIGHT','5'])assert.ok(en.left.includes(word))
})
