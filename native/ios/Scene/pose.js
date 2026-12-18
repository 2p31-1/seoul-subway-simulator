// 비교 포즈 하나를 열어 계속 움직인다. 화면 크기는 페이지 크기를 따른다.
import '../../metal/js/host/index.js'
import {reveal} from './browser.js'
import {afterFrame,busy,lost,ship} from './link.js'

export async function show(pose){
  const app=document.querySelector('#app'),{host}=globalThis
  const progress=setInterval(()=>{app.textContent=host.message},100)
  await host.open({size:[innerWidth,innerHeight],...pose})
  clearInterval(progress)
  if(host.error){app.textContent=host.error;return}
  app.textContent=''
  reveal(true)
  let last
  const frame=now=>{
    requestAnimationFrame(frame)
    const dt=Math.min(.1,(now-(last??now))/1000)
    last=now
    host.sim.step(dt*(pose.rate??1))
    host.render(now)
  }
  requestAnimationFrame(frame)
  afterFrame(()=>{if(!busy())void ship(lost()?host.resync():host.take())})
}
