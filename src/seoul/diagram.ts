import type {Dir,Line} from '../lines.ts'
import {escape} from '../ui.ts'
import {departures,formatTime,local,readRuns,type Run,type Booking} from './service.ts'

/** One hour of time–distance data around the chosen station. Horizontal
 * segments are dwell, sloping segments are runs between timing points. */
function graph(canvas:HTMLCanvasElement,line:Line,index:number,dir:Dir,runs:Run[],time:number,highlight?:Run){
  const w=canvas.clientWidth,h=canvas.clientHeight
  canvas.width=w*2;canvas.height=h*2
  const c=canvas.getContext('2d')!
  c.scale(2,2)
  const shift=Number(line.code==='K9X')
  const first=Math.max(0,Math.min(line.stops.length-8,index-3))
  const last=Math.min(first+7,line.stops.length-1)
  const start=Math.floor((time-600)/600)*600
  const x=(t:number)=>86+(t-start)*(w-101)/3600
  const y=(i:number)=>30+(dir>0?i-first:last-i)*(h-46)/(last-first)
  c.font='11px sans-serif'
  c.textBaseline='middle'
  for(let t=start;t<=start+3600;t+=600){
    c.fillStyle='#304151';c.fillRect(x(t),25,1,h-36)
    c.fillStyle='#a1b3c4'
    if(w>500||t%1200===0)c.fillText(formatTime(t).slice(0,5),x(t)-14,11)
  }
  for(let i=first;i<=last;i++){
    c.fillStyle=i===index?'#6c8551':'#334353';c.fillRect(84,y(i),w-90,1)
    c.fillStyle=i===index?'#dbff77':'#adc1d7'
    c.fillText(line.stops[i].name,4,y(i),77)
  }
  c.beginPath();c.rect(85,22,w-85,h-26);c.clip()
  for(const run of [...runs,...(highlight?[highlight]:[])]){
    if(run[3]!==dir)continue
    c.strokeStyle=run===highlight?'#d9fc65':local(run)?'#66c4f3':'#ff9265'
    c.lineWidth=run===highlight?2.8:1.2
    c.beginPath()
    let prev=-1
    for(const [id,a,b] of run[4]){
      const i=id-shift
      if(prev<0||Math.abs(i-prev)>20)c.moveTo(x(a||b),y(i))
      else c.lineTo(x(a||b),y(i))
      if(b)c.lineTo(x(b),y(i))
      prev=i
    }
    c.stroke()
  }
}
export function picker(dialog:HTMLDialogElement,line:Line,index:number,dir:Dir,selected:Booking|undefined,pick:(b?:Booking)=>void){
  const article=dialog.querySelector('article')!
  const key=line.code
  const station=line.stops[index].name
  const time=selected?selected.run[4][selected.at][2]:7*3600
  article.innerHTML=`<h2>열차 시간표 · ${station}</h2>
    <div class="d-controls"><select aria-label="운행일"><option value="0">평일</option><option value="1">휴일</option></select>
    <select id="service-kind" aria-label="열차 종류"><option value="">전체</option><option value="local">일반</option><option value="fast">급행·직통</option><option value="wait">대피편</option></select>
    <input aria-label="출발 시각" type="time" value="${formatTime(time).slice(0,5)}">
    <button id="free">자유 운행</button></div>
    <canvas id="diagram" aria-label="운행 다이아"></canvas>
    <div class="d-caption">일반　<span>급행·직통</span>　<em>선택 열차</em>　·　대피는 시각표로 추정</div>
    <div class="s-results d-list"></div>`
  const day=article.querySelector('select')!,input=article.querySelector('input')!
  const kind=article.querySelector<HTMLSelectElement>('#service-kind')!
  const list=article.querySelector<HTMLElement>('.d-list')!
  const chart=article.querySelector('canvas')!
  day.value=String(selected?.day??0)
  function finish(b?:Booking){dialog.close();pick(b)}
  article.querySelector<HTMLButtonElement>('#free')!.onclick=()=>finish()
  let version=0
  async function refresh(){
    const token=++version
    list.textContent='열차를 찾고 있습니다.'
    let runs:Run[]
    try{runs=await readRuns(key,+day.value)}catch{list.textContent='시간표를 불러오지 못했습니다.';return}
    if(version!==token||!chart.isConnected)return
    const clock=(input.valueAsNumber||0)/1000
    const t=clock+(clock<10800?86400:0)
    const choices=departures(runs,key,index,dir,+day.value).filter(({run,at})=>{
      if(kind.value==='wait')return run[4].slice(at).some(c=>c[4])
      if(kind.value==='fast')return !local(run)
      return kind.value!=='local'||local(run)
    })
    const extract=(b:Booking)=>b.run[4][b.at][2]
    const j=choices.findIndex(b=>extract(b)>=t)
    const items=j<0?choices.slice(-12):choices.slice(j)
    list.innerHTML=items.map(({run,at},i)=>{
      const [num,type,,,calls]=run
      const dest=line.stops[calls.at(-1)![0]-Number(key==='K9X')].name
      const passes=calls.slice(at).filter(c=>c[4])
      const waiting=passes.length?' · '+passes.map(c=>line.stops[c[0]-Number(key==='K9X')].name).join('·')+' 대피':''
      return `<button data-run="${i}"><time>${formatTime(calls[at][2])}</time>
        <strong class="${local(run)?'':'fast'}">${type}</strong>
        <span>${dest}행${waiting}</span><small>${escape(num)}</small></button>`
    }).join('')||'이 방향에 해당하는 열차가 없습니다.'
    if(j<0&&items.length)list.insertAdjacentHTML('afterbegin','<p>막차 이전의 열차를 표시합니다.</p>')
    list.scrollTop=0
    const draw=(i:number)=>graph(chart,line,index,dir,runs,items[i]?extract(items[i]):t,items[i]?.run)
    draw(0)
    list.querySelectorAll('button').forEach((button,i)=>{
      button.onmouseenter=button.onfocus=()=>draw(i)
      button.onclick=()=>finish(items[i])
    })
  }
  day.onchange=kind.onchange=input.onchange=()=>void refresh()
  dialog.showModal()
  void refresh()
}
