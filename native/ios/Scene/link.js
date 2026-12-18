// 앱과 주고받는 길. 앱은 seoul:// 요청에 답하고, 묶음은 POST 본문으로 받는다.
const request=globalThis.requestAnimationFrame.bind(globalThis)
export const post=(name,body='')=>fetch('./'+name,{method:'POST',body})

// 앱이 묶음을 반영하면 답한다. 답을 받지 못한 묶음이 둘이면 페이지의 프레임도 쉰다.
// 웹의 Game은 실제로 지난 시간만큼 진행하므로 운행 시간은 그대로다.
const limit=2
let sending=0,serial=0,broken=false
// 전체 장면처럼 큰 묶음을 넘기느라 프레임이 오래 끊기면 그 시간을 화면 시계에서 뺀다.
// 웹의 Game은 2초 넘게 끊기면 일시정지하므로, 그대로 두면 출발하자마자 멈춘다.
const clock=performance.now.bind(performance),large=1<<20,hitch=1000,step=50
let lag=0,previous=0,stalled=false
performance.now=()=>clock()-lag
export const busy=()=>sending>=limit
export async function ship(bytes){
  sending++
  if(bytes.byteLength>large)stalled=true
  try{
    const reply=await post('packet/'+serial++,bytes)
    if(!reply.ok)broken=true
  }catch{broken=true}
  sending--
}
/** 앱이 묶음을 쓰지 못했으면 한 번 참을 돌려준다. 다음에는 전체 장면을 보내야 한다. */
export function lost(){
  const value=broken
  broken=false
  return value
}

const waiting=new Map,after=[]
let id=0,asked=false
function ask(){
  if(asked)return
  asked=true
  request(run)
}
function run(now){
  asked=false
  if(busy())stalled=true
  else{
    if(stalled&&now-previous>hitch)lag+=now-previous-step
    previous=now
    stalled=false
    now-=lag
    const calls=[...waiting.values()]
    waiting.clear()
    for(const call of [...calls,...after])try{call(now)}catch(e){reportError(e)}
  }
  if(waiting.size)ask()
}
globalThis.requestAnimationFrame=call=>{
  waiting.set(++id,call)
  ask()
  return id
}
globalThis.cancelAnimationFrame=n=>{waiting.delete(n)}
/** 애니메이션 프레임을 모두 돌린 다음에 부른다. */
export const afterFrame=call=>{after.push(call)}
