// game.ts: 장면·HUD·소리 자리에 기록만 하는 대역을 두고 웹의 Game을 그대로 움직인다.
// 입력은 input.steps에 [시각, 입력 목록]으로 있다. 같은 입력에 대한 장면 호출과 화면·소리 요청을 비교한다.
import {registerHooks} from 'node:module'
import {departure} from '../../../src/seoul/network.ts'
import {departures,readRuns} from '../../../src/seoul/service.ts'
import {defaults} from '../../../src/ui.ts'
import {notchKeys,nextNotch} from '../../../src/seoul/driving-keys.ts'
import {data} from '../fixture.mjs'
import {control} from './seoul/operations.mjs'
import {written} from './simulation.mjs'

const double=globalThis.portGame={}
const doubles={
  './scene/world.ts':'export const RailWorld=portGame.World',
  './hud.ts':'export const Hud=portGame.Hud;export const views=["cab","passenger","window","exterior","front"].map(v=>[v]);export const incidentViews=["exterior","side","top","cab","passenger","drone","free"].map(v=>[v])',
  './audio.ts':'export const RailAudio=portGame.Audio',
  './touch-hud.ts':'export const haptic=n=>portGame.ask("haptic",n)',
  './ui.ts':'export const {$,prefs,toast,savePrefs}=portGame'
}
registerHooks({resolve(id,context,next){
  const source=context.parentURL?.endsWith('/src/game.ts')&&doubles[id]
  return source?{url:'data:text/javascript,'+encodeURIComponent(source),shortCircuit:true}:next(id,context)
}})
let calls=[],asked=[],tick=0
const call=(...args)=>calls.push([tick,...args])
double.ask=(...args)=>asked.push([tick,...args])
const ask=double.ask
// ui.ts의 설정은 environment.ts도 읽지 않으므로 이 사례만의 사본이면 된다.
double.prefs={...defaults}
double.toast=(text,ms)=>ask('toast',text,ms)
double.savePrefs=()=>ask('save')
const listeners={}
const element=name=>({hidden:false,dataset:{},setAttribute(){},replaceChildren(){},getBoundingClientRect:()=>({left:0,top:0,width:200,height:100}),
  addEventListener(type,f){(listeners[name+' '+type]??=[]).push(f)}})
const elements={}
double.$=s=>elements[s]??=element(s)
const flights=['forward','back','left','right','up','down','fast','crouch']
const flying=mode=>mode==='free'||mode==='drone'||mode==='glide'
double.World=class{
  constructor(canvas,sim,net,mode){Object.assign(this,{sim,mode,car:0,sitting:false,person:{},audibility:1})}
  async open(){}
  get flying(){return flying(this.mode)}
  switchTo(mode){call('switchTo',mode);this.mode=mode;this.sitting=false}
  reset(){call('reset')}
  passengerChoice(car,sitting){
    this.car=Math.max(0,Math.min(9,car))
    call('passengerChoice',this.car,sitting)
    if(this.mode==='window'&&sitting)this.mode='passenger'
    this.sitting=sitting
  }
  focusDispatch(){call('focusDispatch')}
  followMouse(x,y){call('followMouse',x,y)}
  releaseMouse(){call('releaseMouse')}
  trackMouse(dt){call('trackMouse',dt,double.prefs.mouseLook&&!this.sim.derailment)}
  moveFlight(dt,held){
    call('moveFlight',dt,...flights.map(held))
    // 두 번 뛰면 시점이 바뀌는 일을 대신한다.
    if(this.mode!=='drone'&&held('up')&&held('left'))this.mode=this.mode==='free'?'glide':'free'
  }
  moveCab(z){call('moveCab',z)}
  turnHead(x,y){call('turnHead',x,y)}
  zoom(v){call('zoom',v)}
  walk(a,b){call('walk',a,b)}
  render(now,unloading=0){call('render',now===undefined?performance.now():now,unloading)}
  checkContact(){call('checkContact');if(double.contact){double.contact=false;this.sim.derail('collision',1,-1)}}
  crash(){call('crash');this.sim.derailment.duration=6.4}
  restore(){call('restore')}
  updateSettings(){call('updateSettings')}
  resize(){}
  dispose(){}
}
double.Hud=class{
  hidden=false
  touch={cancel:()=>ask('releaseTouch'),dispose(){}}
  constructor(root,sim,wall,host){double.handle=host;double.hud=this}
  update(){ask('refresh')}
  view(mode,car=0,sitting=false){ask('view',mode,car,sitting)}
  mode(){ask('mode')}
  toggle(){this.hidden=!this.hidden;ask('hidden',this.hidden)}
  resetFps(){ask('resetFps')}
  toggleFps(){double.prefs.fps=!double.prefs.fps;ask('save');ask('fps')}
  pause(end){ask('pause',end)}
  route(){ask('route')}
  incident(end=false){ask('incident',end)}
  arrival(){}
  frame(){}
  gliding(){}
  layoutControls(){return false}
}
double.Audio=class{
  ready=true
  async init(){}
  event(name,sim){ask('event',name,sim.elapsed)}
  update(){ask('mix')}
  rewind(sim){ask('rewind',sim.elapsed)}
  dispose(){}
}
const {Game}=await import('../../../src/game.ts')

const random=seed=>()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/2**32}
const codes=[...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map(c=>'Key'+c).concat([...'0123456789'].flatMap(n=>['Digit'+n,'Numpad'+n]),
  ['Escape','Space','ArrowUp','ArrowDown','ArrowLeft','ArrowRight','PageUp','PageDown','Minus','Equal','Comma','Period','Slash',
    'BracketLeft','BracketRight','Backslash','ShiftLeft','ShiftRight','ControlLeft','ControlRight','F3'])
// 탈선 뒤에만 쓰는 키와 버튼. 다른 사례의 난수 순서를 바꾸지 않게 따로 둔다.
const watching=['Backspace','Enter','KeyV','KeyR','Digit1','Digit2','Digit5','Digit7','Digit9','ArrowLeft','Minus','KeyW']
const actions=['pause','resume','exit','chart','line','route-close','restart','turn','settings','help','full','sound','hide','prev-car','next-car',
  'seat','speed','swap','assist','dispatch','ato','switch-power','switch-signal','regen','forward','direction-neutral','reverse','door-auto',
  'headlight','foglight','neutral','emergency','door']
const views=['cab','passenger','window','exterior','front','drone','free','glide']
const stages=['loading','on','pause','route','chart','finish']
const phases=['open','closing','closed','driving','stopped','opening','missed','derailed','end']
// [이름, 노선, 방향, 출발역, 모드, 초, 무작위 정도, 선택 사항]
const trips=[
  ['drive','K3',1,'옥수','drive',420,0,{}],['ride','K2',1,'강남','ride',300,0,{}],['booked','K4',1,'남태령','drive',420,.02,{day:0}],
  ['collision','K5',1,'여의도','drive',150,0,{contact:100}],['watch','K5',1,'여의도','drive',110,0,{contact:50,watch:true}],['watch 1','K7',1,'장암','drive',150,.01,{contact:70,watch:true,seed:57}],['end','K7',-1,'도봉산','drive',260,.004,{run:true}],
  ['twin','Kd',1,'정자','drive',300,.03,{}],['twin 1','K1',1,'용산','drive',300,.03,{vehicle:'5111'}],['ride end','K8',-1,'강동구청','ride',420,.002,{last:true}],
  ...Array.from({length:10},(_,i)=>['keys '+i,['K1','K3','K4','K9','Kf','K6','K2','K7','Ke','K5'][i],i%2?-1:1,null,i%3?'drive':'ride',240,.06+i*.01,
    {seed:11+i*101,contact:i===4?200:undefined}])
]
async function play([name,key,dir,from,mode,seconds,wild,{day,contact,seed=3,vehicle,last,run,watch}]){
  const db=await data(),stops=db[key].stops,all=(departure(db,key,0,1).plan.line.stops)
  let index=last?1:from?all.findIndex(s=>s.name===from):Math.floor(all.length/2),booking
  if(index<0)throw Error(name+' '+from)
  if(day!==undefined){
    const runs=await readRuns(key,day),list=departures(runs,key,index,dir,day).filter(b=>b.at<b.run[4].length-4)
    booking=list[Math.floor(list.length*.4)]
  }
  const {plan,tracks}=departure(db,key,index,dir,booking,vehicle)
  const r=random(seed),pick=a=>a[Math.floor(r()*a.length)]
  calls=[];asked=[];tick=-1
  for(const k in listeners)delete listeners[k]
  Object.assign(double.prefs,defaults);double.contact=false
  // 시계, 타이머, 화면 갱신을 손으로 돌린다.
  const real={setTimeout,clearTimeout,raf:globalThis.requestAnimationFrame,caf:globalThis.cancelAnimationFrame,now:performance.now,date:Date.now,window:globalThis.window}
  let now=1000,id=0,frame
  const wall=Date.UTC(2026,11,18,3,0,0),timers=new Map()
  const steps=[],rows=[]
  try{
    globalThis.setTimeout=(f,ms)=>{timers.set(++id,[now+ms,f]);return id}
    globalThis.clearTimeout=i=>timers.delete(i)
    globalThis.requestAnimationFrame=f=>{frame=f;return 1}
    globalThis.cancelAnimationFrame=()=>{}
    performance.now=()=>now
    Date.now=()=>wall+now
    globalThis.window={addEventListener:(type,f)=>(listeners['window '+type]??=[]).push(f)}
    const host={tracks,branch:()=>ask('branch'),back:()=>ask('back'),chart:(line,d)=>ask('chart',d),message(){},help:()=>ask('help'),settings:()=>ask('settings'),
      full:()=>ask('full'),sound:()=>ask('sound'),vehicles:()=>({vehicles:[],now:0}),
      keep:(sim,look)=>sim?ask('keep',sim===game.sim?-1:sim.elapsed,look.view,look.car,look.sitting):ask('forget'),
      restart:(m,p)=>ask('restart',m,p.start,p.dir,!!p.service)}
    const game=new Game([],plan,mode,{state:'running'},host)
    await game.open()
    calls=[];asked=[]
    const sim=game.sim,fire=(name,e)=>{for(const f of listeners[name]??[])f(e)}
    const button=dataset=>({target:{closest:s=>s==='button'?{dataset,disabled:false,blur(){},closest:()=>null,setPointerCapture(){}}:null}})
    // 조이패드의 두 단추 자리. 드론에는 없다.
    const box=(left,top)=>({left,top,right:left+50,bottom:top+50}),pad={querySelector:s=>({getBoundingClientRect:()=>s.includes('left')?box(0,50):box(50,100)})}
    const fly=flight=>({target:{closest:s=>s==='button'?{dataset:{flight},closest:()=>game.world.mode==='drone'?null:pad,setPointerCapture(){}}:null}})
    const perform=([what,...a])=>{switch(what){
      case 'key':return game.key({code:a[0],repeat:a[1],shiftKey:a[2],ctrlKey:a[3],preventDefault(){}})
      case 'up':return fire('window keyup',{code:a[0]})
      case 'act':return fire('#game click',{...button({act:a[0]}),detail:1})
      case 'view':return fire('#game click',{...button({view:a[0]}),detail:1})
      case 'press':return fire('#game pointerdown',{...button({act:a[1]}),pointerId:a[0],button:0})
      case 'tap':return fire('#game click',{...button({act:a[0]}),detail:0})
      case 'flight':return fire('#game pointerdown',{...fly(a[1]),pointerId:a[0],button:0})
      case 'steer':return fire('#game pointermove',{pointerId:a[0],clientX:a[1],clientY:a[2]})
      case 'click flight':return fire('#game click',{...button({flight:a[0]}),detail:0})
      case 'pointer up':return fire('window pointerup',{pointerId:a[0]})
      case 'mouse':return fire('#view pointermove',{pointerType:'mouse',buttons:0,clientX:a[0]*100+100,clientY:a[1]*50+50})
      case 'blur':return fire('window blur')
      case 'lever':return double.handle.notch(a[0])
      case 'lever press':return double.handle.press(a[0])
      case 'lever release':return double.handle.release()
      case 'away':return game.autoPause()
      case 'from map':return game.fromMap()
      case 'settings':Object.assign(double.prefs,a[0]);return game.applySettings()
      case 'contact':double.contact=true
    }}
    // 막힌 시간이 길면 밀린 타이머는 한 번만, 그때의 시각으로 실행된다.
    const advance=t=>{
      const from=now
      for(;;){
        const next=[...timers].filter(([,[at]])=>at<=t).sort((a,b)=>a[1][0]-b[1][0])[0]
        if(!next)break
        timers.delete(next[0])
        now=t-next[1][0]>135?t:Math.max(from,next[1][0])
        next[1][1]()
        if(now===t)break
      }
      now=t
    }
    tick=0;game.begin()
    const down=new Set(),pressed=new Set()
    const total=Math.round(seconds*60)
    for(tick=1;tick<=total&&game.stage!=='off';tick++){
      const at=now+(r()<.0015?(r()<.3?2600:450):r()<.05?40:1000/60)
      const inputs=[]
      const add=(...a)=>inputs.push(a)
      if(contact&&tick===contact*60)add('contact')
      if(wild<.05&&mode==='drive'&&tick%30===0&&game.stage==='on'){
        const c=control(sim,run&&sim.phase==='driving'&&sim.remaining>300?'reckless':'manual',tick/30)
        if(c){
          const k={useDoor:'door',switchPower:'switch-power',switchSignal:'switch-signal'}[c[0]]
          if(k)add('act',k)
          else if(c[0]==='setNotch')add('lever',c[1])
          else add('key',c[1]>0?'ArrowUp':'ArrowDown',false,false,false)
        }
      }
      if(watch&&sim.derailment&&tick%23===0)add('key',watching[(tick/23*5)%watching.length],false,false,false)
      if(watch&&sim.derailment&&tick%211===0)add('act',tick%2?'rewind':'skip')
      if(watch&&sim.derailment&&tick%97===0)add('view',tick%2?'top':'side')
      if(r()<wild){
        const kind=r()
        if(kind<.45){
          const code=r()<.5?pick(['KeyW','KeyS','KeyQ','KeyZ','KeyA','Space','KeyD','ArrowUp','ArrowLeft','KeyF']):pick(codes)
          add('key',code,down.has(code),r()<.1,r()<.03);down.add(code)
        }else if(kind<.6)add('act',pick(r()<.4?['door','ato','neutral','forward','speed','seat','next-car']:actions))
        else if(kind<.67)add('view',pick(views))
        else if(kind<.74){const id=Math.floor(r()*3);add('press',id,pick(['power','brake']));pressed.add(id)}
        else if(kind<.76)add('tap',pick(['power','brake']))
        else if(kind<.82){const id=5+Math.floor(r()*3);add('flight',id,pick(flights));pressed.add(id)}
        else if(kind<.84)add('click flight',pick([...flights,'reset']))
        else if(kind<.88)add('mouse',Math.floor(r()*21-10)/10,Math.floor(r()*21-10)/10)
        else if(kind<.89)add('blur')
        else if(kind<.92)add('lever',Math.floor(r()*15)-9)
        else if(kind<.94)add('lever press',pick(['masterUp','masterDown']))
        else if(kind<.96)add('lever release')
        else if(kind<.965)add('away')
        else add('settings',pick([{assist:true},{assist:false,passengers:r()<.5},{light:pick(['real','day','dusk','night']),time:''},{time:'07:30',light:'real'},
          {weather:pick(['rain','clear'])},{mouseLook:true},{quality:'low'}]))
      }
      if(wild&&tick%7===0&&game.world.flying)add('steer',5+tick%3,tick*31%170-10,tick*47%170-10)
      // 무작위 입력이 운행을 멈춰 둔 채로 두지 않게 한다.
      if(tick%240===0&&game.stage!=='on'&&game.stage!=='finish')
        add(...game.stage==='chart'?['from map']:['act','resume'])
      for(const code of down)if(r()<.03){add('up',code);down.delete(code)}
      for(const id of pressed)if(r()<.03){add('pointer up',id);pressed.delete(id)}
      const when=now+(at-now)*.6
      if(inputs.length){advance(when);for(const i of inputs)perform(i)}
      advance(at)
      const f=frame;f(at)
      steps.push([inputs.length?when:at,at,inputs])
      if(tick%6===0)rows.push([sim.position,sim.speed,sim.notch,phases.indexOf(sim.phase),sim.mode==='drive',sim.elapsed,sim.reverser,sim.environmentStart,
        sim.driverAssist,sim.headlight,sim.foglight,stages.indexOf(game.stage),game.rate,double.hud.hidden,double.prefs.fps,double.prefs.mouseLook])
      await null
    }
    game.stage='off'
  }finally{
    globalThis.setTimeout=real.setTimeout;globalThis.clearTimeout=real.clearTimeout;globalThis.requestAnimationFrame=real.raf
    globalThis.cancelAnimationFrame=real.caf;performance.now=real.now;Date.now=real.date;globalThis.window=real.window
  }
  return {input:{line:plan.line,dir,track:(({service,...rest})=>rest)(new (await import('../../../src/course.ts')).Course(plan.line,dir,tracks).track),
    plan:written(plan),mode,wall,begin:1000,steps},output:{calls,asked,rows:Float64Array.from(rows.flat(),Number)}}
}
const keys=()=>{
  const asked=['single','twin'].flatMap(l=>Object.values(notchKeys).flatMap(a=>Array.from({length:15},(_,i)=>[i-9,a,l])))
  return {input:asked,output:asked.map(a=>nextNotch(...a))}
}
export default {notches:keys,...Object.fromEntries(trips.map(t=>[t.slice(0,2).join(' '),()=>play(t)]))}
