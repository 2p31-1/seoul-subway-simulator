import {formatTime} from './seoul/service.ts'
import {DriveGuide,type GuideReading} from './seoul/drive-guide.ts'
import type {Person} from './scene/person.ts'
import type {CameraType} from './game.ts'
import {icon,action,badge,escape,basis,$,all,prefs,savePrefs,identityNotice,operatorLabel,type Icon} from './ui.ts'
import {displayCode} from './identity.ts'
import {isEnglish,isKorean,lineName,modelName,stationName,tr} from './i18n.ts'
import {type Simulation,type Phase,notchLabel,reverseSpeed} from './simulation.ts'
import {clamp,jst,km} from './lines.ts'
import {TouchHud,touchHTML,touchScreen,type HandleHost} from './touch-hud.ts'
import {handleLayout} from './train/handle-layout.ts'

export const views:[CameraType,string,string,Icon][]=[
  ['cab','運転台','Cab','Gauge'],['passenger','客室','Interior','Armchair'],['window','窓際','Window','Eye'],
  ['exterior','車外','Exterior','TrainFront'],['front','前面','Front','Route']
]
/** Where a derailment can be watched from, with the keys. */
export const incidentViews:[CameraType,string,string,Icon,string][]=[
  ['exterior','추적','Chase','TrainFront','5'],['side','측면','Side','Eye','1'],['top','위에서','Above','ChevronsDown','7'],
  ['cab','운전실','Cab','Gauge','2'],['passenger','객실','Interior','Armchair','3'],['drone','드론','Drone','Drone','8'],['free','걷기','Walk','Move','9']
]
function flightControls(key:CameraType){
  const drone=key==='drone',air=key==='glide'
  const button=(action:string,key:string,label:string,ic:Icon)=>
    `<button type="button" data-flight="${action}" title="${label} (${key})" aria-label="${label}">${icon(ic,18)}${label}</button>`
  if(drone)return `<div class="flight-keys">W/S·휠 거리 조절 · A/D·드래그 회전<br>E 상승 · Q 하강 · Shift 가속 · R 초기화</div>
    <div class="flight-pad">
      ${button('left','A','좌회전','ChevronLeft')}
      ${button('forward','W','가까이','Plus')}
      ${button('back','S','멀리','Minus')}
      ${button('right','D','우회전','ChevronRight')}
      ${button('up','E','상승','ChevronsUp')}
      ${button('down','Q','하강','ChevronsDown')}
      ${button('reset','R','초기화','RotateCcw')}
    </div>`
  return `${air?'<div id="glide-stats"><b>날기</b><span id="air-speed"></span><span id="air-height"></span></div>':''}
    <div class="flight-keys">${air?'WASD 이동 · W 두 번 빠르게 · 드래그·Y 시선<br>Space 상승, 두 번 걷기 · Shift 하강 · R 초기화'
      :'WASD 이동 · W 두 번 달리기 · 드래그·Y 시선<br>Space 점프, 두 번 날기 · Shift 웅크리기 · R 초기화'}</div>
    <div class="flight-pad person">
      ${button('left','A','왼쪽','ChevronLeft')}
      ${button('forward','W','앞으로','ChevronUp')}
      ${button('back','S','뒤로','ChevronDown')}
      ${button('right','D','오른쪽','ChevronRight')}
      ${button('crouch','Shift',air?'계속 하강':'웅크리기','Minus')}
      ${button('reset','R','초기화','RotateCcw')}
      <div class="flight-jump">${button('up','Space',air?'상승':'점프','ChevronsUp')}${air?button('down','Shift','하강','ChevronsDown'):''}</div>
    </div>`
}
function verticalProfile(sim:Simulation){
  const c=sim.course
  const begin=sim.calls[0].d
  const total=Math.max(.01,sim.final.d-begin)
  const data=Array.from({length:181},(_,i)=>c.frame(begin+total*i/180).y)
  const lo=Math.min(...data)-2,hi=Math.max(...data)+2
  const x=(d:number)=>4+312*clamp((d-begin)/total,0,1)
  const y=(m:number)=>46-41*(m-lo)/(hi-lo)
  const trace=data.map((z,i)=>(i?'L':'M')+(4+i/180*312).toFixed(2)+' '+y(z).toFixed(2)).join('')
  const grade=c.grade(sim.position)*1000
  const current=c.frame(sim.position).y
  const dots=sim.calls.map(p=>'<circle cx="'+x(p.d)+'" cy="'+y(c.frame(p.d).y)+'" r="2.3" fill="#fff"/>').join('')
  return '<div class="profile"><div><b>'+tr('走行区間の高低差','Elevation profile')+'</b><span>'+tr('推定勾配','Est. grade')+' '+(grade>0?'+':'')+grade.toFixed(1)+'‰</span></div>'+
    '<svg viewBox="0 0 320 53" role="img" aria-label="'+tr('駅の標高と推定勾配。高低差を強調した図です。','Station elevations and estimated grade. The vertical scale is exaggerated.')+'">'+
    '<path d="'+trace+'L316 53H4Z" fill="var(--route)" opacity=".13"/>'+
    '<path d="'+trace+'" stroke="var(--route)" stroke-width="1.8" stroke-linejoin="round" fill="none"/>'+dots+
    '<circle cx="'+x(sim.position)+'" cy="'+y(current)+'" r="4.25" fill="#0d1620" stroke="var(--route)" stroke-width="2.5"/></svg>'+
    '<div><small>'+escape(stationName(sim.calls[0].stop))+'</small><small>'+tr('高低差を強調・概算','Approximate · vertical scale exaggerated')+'</small><small>'+escape(stationName(sim.final.stop))+'</small></div></div>'
}
const act=(id:string,title:string,ic:Icon,cls='')=>`<button class="ib ${cls}" data-act="${id}" title="${title}" aria-label="${title}">${icon(ic,19)}</button>`
const brakeLevel=(value:number)=>value>0&&value<.01?'<1%':Math.round(value*100)+'%'
const ahead=(m:number)=>m>=1000?(m/1000).toFixed(2)+' km':(m<10?m.toFixed(1):Math.ceil(m))+' m'
const reverseLimit=Math.round(reverseSpeed*3.6)
function directionHint(sim:Simulation,powerKey:string){
  if(!sim.brakes||sim.mode!=='drive')return
  if(sim.buzzer>0)return {cue:'문 닫힘 부저가 끝나면 출발하세요',key:''}
  if(sim.autoDoors&&sim.phase==='open')return {cue:'자동문 · 닫힘 대기',key:''}
  if(sim.autoDoors&&sim.phase==='stopped')return {cue:'자동문 · 열림 대기',key:''}
  if(sim.phase==='missed'){
    const steps=sim.notch>0?'노치 N → ':''
    return {cue:steps+(sim.reverser===-1?'':'역전기 후진 → ')+powerKey+(powerKey==='역행'?'으로':'로')+' 정차 위치까지 이동하세요',key:''}
  }
  if(sim.phase!=='closed'&&sim.phase!=='driving')return
  if(sim.phase==='closed'&&sim.notch>0)return {cue:'노치를 N으로 되돌린 뒤 출발하세요',key:'N'}
  if(sim.reverser===0)return {cue:'운전 방향을 선택하세요',key:'↑ / ↓'}
  if(sim.reverser!==-1)return
  if(sim.atReverseBoundary)return {
    cue:(sim.position<=sim.current.d?'출발역 뒤로 이동할 수 없습니다':'더 후진할 수 없습니다')+' · 전진을 선택하세요',key:'↑'
  }
  return {cue:'후진 중 · 제한 '+reverseLimit+' km/h',key:''}
}
const labels:Record<Phase,[string,string]>={
  open:['ドア開','Doors open'],closing:['ドア閉扉中','Doors closing'],closed:['発車準備完了','Ready to depart'],
  driving:['走行中','In motion'],stopped:['停車','Stopped'],opening:['ドア開扉中','Doors opening'],
  missed:['停止位置超過','Overshot stop'],derailed:['脱線','Derailed'],end:['終点','Last stop']
}
const gauge=`<svg class="speed-scale" viewBox="0 0 164 110" aria-hidden="true">
  <path id="gauge-bg" d="M 17,102 A 69,69 0 1 1 147,102" pathLength="100"/>
  <path id="gauge-fill" d="M 17,102 A 69,69 0 1 1 147,102" pathLength="100"/>
  ${Array.from({length:31},(_,i)=>{
    const a=(-200.17+220.34*i/30)*Math.PI/180,x=Math.cos(a),y=Math.sin(a),r=60-(i%5===0?6:2)
    return `<path d="M ${82+x*r} ${79+y*r} L${82+x*60} ${79+y*60}" stroke="${i%5===0?'#c0c9d1':'#758394'}" stroke-width="1.5"/>`
  }).join('')}
  </svg>`
function gaugeHTML(changeover:boolean){
  return `<div class="speedo glass">
      ${changeover?`<div id="changeover" class="glass" role="group" aria-label="전원·신호 절환">
        <div id="change-alert" hidden>
          <div><span id="change-location"></span><b id="change-distance"></b></div>
          <strong id="change-notice" role="status"></strong>
        </div>
        <button data-act="switch-power" aria-keyshortcuts="J" title="교직 절환 · AC / DC (J)" disabled>전원 <b id="supply"></b><kbd>J</kbd></button>
        <button data-act="switch-signal" aria-keyshortcuts="K" title="신호 절환 · ATS / ATC (K)" disabled>신호 <b id="signal-system"></b><kbd>K</kbd></button>
      </div>`:''}
      <div class="dial">${gauge}<div><strong id="kmh">0</strong><small>km/h</small></div></div>
      <div class="drive-metrics">
        <div class="speed-limit" title="${tr('制限速度（km/h）','Speed limit (km/h)')}"><span id="limit">65</span></div>
        <div class="notch"><b id="notch">N</b><span id="brake-kind">${tr('惰行','Coast')}</span></div>
      </div>
      <div id="guidance"><span>${tr('目安','Target')} <b id="ideal"></b> km/h</span><span id="braking" title="${tr('制動距離','Braking distance')}"></span></div>
    </div>`
}
export class Hud {
  root:HTMLElement
  private sim:Simulation
  private guide?:DriveGuide
  private clock=0
  private prev=''
  private text=new Map<string,HTMLElement>()
  private rail!:HTMLElement
  private arc!:SVGElement
  private stamp=0
  private fps?:HTMLElement
  private fpsStart?:number
  private frames=0
  private powerKey='↑'
  private brakeKey='↓'
  /** None on foot and in the air, where Space jumps. */
  private doorKey='Space'
  hidden=false
  touch?:TouchHud
  private handle?:HandleHost
  private shown:[CameraType,number,boolean]=['cab',0,false]
  constructor(game:HTMLElement,sim:Simulation,start:number,handle?:HandleHost){
    this.root=game;this.sim=sim;this.clock=start;this.handle=handle
    const line=sim.course.line
    game.style.setProperty('--route',line.color)
    game.innerHTML=`
      <canvas id="view"></canvas>
      <div id="heads-up"></div>
      <button id="capture-credit" type="button" class="capture-credit" data-act="hide"></button>
      <button data-act="hide" id="hud-return" hidden>${icon('Eye',18)}</button>
      <div id="incident-tools" hidden></div>
      <div id="pause-layer" hidden></div>
      <div id="route-layer" hidden></div>`
    this.refreshLanguage()
  }
  // Only the HUD controls are rebuilt. Keep the canvas, the delegated game
  // listeners and the player's current view in place while the map is open.
  refreshLanguage(){
    const game=this.root
    const seoul=this.sim.plan.line.code.startsWith('K')
    const scoreVisible=$('#leg-score',game)?.hidden===false
    this.text.clear()
    // Closed menus are rendered on demand. Discard labels from the last visit.
    for(const layer of all('#pause-layer[hidden],#route-layer[hidden]',game))layer.replaceChildren()
    $('#view',game).setAttribute('aria-label',tr('地下鉄の3Dシミュレーター','3D subway simulator'))
    const credit=$('#capture-credit',game)
    credit.textContent=tr('非公式・個人制作','Unofficial fan project')
    credit.setAttribute('aria-label',tr('非公式・個人制作。HUD を表示','Unofficial fan project. Show HUD'))
    $('#hud-return',game).setAttribute('aria-label',tr('HUD を表示','Show HUD'))
    this.touch?.dispose()
    this.touch=undefined
    const touch=!!this.sim.brakes&&!!this.handle&&touchScreen()
    game.classList.toggle('touch-cab',touch)
    game.classList.toggle('lefty',touch&&prefs.lefty)
    $('#heads-up',game).innerHTML=touch?touchHTML(this.sim,views):`
        <div class="game-top">
          <div class="trip-context">
          <button class="trip glass" data-act="line" title="${tr('停車駅と走行位置','Stops and current position (L)')}">
            <div class="trip-title"></div>
            <div class="next-stop"><span id="when">${tr('次は','Next')}</span><b id="next-name"></b><small id="next-id"></small><em id="meters"></em></div>
            ${this.sim.brakes?`<div id="drive-guide" hidden>
              <div id="guide-pass" hidden><span>통과</span><b id="pass-name"></b><span id="pass-distance"></span><time id="pass-time"></time></div>
              <div id="guide-limit" hidden><span id="limit-kind"></span><b id="upcoming-limit"></b><strong id="limit-notice" role="status"></strong><span id="limit-distance"></span></div>
            </div>`:''}
            <div id="journey-progress"><i></i></div>
          </button>
          <div class="identity-notice hud-identity"><span id="hud-operator"></span>${identityNotice()}
            ${seoul?'<span id="fps" title="초당 프레임 수 (F3)" hidden></span>':''}
          </div>
          </div>
          <div class="right-tools">
            <div class="glass game-buttons">
              <time id="watch"></time>
              <button id="time-rate" class="ib" data-act="speed" title="${tr('時間倍率（T）','Simulation speed (T)')}">1×</button>
              ${act('pause',tr('一時停止（P）','Pause (P)'),'Pause')}${action('sound','Volume2',tr('サウンド（M）','Toggle sound (M)'),18,'sound')}
              ${act('hide',tr('HUD 表示切り替え（H）','Toggle HUD (H)'),'EyeOff')}
              ${act('pause',tr('メニュー（Esc）','Menu (Esc)'),'Settings','game-settings')}
              ${act('chart',tr('現在地と運行マップ（G）','Show my position on the network map (G)'),'MapIcon')}
            </div>
            <div id="state-pill" class="glass"><i></i><span id="state-label" role="status"></span></div>
            <div id="in-car" class="glass" hidden>
              ${act('prev-car',tr('前の号車','Previous car'),'ChevronLeft')}
              <span id="car-id"></span>
              ${act('next-car',tr('後ろの号車','Next car'),'ChevronRight')}
              <button data-act="seat" id="sit">${tr('座る','Sit')}</button>
            </div>
          </div>
        </div>
        <div class="drive-bottom${seoul?' seoul-controls':''}">
          ${gaugeHTML(!!this.sim.changeover)}
          <div class="views-and-action">
            <div id="hint" class="glass"></div>
            ${seoul?'<div id="flight" class="glass" role="group" aria-label="카메라 조작" hidden></div>':''}
            <div class="glass views">${views.map(([key,ja,en,ic],i)=>
              `<button type="button" data-view="${key}" aria-label="${tr(ja+'視点',en+' view')}" title="${tr(ja+'（'+(i+1)+'）',en+' ('+(i+(seoul?2:1))+')')}">${icon(ic,17)}<span>${tr(ja,en)}</span></button>`
            ).join('')}${/^K[2-8]/.test(this.sim.plan.line.code)?`<button id="desk-view" data-act="dispatch" title="열차 위치·시각표 (7)" aria-label="열차 위치·시각표">${icon('LocateFixed',17)}<span>열차 위치</span></button>`:''}
            ${seoul?`<button type="button" data-view="drone" title="드론 시점 (8)" aria-label="드론 시점">${icon('Drone',17)}<span>드론</span></button>
              <button type="button" data-view="free" title="걷기 (9)" aria-label="걷기">${icon('Move',17)}<span>걷기</span></button>
              <button type="button" data-view="glide" title="날기 (0)" aria-label="날기">${icon('Navigation',17)}<span>날기</span></button>`:''}
            </div>
          </div>
          <div class="console glass">
            <button id="mode-swap" data-act="swap" title="${tr('乗車・運転の切り替え（C）','Switch between riding and driving (C)')}"></button>
            ${this.sim.brakes?`<div id="brake-blend" role="group" aria-label="최대 상용제동 대비 제동량" title="최대 상용제동 대비 제동량">
              <span id="regen-state"></span><b id="regen-level"></b>
              <span>공기 제동</span><b id="air-level"></b>
              <button data-act="regen" aria-keyshortcuts="I"><span id="regen-action"></span><kbd>I</kbd></button>
            </div>`:''}
            <div id="driver">
              ${seoul?`<div class="cab-options" id="reverser" role="group" aria-label="역전기 · 정차 후 N이나 제동에서 전환">
                <button data-act="forward" aria-keyshortcuts="[" title="전진 선택 [ · 정차 후 N이나 제동에서 전환">전진</button>
                <button data-act="direction-neutral" aria-keyshortcuts="\\" title="역전기 중립 선택 \\ · 정차 후 N이나 제동에서 전환">중립</button>
                <button data-act="reverse" aria-keyshortcuts="]" title="후진 선택 ] · 정차 후 N이나 제동에서 전환">후진</button>
              </div>
              <div class="cab-options" id="cab-aux">
                <button data-act="door-auto" title="자동문 전환 (X)" aria-keyshortcuts="X">${icon('DoorOpen',15)}자동문</button>
                <button data-act="headlight" title="전조등 (U)" aria-keyshortcuts="U">${icon('Sun',15)}전조등</button>
                <button data-act="foglight" title="안개등 (O)" aria-keyshortcuts="O">${icon('CloudFog',15)}안개등</button>
              </div>`:''}
              <div class="departure-keys"><button class="key-action" data-act="door" id="door"></button><button class="key-action" id="ato" data-act="ato" hidden></button></div>
              <div class="keys-drive">
                <button data-act="brake" title="${tr('ブレーキ側（↓ / S）','Reduce power or increase braking (↓ / S)')}" aria-label="${tr('ブレーキ','Brake')}">${icon('ChevronsDown',19)}<span>${tr('制動','Brake')}</span></button>
                <button data-act="neutral" title="${tr('惰行（N）','Coast (N)')}" aria-label="${tr('惰行','Coast')}">N</button>
                <button data-act="power" title="${tr('力行側（↑ / W）','Reduce braking or increase power (↑ / W)')}" aria-label="${tr('力行','Power')}">${icon('ChevronsUp',19)}<span>${tr('力行','Power')}</span></button>
              </div>
              <div class="grid-n"><button data-act="emergency" title="${tr('非常ブレーキ（B）','Emergency brake (B)')}">${tr('非常','Emergency')}</button><button data-act="assist" id="assist">${tr('ブレーキ補助','Brake assist')}</button></div>
            </div>
            <button id="ride-info" data-act="line" title="${tr('停車駅と走行位置（L）','Stops and current position (L)')}"></button>
            <button id="follow" data-act="follow" title="${tr('実位置の参照を切り替え','Toggle live position updates')}" hidden></button>
          </div>
        </div>
        <div id="leg-score" class="glass" hidden></div>`
    if(touch)this.touch=new TouchHud(game,this.sim,this.handle!)
    this.rail=$('#journey-progress i',game)
    this.arc=game.querySelector<SVGElement>('#gauge-fill')!
    this.fps=seoul?$('#fps',game):undefined
    this.resetFps()
    this.identity()
    this.mode()
    if(scoreVisible)this.showScore()
  }
  private identity(){
    const sim=this.sim,line=sim.course.line
    const dest=escape(stationName(sim.final.stop))
    $('.trip-title',this.root).innerHTML=`${badge(line,line.code)}<span class="trip-name">${escape(lineName(line.code))}</span>
      <span class="trip-dest" id="trip-dest">${tr(dest+'行','to '+dest)}</span>${icon('ChevronDown',16)}`
    $('#hud-operator',this.root).innerHTML=operatorLabel(line.code)
    this.put('next-id',displayCode((sim.stopped?sim.current:sim.target).stop.code))
  }
  private put(id:string,value:string){
    let el=this.text.get(id);if(!el){el=$('#'+id,this.root);this.text.set(id,el)}
    if(el.textContent!==value)el.textContent=value
  }
  resetFps(){
    this.fpsStart=undefined
    this.frames=0
    if(this.fps){
      this.fps.hidden=!prefs.fps
      this.fps.textContent='— FPS'
    }
  }
  toggleFps(){
    if(!this.fps)return
    prefs.fps=!prefs.fps
    savePrefs()
    this.resetFps()
  }
  // Count completed render intervals in real time, independent of simulation speed.
  frame(now:number){
    if(!this.fps||this.fps.hidden)return
    if(this.fpsStart===undefined){this.fpsStart=now;return}
    this.frames++
    const elapsed=now-this.fpsStart
    if(elapsed<1000)return
    this.fps.textContent=Math.round(this.frames*1000/elapsed)+' FPS'
    this.fpsStart=now
    this.frames=0
  }
  mode(){
    const sim=this.sim,ride=sim.mode==='ride'
    this.root.dataset.mode=sim.mode
    const line=sim.course.line
    const handle=line.code.startsWith('K')?`<small id="handle-layout">${handleLayout(line.code,line.train.number)==='single'?'원핸들':'투핸들'}</small>`:''
    $('#mode-swap').innerHTML=`${icon(ride?'Armchair':'Gauge',17)}<span>${ride?tr('乗車中','Riding'):tr('手動運転','Driving')}</span>${handle}<b>${ride?tr('運転する','Drive'):tr('乗車に戻る','Ride')}</b>${icon('ArrowRight',14)}`
    $('#driver').hidden=ride
    $('#ride-info').hidden=!ride
    $('#follow').hidden=!ride||sim.plan.train?.basis!=='live'
    this.prev=''
  }
  // A rotated tablet or an attached pointer can cross between the two layouts.
  layoutControls(){
    this.root.classList.toggle('lefty',!!this.touch&&prefs.lefty)
    if(!this.sim.brakes||!this.handle||touchScreen()===!!this.touch)return false
    const open=this.root.querySelector('#branch-choice')
    this.refreshLanguage()
    if(open)$('#heads-up',this.root).append(open)
    this.view(...this.shown)
    return true
  }
  gliding(g:Person){
    this.put('air-speed',Math.round(g.speed*3.6)+' km/h')
    this.put('air-height','지상 '+Math.round(g.height)+' m')
  }
  view(key:CameraType,car=0,sitting=false){
    this.shown=[key,car,sitting]
    this.root.querySelector('#desk-view')?.setAttribute('aria-pressed','false')
    all('[data-view]',this.root).forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.view===key)))
    const pad=this.root.querySelector<HTMLElement>('#incident-tools .flight-pad')
    if(pad){
      pad.hidden=!touchScreen()||key!=='drone'&&key!=='free'&&key!=='glide'
      pad.classList.toggle('person',key!=='drone')
      pad.innerHTML=pad.hidden?'':(new DOMParser().parseFromString(flightControls(key),'text/html').querySelector('.flight-pad')?.innerHTML??'')
    }
    const flight=this.root.querySelector<HTMLElement>('#flight')
    if(flight){
      flight.hidden=key!=='drone'&&key!=='free'&&key!=='glide'
      this.powerKey=this.touch?'역행':flight.hidden?'W':'Z'
      this.brakeKey=flight.hidden?'S':'마침표'
      this.doorKey=key==='free'||key==='glide'?'':'Space'
      if(!this.touch){
        $('[data-act=power]',this.root).title='가속 ('+this.powerKey+')'
        $('[data-act=brake]',this.root).title='제동 ('+this.brakeKey+')'
      }
      if(!flight.hidden&&flight.dataset.camera!==key){
        flight.dataset.camera=key
        for(const id of ['air-speed','air-height'])this.text.delete(id)
        flight.innerHTML=flightControls(key)
      }
    }
    $('#in-car').hidden=key!=='passenger'&&key!=='window'
    this.put('car-id',tr((car+1)+' 号車','Car '+(car+1)))
    this.put('sit',sitting?tr('立つ','Stand'):tr('座る','Sit'))
    $<HTMLButtonElement>('[data-act=prev-car]').disabled=car<=0
    $<HTMLButtonElement>('[data-act=next-car]').disabled=car>=this.sim.course.line.train.count-1
  }
  toggle(){
    this.hidden=!this.hidden
    $('#heads-up').hidden=this.hidden||!!this.sim.derailment
    $('#hud-return').hidden=!this.hidden||!!this.sim.derailment
  }
  /** Small buttons over the replay. The report has its own. */
  incident(end=false){
    const box=$('#incident-tools',this.root),on=!!this.sim.derailment&&!end
    box.hidden=!on
    this.root.classList.toggle('derailed',!!this.sim.derailment)
    if(!on){box.replaceChildren();$('#heads-up',this.root).hidden=this.hidden||!!this.sim.derailment;return}
    const ko=isKorean()
    box.innerHTML=`<div class="incident-corner">
        <button type="button" data-act="rewind" title="${ko?'탈선 전으로 돌아가기 (Backspace)':tr('脱線前に戻る（Backspace）','Back before the derailment (Backspace)')}">${icon('RotateCcw',14)}<span>${ko?'이전으로 돌아가기':tr('前に戻る','Go back')}</span></button>
        <button type="button" data-act="exit">${icon('X',14)}<span>${ko?'나가기':tr('終了','Exit')}</span></button>
      </div>
      <div class="incident-views">
        ${incidentViews.map(([key,ko_,en,ic,k])=>`<button type="button" data-view="${key}" title="${ko?ko_:en} (${k})" aria-label="${ko?ko_:en}">${icon(ic,15)}<span>${ko?ko_:en}</span></button>`).join('')}
        <button type="button" data-act="skip" title="${ko?'결과 보기 (Enter)':tr('結果を見る（Enter）','Show the report (Enter)')}">${icon('ArrowRight',15)}<span>${ko?'결과':tr('結果','Report')}</span></button>
      </div>
      <div class="flight-pad" hidden></div>`
    this.view(...this.shown)
  }
  arrival(){
    if(this.sim.mode==='ride')return
    this.stamp=this.sim.elapsed
    this.showScore()
  }
  private showScore(){
    const r=this.sim.results.at(-1)
    if(!r)return
    const box=$('#leg-score')
    const label=escape(tr(r.name+'　停車','Stopped at '+stationName(this.sim.current.stop)))
    box.innerHTML=`<b>${label}</b><span>${!this.sim.brakes&&r.corrected?tr('位置修正','Adjusted'):(r.error>=0?'+':'')+r.error.toFixed(2)+' m'}</span><strong>${r.score} ${tr('点',r.score===1?'pt':'pts')}</strong>`
    box.hidden=false
  }
  private updateChangeover(state:NonNullable<Simulation['changeover']>){
    this.put('supply',state.power)
    this.put('signal-system',state.signal)
    const panel=$('#changeover',this.root)
    const power=$<HTMLButtonElement>('[data-act=switch-power]',panel)
    const signal=$<HTMLButtonElement>('[data-act=switch-signal]',panel)
    power.toggleAttribute('disabled',!state.canSwitchPower)
    signal.toggleAttribute('disabled',!state.canSwitchSignal)
    const alert=$('#change-alert',this.root)
    alert.toggleAttribute('hidden',!state.notice)
    if(!state.notice)return
    const blocked=state.tractionBlocked&&!state.neutral
    alert.classList.toggle('blocked',blocked)
    this.put('change-location',state.location)
    this.put('change-distance',blocked?'역행 차단':Number.isFinite(state.distance)&&state.distance>0?Math.ceil(state.distance)+' m':'')
    this.put('change-notice',state.notice)
  }
  private updateBrakes(brakes:NonNullable<Simulation['brakes']>){
    const {regen,air,cutOut}=brakes
    const panel=$('#brake-blend',this.root)
    const button=$('[data-act=regen]',this.root)
    const action=cutOut?'복귀':'개방'
    const state=cutOut?'개방':regen>0?'작동':'대기'
    if(panel.dataset.state!==state){
      panel.dataset.state=state
      this.put('regen-state','회생 '+state)
      this.put('regen-action',action)
      button.title='회생제동 '+action+' (I)'
      button.setAttribute('aria-label',button.title)
    }
    button.toggleAttribute('hidden',this.sim.mode==='ride')
    this.put('regen-level',brakeLevel(regen))
    this.put('air-level',brakeLevel(air))
  }
  private updateGuide(reading?:GuideReading){
    const panel=$('#drive-guide',this.root)
    panel.toggleAttribute('hidden',!reading)
    const sim=this.sim
    this.put('trip-dest',reading&&sim.stopped?sim.current.stop.name+' 정차 중':sim.final.stop.name+'행')
    if(!reading)return
    const {pass,next,signal}=reading
    $('#guide-pass',panel).toggleAttribute('hidden',!pass)
    $('#guide-pass',panel).classList.toggle('near',!!pass&&pass.distance<1500)
    if(pass){
      this.put('pass-name',pass.name)
      this.put('pass-distance',ahead(pass.distance))
      const label=pass.basis==='예상'?'도달 예상':pass.basis==='추정'?'추정 목표':'목표'
      this.put('pass-time',label+' '+formatTime(pass.time))
    }
    const row=$('#guide-limit',panel)
    row.toggleAttribute('hidden',!next)
    if(!next)return
    const notice=signal?.braking?'방호제동':next.decelerate?'감속 예고':''
    row.classList.toggle('caution',!!notice)
    row.classList.toggle('near',!!notice||next.distance<700)
    this.put('limit-kind',signal?signal.system+' 정지':next.kind==='curve'?'곡선 제한':'다음 제한')
    this.put('upcoming-limit',next.limit+' km/h')
    this.put('limit-notice',notice)
    this.put('limit-distance',signal?'':ahead(next.distance)+' 앞')
  }
  update(rate:number){
    const sim=this.sim
    if(sim.derailment){
      $('#heads-up',this.root).hidden=true
      $('#hud-return',this.root).hidden=true
      return
    }
    if(this.hidden)return
    const d=sim.remaining,v=sim.velocity
    const auto=sim.mode==='ride'
    const origin=sim.course.line.code.startsWith('K')&&!sim.plan.service?sim.environmentStart:this.clock
    const guide=sim.brakes&&!auto?
      (this.guide??=new DriveGuide(sim)).read(origin/1000+32400+sim.elapsed):undefined
    if(sim.brakes)this.updateGuide(guide)
    const reversing=sim.reverser===-1&&sim.phase==='driving'
    const risk=guide?.risk??0,limit=reversing?reverseLimit:guide?.limit??sim.lineSpeed
    const ideal=Math.round(Math.min(limit,sim.reference))
    const stopped=sim.stopped
    const nearTerminus=sim.current.index===sim.final.index
    const current=sim.current.stop
    const target=nearTerminus?current:sim.target.stop
    const shown=stopped&&!guide?current:target
    const when=nearTerminus?tr('終点','Last stop'):guide?'정차 목표':stopped?tr('停車中','At'):d<160?tr('まもなく','Arriving'):tr('次は','Next')
    this.put('when',when)
    this.put('next-name',stationName(shown))
    this.put('next-id',displayCode(shown.code))
    this.put('meters',nearTerminus?tr('到着','Arrived'):guide?ahead(Math.abs(d))+(d<0?' 초과':''):stopped?tr('次は ','Next · ')+stationName(target):km(Math.abs(d)))
    this.rail.style.width=(nearTerminus?100:sim.progress*100)+'%'
    this.put('kmh',String(Math.round(v)))
    this.put('limit',String(limit))
    this.put('notch',sim.notch===-9&&(isEnglish()||isKorean())?'EB':notchLabel(sim.notch))
    this.put('brake-kind',sim.notch===0?tr('惰行','Coast'):sim.notch>0?tr('力行','Power'):tr('制動','Brake'))
    this.arc.style.strokeDasharray=(Math.min(1,v/Math.max(80,limit))*100)+' 100'
    const overspeed=risk>0||sim.phase==='driving'&&(guide?.signal?v>limit:sim.overLimit)
    this.root.classList.toggle('overspeed',overspeed)
    this.root.dataset.ctrl=sim.notch<0?'brake':sim.notch>0?'power':'coast'
    this.put('ideal',String(ideal))
    this.put('braking',tr('制動距離','Braking')+' '+Math.round(sim.brakingDistance)+' m')
    this.put('time-rate',rate+'×')
    const changeover=sim.changeover
    if(changeover)this.updateChangeover(changeover)
    if(sim.brakes)this.updateBrakes(sim.brakes)
    this.put('watch',jst(origin+sim.elapsed*1000))
    const state=$('#state-pill')
    const buzzing=sim.buzzer>0
    const label=buzzing?'문 닫힘 부저 '+(Math.ceil(sim.buzzer*10)/10).toFixed(1)+'초':
      reversing?(sim.atReverseBoundary?'후진 한계':'후진 중'):sim.ato?(sim.phase==='closed'?'ATO 출발 대기':sim.autoBraking?'ATO 제동':'ATO 운전'):sim.phase==='driving'?
      (sim.autoBraking?tr('自動制動','Auto braking'):auto?tr('自動運転','Automatic'):tr('手動運転','Manual')):tr(...labels[sim.phase])
    const side=sim.phase==='open'||sim.phase==='opening'?(sim.course.doorSide(sim.current)>0?tr('右側 ',' · right'):tr('左側 ',' · left')):''
    state.classList.toggle('alarm',sim.phase==='missed'||overspeed)
    state.classList.toggle('buzzing',buzzing)
    state.classList.toggle('derail-risk',risk>0)
    if(risk>0)state.style.setProperty('--risk',Math.ceil(risk*100)+'%')
    this.put('state-label',risk>0?(isKorean()?'감속 · 탈선 위험':tr('減速・脱線の危険','Slow down · Derailment risk')):isEnglish()?label+side:side+label)
    const brake=sim.phase==='driving'&&v>ideal+2&&!sim.driverAssist&&!sim.ato&&!guide?.signal?.braking
    const due=sim.stopped?sim.departureTime:sim.arrivalTime
    const other=sim.stopped&&sim.plan.service?.times[sim.current.i]?.[4]
    const timing=due?(other?other+' 대피 · ':'')+(sim.stopped?'출발 ':'도착 ')+formatTime(due)+
      (sim.serviceTime>due?' · '+Math.floor(sim.serviceTime-due)+'초 지연':''):''
    const blocked=changeover?.tractionBlocked&&!changeover.neutral
    const direction=directionHint(sim,this.powerKey)
    const cue=direction?direction.cue:!sim.brakes&&sim.phase==='missed'?tr('停止位置を修正してください','Adjust your stopping position'):
      auto?timing:sim.phase==='open'?tr('ドアを閉めて発車準備','Close the doors to depart'):
      sim.phase==='closing'?tr('ドアが閉まります','Doors closing'):sim.phase==='closed'?(blocked?changeover.notice:tr('力行で発車','Apply power to depart')):
      sim.phase==='stopped'?tr('ドアを開けましょう','Open the doors'):
      sim.phase==='driving'&&sim.speed<.035&&d<20?tr('停止位置まで '+d.toFixed(1)+' m',Math.abs(d).toFixed(1)+(d<0?' m past the stop marker':' m to the stop marker')):
      brake?tr('ブレーキ　目安 '+ideal+' km/h','Brake to '+ideal+' km/h'):timing
    const departureKey=blocked?(changeover.canSwitchPower?'J':'K'):this.powerKey
    const kbd=this.touch?'':direction?direction.key:auto?'':sim.phase==='open'||sim.phase==='stopped'?this.doorKey:sim.phase==='closed'?departureKey:brake?this.brakeKey:''
    const hint=$('#hint')
    hint.hidden=!cue
    hint.classList.toggle('timing',cue===timing)
    if(cue&&hint.dataset.cue!==cue+kbd){
      hint.innerHTML=escape(cue)+(kbd?'<kbd>'+kbd+'</kbd>':'')
      hint.dataset.cue=cue+kbd
    }
    if(auto){
      const wait=Math.ceil(Math.max(0,sim.dwell)+4.5)
      const info=sim.phase==='open'&&!sim.following?tr('発車まで '+wait+' 秒','Departs in '+wait+' s'):tr('停車駅を確認','View stops')
      if(sim.plan.train?.basis==='live'){
        const follow=$('#follow')
        follow.setAttribute('aria-pressed',String(sim.followEnabled))
        follow.classList.toggle('following',sim.following)
        follow.textContent=sim.following?tr('● 実位置を参照中　'+sim.referenceAge+' 秒前','● Live position · '+sim.referenceAge+' s ago'):
          sim.followEnabled?tr('位置参照 待機中','Awaiting live position'):tr('位置参照 オフ','Live position off')
      }
      const el=$('#ride-info')
      if(el.dataset.cue!==info){
        el.dataset.cue=info
        el.innerHTML=icon('Route',15)+info+icon('ChevronRight',14)
      }
    }else{
      const correction=!sim.brakes&&(sim.phase==='missed'||(sim.phase==='driving'&&sim.speed<.025&&Math.abs(d)<20))
      const missed=!!sim.brakes&&sim.phase==='missed'
      const available=sim.brakes?sim.phase!=='end':sim.phase==='closed'||sim.phase==='driving'
      // The power button also releases the brake one notch at a time.
      const inhibitPower=sim.notch>=0&&(!!blocked||sim.reverser===0||sim.atReverseBoundary||(missed&&sim.reverser!==-1)||!!sim.brakes&&!sim.tractionReady)
      const directionLocked=sim.ato||sim.speed!==0||sim.notch!==0
      const key=sim.phase+correction+sim.driverAssist+available+sim.canDispatch+sim.ato+inhibitPower+
        sim.reverser+directionLocked+sim.headlight+sim.foglight+sim.autoDoors+buzzing
      if(key!==this.prev){
        this.prev=key
        if(sim.brakes){
          for(const [i,b] of all<HTMLButtonElement>('#reverser button',this.root).entries()){
            b.disabled=directionLocked
            b.setAttribute('aria-pressed',String(sim.reverser===1-i))
          }
          $('[data-act=door-auto]').setAttribute('aria-pressed',String(sim.autoDoors))
          $('[data-act=headlight]').setAttribute('aria-pressed',String(sim.headlight))
          $('[data-act=foglight]').setAttribute('aria-pressed',String(sim.foglight))
        }
        const ato=$<HTMLButtonElement>('#ato')
        ato.hidden=!sim.atoAvailable
        if(!ato.hidden){
          ato.disabled=(!sim.canDispatch||buzzing)&&!sim.ato
          ato.textContent=sim.ato?'ATO 해제':'ATO 출발'
          ato.setAttribute('aria-pressed',String(sim.ato))
          ato.title=sim.ato?'자동운전 해제 (F)':'부저가 끝나고 전진·노치 N에서 다음 정차역까지 자동운전 (F)'
        }
        const button=$<HTMLButtonElement>('#door')
        button.disabled=!correction&&!['open','closed','stopped'].includes(sim.phase)
        const label=correction?tr('停止位置を修正','Adjust stop'):sim.phase==='open'?tr('ドアを閉める','Close doors'):sim.phase==='driving'||missed?tr('ドア閉鎖中','Doors locked'):
          sim.phase==='closing'?tr('閉扉中','Closing doors'):sim.phase==='opening'?tr('開扉中','Opening doors'):tr('ドアを開ける','Open doors')
        button.title=button.disabled?label:label+(this.doorKey&&tr('（Space）',' (Space)'))
        button.innerHTML=icon(correction?'RotateCcw':sim.phase==='open'?'DoorClosed':'DoorOpen',16)+label
        all<HTMLButtonElement>('.keys-drive button,[data-act=emergency]').forEach(b=>b.disabled=!available)
        if(inhibitPower)$<HTMLButtonElement>('[data-act=power]').disabled=true
        $('#assist').setAttribute('aria-pressed',String(sim.driverAssist))
      }
    }
    if(sim.elapsed-this.stamp>5)$('#leg-score').hidden=true
    this.touch?.update()
  }
  route(){
    const sim=this.sim,l=sim.course.line,train=sim.plan.train
    const dest=stationName(sim.final.stop)
    const source=sim.plan.service&&train?train.number+' · '+train.type:train?tr(train.number+' から開始（'+basis(train)+'）','Started on train '+train.number+' ('+basis(train)+')'):tr('フリー走行','Free play')
    const container=$('#route-layer')
    container.hidden=false
    container.innerHTML=`<article class="glass route-board">
      <header>${badge(l,l.code)}<b>${escape(lineName(l.code))}${escape(tr('　'+dest+'行',' to '+dest))}</b>${act('route-close',tr('閉じる','Close'),'X')}</header>
      <p>${escape(modelName(l))}${tr(' ・ ',' · ')}${l.train.count}${tr('両　 ',' cars · ')}${escape(source)}</p>
      ${verticalProfile(sim)}
      <div class="call-list">${sim.calls.map(s=>{
        const state=s.index<sim.current.index?'past':s.index===sim.current.index?'now':s.index===sim.target.index?'next':''
        const call=sim.plan.service?.times[s.i]
        const depth=s.platformDepth
        const meters=depth==null?'':Math.abs(depth).toFixed(1)+' m'
        const height=depth==null?'':tr((depth>0?'地下':'地上')+meters,depth===0?'Ground level':meters+(depth>0?' deep':' above ground'))
        return `<div class="call ${state}"><span><i></i></span><small>${displayCode(s.stop.code)}</small><b>${escape(stationName(s.stop))}</b>
          <em>${call?(call[4]?'대피 '+escape(call[4])+' · ':'')+formatTime(call[2]||call[1]):state==='now'?sim.stopped?tr('停車中','Stopped'):tr('出発済','Departed'):state==='next'?tr('次の停車駅','Next stop'):height||(Math.abs(s.stop.d-sim.calls[0].stop.d)/1000).toFixed(1)+' km'}</em></div>`
      }).join('')}</div>
      <div class="route-footer"><span>${Math.round(sim.distanceTravelled).toLocaleString(tr('ja-JP','en-US'))} m ${tr('走行','traveled')}</span><button data-act="route-close">${tr('走行に戻る','Back to trip')} ${icon('ArrowRight',16)}</button></div>
      <div class="identity-notice menu-identity">${identityNotice()}</div>
    </article>`
    $('.call.now')?.scrollIntoView({block:'center'})
  }
  private incidentReport(incident:NonNullable<Simulation['derailment']>){
    const {line,stations}=this.sim.course
    // Include intermediate stations skipped by an express, in travel order.
    const next=stations.findIndex(s=>s.d>=incident.position)
    const index=next<0?stations.length-1:Math.max(1,next)
    const segment=stationName(stations[index-1].stop)+' → '+stationName(stations[index].stop)
    const cause=incident.cause==='overspeed'?(isKorean()?'제한속도 초과':tr('速度超過','Overspeed')):
      incident.cause==='buffer'?(isKorean()?'차막이 충돌':tr('車止めに衝突','Buffer stop collision')):
      (isKorean()?'열차 충돌':tr('列車衝突','Train collision'))
    return `<article class="glass menu-board incident-report" role="dialog" aria-labelledby="incident-title">
      <div class="pause-title">${icon('CircleAlert',29)}
        <h2 id="incident-title">${isKorean()?'탈선으로 운행 종료':tr('脱線により運転終了','Trip ended · Derailment')}</h2>
      </div>
      <div class="incident-route">${badge(line)}<span>${escape(lineName(line.code))} · ${escape(segment)}</span></div>
      <dl>
        <div><dt>${isKorean()?'사고 원인':tr('事故原因','Cause')}</dt><dd>${cause}</dd></div>
        <div><dt>${isKorean()?'사고 당시 속도':tr('事故時の速度','Speed at incident')}</dt><dd>${incident.speed.toFixed(1)} km/h</dd></div>
        <div><dt>${isKorean()?'제한속도':tr('制限速度','Speed limit')}</dt><dd>${incident.limit} km/h</dd></div>
      </dl>
      <div class="incident-actions">
        <button class="btn amber" data-act="rewind">${icon('RotateCcw',17)}${isKorean()?'이전으로 돌아가기':tr('脱線前に戻る','Back before the derailment')}</button>
        <button class="btn light" data-act="restart">${icon('Play',17)}${tr('最初からやり直す','Restart trip')}</button>
        <button class="btn light" data-act="exit">${icon('MapIcon',17)}${tr('路線マップに戻る','Back to network map')}</button>
      </div>
      <div class="identity-notice menu-identity">${identityNotice()}</div>
    </article>`
  }
  pause(end=false){
    this.resetFps()
    const s=this.sim,line=s.course.line
    const layer=$('#pause-layer')
    layer.hidden=false
    layer.classList.remove('at-scene')
    if(end&&s.derailment){
      layer.innerHTML=this.incidentReport(s.derailment)
      layer.classList.add('at-scene')
      $('button[data-act=rewind]',layer).focus({preventScroll:true})
      return
    }
    const dest=stationName(s.final.stop)
    const summary=`${lineName(line.code)}${tr('　',' · ')}${stationName(s.plan.line.stops[s.plan.start])} → ${dest}`
    const manual=s.results.filter(r=>!r.automatic)
    const average=manual.length?Math.round(manual.reduce((n,r)=>n+r.score,0)/manual.length):0
    layer.innerHTML=`<article class="glass menu-board">
       <div class="pause-title">${badge(line,line.code)}<div><h2>${end?escape(tr(dest+' に到着','Arrived at '+dest)):tr('一時停止','Paused')}</h2><small>${escape(summary)}</small></div></div>
       <div class="resume-stats"><div><b>${(s.distanceTravelled/1000).toFixed(2)}</b> km<span>${tr('走行距離','Distance')}</span></div>
         <div><b>${Math.floor(s.elapsed/60)}:${String(Math.floor(s.elapsed%60)).padStart(2,'0')}</b><span>${tr('経過時間','Elapsed time')}</span></div>
         <div><b>${manual.length?average:s.results.length}</b> ${manual.length?tr('点',average===1?'pt':'pts'):tr('駅','')}<span>${manual.length?tr('平均停車スコア','Avg. stop score'):tr('停車回数','Stops made')}</span></div></div>
       ${end?`<button class="btn amber" data-act="turn">${icon('ArrowUpDown',18)}${tr('反対方面へ折り返す','Start the return trip')}</button>`:`<button class="btn amber" data-act="resume">${icon('Play',18)}${tr('走行を再開','Resume trip')}</button>`}
       <button class="btn light" data-act="restart">${icon('RotateCcw',17)}${tr('最初からやり直す','Restart trip')}</button>
       <button class="btn light" data-act="exit">${icon('MapIcon',17)}${tr('路線マップに戻る','Back to network map')}</button>
       <div class="menu-tools">${act('help',tr('操作方法','How to play'),'CircleHelp')}${act('settings',tr('設定','Settings'),'Settings')}${act('sound',tr('音声切替','Toggle sound'),prefs.muted?'VolumeOff':'Volume2')}${act('full',tr('全画面','Toggle fullscreen'),'Fullscreen')}</div>
       <div class="identity-notice menu-identity">${identityNotice()}</div>
    </article>`
  }
}
