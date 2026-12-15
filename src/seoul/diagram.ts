import type {Dir,Line} from '../lines.ts'
import {escape} from '../ui.ts'
import {corridor,departures,formatTime,local,readRuns,type Run,type Booking} from './service.ts'

/** One hour of time–distance data around the chosen station. Horizontal
 * segments are dwell, sloping segments are runs between timing points. */
export function drawDiagram(canvas:HTMLCanvasElement,line:Line,index:number,dir:Dir,runs:Run[],time:number,highlight?:Run){
  const w=canvas.clientWidth,h=canvas.clientHeight
  canvas.width=w*2;canvas.height=h*2
  const c=canvas.getContext('2d')!
  c.scale(2,2)
  const shift=Number(line.code==='K9X')
  // Timetable IDs wrap at City Hall. Keep consecutive stations on
  // consecutive rows across that seam in both directions.
  const loop=line.code==='K2'
  const min=line.code==='K6'&&dir<0?6:0
  const n=line.stops.length-Number(loop)
  const first=loop?index-3:Math.max(min,Math.min(n-8,index-3))
  const rows=Array.from({length:Math.min(8,n-min)},(_,i)=>(first+i+n)%n)
  if(dir<0)rows.reverse()
  const start=Math.floor((time-600)/600)*600
  const x=(t:number)=>86+(t-start)*(w-101)/3600
  const y=(i:number)=>30+i*(h-46)/(rows.length-1)
  c.font='11px sans-serif'
  c.textBaseline='middle'
  for(let t=start;t<=start+3600;t+=600){
    c.fillStyle='#304151';c.fillRect(x(t),25,1,h-36)
    c.fillStyle='#a1b3c4'
    if(w>500||t%1200===0)c.fillText(formatTime(t).slice(0,5),x(t)-14,11)
  }
  const positions=new Map<number,number>()
  for(const [row,i] of rows.entries()){
    positions.set(i+shift,y(row))
    c.fillStyle=i===index?'#6c8551':'#334353';c.fillRect(84,y(row),w-90,1)
    c.fillStyle=i===index?'#dbff77':'#adc1d7'
    const label=line.code==='K6'&&i===0?'응암 · 순환':line.code==='K6'&&i===6&&dir>0?'응암 · 새절 방면':line.stops[i].name
    c.fillText(label,4,y(row),77)
  }
  c.beginPath();c.rect(85,22,w-85,h-26);c.clip()
  const sections:{run:Run,x1:number,y1:number,x2:number,y2:number}[]=[]
  for(const run of [...runs,...(highlight?[highlight]:[])]){
    const calls=run[4]
    if(run[3]!==dir||calls[0][2]>start+3600||(calls.at(-1)![2]||calls.at(-1)![1])<start)continue
    const other=run[2]!==corridor(line.code)
    c.strokeStyle=run===highlight?'#d9fc65':other?'#bb9de3':local(run)?'#66c4f3':'#ff9265'
    c.setLineDash(other?[4,3]:[])
    c.lineWidth=run===highlight?2.8:1.2
    c.beginPath()
    let prev:{x:number,y:number}|undefined
    for(const [id,a,b] of calls){
      const py=positions.get(id)
      if(py===undefined){prev=undefined;continue}
      const px=x(a||b)
      if(prev){
        c.lineTo(px,py)
        sections.push({run,x1:prev.x,y1:prev.y,x2:px,y2:py})
      }else c.moveTo(px,py)
      if(b)c.lineTo(x(b),py)
      if(a&&b)sections.push({run,x1:px,y1:py,x2:x(b),y2:py})
      prev={x:x(b||a),y:py}
    }
    c.stroke()
  }
  return sections
}
export function picker(dialog:HTMLDialogElement,line:Line,index:number,dir:Dir,selected:Booking|undefined,pick:(b?:Booking)=>void,departureTime=''){
  const article=dialog.querySelector('article')!
  const key=line.code
  const station=line.stops[index].name
  const time=selected?formatTime(selected.run[4][selected.at][2]).slice(0,5):departureTime||'07:00'
  const direction=key==='K2'?(dir>0?'내선순환':'외선순환'):line.stops[dir>0?line.stops.length-1:0].name+' 방면'
  const other=key==='K5'?'마천 지선':key==='K5M'?'하남 본선':''
  article.innerHTML=`<h2>열차 시간표 · ${station} · ${direction}</h2>
    <div class="d-controls"><select aria-label="운행일"><option value="0">평일</option><option value="1">휴일</option></select>
    <select id="service-kind" aria-label="열차 종류"><option value="">전체</option><option value="local">일반</option><option value="fast">급행·직통</option><option value="wait">대피편</option></select>
    <input aria-label="출발 시각" type="time" value="${time}">
    <button id="free">자유 운행</button></div>
    <canvas id="diagram" aria-label="운행 다이아"></canvas>
    <div class="d-caption">일반　${other?`<span style="color:#bb9de3">┄ ${other} 공통 구간</span>`:'<span>급행·직통</span>'}　<em>선택 열차</em>${other?'':'　·　대피는 시각표로 추정'}</div>
    <div class="d-tip">탑승 가능한 열차의 선을 눌러 목록에서 찾으세요.</div>
    <div class="s-results d-list"></div>`
  const day=article.querySelector('select')!,input=article.querySelector('input')!
  const kind=article.querySelector<HTMLSelectElement>('#service-kind')!
  const list=article.querySelector<HTMLElement>('.d-list')!
  const chart=article.querySelector('canvas')!
  day.value=String(selected?.day??0)
  function finish(b?:Booking){dialog.close();pick(b)}
  article.querySelector<HTMLButtonElement>('#free')!.onclick=()=>finish()
  let version=0
  let redraw=()=>{}
  const observer=new ResizeObserver(()=>redraw())
  observer.observe(chart)
  dialog.addEventListener('close',()=>{version++;observer.disconnect()},{once:true})
  async function refresh(){
    const token=++version
    chart.onclick=null
    redraw=()=>{}
    list.textContent='열차를 찾고 있습니다.'
    let runs:Run[]
    try{runs=await readRuns(key,+day.value)}catch{if(version===token)list.textContent='시간표를 불러오지 못했습니다.';return}
    if(version!==token||!chart.isConnected)return
    const clock=(input.valueAsNumber||0)/1000
    const t=clock+(clock<10800?86400:0)
    const all=departures(runs,key,index,dir,+day.value)
    function matches({run,at}:Booking,value:string){
      if(value==='wait')return run[4].slice(at).some(c=>c[4])
      if(value==='fast')return !local(run)
      return value!=='local'||local(run)
    }
    for(const option of kind.options)option.disabled=!!option.value&&!all.some(b=>matches(b,option.value))
    if(kind.selectedOptions[0]?.disabled)kind.value=''
    const choices=all.filter(b=>matches(b,kind.value))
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
    const buttons=list.querySelectorAll('button')
    const indices=new Map(items.map((b,i)=>[b.run,i]))
    let anchor=items.length?extract(items[0]):t,active=0
    let sections:ReturnType<typeof drawDiagram>
    redraw=()=>{sections=drawDiagram(chart,line,index,dir,runs,anchor,items[active]?.run)}
    function draw(i:number,keepTime=false){
      buttons[active]?.removeAttribute('aria-current')
      active=i
      buttons[i]?.setAttribute('aria-current','true')
      if(!keepTime&&items[i])anchor=extract(items[i])
      redraw()
    }
    draw(0)
    chart.onclick=e=>{
      if(e.offsetX<85)return
      let closest=15,index=-1
      for(const {run,x1,y1,x2,y2} of sections){
        const dx=x2-x1,dy=y2-y1,x=e.offsetX-x1,y=e.offsetY-y1
        const u=Math.max(0,Math.min(1,(x*dx+y*dy)/(dx*dx+dy*dy||1)))
        const distance=Math.hypot(x-u*dx,y-u*dy)
        if(distance<closest){closest=distance;index=indices.get(run)??-1}
      }
      if(index<0)return
      draw(index,true)
      const button=buttons[index].getBoundingClientRect()
      list.scrollTop+=button.top-list.getBoundingClientRect().top+(button.height-list.clientHeight)/2
      list.scrollIntoView({block:'nearest'})
    }
    buttons.forEach((button,i)=>{
      button.onmouseenter=button.onfocus=()=>draw(i)
      button.onclick=()=>finish(items[i])
    })
  }
  day.onchange=kind.onchange=input.onchange=()=>void refresh()
  dialog.showModal()
  void refresh()
}
