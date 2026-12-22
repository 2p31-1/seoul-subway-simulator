// Interface states shared by the Chromium reference and the native page.
// Each entry runs inside the page after the start screen has loaded.
globalThis.__states=(()=>{
const $=s=>document.querySelector(s)
const until=async test=>{
  for(let i=0;i<4000;i++){
    if(test())return
    await new Promise(r=>setTimeout(r,5))
  }
  throw Error('timeout '+test)
}
async function choose(p){
  const regional=$('#regional')
  if(/^K[1-9]/.test(p.route))$(`[data-key=${p.route.slice(0,2)}]`).click()
  else{regional.value=p.route.slice(0,2);regional.onchange()}
  const route=$('#route')
  if(route.value!==p.route){route.value=p.route;route.onchange()}
  const station=$('#station')
  const i=[...station.options].findIndex(o=>o.textContent.split('　')[1]===p.station)
  if(i<0)throw Error('station '+p.station)
  station.value=station.options[i].value
  station.onchange()
  if(p.dir){
    const button=$(`#direction [data-dir="${p.dir}"]`)
    if(!button.disabled)button.click()
  }
}
async function drive(p){
  await choose(p)
  $(p.mode==='ride'?'#ride':'#drive').click()
  await until(()=>globalThis.__metalGame)
  const g=globalThis.__metalGame
  await until(()=>g.stage==='on')
  g.stage='pause'
  const s=g.sim
  s.elapsed=3;s.environmentStart-=3000
  s.position=s.current.d+(p.offset??0)
  s.speed=(p.speed??0)/3.6;s.accel=0;s.notch=p.notch??(p.mode==='ride'?-4:0);s.buzzer=0;s.stage=1
  const here=s.calls.findLast(v=>v.d<=s.position+1.25)??s.calls[0]
  s.current=here;s.target=s.calls.find(v=>v.index>here.index)??s.final
  const stopped=!p.speed&&Math.abs(here.d-s.position)<=1.25
  s.phase=stopped?(p.doors?'open':'closed'):'driving'
  s.doors=stopped&&p.doors?1:0
  s.changeover?.update(s.position,true)
  s.updateBrakes(0)
  if(p.view)g.view(p.view)
  if(!(stopped&&p.doors))$('#branch-choice')?.remove()
  p.act?.(g,s)
  g.hud.update(1)
  $('#toast').hidden=true
  // Touch readings fade a few seconds after the start.
  $('#game').classList.remove('awake')
  if(p.action){g.stage='on';g.action(p.action);$('#toast').hidden=true;g.stage='pause'}
  return g
}
const oksu={route:'K3',station:'옥수'}
const hud=p=>()=>drive({...oksu,...p})
const menu=(button,p=oksu)=>async()=>{
  await choose(p)
  if(button)$(button).click()
  await new Promise(r=>setTimeout(r,60))
  document.activeElement?.blur?.()
}
return {
  select:menu(''),
  'select-k1':menu('',{route:'K1',station:'용산'}),
  'select-k9x':menu('',{route:'K9X',station:'가양',dir:-1}),
  'select-ke':menu('',{route:'Ke',station:'청라국제도시'}),
  'select-k2':menu('',{route:'K2',station:'강남'}),
  search:menu('#find'),
  settings:menu('#options'),
  help:menu('#guide'),
  schedule:menu('#schedule'),
  'hud-stop':hud({}),
  'hud-run':hud({route:'K9X',station:'가양',offset:900,speed:68,notch:4}),
  'hud-brake':hud({route:'K7',station:'자양',offset:300,speed:60,notch:-4,view:'exterior'}),
  'hud-drone':hud({route:'K1',station:'용산',offset:1400,view:'drone',speed:50}),
  'hud-glide':hud({view:'glide',offset:417,speed:40,act:g=>g.hud.gliding(g.world.person)}),
  'hud-free':hud({view:'free',offset:417,speed:40}),
  'hud-doors':hud({route:'K2',station:'강남',doors:true}),
  'hud-branch':hud({route:'K1',station:'구로',doors:true}),
  'hud-branch-free':hud({route:'K1',station:'구로',doors:true,view:'free'}),
  'hud-changeover':hud({route:'K4',station:'남태령',offset:400,speed:45}),
  'hud-passenger':hud({view:'passenger',offset:500,speed:60,mode:'ride'}),
  'hud-ride':hud({mode:'ride',doors:true,notch:-4}),
  'hud-score':hud({act:(g,s)=>{s.results.push({name:'옥수',error:.31,corrected:false,time:90,maxSpeed:70,score:89,automatic:false});g.hud.arrival()}}),
  'hud-risk':hud({offset:700,speed:95,notch:5,act:(g,s)=>{s.derailRisk=.6;s.overLimit=true}}),
  'hud-missed':hud({offset:0,act:(g,s)=>{s.phase='missed';s.position=s.current.d+14;s.target=s.current}}),
  'hud-fps':hud({act:g=>{g.hud.toggleFps()}}),
  'hud-hidden':hud({action:'hide'}),
  pause:hud({offset:417,speed:40,act:(g,s)=>{s.elapsed=95;s.distanceTravelled=417},action:'pause'}),
  stops:hud({offset:417,speed:40,action:'line'}),
  chart:hud({offset:417,speed:40,action:'chart'}),
  finish:hud({act:(g,s)=>{s.distanceTravelled=8200;s.elapsed=820;g.pause(true)}}),
  'hud-replay':hud({offset:700,speed:95,act:(g,s)=>{s.derail('overspeed',0,1)}}),
  incident:hud({offset:700,speed:95,act:(g,s)=>{s.derail('overspeed',0,1);s.phase='end';g.pause(true)}})
}})()
// Boxes of every element and text line in document order.
globalThis.__measure=()=>{
  const out=[],r=v=>Math.round(v*100)/100
  const box=b=>[r(b.x),r(b.y),r(b.width),r(b.height)]
  const name=e=>e.tagName.toLowerCase()+(e.id?'#'+e.id:'')+(e.getAttribute('class')?'.'+e.getAttribute('class').trim().split(/\s+/).join('.'):'')
  const visit=(e,depth)=>{
    if(/^(script|style|link|option|optgroup)$/i.test(e.tagName))return
    const b=e.getBoundingClientRect()
    if(!e.getClientRects().length&&!b.width&&!b.height)return
    out.push({d:depth,n:name(e),b:box(b)})
    if(e.tagName==='svg'||e.tagName==='SVG'||e.tagName==='SELECT')return
    for(const c of e.childNodes){
      if(c.nodeType===1)visit(c,depth+1)
      else if(c.nodeType===3&&c.data.trim()){
        const range=document.createRange();range.selectNodeContents(c)
        const lines=[...range.getClientRects()].filter(q=>q.width>0)
        if(lines.length)out.push({d:depth+1,n:'"'+c.data.trim().slice(0,24)+'"',b:box(range.getBoundingClientRect()),l:lines.map(box)})
      }
    }
  }
  visit(document.body,0)
  return out
}
