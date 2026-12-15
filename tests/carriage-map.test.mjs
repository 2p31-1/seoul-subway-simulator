import assert from 'node:assert/strict'
import test from 'node:test'
import {readFileSync} from 'node:fs'
import {gunzipSync} from 'node:zlib'
import db from '../public/data/seoul.json' with {type:'json'}
import {seoulNetwork,boardable} from '../src/seoul/network.ts'
import {getTrainSpec} from '../src/train/fleet.ts'
import {atlasHeight,expressSamples,printedRoutes,stripMap,stripHeight} from '../src/train/carriage-map.ts'
import {interchange,stripPositions} from '../src/train/carriage-diagram.ts'
import {airportPlacard,placard,printing,screen} from '../src/train/printing.ts'

const net=seoulNetwork(db)
const strip=key=>printedRoutes(key,net[key].stops,net)
const ends=row=>[row[0].name,row.at(-1).name]
const links=(key,name)=>strip(key).main.find(s=>s.name===name).transfers

test('the physical strip includes the complete service in either direction, independent of the booked stops',()=>{
  for(const [key,line] of Object.entries(net)){
    const model=strip(key)
    const all=[...model.main,...model.branches.flat()]
    for(const stop of line.stops){
      const dot=all.find(s=>s.code===stop.code)
      assert.equal(dot?.name,stop.name,key+' '+stop.code)
      assert.equal(new Set(dot.transfers).size,dot.transfers.length)
      assert.equal(dot.transfers.includes(key.slice(0,2)),false)
    }
    assert.equal(model.main.length>1,true)
  }
  assert.deepEqual(printedRoutes('K2',[net.K2.stops[15],net.K2.stops[14]],net),strip('K2'))
  assert.deepEqual(strip('K9'),strip('K9X'))
  assert.deepEqual(strip('K1').branches.map(ends),[['구로','신창'],['병점','서동탄'],['금천구청','광명']])
  assert.deepEqual(strip('K2S').branches.map(ends),[['성수','신설동'],['신도림','까치산']])
  assert.deepEqual(strip('K5M').branches.map(ends),[['강동','마천']])
  assert.deepEqual(strip('KcN').branches.map(ends),[['가좌','서울역']])
  assert.deepEqual(ends(strip('KcD').main),['도라산','지평'])
  assert.deepEqual(strip('KfG').branches.map(ends),[['상봉','광운대']])
  assert.deepEqual(ends(strip('Ko').main),['운정중앙','서울역'])
  assert.deepEqual(ends(strip('KoS').main),['수서','동탄'])
})

test('transfers reconcile the two Isu labels without connecting unrelated Yangpyeong or Sinchon stations',()=>{
  assert.deepEqual(links('K7','이수'),['K4'])
  assert.deepEqual(links('K4','총신대입구'),['K7'])
  assert.deepEqual(links('K2','신촌'),[])
  assert.deepEqual(links('K5','양평'),[])
  assert.deepEqual(links('Kc','양평'),[])
  assert.deepEqual(links('Kc','옥수'),['K3'])
  assert.deepEqual(links('K1','용산'),['Kc'])
  assert.deepEqual(links('K9X','김포공항'),['K5','Ke','Ki','Km'])
})

test('the long KORAIL diagram locates every network station and keeps distinct stations apart',()=>{
  const routes=Object.values(net).filter(l=>l.code!=='K9X'&&l.code!=='Kp')
  const positions=stripPositions(routes)
  const ids=routes.flatMap(l=>l.stops.map(s=>interchange(l.code,s.name)))
  assert.deepEqual(new Set(positions.keys()),new Set(ids))
  const seen=[]
  for(const [id,[x,y]] of positions){
    assert.ok(x>=3&&x<=1257&&y>=3&&y<=317,id)
    for(const [other,u,v] of seen){
      if(Math.abs(x-u)<4.6&&Math.abs(y-v)<4.6)assert.ok(Math.hypot(x-u,y-v)>4.6,id+' / '+other)
    }
    seen.push([id,x,y])
  }
})

test('Line 1 express examples match actual weekday calls on the corresponding section',()=>{
  const service=JSON.parse(gunzipSync(readFileSync(new URL('../public/data/service/K1-0.bin',import.meta.url))))
  for(const [number,label,,names] of expressSamples){
    const [,type,key,,calls]=service.find(([num])=>num===number)
    assert.match(type,/급행/)
    assert.equal(label==='서울 급행',type==='서울 급행')
    const row=calls.filter(([,arrival],i)=>!i||arrival>0).map(([i])=>net[key].stops[i].name)
    const displayed=names.split(' ')
    assert.deepEqual(row.slice(row.indexOf(displayed[0]),row.indexOf(displayed.at(-1))+1),displayed)
  }
})

function trace(){
  const words=[],dots=[],arrows=[]
  const c=new Proxy({
    fillText(value){words.push(value)},
    lineTo(x,y){if(y===40&&(x===19||x===621))arrows.push(x)},
    arc(x,y,r){dots.push({x,y,r,color:this.fillStyle})},
    createLinearGradient(){return {addColorStop(){}}},
    measureText(){return {width:25}}
  },{get:(obj,k)=>obj[k]??(()=>{})})
  return {c,words,dots,arrows}
}

test('strip prints each service, including the compact 6 loop and every Line 9 express marker',()=>{
  for(const [key,line] of Object.entries(net)){
    const {c,words,dots}=trace()
    stripMap(c,key,line.stops,net)
    for(const {code,name} of line.stops){
      assert.ok(words.includes(name),key+' '+name)
      assert.ok(words.includes(code),key+' '+code)
    }
    assert.ok(dots.every(d=>d.x-d.r>=0&&d.x+d.r<=2048&&d.y-d.r>=0&&d.y+d.r<=stripHeight),key)
    if(key==='K9'||key==='K9X')assert.equal(dots.filter(d=>d.color==='#d8473a'&&d.r===6).length,
      line.stops.filter(s=>boardable('K9X',s.name)).length)
  }
})

test('Seoul printed notices stay localized and the 7119-style plate follows the selected car',()=>{
  const previous=globalThis.document
  try{
    for(const key of ['K1','K2','K5','K7','Kc','Ke']){
      const {c,words}=trace()
      globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>c})}
      const stops=net[key].stops
      const render=printing(getTrainSpec(key),stops.at(-1).name,'1234',stops,{network:net},key)
      assert.ok(words.includes('수도권 전철 노선도'))
      assert.ok(words.includes('교통약자석'))
      assert.ok(words.includes('비상통화장치'))
      assert.ok(words.includes('임산부 배려석'))
      assert.ok(!words.some(s=>/ご注意|^優先席$|乗 務 員 室|ドアにご注意|非常通報器/.test(s)))
      if(key==='Ke'){
        assert.ok(words.includes('열차 내 객실정보 안내'))
        assert.ok(words.includes('8호차'))
        assert.ok(words.includes('CCTV 설치안내')&&words.includes('제어기 배전반'))
        render.setCar(0);render.setCar(5)
        assert.ok(words.includes('2823')&&words.includes('2123'))
      }
      if(key==='K7'){
        render.setCar(0);render.setCar(1);render.setCar(7)
        assert.ok(words.includes('7062호')&&words.includes('7762호')&&words.includes('7162호'))
      }
      if(key==='K1'){
        render.setCar(0);render.setCar(5);render.setCar(9)
        assert.ok(words.includes('312025')&&words.includes('312525')&&words.includes('312925'))
      }
      render.atlas.dispose();render.display.dispose()
    }
  }finally{
    if(previous===undefined)delete globalThis.document
    else globalThis.document=previous
  }
})

test('gangway LED refreshes its platform arrows and English page independently of the cab speed',()=>{
  const previous=globalThis.document
  try{
    const {c,words,arrows}=trace(),stops=net.K3.stops,station=stops.find(s=>s.name==='옥수')
    globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>c})}
    const render=printing(getTrainSpec('K3'),'오금','387',stops,{network:net},'K3')
    words.length=arrows.length=0
    render.update(0,0,1,0,station.name,true,80,1,0,0)
    assert.ok(words.includes(station.name))
    assert.deepEqual(arrows,[19])
    words.length=arrows.length=0
    render.update(0,0,0,1,station.name,true,80,4.2,1,0)
    assert.ok(words.includes(station.en))
    assert.deepEqual(arrows,[621])
    render.atlas.dispose();render.display.dispose()
  }finally{
    if(previous===undefined)delete globalThis.document
    else globalThis.document=previous
  }
})

test('Line 9 identifies each door on the selected car without repainting the static sheet on every frame',()=>{
  const previous=globalThis.document
  try{
    const {c,words}=trace(),stops=net.K9.stops
    globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>c})}
    const render=printing(getTrainSpec('K9'),'중앙보훈병원','947',stops,{network:net},'K9')
    render.setCar(0)
    const version=render.atlas.version
    assert.equal(words.filter(w=>w==='번 출입문입니다.').length,8)
    render.setCar(0)
    render.update(0,0,1,0,'개화',true,80,9,0,0)
    assert.equal(render.atlas.version,version)
    words.length=0
    render.setCar(5)
    assert.equal(render.atlas.version,version+1)
    assert.deepEqual(words.flatMap((w,i)=>w==='이 위치는'?[[words[i+1],words[i+3]]]:[]),
      Array.from({length:8},(_,i)=>['9517',String(i+1)]))
    render.atlas.dispose();render.display.dispose()
  }finally{
    if(previous===undefined)delete globalThis.document
    else globalThis.document=previous
  }
})

test('car plates follow 245 and 258 from both ends and keep all four digits on trains 316 and 458',()=>{
  const previous=globalThis.document
  try{
    for(const [key,ids] of [['K2D',['2045','2145','2245','2345','2445','2545']],['K2S',['2058','2158','2258','2358']],
      ['K3',['3016','3116','3216']],['K4',['4058','4158','4258']]]){
      for(const back of key.startsWith('K2')?[false,true]:[false]){
        const {c,words}=trace(),stops=net[key].stops,calls=back?stops.toReversed():stops
        globalThis.document={documentElement:{lang:'ko'},createElement:()=>({getContext:()=>c})}
        const render=printing(getTrainSpec(key),calls.at(-1).name,'2134',stops,{calls,network:net},key)
        for(const [i,id] of (back?ids.toReversed():ids).entries()){
          words.length=0
          render.setCar(i)
          assert.ok(words.includes(id),key+' '+id)
        }
        render.atlas.dispose();render.display.dispose()
      }
    }
  }finally{
    if(previous===undefined)delete globalThis.document
    else globalThis.document=previous
  }
})

test('door strip, prohibition discs and the dynamic car plate avoid bleed into neighbouring UVs',()=>{
  const overlap=([x,y,w,h],[a,b,c,d])=>x<a+c&&x+w>a&&y<b+d&&y+h>b
  assert.equal(placard.strip[1]*atlasHeight,3330)
  for(const key of ['ad1','map','ad3','doornote','maternity','maternityFloor','lean','korail','accessBar','metroStrip'])
    assert.equal(overlap(placard.strip,placard[key]),false,key)
  for(const key of ['maternity','maternityFloor','lean','korail','accessBar','metroStrip']){
    for(const [other,rect] of Object.entries(placard)){
      if(key==='metroStrip'&&other.startsWith('door9_'))continue
      if(key!==other)assert.equal(overlap(placard[key],rect),false,key+' / '+other)
    }
  }
  assert.equal(overlap(placard.airportChart,placard.airportMap),false)
  const doors=Object.fromEntries(Object.entries(placard).filter(([key])=>key.startsWith('door9_')))
  assert.equal(Object.keys(doors).length,8)
  for(const sheet of [airportPlacard,doors])for(const [key,rect] of Object.entries(sheet)){
    const [x,y,w,h]=rect,[a,b,c,d]=placard.metroStrip
    assert.ok(x>=a&&y>=b&&x+w<=a+c&&y+h<=b+d,key)
    for(const [other,b] of Object.entries(sheet))
      if(key!==other)assert.equal(overlap(rect,b),false,key+' / '+other)
  }
  for(const key of ['car','carLabel','travel','dial0','speedReadout'])assert.equal(overlap(screen.hotline,screen[key]),false,key)
})
