// src/game.ts가 만드는 RailWorld. 렌더러가 기록기로 바뀐 웹의 장면을 호스트에 맡기고
// 프레임마다 바뀐 것을 앱으로 보낸다.
import '../../metal/js/host/index.js'
import {reveal} from './browser.js'
import {afterFrame,busy,lost,post,ship} from './link.js'

// 경계를 넘을 때 새로 만드는 것을 프레임마다 이만큼씩 나눠 만든다(ms).
globalThis.host.pace.ms=4
let current,at=''
const drawn=()=>globalThis.host.packer?.passes.length
export class RailWorld extends globalThis.host.RailWorld{
  constructor(...args){
    super(...args)
    globalThis.host.adopt(this)
  }
  async open(progress){
    await super.open(progress)
    if(this.disposed)return
    // 첫 장면이 화면에 나올 때까지 불러오기 화면을 둔다. 준비 중에 찍은 역 반사도 이때 보낸다.
    this.render()
    await ship(globalThis.host.take())
    if(!this.disposed){current=this;reveal(true)}
  }
  dispose(){
    this.disposed=true
    if(current===this){current=undefined;reveal(false)}
    super.dispose()
  }
}
afterFrame(()=>{
  if(!current||!drawn()||busy())return
  void ship(lost()?globalThis.host.resync():globalThis.host.take())
  // WebKit이 종료되면 앱은 마지막으로 선 역을 골라 다시 연다.
  const {course,current:stop}=current.sim
  const now=new URLSearchParams({route:course.line.code,station:stop.stop.name,dir:course.dir}).toString()
  if(now!==at)void post('trip',at=now)
})
