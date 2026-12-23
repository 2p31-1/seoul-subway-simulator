import '@fontsource-variable/inter'
import '@fontsource/barlow-condensed/600.css'
import '../style.css'
import './style.css'
import {icon,$,prefs,savePrefs,toast,volumeIcon,escape,type Preferences} from '../ui.ts'
import {jst,pointAt,type Dir} from '../lines.ts'
import type {Game} from '../game.ts'
import {validTime,weatherNames,type Weather} from './environment.ts'
import {branchOptions} from './branches.ts'
import type {Mode,Simulation} from '../simulation.ts'
import {boardable,departure,routes,seoulNetwork,type Database} from './network.ts'
import {available,formatTime,type Booking} from './service.ts'
import {picker} from './diagram.ts'
import {lineOneCars} from '../train/fleet.ts'
import {MapView} from './map.ts'
import {installGuide,standalone} from './install.ts'
import {enterFullscreen,leaveFullscreen} from './fullscreen.ts'
import {touchScreen} from '../touch-hud.ts'
import {hasVoice} from './announcement.ts'
import * as store from './saved.ts'
import {device,reportAddress,soundState,words} from '../report.ts'
import {version} from '../../package.json'

async function init(){
  const db:Database=await (await fetch('./data/seoul.json')).json()
  const net=seoulNetwork(db)
  const parameters=new URLSearchParams(location.search)
  let key=parameters.get('route')||'K1'
  if(!Object.hasOwn(net,key))key='K1'
  let vehicle=lineOneCars.find(n=>n===parameters.get('vehicle'))??'312025'
  let index=net[key].home,dir:Dir=1
  let booking:Booking|undefined
  let game:Game|undefined,request=0
  // What the game goes along. Another line may be chosen meanwhile.
  let riding:Pick<store.Choice,'key'|'dir'|'booking'>={key,dir}
  const hub=document.querySelector('#app')!
  hub.innerHTML=`
    <section id="seoul">
      <header class="s-top">
        <div class="s-title"><i>${icon('TrainFront',25)}</i><div>서울 지하철 시뮬레이터<small>SEOUL SUBWAY SIMULATOR</small></div></div>
        <button id="resume" hidden>${icon('Play')} 운행 계속</button>
        <time id="kst"></time>
        <button class="ib" id="sound" aria-label="음소거"></button>
        <button class="ib" id="options" aria-label="설정">${icon('Settings')}</button>
        <button class="ib" id="guide" aria-label="도움말">${icon('CircleHelp')}</button>
      </header>
      <div class="s-layout">
        <aside>
          <div class="s-lines">${Object.values(net).filter(l=>/^K[1-9]$/.test(l.code)).map(l=>
            `<button style="--line:${l.color}" data-key="${l.code}" aria-label="${l.name}">${l.code[1]}</button>`).join('')}</div>
          <select id="regional" aria-label="수도권 전철 노선">
            <option value="">그 외 수도권 전철</option>
            ${Object.values(net).filter(l=>/^K[a-p]$/.test(l.code)).map(l=>`<option value="${l.code}">${l.name}</option>`).join('')}
          </select>
          <div id="s-vehicle"></div>
          <div class="s-form">
            <label id="vehicle-select" hidden>1호선 차량<select id="car-choice"></select></label>
            <label>운행 계통<select id="route"></select></label>
            <label>출발역<select id="station"></select></label>
            <div class="s-direction">운행 방향<div id="direction"></div></div>
          </div>
          <div class="s-departure">
            <label for="start-time">${icon('Clock',16)} 출발 시각</label>
            <input id="start-time" type="time" step="60" aria-label="자유 운행 출발 시각">
            <button id="start-live" title="현재 시각과 지정 시각 전환"></button>
          </div>
          <button id="schedule"></button>
          <div id="s-summary"></div>
          <div class="s-actions"><button id="ride">${icon('Armchair',20)} 탑승하기</button><button id="drive">${icon('Gauge',21)} 직접 운전</button></div>
        </aside>
        <div class="s-map">
          <canvas id="s-map" aria-label="수도권 전철 지도"></canvas>
          <button id="find">${icon('Search',18)} 역 이름 · 역번호 검색</button>
          <div class="s-zoom">
            <button id="zoom-in" title="확대">${icon('Plus')}</button><button id="zoom-out" title="축소">${icon('Minus')}</button>
            <button id="locate" title="출발역으로 이동">${icon('LocateFixed')}</button>
            <button id="fit" title="선택 노선 전체 보기">${icon('Scan')}</button>
          </div>
          <div id="saved" hidden>
            <button id="go-on">${icon('Play',22)}<span><b>계속하기</b><time></time><small></small></span></button>
            <button id="forget" aria-label="저장한 운행 지우기" title="저장한 운행 지우기">${icon('X',18)}</button>
          </div>
          <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">© OpenStreetMap contributors</a>
        </div>
      </div>
    </section>
    <section id="game" hidden></section>
    <dialog id="sheet"><form method="dialog"><button aria-label="닫기">${icon('X')}</button></form><article></article></dialog>
    <div id="loading" hidden><div class="loader">${icon('TrainFront',38)}<strong></strong><span></span><div><i></i></div><button>취소</button></div></div>
    <div class="glass" id="toast" role="status" hidden></div>`
  const dialog=$<HTMLDialogElement>('#sheet')
  const station=$<HTMLSelectElement>('#station'),route=$<HTMLSelectElement>('#route')
  const regional=$<HTMLSelectElement>('#regional')
  regional.onchange=()=>choose(regional.value||'K1')
  // Keep the selected direction when jumping between stops or branches.
  // choose() will still reverse at a terminus and on the Eungam loop.
  const selectStop=(k:string,i:number)=>choose(k,i,k[1]===key[1]?dir:1)
  const map=new MapView($('#s-map'),net,selectStop)
  let saved=store.kept(net)
  function showSaved(){
    $('#saved').hidden=!saved||!!game?.onMap
    if(!saved)return
    $('#saved small').textContent=net[saved.key].name+' '+saved.bound+' · '+store.place(saved)
    $('#saved time').textContent=store.when(saved.saved,Date.now())
  }
  showSaved()
  const startTime=$<HTMLInputElement>('#start-time')
  const startLive=$<HTMLButtonElement>('#start-live')
  const preset=()=>prefs.time||({real:'',day:'12:00',dusk:'18:00',night:'22:00'})[prefs.light]
  function syncDeparture(){
    const fixed=preset()
    startTime.value=fixed||jst(Date.now()).slice(0,5)
    startLive.textContent=fixed?'고정':'실시간'
    startLive.setAttribute('aria-pressed',String(!!fixed))
    startLive.title=fixed?'현재 시각으로 돌아가기':'지금 표시된 시각으로 고정'
  }
  function pinTime(value:string){
    prefs.time=validTime(value)?value:''
    prefs.light='real'
    savePrefs()
    syncDeparture()
  }
  startTime.onchange=()=>pinTime(startTime.value)
  startLive.onclick=()=>pinTime(preset()?'':startTime.value)
  syncDeparture()
  const clock=()=>{
    const now=jst(Date.now())
    $('#kst').textContent=now+' KST'
    if(!preset()&&document.activeElement!==startTime)startTime.value=now.slice(0,5)
  }
  clock();setInterval(clock,1000)
  function sound(toggle=true){
    if(toggle){prefs.muted=!prefs.muted;savePrefs();game?.applySettings()}
    for(const el of document.querySelectorAll('#sound, .sound'))el.innerHTML=volumeIcon(prefs.muted)
  }
  sound(false)
  const carChoice=$<HTMLSelectElement>('#car-choice')
  carChoice.innerHTML=lineOneCars.map(n=>'<option value="'+n+'">'+(n==='5111'?'5000':n.slice(0,3)+'000')+'호대 · '+n+'</option>').join('')
  carChoice.value=vehicle
  carChoice.onchange=()=>{vehicle=lineOneCars[carChoice.selectedIndex];showBooking(booking)}
  let freeSummary=''
  function showBooking(b?:Booking){
    booking=b
    $('.s-departure').hidden=!!b
    if(b){
      const calls=b.run[4].slice(b.at)
      const stopCount=calls.filter(c=>!!c[1]).length-Number(!!calls[0][1])
      $('#s-summary').textContent=stopCount+'개 구간 · '+formatTime(calls.at(-1)![1])+' 도착 예정'
    }else $('#s-summary').innerHTML=freeSummary
    const direct=key==='Ke'&&b?.run[1]==='직통'
    const first=key.startsWith('K1')
    $('#vehicle-select').hidden=!first
    $('#s-vehicle .s-spec b').textContent=first?carChoice.selectedOptions[0].text:(direct?'1000호대 직통':net[key].model)+' 전동차'
    const express=key==='K9X'||key==='K9'&&b?.run[1]==='급행'
    const car=vehicle==='312025'?'1':vehicle
    const art=first?(key==='K1G'?'1G-'+car:car):direct?'eX':express?'9X':
      key==='K2S'||key==='K2D'?key.slice(1):key[1]
    const preview=$<HTMLImageElement>('#s-vehicle img')
    preview.src='./art/seoul/'+art+'.webp'
    preview.alt=$('#s-vehicle .s-spec b').textContent??net[key].model
    const btn=$<HTMLButtonElement>('#schedule')
    btn.disabled=!available(key)
    btn.classList.toggle('booked',!!b)
    btn.textContent=b?formatTime(b.run[4][b.at][2])+' · '+b.run[0]+' '+b.run[1]+' · '+net[key].stops[b.run[4].at(-1)![0]-Number(key==='K9X')].name+'행':
      btn.disabled?'자유 운행 전용':key==='Kg'?'신분당선 시간표 · 운행 연결 추정　›':'시간표 · 운행 다이아 보기　›'
  }
  $('#schedule').onclick=()=>picker(dialog,net[key],index,dir,booking,showBooking,preset())
  function choose(k:string,i=net[k].home,d:Dir=1,center=true){
    const l=net[k],n=l.stops.length
    key=k;index=k==='K2'?i%(n-1):i;dir=d
    regional.value=/^K[a-p]/.test(k)?k.slice(0,2):''
    const origin=l.stops[index]
    const circular=k==='K2'
    const valid=(v:number)=>circular||(k==='K6'&&index<=6?v===1:index+v>=0&&index+v<n)
    if(!valid(dir))dir=dir===1?-1:1
    const dest=circular?origin:l.stops[dir===1?n-1:0]
    const next=(v:Dir)=>{
      const names=circular?[...l.stops.slice(0,-1),...l.stops.slice(0,-1)]:l.stops
      const start=circular&&v===-1?index+n-1:index
      for(let j=start+v;names[j];j+=v)if(boardable(k,names[j].name))return names[j].name
      return ''
    }
    $('#seoul').style.setProperty('--tint',l.color)
    for(const el of document.querySelectorAll<HTMLElement>('[data-key]'))el.setAttribute('aria-pressed',String(el.dataset.key===k.slice(0,2)))
    $('#s-vehicle').innerHTML=`
      <div class="s-name"><b>${l.name}</b><span>${l.operator}</span></div>
      <img alt="${l.model} 전동차">
      <div class="s-spec"><b>${l.model} 전동차</b><span>${l.train.count}량 편성</span></div>`
    showBooking()
    route.innerHTML=Object.keys(net).filter(id=>id[1]===k[1]).map(id=>`<option value="${id}">${routes[id][0]}</option>`).join('')
    route.value=k
    station.innerHTML=l.stops.map((s,j)=>!boardable(k,s.name)||circular&&j===n-1?'':`<option value="${j}">${s.code}　${s.name}${k==='K6'&&s.name==='응암'?(j===0?' · 순환 진입':' · 새절 방면'):''}</option>`).join('')
    station.value=String(index)
    $('#direction').innerHTML=([1,-1] as Dir[]).map(v=>{
      const name=circular?(v===1?'내선순환':'외선순환'):l.stops[v===1?n-1:0].name+(k==='K6'&&v===-1?'순환':'행')
      return `<button data-dir="${v}" aria-pressed="${v===dir}" ${valid(v)?'':'disabled'}>${name}<small>${valid(v)?next(v)+' 방면':'선택 불가'}</small></button>`
    }).join('')
    const calls=circular?n-1:l.stops.filter((s,j)=>(j-index)*dir>0&&boardable(k,s.name)).length
    const distance=circular?l.length:Math.abs(dest.d-origin.d)
    freeSummary=$('#s-summary').innerHTML=`${icon('Route',16)} ${circular?'한 바퀴 · ':''}${calls}개 구간 <i></i> ${(distance/1000).toFixed(1)} km`
    map.select(key,index,center)
  }
  const at=net[key].stops.findIndex(s=>s.name===parameters.get('station')&&boardable(key,s.name))
  choose(key,at>=0?at:net[key].home,parameters.get('dir')==='-1'?-1:1,parameters.has('route'))
  route.onchange=()=>{
    const k=route.value
    const j=net[k].stops.findIndex(s=>s.name===net[key].stops[index].name&&boardable(k,s.name))
    if(j>=0)choose(k,j,dir)
    else choose(k)
  }
  station.onchange=()=>choose(key,Number(station.value),dir)
  $('.s-lines').onclick=e=>{
    const k=(e.target as Element).closest('button')?.dataset.key
    if(k)choose(k)
  }
  $('#direction').onclick=e=>{
    const v=(e.target as Element).closest('button')?.dataset.dir
    if(v)choose(key,index,Number(v) as Dir,false)
  }
  $('#zoom-in').onclick=()=>map.scale(1.5)
  $('#zoom-out').onclick=()=>map.scale(1/1.5)
  $('#fit').onclick=()=>map.fit()
  $('#locate').onclick=()=>map.select(key,index)
  const open=(title:string,html:string)=>{
    $('article',dialog).innerHTML='<h2>'+title+'</h2>'+html
    dialog.showModal()
  }
  $('#find').onclick=()=>{
    open('역 검색','<input placeholder="서울역, 133, Seoul" autofocus><div class="s-results"></div>')
    const input=$<HTMLInputElement>('input',dialog)
    function filter(){
      const q=input.value.trim().toLowerCase()
      const results=$('.s-results')
      results.innerHTML=Object.values(net).flatMap(l=>l.stops.map((s,j)=>{
        if(!boardable(l.code,s.name)||l.code==='K2'&&j===43||![s.name,s.en,s.code].some(t=>t.toLowerCase().includes(q)))return ''
        return `<button data-place="${l.code}:${j}"><b style="background:${l.color}">${l.name.slice(0,2)}</b> ${escape(s.name)} <small>${s.code} · ${routes[l.code][0]}</small></button>`
      })).join('')||'<p>검색 결과가 없습니다.</p>'
      results.scrollTop=0
      results.onclick=e=>{
        const place=(e.target as Element).closest('button')?.dataset.place
        if(!place)return
        const [k,j]=place.split(':')
        dialog.close();selectStop(k,Number(j))
      }
    }
    input.oninput=filter;input.focus();filter()
  }
  function help(){
    const touch=touchScreen()?`<p><b>터치 운전</b><br>오른쪽 레버를 위로 밀면 역행, 아래로 당기면 제동입니다. 손을 떼도 노치는 유지됩니다. 레버 위쪽과 아래쪽을 짧게 누르면 한 칸씩, 길게 누르면 연속으로 움직이고 N을 누르면 타행합니다.<br>비상제동은 <b>비상</b>을 길게 누르거나 레버를 B8 아래로 끝까지 당겨 잠시 멈추면 걸립니다.<br><b>시점</b>에서 카메라와 열차 위치·시각표를, <b>운전대</b>에서 역전기·문·자동문·전조등·회생제동·승객 모드를, 오른쪽 위 <b>메뉴</b>에서 일시 정지·배속·소리·지도·정차역·설정을 엽니다.<br>문과 ATO, 전원·신호 전환 버튼은 쓸 수 있을 때 화면 아래에 나타납니다. 화면을 한 번 누르면 이름과 시각이 잠시 보이고, 드래그로 둘러보고 두 손가락으로 확대합니다. 레버 위치는 환경 설정의 왼손 배치에서 바꿉니다.</p><p><b>키보드</b></p>`:''
    open('조작 방법',`${touch}<p>승객 모드는 열차가 자동으로 운행합니다. 직접 운전에서는 Space로 문을 닫고 부저가 끝나면 W로 출발하세요. X로 자동문을 켜도 노치와 역전기는 그대로 유지됩니다.</p>
    <p><b>운전대</b><br>W 역행 쪽　S 제동 쪽　N 즉시 중립　1 · B · / 비상제동<br>한 번 누르면 한 칸, 길게 누르면 연속으로 이동합니다. A는 중립 쪽으로 한 칸씩 이동해 N에서 멈춥니다.<br>원핸들　Q 제동 쪽　Z 역행 쪽<br>투핸들　Q 역행 감소　Z 역행 증가<br>쉼표 제동 완해　마침표 제동 증가<br>정차 후 노치를 N이나 제동에 놓고 ↑·↓로 역전기를 한 단계씩 바꾸거나 [ · \\ · ] 로 전진·중립·후진을 직접 선택합니다. 정차점에서 ±1.25 m 이내에 멈춰야 문을 열 수 있습니다. 초과 시 직접 후진해 제동하세요. 후진은 25 km/h까지 가능하고 후진 한계 앞에서는 저절로 줄어듭니다.</p>
    <p>U 전조등　O 안개등　F3 FPS 표시<br>Space 문 열기·닫기　C 운전 전환<br>2 운전실　3 객실　4 창가　5 외부　6 전방<br>7 열차 위치·시각표 (2~8호선)　F ATO 출발·해제<br>8 드론　9 걷기　0 날기　R 위치 초기화<br>Y 마우스 따라보기 켜기·끄기<br>←·→ 좌우 보기　Shift + ↑·↓ 위아래 보기<br>운전실 앞뒤 이동은 Page Up·Page Down 또는 Shift + 휠입니다. 드래그로 고개를 돌리고 휠·두 손가락·−/＋로 화각을 조절합니다.</p>
    <p>걷기에서는 WASD 이동, W 두 번이나 Ctrl(macOS) 달리기, Space 점프, Shift 웅크리기입니다. 웅크리면 모서리에서 떨어지지 않습니다. Space를 두 번 빠르게 누르면 날고, 날 때는 Space 상승, Shift 하강입니다. 다시 두 번 누르거나 땅에 닿으면 걷습니다. 드래그하거나 마우스 따라보기(Y)로 둘러봅니다.<br>벽은 지나갈 수 없습니다. 계단으로 승강장과 대합실을 오가고, 지하철 출입구로 내려가면 그 역의 승강장 계단으로 이어집니다.<br>드론에서는 W·S와 휠로 거리를, E·Q로 높이를 바꾸고 A·D로 돕니다.<br>WASD 승객 모드 객실 이동<br>G 지도　L 정차역　T 배속　P 일시 정지</p>
    <p>ATO 지원 차량에서는 부저가 끝나고 전진·노치 N에서 F를 누르면 다음 정차역까지 자동으로 운전합니다. 시간표 운행은 출발 시각까지 기다립니다. F를 다시 누르거나 운전대를 조작하면 해제됩니다. 2호선은 실증 운전을 가정합니다.</p>
    <p>1·4호선에서 절연구간 예고가 뜨면 N으로 타행하고 J로 교류·직류를 전환합니다. 신호 전환 예고는 K로 ATS·ATC를 바꿉니다. 승객 모드에서는 자동으로 전환합니다.</p>
    <p>I를 누르면 회생제동을 개방해 공기제동만 사용합니다. 다시 누르면 회생제동이 복귀합니다. 저속이나 절연구간처럼 회생력이 부족한 때도 공기제동이 보충됩니다.</p>
    <p>자유 운행 중 출입문이 열려 있을 때 왼쪽 분기 버튼으로 행선지를 바꿀 수 있습니다. 현재 역에서 새 계통을 불러오고 이전 운전 기록은 유지됩니다. 시간표 열차는 지정된 계통으로 운행합니다.</p>
    <p>역 접근 시 한국어와 영어가 순서대로 나옵니다. 브라우저에 설치된 음성에 따라 다르게 들릴 수 있습니다. 환경 설정에서 시각, 날씨, 풍경과 승객 표시를 바꿀 수 있습니다.</p>
    <p>출발 시각을 입력하면 자유 운행을 시작할 때마다 그 시각부터 시간이 흐릅니다. 고정 버튼을 누르면 현재 시각으로 돌아갑니다. 시간표에서 열차를 고르면 정차역과 예정 시각을 따라갑니다. 시간표를 선택하지 않으면 자유 운행입니다. 대피는 정차 시각으로 추정하며 실제 운행과 차이가 있습니다. 선로는 OpenStreetMap을 바탕으로 했으며 역사, 차량, 신호와 주변 건물은 근사 모델입니다.</p>
    <p>Contains modified Copernicus Sentinel data 2025 · Terrain Tiles © Mapzen<br>© ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) processed by ESA WorldCover consortium</p>
    <a href="./licenses/seoul.md" target="_blank">자료 출처 및 이용 조건</a>${import.meta.env.BASE_URL==='/'?'　<a href="./tokyo.html">도쿄 시뮬레이터</a>':''}`)
  }
  /** Where to tell of a problem, with what is on now. */
  function problem(){
    const w=words.ko,ride=game?.now
    const line=ride?.sim.course.line??net[key]
    const at=ride?{bound:store.bound(ride.sim,riding),station:store.place(store.between(ride.sim)),view:w.views[ride.view]}:
      {bound:$('#direction [aria-pressed=true]').firstChild!.textContent!,station:line.stops[index].name}
    return reportAddress(w,{app:w.web+' '+version,...device(navigator.userAgent,navigator.maxTouchPoints),line:line.name,...at,
      sound:soundState(w,prefs,game?.audioContext,globalThis.speechSynthesis?.getVoices())})
  }
  function settings(){
    const layers=[['terrain','지형','Mountain'],['roads','도로','Milestone'],['cars','자동차·버스','CarFront'],['passengers','승객·보행자','Users']] as const
    const weatherIcons={clear:'Sun',cloudy:'Cloud',rain:'CloudRain',snow:'Snowflake',fog:'CloudFog'} as const
    const at=prefs.time||({real:jst(Date.now()).slice(0,5),day:'12:00',dusk:'18:00',night:'22:00'})[prefs.light]
    open('환경 설정',`<section id="environment">
      <div class="env-row">
        <label>시간대<select id="light"><option value="real">현재 시각 · 시간표</option><option value="day">낮</option><option value="dusk">해질녘</option><option value="night">밤</option><option value="manual">직접 지정</option></select></label>
        <label>시각 설정<input type="time" id="scene-time" value="${at}" step="60"></label>
      </div>
      <p>시간표 운행 중에는 풍경의 시각만 바뀝니다.</p>
      <fieldset><legend>날씨</legend><div class="sky-modes">${(Object.keys(weatherNames) as Weather[]).map(k=>
        `<button data-weather="${k}" aria-pressed="${prefs.weather===k}">${icon(weatherIcons[k],21)}${weatherNames[k]}</button>`).join('')}</div></fieldset>
      <fieldset><legend>풍경과 승객</legend><div class="env-row">${layers.map(([key,name,image])=>
        `<label>${icon(image,18)}${name}<input role="switch" type="checkbox" id="${key}" ${prefs[key]?'checked':''}></label>`).join('')}</div></fieldset>
      <div class="env-row">
        <label>그래픽<select id="quality"><option value="auto">자동</option><option value="high">높음</option><option value="low">낮음</option></select></label>
        <label>음량 <output>${Math.round(prefs.volume*100)}%</output><input id="volume" type="range" min="0" max="1" step=".01" value="${prefs.volume}"></label>
        <label title="초당 프레임 수 표시 (F3)">${icon('Activity',18)}FPS 표시 · F3<input id="env-fps" role="switch" type="checkbox" ${prefs.fps?'checked':''}></label>
        <button type="button" id="install-help" style="margin-top:0" ${standalone()?'hidden':''}>홈 화면에 추가</button>
      </div>
      <div class="env-row">
        <label title="마우스를 움직여 시선을 돌립니다 (Y)">마우스 따라보기 · Y<input id="env-mouseLook" role="switch" type="checkbox" ${prefs.mouseLook?'checked':''}></label>
        <label>제동 보조<input id="env-assist" role="switch" type="checkbox" ${prefs.assist?'checked':''}></label>
        <label title="2000년대 운영사별 환승곡: 5~8호선 비발디, 그 밖의 노선 모차르트">옛 환승 음악<input id="env-oldChime" role="switch" type="checkbox" ${prefs.oldChime?'checked':''}></label>
        <label title="차내와 승강장의 안내방송을 글로도 보여 줍니다">자막<input id="env-captions" role="switch" type="checkbox" ${prefs.captions??!hasVoice()?'checked':''}></label>
        <label title="탈선할 때 승객의 비명과 웅성거림을 끄고 충돌음을 줄입니다">탈선 음향 줄이기<input id="env-quietDerail" role="switch" type="checkbox" ${prefs.quietDerail?'checked':''}></label>
        ${touchScreen()?`<label>왼손 배치<input id="env-lefty" role="switch" type="checkbox" ${prefs.lefty?'checked':''}></label>`:''}
      </div>
      <a id="report" target="_blank" rel="noopener noreferrer">${words.ko.title}${icon('ExternalLink',18)}</a><p>${words.ko.note}</p>
      <div class="env-row env-bottom">
      <button id="env-done">완료</button></div>
    </section>`)
    const light=$<HTMLSelectElement>('#light'),quality=$<HTMLSelectElement>('#quality')
    const time=$<HTMLInputElement>('#scene-time'),volume=$<HTMLInputElement>('#volume')
    light.value=prefs.time?'manual':prefs.light
    quality.value=prefs.quality
    const apply=()=>{savePrefs();syncDeparture();game?.applySettings()}
    const changeTime=()=>{
      if(!validTime(time.value))return
      light.value='manual';prefs.time=time.value;prefs.light='real';apply()
    }
    time.onchange=changeTime
    light.onchange=()=>{
      if(light.value==='manual'){changeTime();time.focus();return}
      prefs.light=light.value as Preferences['light']
      prefs.time=''
      time.value=({real:jst(Date.now()).slice(0,5),day:'12:00',dusk:'18:00',night:'22:00'})[prefs.light]
      apply()
    }
    const weather=dialog.querySelectorAll<HTMLButtonElement>('[data-weather]')
    for(const button of weather)button.onclick=()=>{
      prefs.weather=button.dataset.weather as Weather
      for(const b of weather)b.setAttribute('aria-pressed',String(b===button))
      apply()
    }
    quality.onchange=()=>{prefs.quality=quality.value as Preferences['quality'];apply()}
    for(const key of [...layers.map(([k])=>k),'assist','fps','mouseLook','lefty','oldChime','quietDerail','captions'] as const){
      const toggle=$<HTMLInputElement>((key==='assist'||key==='fps'||key==='mouseLook'||key==='lefty'||key==='oldChime'||key==='quietDerail'||key==='captions'?'#env-':'#')+key,dialog)
      if(!toggle)continue
      toggle.onchange=()=>{prefs[key]=toggle.checked;apply()}
    }
    volume.oninput=()=>{
      prefs.volume=volume.valueAsNumber
      $('output',dialog).textContent=Math.round(prefs.volume*100)+'%'
      apply()
    }
    const report=$<HTMLAnchorElement>('#report')
    report.href=problem()
    // The train has moved on since.
    report.onclick=()=>{report.href=problem()}
    $('#env-done').onclick=()=>dialog.close()
    $('#install-help').onclick=()=>installGuide()
  }
  dialog.onclose=()=>{$('article',dialog).oninput=null}
  $('#sound').onclick=()=>sound()
  $('#options').onclick=settings;$('#guide').onclick=help
  function visible(inGame:boolean){
    $('#seoul').hidden=inGame;$('#game').hidden=!inGame
    $('#loading').hidden=true;$('#resume').hidden=!game?.onMap||inGame
    // It may have been kept or forgotten since, also by another window.
    if(!inGame){saved=store.kept(net);showSaved()}
  }
  function back(){
    leaveFullscreen()
    request++;game?.dispose();game=undefined;visible(false);map.select(key,index)
  }
  function resume(){if(game?.onMap){visible(true);game.fromMap()}}
  async function play(mode:Mode,k=key,i=index,d=dir,b:Booking|undefined=undefined,previous?:Simulation,from?:store.Saved){
    enterFullscreen()
    const token=++request
    const audio=game?.audioContext??(window.AudioContext?new AudioContext():undefined)
    void audio?.resume().catch(()=>{})
    game?.dispose(true);game=undefined
    $('#loading').hidden=false
    $('#loading strong').textContent=net[k].name+' · '+(k==='Ke'&&b?.run[1]==='직통'?'1000호대 직통':net[k].model)
    $('#loading span').textContent='전동차 준비 중'
    try{
      const {Game}=await import('../game.ts')
      if(token!==request){void audio?.close();return}
      const {plan,tracks}=departure(db,k,i,d,b,vehicle)
      $('#seoul').hidden=true;$('#game').hidden=false
      riding={key:k,dir:d,booking:b}
      const current=game=new Game(net,plan,mode,audio,{
        branch:b?undefined:sim=>{
          document.querySelector('#branch-choice')?.remove()
          if(sim.derailment)return
          const end=sim.phase==='end'
          if(!end&&sim.phase!=='open')return
          const options=branchOptions(net,k,sim.current.stop.name,d)
          if(!options.length)return
          const box=document.createElement('div')
          box.id='branch-choice'
          for(const opt of options){
            const button=document.createElement('button')
            button.type='button'
            button.textContent=opt.junction+' 분기 · '+opt.destination
            button.onclick=()=>{
              if(game!==current||sim.phase!=='open'&&sim.phase!=='end')return
              choose(opt.key,opt.index,opt.dir,false)
              void play(sim.mode,opt.key,opt.index,opt.dir,undefined,sim)
            }
            box.append(button)
          }
          if(end)$('#pause-layer .resume-stats').after(box)
          else $('#heads-up').append(box)
        },
        saved:from,
        keep:(sim,look)=>sim?store.keep(store.write(sim,{key:k,index:i,dir:d,vehicle,booking:b},look,prefs.time+prefs.light,Date.now())):store.forget(),
        tracks,back,help,settings,sound,vehicles:()=>({vehicles:[],now:0}),
        full:()=>void(document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen()),
        message:t=>$('#loading span').textContent=t,
        chart:(line,dist)=>{visible(false);map.select(k,i,true,pointAt(line.path,dist))},
        restart:(m,p)=>{
          const start=k==='K2'?i:p.start
          void play(m,k,start,p.dir,p.service?b:undefined)
        }
      })
      await current.open()
      if(token!==request)return
      if(previous)current.continueTrip(previous)
      visible(true);sound(false);current.begin()
    }catch(error){
      if(token!==request)return
      console.error(error)
      if(!game)void audio?.close()
      if(error instanceof store.Unfit)store.forget()
      back();toast(error instanceof store.Unfit?lost:'3D 장면을 불러오지 못했습니다. WebGL 2 지원 여부를 확인하세요.',6000)
    }
  }
  const lost='저장한 운행을 이어 갈 수 없습니다.'
  $('#go-on').onclick=async()=>{
    // Another window may have gone further.
    const from=saved=store.kept(net)
    if(!from){showSaved();toast(lost);return}
    let b:Booking|undefined
    try{b=await store.findBooking(from)}catch(error){
      if(error instanceof store.Unfit){store.forget();saved=undefined;showSaved();toast(lost)}
      else toast('시간표를 불러오지 못했습니다. 연결을 확인하고 다시 누르세요.')
      return
    }
    vehicle=lineOneCars.find(n=>n===from.vehicle)??vehicle
    carChoice.value=vehicle
    choose(from.key,from.index,from.dir)
    if(b)showBooking(b)
    void play(from.sim.mode,key,index,dir,b,undefined,from)
  }
  $('#forget').onclick=()=>{
    store.forget();saved=undefined;showSaved();map.select(key,index,false)
    toast('저장한 운행을 지웠습니다.')
  }
  $('#ride').onclick=()=>void play('ride',key,index,dir,booking)
  $('#drive').onclick=()=>void play('drive',key,index,dir,booking)
  $('#resume').onclick=resume
  $('#loading button').onclick=back
  $('#game').onclick=e=>{if((e.target as Element).closest('[data-do=sound]'))sound()}
  window.onkeydown=e=>{
    if(dialog.open||!$('#loading').hidden)return
    if(e.code==='KeyM')sound()
    else if(game?.onMap){if(e.code==='KeyG'||e.key==='Escape')resume()}
    else game?.key(e)
  }
  document.onvisibilitychange=()=>{if(document.hidden)game?.autoPause()}
  window.onpagehide=()=>game?.autoPause()
  installGuide(true)
}
void init().catch(error=>{console.error(error);$('#app').textContent='노선을 불러오지 못했습니다. 새로고침해 주세요.'})
