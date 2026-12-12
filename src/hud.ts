import type {CameraType} from './game.ts'
import {icon,action,badge,escape,basis,$,all,prefs,identityNotice,operatorLabel,type Icon} from './ui.ts'
import {displayCode,displayLine} from './identity.ts'
import {type Simulation, notchLabel} from './simulation.ts'
import {clamp,jst,km} from './lines.ts'

export const views:[CameraType,string,Icon][]=[
  ['cab','運転台','Gauge'],['passenger','客室','Armchair'],['window','窓際','Eye'],['exterior','車外','TrainFront'],['front','前面','Route']
]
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
  return '<div class="profile"><div><b>走行区間の高低差</b><span>推定勾配 '+(grade>0?'+':'')+grade.toFixed(1)+'‰</span></div>'+
    '<svg viewBox="0 0 320 53" role="img" aria-label="駅の標高と推定勾配。高低差を強調した図です。">'+
    '<path d="'+trace+'L316 53H4Z" fill="var(--route)" opacity=".13"/>'+
    '<path d="'+trace+'" stroke="var(--route)" stroke-width="1.8" stroke-linejoin="round" fill="none"/>'+dots+
    '<circle cx="'+x(sim.position)+'" cy="'+y(current)+'" r="4.25" fill="#0d1620" stroke="var(--route)" stroke-width="2.5"/></svg>'+
    '<div><small>'+sim.calls[0].stop.name+'</small><small>高低差を強調・概算</small><small>'+sim.final.stop.name+'</small></div></div>'
}
const act=(id:string,title:string,ic:Icon,cls='')=>`<button class="ib ${cls}" data-act="${id}" title="${title}" aria-label="${title}">${icon(ic,19)}</button>`
const labels={open:'ドア開',closing:'ドア閉扉中',closed:'発車準備完了',driving:'走行中',stopped:'停車',opening:'ドア開扉中',missed:'停止位置超過',end:'終点'}
const gauge=`<svg class="speed-scale" viewBox="0 0 164 110" aria-hidden="true">
  <path id="gauge-bg" d="M 17,102 A 69,69 0 1 1 147,102" pathLength="100"/>
  <path id="gauge-fill" d="M 17,102 A 69,69 0 1 1 147,102" pathLength="100"/>
  ${Array.from({length:31},(_,i)=>{
    const a=(-200.17+220.34*i/30)*Math.PI/180,x=Math.cos(a),y=Math.sin(a),r=60-(i%5===0?6:2)
    return `<path d="M ${82+x*r} ${79+y*r} L${82+x*60} ${79+y*60}" stroke="${i%5===0?'#c0c9d1':'#758394'}" stroke-width="1.5"/>`
  }).join('')}
  </svg>`
function gaugeHTML(){
  return `<div class="speedo glass">
      <div class="dial">${gauge}<div><strong id="kmh">0</strong><small>km/h</small></div></div>
      <div class="drive-metrics">
        <div class="speed-limit" title="制限速度（km/h）"><span id="limit">65</span></div>
        <div class="notch"><b id="notch">N</b><span id="brake-kind">惰行</span></div>
      </div>
      <div id="guidance"><span>目安 <b id="ideal"></b> km/h</span><span id="braking"></span></div>
    </div>`
}
export class Hud {
  root:HTMLElement
  private sim:Simulation
  private clock=0
  private prev=''
  private text=new Map<string,HTMLElement>()
  private rail:HTMLElement
  private arc:SVGElement
  private stamp=0
  hidden=false
  constructor(game:HTMLElement,sim:Simulation,start:number){
    this.root=game;this.sim=sim;this.clock=start
    const line=sim.course.line
    game.style.setProperty('--route',line.color)
    game.innerHTML=`
      <canvas id="view" aria-label="地下鉄の3Dシミュレーター"></canvas>
      <div id="heads-up">
        <div class="game-top">
          <div class="trip-context">
          <button class="trip glass" data-act="line" title="停車駅と走行位置">
            <div class="trip-title"></div>
            <div class="next-stop"><span id="when">次は</span><b id="next-name"></b><small id="next-id"></small><em id="meters"></em></div>
            <div id="journey-progress"><i></i></div>
          </button>
          <div class="identity-notice hud-identity"><span id="hud-operator"></span>${identityNotice}</div>
          </div>
          <div class="right-tools">
            <div class="glass game-buttons">
              <time id="watch"></time>
              <button id="time-rate" class="ib" data-act="speed" title="時間倍率（T）">1×</button>
              ${act('pause','一時停止（P）','Pause')}${action('sound','Volume2','サウンド（M）',18,'sound')}
              ${act('hide','HUD 表示切り替え（H）','EyeOff')}
              ${act('pause','メニュー（Esc）','Settings','game-settings')}
              ${act('chart','現在地と運行マップ（G）','MapIcon')}
            </div>
            <div id="state-pill" class="glass"><i></i><span></span></div>
            <div id="in-car" class="glass" hidden>
              ${act('prev-car','前の号車','ChevronLeft')}
              <span id="car-id"></span>
              ${act('next-car','後ろの号車','ChevronRight')}
              <button data-act="seat" id="sit">座る</button>
            </div>
          </div>
        </div>
        <div class="drive-bottom">
          ${gaugeHTML()}
          <div class="views-and-action">
            <div id="hint" class="glass"></div>
            <div class="glass views">${views.map(([key,label,ic],i)=>`<button type="button" data-view="${key}" aria-label="${label}視点" title="${label}（${i+1}）">${icon(ic,17)}<span>${label}</span></button>`).join('')}</div>
          </div>
          <div class="console glass">
            <button id="mode-swap" data-act="swap" title="乗車・運転の切り替え（C）"></button>
            <div id="driver">
              <button class="key-action" data-act="door" id="door"></button>
              <div class="keys-drive">
                <button data-act="brake" title="ブレーキ側（↓ / S）" aria-label="ブレーキ">${icon('ChevronsDown',19)}<span>制動</span></button>
                <button data-act="neutral" title="惰行（N）" aria-label="惰行">N</button>
                <button data-act="power" title="力行側（↑ / W）" aria-label="力行">${icon('ChevronsUp',19)}<span>力行</span></button>
              </div>
              <div class="grid-n"><button data-act="emergency">非常</button><button data-act="assist" id="assist">ブレーキ補助</button></div>
            </div>
            <button id="ride-info" data-act="line"></button>
            <button id="follow" data-act="follow" hidden></button>
          </div>
        </div>
        <div id="leg-score" class="glass" hidden></div>
      </div>
      <button id="capture-credit" type="button" class="capture-credit" data-act="hide" aria-label="非公式・個人制作。HUD を表示">非公式・個人制作</button>
      <button data-act="hide" id="hud-return" aria-label="HUD を表示" hidden>${icon('Eye',18)}</button>
      <div id="pause-layer" hidden></div>
      <div id="route-layer" hidden></div>`
    this.rail=$('#journey-progress i',game)
    this.arc=game.querySelector<SVGElement>('#gauge-fill')!
    this.identity()
    this.mode()
  }
  private identity(){
    const sim=this.sim,line=sim.course.line
    $('.trip-title',this.root).innerHTML=`${badge(line,line.code)}<span class="trip-name">${displayLine(line.code).name}</span>
      <span class="trip-dest">${escape(sim.destination)}行</span>${icon('ChevronDown',16)}`
    $('#hud-operator',this.root).innerHTML=operatorLabel(line.code)
    this.put('next-id',displayCode((sim.stopped?sim.current:sim.target).stop.code))
  }
  private put(id:string,value:string){
    let el=this.text.get(id);if(!el){el=$('#'+id,this.root);this.text.set(id,el)}
    if(el.textContent!==value)el.textContent=value
  }
  mode(){
    const sim=this.sim,ride=sim.mode==='ride'
    this.root.dataset.mode=sim.mode
    $('#mode-swap').innerHTML=`${icon(ride?'Armchair':'Gauge',17)}<span>${ride?'乗車中':'手動運転'}</span><b>${ride?'運転する':'乗車に戻る'}</b>${icon('ArrowRight',14)}`
    $('#driver').hidden=ride
    $('#ride-info').hidden=!ride
    $('#follow').hidden=!ride||sim.plan.train?.basis!=='live'
    this.prev=''
  }
  view(key:CameraType,car=0,sitting=false){
    all('[data-view]',this.root).forEach(b=>b.setAttribute('aria-pressed',String(b.dataset.view===key)))
    $('#in-car').hidden=key!=='passenger'&&key!=='window'
    this.put('car-id',(car+1)+' 号車')
    this.put('sit',sitting?'立つ':'座る')
    $<HTMLButtonElement>('[data-act=prev-car]').disabled=car<=0
    $<HTMLButtonElement>('[data-act=next-car]').disabled=car>=this.sim.course.line.train.count-1
  }
  toggle(){
    this.hidden=!this.hidden
    $('#heads-up').hidden=this.hidden
    $('#hud-return').hidden=!this.hidden
  }
  arrival(){
    const r=this.sim.results.at(-1)
    if(!r||this.sim.mode==='ride')return
    const box=$('#leg-score')
    box.innerHTML=`<b>${r.name}　停車</b><span>${r.corrected?'位置修正':(r.error>=0?'+':'')+r.error.toFixed(2)+' m'}</span><strong>${r.score} 点</strong>`
    box.hidden=false;this.stamp=this.sim.elapsed
  }
  update(rate:number){
    const sim=this.sim
    if(this.hidden)return
    const d=sim.remaining,v=sim.velocity,limit=sim.lineSpeed
    const stopped=sim.stopped
    const auto=sim.mode==='ride'
    const nearTerminus=sim.current.index===sim.final.index
    const current=sim.current.stop
    const target=nearTerminus?current:sim.target.stop
    const shown=stopped?current:target
    const when=nearTerminus?'終点':stopped?'停車中':d<160?'まもなく':'次は'
    this.put('when',when)
    this.put('next-name',shown.name)
    this.put('next-id',displayCode(shown.code))
    this.put('meters',nearTerminus?'到着':stopped?'次は '+target.name:km(Math.abs(d)))
    this.rail.style.width=(nearTerminus?100:sim.progress*100)+'%'
    this.put('kmh',String(Math.round(v)))
    this.put('limit',String(limit))
    this.put('notch',notchLabel(sim.notch))
    this.put('brake-kind',sim.notch===0?'惰行':sim.notch>0?'力行':sim.notch===-9?'制動':'制動')
    this.arc.style.strokeDasharray=(Math.min(1,v/Math.max(80,limit))*100)+' 100'
    this.root.classList.toggle('overspeed',sim.overLimit&&sim.phase==='driving')
    this.root.dataset.ctrl=sim.notch<0?'brake':sim.notch>0?'power':'coast'
    this.put('ideal',String(Math.round(sim.reference)))
    this.put('braking','制動距離 '+Math.round(sim.brakingDistance)+' m')
    this.put('time-rate',rate+'×')
    this.put('watch',jst(this.clock+sim.elapsed*1000))
    const state=$('#state-pill')
    const label=sim.phase==='driving'?(sim.autoBraking?'自動制動':auto?'自動運転':'手動運転'):labels[sim.phase]
    $('span',state).textContent=(sim.phase==='open'||sim.phase==='opening'?sim.current.side>0?'右側 ':'左側 ':'')+label
    state.classList.toggle('alarm',sim.phase==='missed'||sim.overLimit&&sim.phase==='driving')
    const ideal=Math.round(sim.reference)
    const cue=sim.phase==='missed'?'停止位置を修正してください':
      auto?'':sim.phase==='open'?'ドアを閉めて発車準備':sim.phase==='closing'?'ドアが閉まります':sim.phase==='closed'?'力行で発車':
      sim.phase==='stopped'?'ドアを開けましょう':sim.phase==='driving'&&sim.speed<.035&&d<20?'停止位置まで '+d.toFixed(1)+' m':
      sim.phase==='driving'&&v>ideal+2&&!sim.driverAssist?'ブレーキ　目安 '+ideal+' km/h':''
    const kbd=sim.phase==='open'||sim.phase==='stopped'?'Space':sim.phase==='closed'?'↑':cue.startsWith('ブレーキ')?'↓':''
    const hint=$('#hint')
    hint.hidden=!cue
    if(cue&&hint.dataset.cue!==cue){
      hint.innerHTML=escape(cue)+(kbd?'<kbd>'+kbd+'</kbd>':'')
      hint.dataset.cue=cue
    }
    if(auto){
      const info=sim.phase==='open'?(sim.following?'停車駅を確認':'発車まで '+Math.ceil(Math.max(0,sim.dwell)+4.5)+' 秒'):'停車駅を確認'
      if(sim.plan.train?.basis==='live'){
        const follow=$('#follow')
        follow.setAttribute('aria-pressed',String(sim.followEnabled))
        follow.classList.toggle('following',sim.following)
        follow.textContent=sim.following?'● 実位置を参照中　'+sim.referenceAge+' 秒前':
          sim.followEnabled?'位置参照 待機中':'位置参照 オフ'
      }
      const el=$('#ride-info')
      if(el.dataset.cue!==info){
        el.dataset.cue=info
        el.innerHTML=icon('Route',15)+info+icon('ChevronRight',14)
      }
    }else{
      const correction=sim.phase==='missed'||(sim.phase==='driving'&&sim.speed<.025&&Math.abs(d)<20)
      const available=sim.phase==='closed'||sim.phase==='driving'
      const key=sim.phase+correction+sim.driverAssist+available
      if(key!==this.prev){
        this.prev=key
        const button=$<HTMLButtonElement>('#door')
        button.disabled=!correction&&!['open','closed','stopped'].includes(sim.phase)
        const label=correction?'停止位置を修正':sim.phase==='open'?'ドアを閉める':sim.phase==='driving'?'ドア閉鎖中':
          sim.phase==='closing'?'閉扉中':sim.phase==='opening'?'開扉中':'ドアを開ける'
        button.innerHTML=icon(correction?'RotateCcw':sim.phase==='open'?'DoorClosed':'DoorOpen',16)+label
        all<HTMLButtonElement>('.keys-drive button,[data-act=emergency]').forEach(b=>b.disabled=!available)
        $('#assist').setAttribute('aria-pressed',String(sim.driverAssist))
      }
    }
    if(sim.elapsed-this.stamp>5)$('#leg-score').hidden=true
  }
  route(){
    const sim=this.sim,c=sim.course,l=c.line
    const container=$('#route-layer')
    container.hidden=false
    container.innerHTML=`<article class="glass route-board">
      <header>${badge(l,l.code)}<b>${displayLine(l.code).name}　${sim.destination}行</b>${act('route-close','閉じる','X')}</header>
      <p>${l.model} ・ ${l.train.count}両　 ${sim.plan.train?escape(sim.plan.train.number)+' から開始（'+basis(sim.plan.train)+'）':'フリー走行'}</p>
      ${verticalProfile(sim)}
      <div class="call-list">${sim.calls.map(s=>{
        const state=s.index<sim.current.index?'past':s.index===sim.current.index?'now':s.index===sim.target.index?'next':''
        const depth=s.platformDepth
        const height=depth==null?'':(depth>0?'地下':'地上')+Math.abs(depth).toFixed(1)+' m'
        return `<div class="call ${state}"><span><i></i></span><small>${displayCode(s.stop.code)}</small><b>${s.stop.name}</b>
          <em>${state==='now'?sim.stopped?'停車中':'出発済':state==='next'?'次の停車駅':height||(Math.abs(s.stop.d-sim.calls[0].stop.d)/1000).toFixed(1)+' km'}</em></div>`
      }).join('')}</div>
      <div class="route-footer"><span>${Math.round(sim.distanceTravelled).toLocaleString('ja-JP')} m 走行</span><button data-act="route-close">走行に戻る ${icon('ArrowRight',16)}</button></div>
      <div class="identity-notice menu-identity">${identityNotice}</div>
    </article>`
    $('.call.now')?.scrollIntoView({block:'center'})
  }
  pause(end=false){
    const s=this.sim,line=s.course.line
    const layer=$('#pause-layer')
    const summary=`${displayLine(line.code).name}　${s.plan.line.stops[s.plan.start].name} → ${s.destination}`
    layer.hidden=false
    const manual=s.results.filter(r=>!r.automatic)
    const average=manual.length?Math.round(manual.reduce((n,r)=>n+r.score,0)/manual.length):0
    layer.innerHTML=`<article class="glass menu-board">
       <div class="pause-title">${badge(line,line.code)}<div><h2>${end?s.destination+' に到着':'一時停止'}</h2><small>${summary}</small></div></div>
       <div class="resume-stats"><div><b>${(s.distanceTravelled/1000).toFixed(2)}</b> km<span>走行距離</span></div>
         <div><b>${Math.floor(s.elapsed/60)}:${String(Math.floor(s.elapsed%60)).padStart(2,'0')}</b><span>経過時間</span></div>
         <div><b>${manual.length?average:s.results.length}</b> ${manual.length?'点':'駅'}<span>${manual.length?'平均停車スコア':'停車回数'}</span></div></div>
       ${end?`<button class="btn amber" data-act="turn">${icon('ArrowUpDown',18)}反対方面へ折り返す</button>`:`<button class="btn amber" data-act="resume">${icon('Play',18)}走行を再開</button>`}
       <button class="btn light" data-act="restart">${icon('RotateCcw',17)}最初からやり直す</button>
       <button class="btn light" data-act="exit">${icon('MapIcon',17)}路線マップに戻る</button>
       <div class="menu-tools">${act('help','操作方法','CircleHelp')}${act('settings','設定','Settings')}${act('sound','音声切替',prefs.muted?'VolumeOff':'Volume2')}${act('full','全画面','Fullscreen')}</div>
       <div class="identity-notice menu-identity">${identityNotice}</div>
    </article>`
  }
}
