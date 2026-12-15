import './install.css'

interface InstallPrompt extends Event{
  prompt:()=>Promise<unknown>
  userChoice:Promise<{outcome:'accepted'|'dismissed'}>
}

const base=import.meta.env.BASE_URL
const key='seoul:install-guide:v1'+(base==='/'?'':':'+base)
const ios=/iP(ad|hone|od)/.test(navigator.userAgent)||navigator.platform==='MacIntel'&&navigator.maxTouchPoints>1
const mobile=ios||/Android|Mobile/i.test(navigator.userAgent)||matchMedia('(pointer: coarse) and (max-width: 1024px)').matches
let prompt:InstallPrompt|undefined,installed=false
let sheet:HTMLDialogElement|undefined
export function standalone(){
  return installed||matchMedia('(display-mode: standalone)').matches||(navigator as Navigator&{standalone?:boolean}).standalone===true
}
function remember(){
  try{localStorage.setItem(key,'1')}catch{/* Storage may be disabled in private browsing. */}
}
function refresh(){
  if(!sheet)return
  const confirm=sheet.querySelector<HTMLButtonElement>('#install-confirm')!
  confirm.hidden=!prompt
  sheet.querySelector<HTMLElement>('.install-steps')!.hidden=!!prompt
  sheet.querySelector<HTMLElement>('#install-dismiss')!.textContent=prompt?'나중에':'확인'
}

window.addEventListener('beforeinstallprompt',e=>{
  e.preventDefault()
  prompt=e as InstallPrompt
  refresh()
})
window.addEventListener('appinstalled',()=>{
  remember()
  installed=true
  prompt=undefined
  sheet?.close()
  document.getElementById('install-help')?.setAttribute('hidden','')
})

// Register only the built worker. A development tab should never cache Vite modules.
if(import.meta.env.PROD&&window.isSecureContext&&'serviceWorker' in navigator){
  navigator.serviceWorker.register(base+'seoul-sw.js',{scope:base,updateViaCache:'none'})
    .catch(error=>console.warn('홈 화면 오프라인 저장을 시작하지 못했습니다.',error))
}

export function installGuide(automatic=false){
  if(standalone()||sheet?.open)return
  if(automatic){
    if(!mobile)return
    try{if(localStorage.getItem(key))return}catch{/* Show once in this page. */}
  }
  const dialog=document.createElement('dialog')
  sheet=dialog
  const instructions=ios?
    'Safari에서 <b>공유</b>를 누르고 <b>홈 화면에 추가</b>를 선택하세요. <b>웹 앱으로 열기</b>가 보이면 켜고 <b>추가</b>를 누르세요.':
    mobile?'Chrome의 <b>⋮ 메뉴</b>에서 <b>홈 화면에 추가</b> 또는 <b>앱 설치</b>를 선택하세요.':
    'Chrome 또는 Edge에서 주소창의 설치 아이콘이나 브라우저 메뉴의 <b>앱 설치</b>를 선택하세요.'
  dialog.id='install-seoul'
  dialog.setAttribute('aria-labelledby','install-title')
  dialog.innerHTML=`
    <div class="install-head"><img src="${base}icons/seoul-192.png" width="56" height="56" alt="">
    <h2 id="install-title">서울 지하철 시뮬레이터<small>홈 화면에서 바로 시작하세요</small></h2></div>
    <p class="install-steps">${instructions}</p>
    <div class="install-actions"><button id="install-dismiss">확인</button><button id="install-confirm" hidden>앱 설치</button></div>`
  document.body.append(dialog)
  const confirm=dialog.querySelector<HTMLButtonElement>('#install-confirm')!
  confirm.onclick=async()=>{
    const event=prompt
    if(!event)return
    prompt=undefined
    confirm.disabled=true
    try{
      await event.prompt()
      const choice=await event.userChoice
      if(choice.outcome==='accepted')remember()
      dialog.close()
    }catch{
      // Only one native prompt is allowed per captured event.
      refresh()
    }finally{confirm.disabled=false}
  }
  dialog.querySelector<HTMLButtonElement>('#install-dismiss')!.onclick=()=>dialog.close()
  dialog.onclose=()=>{
    dialog.remove()
    sheet=undefined
  }
  dialog.addEventListener('keydown',event=>event.stopPropagation())
  refresh()
  dialog.showModal()
  remember()
}
