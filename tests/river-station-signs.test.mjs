import test from 'node:test'
import assert from 'node:assert/strict'
import {FrontSide} from 'three'
import db from '../public/data/seoul.json' with {type:'json'}
import {Course} from '../src/course.ts'
import {departure,seoulNetwork} from '../src/seoul/network.ts'
import {signs} from '../src/scene/signs.ts'
import {signOperator} from '../src/scene/koreanSigns.ts'

const network=seoulNetwork(db)
function capture(t,line,code,dir){
  const {plan,tracks}=departure(db,line,dir>0?0:db[line].stops.length-1,dir)
  const c=new Course(plan.line,dir,tracks)
  const station=c.stations.find(s=>s.stop.code===code)
  const materials=new Map(),jobs=[]
  const kit={
    sign:(key,map)=>materials.set(key,{map}),
    material:key=>materials.get(key),
    remove:keys=>keys.forEach(key=>materials.delete(key))
  }
  const labels=signs(kit,c,station,network,jobs)
  const document={documentElement:{lang:'ko'},createElement(){
    const words=[]
    const context=new Proxy({
      words,createLinearGradient:()=>({addColorStop(){}}),
      fillText(value,x,y,width){
        assert.equal(typeof this.fillStyle,'string',String(value))
        words.push({value,x,y,width,font:this.font})
      }
    },{get:(target,prop)=>target[prop]??(()=>{})})
    return {getContext:()=>context}
  }}
  const before={Path2D:globalThis.Path2D,document:globalThis.document}
  try{
    Object.assign(globalThis,{Path2D:class{},document})
    jobs.forEach(draw=>draw())
  }finally{
    for(const [key,value] of Object.entries(before)){
      if(value===undefined)delete globalThis[key]
      else globalThis[key]=value
    }
  }
  t.after(()=>{labels.dispose();assert.equal(materials.size,0)})
  function read(id){
    const material=materials.get(id)
    assert.ok(material,'missing '+id)
    assert.equal(material.side,FrontSide)
    const {image}=material.map
    const {words}=image.getContext('2d')
    return {find:value=>words.find(w=>w.value===value),aspect:image.width/image.height,
      alpha:material.alphaTest,words:words.map(w=>w.value)}
  }
  return {labels,read,station,c}
}

for(const dir of [-1,1]){
  test('Jayang has a station number, two park names and different exits at each end '+dir,t=>{
    const {labels,read,c,station}=capture(t,'K7','728',dir)
    const col=read(labels.pole),back=read(labels.farPole)
    for(const expected of ['728','(뚝섬한강공원)','Jayang','(Ttukseom Hangang Park)','紫陽   チャヤン'])
      assert.ok(col.find(expected),expected)
    assert.ok(col.find('건대입구').x===back.find('청담').x)
    assert.match(col.find('Jayang').font,/Seoul/)
    assert.ok(read(labels.exterior).find('서울교통공사'))
    assert.ok(read(labels.exterior).alpha>0)
    assert.ok(read(labels.exit).find('자양3동'))
    assert.ok(read(labels.exit).find('4'))
    assert.ok(read(labels.farExit).find('뚝섬한강공원'))
    assert.ok(read(labels.farExit).find('2'))
    for(const [id,sense] of [[labels.header,1],[labels.farHeader,-1]]){
      const h=read(id)
      const next=c.stations[station.index+sense].stop
      assert.equal(Math.sign(h.find(next.name).x-384),c.doorSide(station))
      assert.ok(h.find(next.code))
      assert.ok(h.find('(뚝섬한강공원)'))
    }
  })
  test('Oksu upper and lower platforms use separate KRIC signs '+dir,t=>{
    const rail=capture(t,'Kc','K114',dir),metro=capture(t,'K3','335',dir)
    const lower=rail.read(rail.labels.pole),upper=metro.read(metro.labels.pole)
    assert.deepEqual(lower.words,['옥','수','Oksu','玉 水','KORAIL'])
    assert.match(lower.find('옥').font,/Korail/)
    assert.ok(upper.find('경의중앙')&&upper.find('갈아타는 곳'))
    assert.equal(upper.aspect,.5)
    assert.equal(rail.read(rail.labels.office).aspect,4)
    assert.ok(rail.read(rail.labels.yongsanTransfer).find('용산역에서'))
    assert.ok(metro.read(metro.labels.waiting).find('고객 대기실'))
    assert.ok(metro.read(metro.labels.daiso).find('다이소'))
    assert.ok(rail.read(rail.labels.daiso).find('다이소'))
    const wall=metro.read(metro.labels.name)
    assert.equal(wall.aspect,6)
    assert.ok(wall.alpha>0)
    assert.ok(wall.find('금  호')&&wall.find('압구정'))
    for(const {read,labels,c,station} of [rail,metro]){
      const exit=read(labels.exit)
      assert.ok(exit.find('나가는 곳')&&exit.find('갈아타는 곳'))
      assert.notEqual(labels.farPlatform,labels.platform)
      for(const [id,offset] of [[labels.header,1],[labels.farHeader,-1]]){
        const next=c.stations[station.index+offset].stop
        const header=read(id)
        assert.equal(Math.sign(header.find(next.code).x-384),c.doorSide(station))
        assert.ok(header.find(station.stop.code))
      }
    }
  })
}

for(const dir of [-1,1]){
  test('photographed wall signs preserve mounting proportions and station order '+dir,t=>{
    for(const [line,code,text,neighbour,framed] of [
      ['Ka','I120','(부평힘찬병원)','동수',true],
      ['Kg','D07','강   남','양재',true],
      ['Ko','X106','서울역','연신내',false],
      ['Kd','K245','수    원','고색',false]
    ]){
      const {labels,read}=capture(t,line,code,dir)
      const {width,height,edge}=labels.plaque
      const front=read(labels.name),back=read(labels.nameFor(true))
      assert.ok(Math.abs(width/height-front.aspect)<.001)
      assert.equal(edge!=null,framed)
      assert.equal(front.alpha>0,!framed)
      assert.equal(back.alpha>0,!framed)
      assert.ok(front.find(code)&&front.find(text))
      // The terminal's timetable stays on the right of both wall plates.
      const centre=line==='Ko'?662:labels.plaque.px/2
      assert.equal(Math.sign(front.find(neighbour).x-centre),Math.sign(centre-back.find(neighbour).x))
      if(line==='Ko')assert.ok(front.find('운정중앙 방면')&&front.find('2024.12.30'))
      if(line==='Kg')assert.ok(front.find('(서초구청)'))
      if(line==='Kd')assert.match(front.find(text).font,/Korail/)
    }
    // Line 2 at Gangnam keeps the round-ended board on the green strip.
    const {labels,read}=capture(t,'K2','222',dir)
    assert.equal(labels.plaque.bands[0][0],2.49)
    assert.ok(read(labels.name).find('222')&&read(labels.name).find('역삼'))
  })
  test('Guro branch, Geumjeong and Suwon lintels put badges on the photographed side '+dir,t=>{
    for(const [line,code,badgeSide] of [['K1','141',1],['K1S','141',-1],['K4','443',-1],['Kd','K245',-1]]){
      const {labels,read,c,station}=capture(t,line,code,dir)
      assert.notEqual(labels.header,labels.farHeader)
      for(const [id,delta] of [[labels.header,1],[labels.farHeader,-1]]){
        const {find}=read(id)
        const target=c.stations[station.index+delta].stop
        assert.equal(Math.sign(find(code).x-find(station.stop.name).x),badgeSide)
        assert.equal(Math.sign(find(target.code).x-find(target.name).x),badgeSide)
        assert.equal(Math.sign(find(target.code).x-384),c.doorSide(station))
      }
    }
  })
  test('Gangdong columns show both branches while the door strip follows the selected line '+dir,t=>{
    for(const [line,branch,other] of [['K5','길동','둔촌동'],['K5M','둔촌동','길동']]){
      const {labels,read}=capture(t,line,'548',dir)
      const near=read(labels.pole),far=read(labels.farPole)
      assert.equal(near.aspect,640/576)
      for(const col of [near,far]){
        assert.ok(col.find('548')&&col.find(branch)&&col.find(other))
        assert.equal(Math.sign(col.find(branch).x-320),Math.sign(320-col.find('천호').x))
      }
      assert.equal(Math.sign(near.find(branch).x-320),Math.sign(320-far.find(branch).x))
      assert.ok(read(labels.header).find(branch))
      assert.ok(!read(labels.header).find(other))
    }
  })
  test('lines 5–8 distinguish wedge, lightbox and bilingual column variants '+dir,t=>{
    for(const [line,code,name] of [
      ['K5','523','영등포구청'],['K5M','526','중앙보훈병원'],['K6','614','연신내'],
      ['K6','618','디지털미디어시티'],['K8','810','암사'],['K8','811','(풍납토성)']
    ]){
      const {labels,read}=capture(t,line,code,dir)
      for(const other of [false,true]){
        const panel=read(labels.nameFor(other))
        assert.ok(panel.alpha>0&&panel.find(code)&&panel.find(name))
      }
    }
    const terminal=capture(t,'K8','804',dir)
    const panel=terminal.read(terminal.labels.name)
    assert.equal(panel.aspect,2)
    assert.ok(panel.find('다산')&&panel.find('Byeollae'))
    for(const [line,code,label] of [['K6','628','(전쟁기념관)'],['K7','729','자양']]){
      const {labels,read}=capture(t,line,code,dir)
      const front=read(labels.pole),back=read(labels.farPole)
      assert.notEqual(labels.pole,labels.farPole)
      assert.equal(front.aspect,labels.column.width/labels.column.height)
      assert.ok(front.find(label)&&back.find(label))
      assert.ok(!front.find('뚝섬유원지'))
    }
  })
}

test('City Hall pilot stickers remain separate from the PSD trim and are limited to Line 2',t=>{
  const {labels,read}=capture(t,'K2','201',1)
  assert.ok(read(labels.cityGlass.name).alpha>0)
  assert.ok(read(labels.cityGlass.name).find('City Hall'))
  assert.ok(read(labels.cityGlass.gap).find('MIND THE GAP'))
  assert.ok(read(labels.pole).find('충정로'))
  assert.equal(capture(t,'K1','132',1).labels.cityGlass,undefined)
  assert.equal(capture(t,'K2','202',1).labels.cityGlass,undefined)
})

test('Jamsil guides the outer loop toward Konkuk, Seongsu, Wangsimni and City Hall',t=>{
  const {labels,read}=capture(t,'K2','216',-1)
  const outer=read(labels.platform)
  const xs=['외선순환','건대입구','성수','왕십리','시청'].map(name=>outer.find(name).x)
  assert.deepEqual(xs,[...xs].sort((a,b)=>a-b))
  assert.ok(!outer.find('잠실'))
  const inner=capture(t,'K2','216',1)
  assert.ok(inner.read(inner.labels.platform).find('내선순환'))
  assert.ok(inner.read(inner.labels.platform).find('삼성'))
})

test('operator labels change at Seoul Station and the western end of Line 7',t=>{
  for(const [line,code,outside,name] of [
    ['K1','133',false,'서울교통공사'],['K1S','133',true,'한국철도공사'],
    ['K7','750',false,'서울교통공사'],['K7','751',false,'인천교통공사'],
    ['K7','761',false,'인천교통공사']
  ])assert.equal(signOperator(network[line],code,outside).ko,name)
  const {labels,read}=capture(t,'K7','751',1)
  assert.ok(read(labels.operator).find('Incheon Transit Corporation'))
  assert.ok(read(labels.map).find('인천교통공사'))
})

for(const dir of [-1,1]){
  test('Hongik University distinguishes AREX wayfinding and the Korail capsule '+dir,t=>{
    const airport=capture(t,'Ke','A03',dir),rail=capture(t,'Kc','K314',dir)
    const portrait=airport.read(airport.labels.name),capsule=rail.read(rail.labels.name)
    assert.equal(portrait.aspect,.75)
    assert.ok(portrait.find(dir<0?'공덕':'디지털미디어시티'))
    assert.ok(airport.read(airport.labels.nameFor(true)).find(dir<0?'김포공항':'서울역'))
    assert.ok(airport.read(airport.labels.exit).find('경의중앙'))
    assert.ok(capsule.alpha>0&&capsule.find('K314')&&capsule.find('서강대')&&capsule.find('가좌'))
    assert.match(capsule.find('홍대입구').font,/Korail/)
    assert.notEqual(rail.labels.farHeader,rail.labels.header)
  })
  test('airport terminal fascia points at Terminal 1 and the surface signs retain newer stops '+dir,t=>{
    const {labels,read}=capture(t,'Ke','A11',dir)
    const front=read(labels.header),back=read(labels.farHeader)
    for(const plate of [front,back]){
      assert.ok(plate.find('A10')&&plate.find('A11')&&plate.find('인천공항 2터미널'))
      assert.ok(plate.find("Incheon Int'l Airport Terminal 1"))
      assert.equal(plate.words.filter(t=>/^A\d+$/.test(t)).length,2)
    }
    assert.equal(Math.sign(front.find('A10').x-384),Math.sign(384-back.find('A10').x))
    assert.ok(read(labels.platform).find('김포공항'))
    const unseo=capture(t,'Ke','A08',dir)
    assert.ok(unseo.read(unseo.labels.name).find('영종'))
    assert.ok(unseo.read(unseo.labels.name).alpha>0)
    const gyeyang=capture(t,'Ke','A06',dir)
    const strip=gyeyang.read(gyeyang.labels.header)
    for(const code of ['A05','A06','A07'])assert.ok(strip.find(code))
  })
}

test('Wangsimni plates, Jamsil and Samseong subtitles are local to their stations',t=>{
  for(const [line,code,subtitle] of [
    ['K2','208','(성동구청)'],['K2','216','(송파구청)'],['K2','221','(센터필드)'],
    ['K5','540','행당'],['Kd','K210','서울숲']
  ]){
    const {labels,read}=capture(t,line,code,1)
    const plate=read(labels.name)
    assert.ok(plate.find(code)&&plate.find(subtitle))
    if(line!=='K2')assert.ok(!plate.find('(성동구청)'))
  }
  const {labels,read}=capture(t,'K2','219',1)
  const column=read(labels.pole)
  assert.ok(column.find('종합운동장')&&column.find('선릉'))
  assert.ok(column.find('(World Trade Center Seoul)'))
})

test('wall diagrams retain Korean codes and show the two AREX services in fixed order',t=>{
  const sinbundang=capture(t,'Kg','D07',1)
  const {find}=sinbundang.read(sinbundang.labels.map)
  for(const code of ['D06','D07','D08'])assert.ok(find(code),code)
  let order
  for(const dir of [1,-1]){
    const {labels,read}=capture(t,'Ke','A03',dir)
    const map=read(labels.map)
    for(const value of ['일반열차','직통열차','KTX','인천1호선','김포골드라인','서해선','GMP','ICN'])
      assert.ok(map.find(value),value)
    const xs=['서울역','홍대입구','김포공항','계양','운서','1터미널','2터미널'].map(v=>map.find(v).x)
    assert.deepEqual(xs,[...xs].sort((a,b)=>a-b))
    if(order)assert.deepEqual(xs,order)
    order=xs
    assert.ok(!map.find('HK01'))
  }
})

test('folded station maps keep the selected Line 1 branch and close Line 2 at City Hall',t=>{
  for(const dir of [1,-1]){
    const ring=capture(t,'K2','208',dir)
    const loop=ring.read(ring.labels.map)
    assert.equal(loop.words.filter(s=>s==='201').length,1)
    const across=['202','243'].map(code=>loop.find(code)).find(stop=>stop.x===loop.find('201').x)
    assert.ok(across&&across.y>loop.find('201').y)
    for(const [line,south,other] of [['K1','142','P142'],['K1S','P142','142']]){
      const {labels,read,c}=capture(t,line,'141',dir)
      const map=read(labels.map)
      assert.ok(map.find(south)&&!map.find(other))
      assert.equal(new Set(c.stations.map(st=>map.find(st.stop.code).y)).size,2)
    }
  }
})
