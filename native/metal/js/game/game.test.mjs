// node --test native/metal/js/game/*.test.mjs
// The desk, view and menu checks of scripts/seoul/check-*.mjs on the native
// bundle. tests/*.test.mjs already cover the web modules on their own.
import {test} from 'node:test'
import assert from 'node:assert/strict'
import {launch} from './harness.mjs'

const night={light:'night',muted:true}
const distance=(a,b)=>Math.hypot(...a.map((v,i)=>v-b[i]))
const clean=app=>assert.deepEqual(app.log,[])

for(const vehicle of ['312025','311047'])test('운전대 조작, 역전기, 길게 누르기, 자동문 '+vehicle,async()=>{
  const app=await launch({query:'?route=K1&station=용산&vehicle='+vehicle,prefs:night})
  await app.start()
  const twin=vehicle==='311047',{sim,world}=app
  const notch=n=>assert.equal(sim.notch,n)
  assert.equal(app.$('#game').dataset.dynamics,'wasm')
  assert.equal(app.text('#handle-layout'),twin?'투핸들':'원핸들')
  await app.key('F3');await app.run(1.1)
  assert.match(app.text('#fps'),/^\d+ FPS$/)
  assert.ok(app.visible('#fps'))
  await app.key('F3')
  assert.ok(!app.visible('#fps'))
  await app.key('KeyU');await app.key('KeyO')
  assert.ok(!sim.headlight&&sim.foglight)
  await app.click('[data-act=headlight]');await app.click('[data-act=foglight]')
  assert.ok(sim.headlight&&!sim.foglight)
  for(const [code,direction] of [['ArrowDown',0],['ArrowDown',-1],['ArrowUp',0],['ArrowUp',1],
    ['BracketRight',-1],['Backslash',0],['BracketLeft',1]]){
    await app.key(code)
    assert.equal(sim.reverser,direction)
  }
  await app.hold('ArrowLeft',()=>world.rot.x>.45)
  await app.key('ArrowDown',1)
  assert.ok(world.rot.y<0&&sim.reverser===1)
  await app.key('KeyR')
  await app.hold('PageUp',()=>world.offset<-.2)
  await app.hold('PageDown',()=>world.offset>.08)
  app.game.wheel(650,350,0,2200);await app.step(16)
  assert.ok(world.camera.fov>=110)
  await app.key('KeyR');await app.step(16)
  assert.equal(world.camera.fov,68)
  assert.equal(world.offset,0)
  app.game.pointer('pointerdown',650,350,1)
  for(let x=670;x<=750;x+=20)app.game.pointer('pointermove',x,350,1)
  app.game.pointer('pointerup',750,350)
  assert.ok(Math.abs(world.rot.x-100*.38*.00435)<1e-9)

  await app.key('KeyX')
  assert.ok(sim.autoDoors)
  await app.key('KeyS');notch(-1)
  await app.run(8,()=>sim.phase==='closing');notch(-1)
  await app.key('KeyN')
  await app.run(5,()=>sim.buzzer>0)
  // Power pressed before the buzzer ends is never queued.
  await app.hold('KeyW',()=>sim.tractionReady)
  await app.run(.4);notch(0)
  app.game.key('KeyW',true)
  await app.hold('KeyZ',()=>sim.notch===5)
  app.game.key('KeyW',false)
  await app.key('KeyA');notch(4)
  await app.hold('KeyA',()=>sim.notch===0)
  await app.key('KeyQ');notch(twin?0:-1)
  await app.key('KeyN')
  await app.hold('Period',()=>sim.notch===-8)
  await app.run(.5)
  await app.key('KeyZ');notch(twin?-8:-7)
  await app.hold('Comma',()=>sim.notch===0)
  app.game.key('KeyW',true);app.game.blur()
  await app.run(.5);notch(1)
  app.game.key('KeyW',false)
  await app.key('KeyN')
  // The large buttons repeat with the same timing.
  app.game.press('[data-act=brake]','pointerdown')
  await app.run(.2);notch(-1)
  await app.run(.3);notch(-3)
  app.game.press('[data-act=brake]','pointerup')
  app.game.click('[data-act=brake]');notch(-3)
  app.game.click('[data-act=brake]',0);notch(-4)
  await app.key('Slash');notch(-9)

  sim.position=sim.target.d-.53;sim.speed=.15;sim.step(.5)
  const {position}=sim
  await app.run(5,()=>sim.phase==='open');notch(-9)
  await app.run(20,()=>sim.phase==='closed'&&!sim.buzzer);notch(-9)
  assert.equal(sim.position,position)
  await app.key('Space')
  assert.ok(!sim.autoDoors);notch(-9)
  clean(app)
})

test('숫자 키와 V가 웹과 같은 시점을 고른다',async()=>{
  const app=await launch({query:'?route=K3&station=옥수',prefs:{muted:true}})
  await app.start()
  const mode=()=>app.state().view.mode
  for(const [digit,view] of [[3,'passenger'],[4,'window'],[5,'exterior'],[6,'front'],[2,'cab'],[8,'drone'],[9,'free'],[0,'glide']]){
    for(const row of ['Digit','Numpad']){
      await app.key(row+digit)
      assert.equal(mode(),view,row+digit)
    }
  }
  await app.key('Digit7')
  assert.equal(mode(),'cab')
  assert.ok(app.state().view.desk)
  assert.ok(app.state().view.fov<35)
  await app.key('Digit2')
  const seen=[]
  for(let i=0;i<8;i++){await app.key('KeyV');seen.push(mode())}
  assert.deepEqual(seen,['passenger','window','exterior','front','drone','free','glide','cab'])
  await app.key('Digit1')
  assert.equal(app.sim.notch,-9)
  assert.equal(mode(),'cab')
  clean(app)
})

for(const [route,station] of [['K1','용산'],['K5','여의도']])test('드론·자유·비행 조작이 운전대를 건드리지 않는다 '+route,async()=>{
  const app=await launch({query:'?route='+route+'&station='+station,prefs:{muted:true},ground:()=>12})
  await app.start()
  const eye=()=>app.state().view.eye
  await app.key('Digit8');await app.step(16)
  const drone=eye()
  app.game.wheel(600,300,0,-150);await app.step(16)
  assert.ok(distance(drone,eye())>.2)
  await app.key('Digit9');await app.step(16)
  const free=eye()
  app.game.key('KeyW',true);await app.run(.6);app.game.key('KeyW',false)
  app.game.key('KeyQ',true);await app.run(.6);app.game.key('KeyQ',false)
  assert.equal(app.sim.notch,0)
  const moved=eye()
  assert.ok(distance(free,moved)>.3)
  await app.key('KeyR');await app.step(16)
  assert.ok(distance(moved,eye())>.3)
  await app.key('KeyV');await app.step(16)
  const glide=app.state().view
  assert.equal(glide.mode,'glide')
  assert.match(app.text('#air-height'),/지상 \d+ m/)
  app.game.key('ShiftLeft',true);await app.run(.5)
  assert.ok(app.state().view.glide.boosting)
  app.game.key('ShiftLeft',false)
  assert.ok(distance(glide.eye,eye())>1)
  await app.key('KeyV');await app.step(16)
  assert.equal(app.state().view.mode,'cab')
  assert.ok(!app.visible('#flight'))
  clean(app)
})

test('분기 단추가 계통을 바꾸고 노치, 시계와 기록을 이어받는다',async()=>{
  const app=await launch({query:'?route=K1&station=용산',prefs:{muted:true}})
  await app.start()
  await app.key('KeyS');await app.run(2)
  const before=app.sim,{elapsed}=before
  const branch=[...app.context.document.querySelectorAll('#branch-choice button')].find(b=>b.textContent.includes('신창행'))
  branch.click()
  await app.run(60,()=>app.game.current?.stage==='on'&&app.game.current.sim!==before)
  assert.equal(app.state().trip.line,'K1S')
  assert.equal(app.sim.notch,-1)
  assert.ok(app.sim.elapsed>=elapsed&&app.sim.elapsed<elapsed+1)
  assert.ok([...app.context.document.querySelectorAll('#branch-choice button')].some(b=>b.textContent.includes('인천행')))
  clean(app)
})

test('시각표에서 고른 열차를 승객 모드로 타고 다음 역까지 간다',async()=>{
  const app=await launch({query:'?route=K9&station=가양',prefs:{muted:true}})
  await app.click('#schedule')
  await app.run(5,()=>app.$('.d-list [data-run]'))
  assert.match(app.text('#sheet h2'),/가양/)
  app.game.set('#service-kind','wait')
  await app.run(5,()=>/대피/.test(app.text('.d-list')))
  await app.click('.d-list [data-run]')
  assert.match(app.text('#schedule'),/행$/)
  await app.start('ride')
  const {service,mode,train}=app.state().trip
  assert.equal(mode,'ride')
  assert.ok(service.departure>service.now&&train.number)
  assert.equal(app.state().view.mode,'passenger')
  assert.match(app.text('#hint'),/출발 \d\d:\d\d:\d\d/)
  await app.run(900,()=>app.sim.results.length===1)
  assert.ok(Math.abs(app.sim.serviceTime-app.sim.plan.service.times[app.sim.current.i][1])<30)
  clean(app)
})

test('일시 정지, 정차역, 지도, 설정, 배속과 긴 멈춤',async()=>{
  const app=await launch({query:'?route=K3&station=옥수',prefs:{muted:true}})
  await app.start()
  const stage=()=>app.state().stage
  await app.key('KeyP');assert.equal(stage(),'pause')
  assert.match(app.text('#pause-layer h2'),/일시/)
  const {elapsed}=app.sim
  await app.run(1)
  assert.equal(app.sim.elapsed,elapsed)
  await app.click('#pause-layer [data-act=settings]')
  assert.ok(app.state().dialog)
  app.game.set('#light','dusk')
  await app.step(16)
  assert.equal(Math.floor(app.state().trip.clock/3600),18)
  app.game.key('Escape',true)
  assert.ok(!app.state().dialog&&stage()==='pause')
  await app.key('Escape');assert.equal(stage(),'on')
  await app.key('KeyL');assert.equal(stage(),'route')
  assert.match(app.text('.call.now b'),/옥수/)
  await app.click('[data-act=route-close]');assert.equal(stage(),'on')
  await app.key('KeyG')
  assert.equal(app.state().screen,'select')
  assert.ok(app.visible('#resume'))
  await app.key('KeyG')
  assert.equal(app.state().screen,'trip')
  for(const rate of [2,4,1]){await app.key('KeyT');assert.equal(app.state().rate,rate)}
  await app.step(2500)
  assert.equal(stage(),'pause')
  assert.ok(app.sim.elapsed-elapsed<2)
  app.game.click('#pause-layer [data-act=exit]');await app.step(16)
  assert.equal(app.state().screen,'select')
  assert.equal(app.game.current,undefined)
  assert.equal(app.stored['ts:prefs:v1'].includes('"light":"dusk"'),true)
  clean(app)
})

test('방송과 혼합기 명령이 순서대로 나가고 음성 종료가 영어 안내를 잇는다',async()=>{
  const app=await launch({query:'?route=Ke&station=청라국제도시'})
  app.game.setVoices([{name:'Yuna',lang:'ko-KR',voiceURI:'yuna',localService:true},{name:'Samantha',lang:'en-US',voiceURI:'sam',localService:true}])
  await app.start()
  await app.run(.1)
  const open=app.game.drain()
  assert.equal(open[0].type,'open')
  assert.equal(open[0].code,'Ke')
  assert.ok(open.some(m=>m.type==='frame'))
  await app.key('Space');await app.step(50)
  const closing=app.game.drain()
  assert.ok(closing.some(m=>m.type==='event'&&m.name==='close'))
  const korean=closing.find(m=>m.type==='speak')
  assert.equal(korean.lang,'ko-KR')
  app.game.spoken(korean.id,'start');app.game.spoken(korean.id,'end')
  await app.run(.4)
  assert.equal(app.game.drain().find(m=>m.type==='speak').lang,'en-US')
  clean(app)
})

test('웹 묶음이 같은 조건에서 같은 결과를 낸다',async()=>{
  const replay=async()=>{
    const app=await launch({query:'?route=K7&station=청담&dir=-1',prefs:{muted:true}})
    await app.start()
    await app.key('Space');await app.run(5)
    await app.hold('KeyW',()=>app.sim.notch===5)
    await app.run(30)
    return app.game.state()
  }
  assert.equal(await replay(),await replay())
})

test('출발 선택이 모든 계통의 양방향을 웹 양식으로 채운다',async()=>{
  const app=await launch()
  const catalog=app.game.catalog()
  let count=0
  for(const [code,codes] of Object.entries(catalog))for(const dir of [1,-1]){
    // Nobody departs from a terminus. The circle line has none.
    for(const station of [dir===1?codes[0]:codes.at(-1),codes[codes.length-Number(dir===1)>>1]]){
      assert.ok(app.game.depart(code,dir,station,'none'),[code,dir,station].join(' '))
      assert.equal(app.$('#route').value,code)
      assert.ok(app.$('#station').selectedOptions[0].textContent.startsWith(station+'\u3000'))
      assert.equal(app.$('#direction [aria-pressed=true]').dataset.dir,String(dir))
      count++
    }
  }
  assert.equal(count,38*4)
  assert.ok(!app.game.depart('K1',1,'999','none'))
  assert.ok(!app.game.depart('K1',1,'161','none'))
  clean(app)
})

test('크기 변경은 관찰 중인 요소에만 번호로 알린다',async()=>{
  const app=await launch()
  app.evaluate('sizes=[];new ResizeObserver(l=>sizes.push(...l.map(e=>e.target.id))).observe(document.querySelector("#find"))')
  const page=JSON.parse(app.game.page()),numbers={}
  const visit=n=>{if(n.a?.id)numbers[n.a.id]=n.n;for(const c of n.c??[])if(c.n)visit(c)}
  visit(page.root)
  app.game.notifyResized([numbers.find,numbers.drive])
  assert.equal(app.evaluate('sizes.join()'),'find')
  clean(app)
})

test('첫 화면의 시계와 출발 시각이 실제 시각에서 시작한다',async()=>{
  const app=await launch({date:'2026-12-16T07:45:10+09:00'})
  assert.match(app.text('#kst'),/^07:45:1\d KST$/)
  assert.equal(app.$('#start-time').value,'07:45')
  clean(app)
})
